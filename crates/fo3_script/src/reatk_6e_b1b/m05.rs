//! その5: 起動切替・UI 更新判定・コマンド送信・キュー送信。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    Sleep(u32),
    MovieStop,
    MoviePlay,
    MovieAdvance,
    AdRefresh,
    ClearCellFlag(i32, i32),
    OsRefresh,
    WindowAdjust(i32, i32),
    CleanupCall,
    PlayerAction(u8),
    PlayerRefresh,
    ShowCall,
    HideCall,
    InterfaceCall(i32),
    ForwardDirect,
    EnqueuePacket(u8),
    DebugBreak,
}

/// 0x006e9380: 有効化時は待機→動画処理→広告→全セル走査→OS 更新→（任意）ウィンドウ調整。
/// 無効化時は掃除とプレイヤー処理。常時 true を返す。
/// wait_ready は待機オブジェクトの ready を引く seam（呼ばれた回数だけ Sleep を記録）。
#[allow(clippy::too_many_arguments)]
pub fn activation_toggle(
    active: bool,
    wait_ready: &mut dyn FnMut() -> bool,
    movie_has: bool,
    movie_active: bool,
    ad_present: bool,
    grid_count: i32,
    cell: &mut dyn FnMut(i32, i32) -> Option<(bool, Option<u32>)>,
    windowed: bool,
    width: i32,
    height: i32,
    cleanup_flag: bool,
    player_present: bool,
    player_gate: bool,
    events: &mut Vec<Ev>,
) -> bool {
    if active {
        while !wait_ready() {
            events.push(Ev::Sleep(5));
        }
        if movie_has {
            events.push(Ev::MovieStop);
            events.push(Ev::MoviePlay);
        }
        if movie_active {
            events.push(Ev::MovieAdvance);
        }
        if ad_present {
            events.push(Ev::AdRefresh);
        }
        for i in 0..grid_count {
            for j in 0..grid_count {
                if let Some((found, flags)) = cell(i, j) {
                    if found {
                        if let Some(f) = flags {
                            if f != 0 {
                                events.push(Ev::ClearCellFlag(i, j));
                            }
                        }
                    }
                }
            }
        }
        events.push(Ev::OsRefresh);
        if windowed {
            events.push(Ev::WindowAdjust(width, height));
        }
    } else {
        if cleanup_flag {
            events.push(Ev::CleanupCall);
        }
        if player_present && player_gate {
            events.push(Ev::PlayerAction(1));
            events.push(Ev::PlayerRefresh);
        }
    }
    true
}

/// 0x006ed400: UI の表示／非表示の複合判定。短絡順序は原典どおりに seam を呼ぶ。
pub struct UiGate<'a> {
    pub flag_f3: bool,
    pub flag_f1: bool,
    pub flag_f0: bool,
    pub controls: Option<&'a mut dyn FnMut() -> bool>,
    pub menu_open: &'a mut dyn FnMut(i32) -> bool,
    pub menu_flags: &'a mut dyn FnMut(i32, i32) -> bool,
    pub menu_obj_blocked: Option<bool>,
    pub busy_a: &'a mut dyn FnMut() -> bool,
    pub busy_b: &'a mut dyn FnMut() -> bool,
    pub busy_c: &'a mut dyn FnMut() -> bool,
    pub busy_d: &'a mut dyn FnMut() -> bool,
    pub iface: &'a mut dyn FnMut(i32) -> bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiOutcome {
    Show,
    Nothing,
    Hide,
}

pub fn ui_update(g: &mut UiGate) -> UiOutcome {
    let cond = g.flag_f3
        && ((g.controls.is_some() && g.controls.as_mut().map(|c| c()).unwrap_or(false))
            || !((g.menu_open)(0x3f1)
                || g.menu_obj_blocked.map(|b| !b).unwrap_or(false)
                || (g.menu_flags)(0x420, 0xb)
                || (g.menu_flags)(0x3e9, 0xb)))
        && !(g.busy_a)()
        && !(g.busy_b)()
        && !g.flag_f1;
    if cond {
        if g.flag_f0 {
            return UiOutcome::Show;
        }
        return UiOutcome::Nothing;
    }
    if !g.flag_f1 {
        return UiOutcome::Nothing;
    }
    if g.controls.is_none() || g.controls.as_mut().map(|c| c()).unwrap_or(false) {
        return UiOutcome::Nothing;
    }
    if !g.flag_f3 || (g.busy_c)() || ((g.busy_b)() && !(g.busy_d)()) || (g.menu_open)(0x3f1) || (g.menu_open)(0x420) {
        if !(g.iface)(1) && !(g.menu_flags)(0x41e, 0) && !(g.menu_flags)(0x3f6, 0) && !(g.menu_flags)(0x424, 0) {
            return UiOutcome::Hide;
        }
    }
    UiOutcome::Nothing
}

/// 0x006f2050: 可変長引数をコマンド表の型IDでメッセージへ詰める。
/// 型 2 は double を float へ変換し、そのビット列を格納する
/// (数値としての変換ではない)。型 1/8 は int 引数をそのまま格納する。
/// 型 4/6 は参照ポインタを読み、null なら 0、非 null なら参照先の
/// refID を格納する。idx は 8 未満の間だけ進む。
/// 型 ID と引数の型が対応しない組み合わせは原典では起きないため、
/// 格納せず idx も進めない。
pub fn pack_command(opcode: u32, ref_id: u32, type_ids: &[u8], args: &[CmdArg], queue_mode: bool, handler_ok: Option<bool>, events: &mut Vec<Ev>) -> [i32; 10] {
    let mut msg = [0i32; 10];
    msg[0] = 0x1f;
    msg[1] = opcode as i32;
    msg[2] = ref_id as i32;
    // idx の初期値は3（種別・操作コード・参照IDの直後）。原典の上限は idx<8。
    let mut idx = 3usize;
    for (i, &t) in type_ids.iter().enumerate() {
        if idx < 8 {
            match (t, args.get(i).copied()) {
                (2, Some(CmdArg::Double(d))) => {
                    msg[idx] = (d as f32).to_bits() as i32;
                    idx += 1;
                }
                (1 | 8, Some(CmdArg::Int(v))) => {
                    msg[idx] = v;
                    idx += 1;
                }
                (4 | 6, Some(CmdArg::Ref(r))) => {
                    msg[idx] = r.map(|id| id as i32).unwrap_or(0);
                    idx += 1;
                }
                _ => {}
            }
        }
    }
    if queue_mode {
        if handler_ok != Some(true) {
            events.push(Ev::DebugBreak);
        }
        return msg;
    }
    events.push(Ev::ForwardDirect);
    msg
}

/// 0x006f2710: アクターが有効なら種別0xcのパケットをキュー／直接送信する。
pub fn send_actor_packet(actor_present: bool, actor_valid: bool, queue_mode: bool, enqueue_ok: bool, events: &mut Vec<Ev>) {
    if !actor_present || !actor_valid {
        return;
    }
    if queue_mode {
        if !enqueue_ok {
            events.push(Ev::DebugBreak);
        } else {
            events.push(Ev::EnqueuePacket(0xc));
        }
    } else {
        events.push(Ev::ForwardDirect);
    }
}


/// 0x006f2050 の可変長引数 1 個。原典は型 ID ごとに異なる型で引数を取る:
/// 型 2 は double、型 1/8 は int、型 4/6 は参照オブジェクトへのポインタ。
/// `Ref(None)` は null ポインタ、`Ref(Some(id))` は参照先の refID を表す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CmdArg {
    Double(f64),
    Int(i32),
    Ref(Option<u32>),
}


#[cfg(test)]
mod pack_command_tests {
    use super::*;

    #[test]
    fn float_arg_stores_converted_bits_not_numeric_value() {
        // 型 2: double 1.5 → float 1.5 のビット列 0x3FC00000。
        // 旧下書きの数値変換 (f32 as i32) なら 1 になっていた。
        let mut ev = Vec::new();
        let msg = pack_command(0x1000, 7, &[2], &[CmdArg::Double(1.5)], false, None, &mut ev);
        assert_eq!(msg[0], 0x1f);
        assert_eq!(msg[1], 0x1000);
        assert_eq!(msg[2], 7);
        assert_eq!(msg[3], 0x3FC0_0000u32 as i32);
        assert_eq!(ev, vec![Ev::ForwardDirect]);
    }

    #[test]
    fn float_arg_rounds_double_to_float() {
        // double の 0.1 は float へ丸めてからビット列を格納する。
        // double のビット列をそのまま読む旧形では一致しない値になる。
        let mut ev = Vec::new();
        let msg = pack_command(0x1000, 0, &[2], &[CmdArg::Double(0.1)], false, None, &mut ev);
        assert_eq!(msg[3], 0.1f32.to_bits() as i32);
    }

    #[test]
    fn ref_args_store_ref_id_or_zero_for_null() {
        // 型 4/6: 非 null は参照先の refID、null は 0。
        // int 引数をそのまま格納する旧形とは異なる。
        let mut ev = Vec::new();
        let msg = pack_command(
            0x1000,
            0,
            &[4, 6, 4],
            &[
                CmdArg::Ref(Some(0x00AB_CDEF)),
                CmdArg::Ref(None),
                CmdArg::Ref(Some(0)),
            ],
            false,
            None,
            &mut ev,
        );
        assert_eq!(msg[3], 0x00AB_CDEF);
        assert_eq!(msg[4], 0);
        assert_eq!(msg[5], 0);
    }

    #[test]
    fn int_args_and_idx_cap() {
        // 型 1/8 は int そのまま。idx は 8 で止まり、6 個目以降は格納されない。
        let mut ev = Vec::new();
        let args: Vec<CmdArg> = (0..7).map(|i| CmdArg::Int(100 + i)).collect();
        let msg = pack_command(0x1000, 0, &[1, 8, 1, 8, 1, 8, 1], &args, true, Some(true), &mut ev);
        assert_eq!(&msg[3..8], &[100, 101, 102, 103, 104]);
        assert_eq!(msg[8], 0);
        assert_eq!(msg[9], 0);
        assert!(ev.is_empty());
    }

    #[test]
    fn queue_mode_handler_failure_records_debug_break() {
        let mut ev = Vec::new();
        let _ = pack_command(0x1000, 0, &[], &[], true, Some(false), &mut ev);
        assert_eq!(ev, vec![Ev::DebugBreak]);
    }
}