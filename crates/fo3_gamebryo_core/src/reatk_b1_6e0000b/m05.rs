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
/// args は (型に依らず) 既に数値化された引数列。idx は 8 未満の間だけ進む。
pub fn pack_command(opcode: u32, ref_id: u32, type_ids: &[u8], args: &[i64], queue_mode: bool, handler_ok: Option<bool>, events: &mut Vec<Ev>) -> [i32; 10] {
    let mut msg = [0i32; 10];
    msg[0] = 0x1f;
    msg[1] = opcode as i32;
    msg[2] = ref_id as i32;
    // idx の初期値は3（種別・操作コード・参照IDの直後）。原典の上限は idx<8。
    let mut idx = 3usize;
    for (i, &t) in type_ids.iter().enumerate() {
        if idx < 8 {
            match t {
                2 => {
                    msg[idx] = f32::from_bits(args[i] as u32) as i32;
                    idx += 1;
                }
                1 | 8 | 4 | 6 => {
                    msg[idx] = args[i] as i32;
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
