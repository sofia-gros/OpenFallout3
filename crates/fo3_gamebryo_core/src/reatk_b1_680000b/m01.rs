//! m01: 終了時設定保存・登録・メニュー入力ハンドラ群。
use crate::reatk_b1_680000b::Log;

/// 0x006806f0: レンダラ設定と INI 設定を書き出し、OS グローバル経由の呼び出しを行い、
/// オプションメニューの再起動フラグ(bit22)が立っていればメッセージを表示して bit22 を落とす。
pub fn settings_exit(options_flags: Option<u32>, log: &mut Log) -> Option<u32> {
    log.push("write_renderer");
    log.push("write_ini");
    log.push("os_call");
    let mut flags = options_flags?;
    if (flags >> 22) & 1 == 1 {
        log.push("restart_msg");
        flags &= !0x400000;
    }
    Some(flags)
}

/// 0x00680960: グローバルが無ければ何もしない。登録呼び出しの後、
/// unk1A0 の bit0 で (0x2000,3) / (0x1000,1) のどちらかを呼ぶ。
pub fn iface_register(present: bool, unk1a0: u32, log: &mut Log) {
    if !present {
        return;
    }
    log.push("reg_fc4");
    if unk1a0 & 1 == 1 {
        log.push("call_2000_3");
    } else {
        log.push("call_1000_1");
    }
}

/// 0x006811b0 の入力（seam 化した呼び先結果とフィールド）。
#[derive(Default)]
pub struct Menu811b0In {
    pub m178_check: bool,
    pub flags_mask: u32,
    pub m1a0: u32,
    pub m1a4: f32,
    pub m1ac_present: bool,
    pub m1ac_check: bool,
    pub global_check: bool,
    pub tile_alpha_check: bool,
    pub mdc_check: bool,
    pub list_ready: bool,
    pub slider_value: f32,
    pub list_start: f32,
    pub input_check: bool,
    pub list_check2: bool,
    pub gate: bool,
    pub counter: u32,
    pub d710: bool,
    pub m54_value: f32,
}

/// 0x006811b0 の結果状態。
pub struct Menu811b0State {
    pub m1a0: u32,
    pub m1a4: f32,
    pub slider_call: Option<(i32, i32)>,
    pub counter: (u32, u32),
}

/// 0x006811b0: フラグ 14/15/20/18 を順に判定し、リストのスライダ追随と
/// カウンタ 0x1f4 到達時のフェード処理を行うメニューハンドラ。
pub fn menu_handler_811b0(inp: &Menu811b0In, log: &mut Log) -> (bool, Menu811b0State) {
    let mut st = Menu811b0State { m1a0: inp.m1a0, m1a4: inp.m1a4, slider_call: None, counter: (inp.counter, 0) };
    let flag = |n: u32| inp.flags_mask & (1 << n) != 0;
    if !inp.m178_check {
        return (false, st);
    }
    if flag(14) {
        st.m1a0 = (st.m1a0 & !0x4000) | 0x8000;
        return (true, st);
    }
    if flag(15) {
        if (inp.m1ac_present && inp.m1ac_check) || (!inp.m1ac_present && inp.global_check) {
            log.push("call_67c5a0_1");
        } else {
            log.push("call_6809b0");
        }
        st.m1a0 &= !0x8000;
        return (true, st);
    }
    if flag(20) && !inp.tile_alpha_check {
        log.push("call_67eea0");
        log.push("call_67e0f0");
        st.m1a0 &= !0x100000;
        return (true, st);
    }
    if flag(18) && !inp.mdc_check {
        log.push("call_67d800");
        return (true, st);
    }
    if inp.list_ready {
        let value = inp.slider_value;
        if value > st.m1a4 {
            let start = (inp.list_start + st.m1a4) as i32;
            st.slider_call = Some((start, start + (value - st.m1a4) as i32));
            st.m1a4 = value;
        }
        if inp.input_check && inp.list_check2 {
            log.push("v3_4_0");
        }
    }
    if inp.gate && inp.counter >= 0x1f4 {
        // カウンタ零化は外側の if の直下 (内側条件には掛からない)。
        // フェード呼び出しだけが内側条件の内側。
        if inp.d710 && inp.m54_value < 255.0 {
            log.push("fade_m54");
        }
        st.counter = (0, 0);
    }
    (true, st)
}

/// 0x00681440: リストが有効でフラグ 0x20000 が無ければ、リストが空になるまで
/// 項目追加を繰り返し、0x40000 が立っていれば都度クリア処理を呼んでフラグを落とす。
pub fn drain_list(
    enabled: bool,
    flag_20000: bool,
    flags: &mut u32,
    done: &mut dyn FnMut() -> bool,
    log: &mut Log,
) {
    if enabled && !flag_20000 {
        while !done() {
            log.push("call_6809b0");
            if *flags & 0x40000 != 0 {
                log.push("call_67d800");
                *flags &= !0x40000;
            }
        }
    }
}

/// 0x006814b0: グローバルが無ければ何もしない。ゲームパッド状態をタイルへ書き、
/// グローバルバイトへ保存し、bit12 が立っていれば更新呼び出しを行う。
pub fn gamepad_tile_update(
    present: bool,
    gamepad: i32,
    has_global: bool,
    bit12: bool,
    log: &mut Log,
) -> Option<u8> {
    if !present {
        return None;
    }
    log.push("set_1009");
    let stored = if has_global { Some(gamepad as u8) } else { None };
    if bit12 {
        log.push("call_6809b0");
    }
    stored
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn counter_zeroed_in_outer_gate_regardless_of_inner() {
        // 判別: 内側条件が偽 (d710=false / m54>=255) でも零化し、フェードは出ない。
        let mut inp = Menu811b0In::default();
        inp.m178_check = true;
        inp.gate = true;
        inp.counter = 0x200;
        inp.d710 = false;
        inp.m54_value = 100.0;
        let mut log = Vec::new();
        let (_, st) = menu_handler_811b0(&inp, &mut log);
        assert_eq!(st.counter, (0, 0));
        assert!(!log.iter().any(|e| *e == "fade_m54"));
        inp.d710 = true;
        inp.m54_value = 255.0;
        let mut log = Vec::new();
        let (_, st) = menu_handler_811b0(&inp, &mut log);
        assert_eq!(st.counter, (0, 0));
        assert!(!log.iter().any(|e| *e == "fade_m54"));
        inp.m54_value = 100.0;
        let mut log = Vec::new();
        let (_, st) = menu_handler_811b0(&inp, &mut log);
        assert_eq!(st.counter, (0, 0));
        assert!(log.iter().any(|e| *e == "fade_m54"));
        // 外側ゲートが偽なら零化しない。
        inp.gate = false;
        let (_, st) = menu_handler_811b0(&inp, &mut Vec::new());
        assert_eq!(st.counter, (0x200, 0));
    }
}
