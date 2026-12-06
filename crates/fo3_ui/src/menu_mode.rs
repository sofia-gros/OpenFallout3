//! メニューモードスタック、キーボード処理、コントローラ入力状態。

/// VA 00620320 の所有者状態: モードスタックと現在状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeStack {
    pub modes: [i32; 10],
    pub state: i32,
}

/// VA 00620320: モード値をスタックへ積む。値 3 は先頭へ割り込む特殊経路。
pub fn push_menu_mode<N: FnMut()>(s: &mut ModeStack, value: i32, notify: &mut N) -> i32 {
    let mut index: i32;
    if value == 3 {
        let mut previous = s.modes[0];
        s.modes[0] = 3;
        index = 1;
        loop {
            let old = s.modes[index as usize];
            s.modes[index as usize] = previous;
            previous = old;
            if old == 0 {
                break;
            }
            index += 1;
            if !(index < 9) {
                break;
            }
        }
        if index == 1 {
            s.state = 3;
            notify();
        }
    } else {
        index = 0;
        while index < 10 && s.modes[index as usize] != 0 {
            index += 1;
        }
        if index >= 10 {
            return -1;
        }
        s.modes[index as usize] = value;
        if index == 0 {
            s.state = 3;
            if value != 1001 {
                notify();
            }
        } else if index == 1 && s.modes[0] == 1001 {
            notify();
        }
    }
    index
}

/// VA 00620960 の所有者状態: 修飾キー状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyboardState {
    pub modifiers: i32,
    pub shifted: bool,
}

/// VA 00620960: キーイベント処理。
/// translate: キー翻訳シーム (key, shifted) -> 文字コード。
/// escape_allowed: エスケープ抑止判定シーム。notify: 後段通知シーム。
pub fn keyboard_event<T: FnMut(i32, bool) -> i32, E: FnMut() -> bool, N: FnMut(u32)>(
    s: &mut KeyboardState,
    event: i32,
    key: i32,
    translate: &mut T,
    escape_allowed: &mut E,
    notify: &mut N,
) -> u32 {
    let mut result: u32 = 0;
    if event == 2 {
        if key == 0x2a || key == 0x36 {
            s.modifiers &= 0xfffb;
            s.shifted = false;
        } else if key == 0x38 || key == 0xb8 {
            s.modifiers &= 0xfffe;
        } else if key == 0x1d || key == 0x9d {
            s.modifiers &= 0xfffd;
        }
        notify(0);
    } else if event == 1 {
        let translated = translate(key, s.shifted);
        if translated == 0x1b && !escape_allowed() {
            result = 0;
        } else if translated == 8 {
            result = 0x80000000;
            notify(0x80000000);
        } else if translated == 0x7c {
            result = 0;
        } else if translated == 0xd {
            result = 0x80000008;
        } else if key == 0x2a || key == 0x36 {
            s.modifiers |= 4;
            s.shifted = true;
        } else if key == 0x38 || key == 0xb8 {
            s.modifiers |= 1;
        } else if key == 0x1d || key == 0x9d {
            s.modifiers |= 2;
        } else if key == 0xcb {
            result = 0x80000001;
            notify(0x80000001);
        } else if key == 0xcd {
            result = 0x80000002;
            notify(0x80000002);
        } else if key == 0xc8 {
            result = 0x80000003;
            notify(0x80000003);
        } else if key == 0xd0 {
            result = 0x80000004;
            notify(0x80000004);
        } else if key == 0xc7 {
            result = 0x80000005;
        } else if key == 0xcf {
            result = 0x80000006;
        } else if key == 0xd1 {
            result = 0x8000000a;
        } else if key == 0xc9 {
            result = 0x80000009;
        } else if key == 0xd3 {
            result = 0x80000007;
            notify(0x80000007);
        } else {
            result = translated as u32;
        }
    }
    result
}

/// VA 006211b0 用パッドスナップショット（前回/今回）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadSnap {
    pub buttons: u32,
    pub left_x: i32,
    pub left_y: i32,
    pub left_trigger: i32,
    pub right_trigger: i32,
}

/// VA 006211b0 のゲート状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadGates {
    pub present: bool,
    pub blocked_ui: bool,
    pub input_blocked: bool,
}

/// VA 006211b0: アクションの押下状態を返す (2=押した瞬間, 0=押下中, 1=離した瞬間, -1=無入力)。
/// prev=前回スナップショット, cur=今回スナップショット。
pub fn controller_action_state(gates: &PadGates, prev: &PadSnap, cur: &PadSnap, action: u32, use_thumbstick: bool) -> i32 {
    if !gates.present || gates.blocked_ui || gates.input_blocked {
        return 1;
    }
    let mask: u32 = match action {
        9 => 0x1000,
        10 => 0x2000,
        11 => 0x4000,
        12 => 0x8000,
        6 => 0x20,
        5 => 0x10,
        15 => 0x100,
        16 => 0x200,
        1 => 1,
        2 => 2,
        4 => 4,
        3 => 8,
        17 => 0x40,
        18 => 0x80,
        _ => 0,
    };
    if action == 13 || action == 14 {
        if action == 13 {
            if cur.left_trigger > 0 {
                return if prev.left_trigger > 0 { 0 } else { 2 };
            }
            return if prev.left_trigger > 0 { 1 } else { -1 };
        }
        if cur.right_trigger > 0 {
            return if prev.right_trigger > 0 { 0 } else { 2 };
        }
        return if prev.right_trigger > 0 { 1 } else { -1 };
    }
    if use_thumbstick {
        let dead_zone: i32 = 7849;
        let (old_direction, new_direction) = match mask {
            1 => (prev.left_y > dead_zone, cur.left_y > dead_zone),
            2 => (prev.left_y < -dead_zone, cur.left_y < -dead_zone),
            4 => (prev.left_x < -dead_zone, cur.left_x < -dead_zone),
            8 => (prev.left_x > dead_zone, cur.left_x > dead_zone),
            _ => {
                return digital_button(prev, cur, mask);
            }
        };
        if !old_direction {
            if new_direction {
                return 2;
            }
        } else {
            if !new_direction {
                return 1;
            }
            return 0;
        }
    }
    digital_button(prev, cur, mask)
}

/// VA 006211b0 のデジタルボタン判定部（トレース内のインライン式）。
fn digital_button(prev: &PadSnap, cur: &PadSnap, mask: u32) -> i32 {
    if cur.buttons & mask != 0 {
        return if prev.buttons & mask != 0 { 0 } else { 2 };
    }
    if prev.buttons & mask != 0 { 1 } else { -1 }
}
