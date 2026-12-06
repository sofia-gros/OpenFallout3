// 0x006275f0 frame update (modelled sections) and 0x0062b620 console editor.

// Mode-change dispatch for mode 1 (returns the seam argument).
pub fn mode1_dispatch(vf22c: bool, vf214: bool, check: i32, pred_c: bool, pred_13: bool, pred_15: bool, hud_flags: i32) -> Option<i32> {
    if vf22c {
        return Some(7);
    }
    if vf214 {
        return Some(1);
    }
    if check != 0x17 {
        if pred_c {
            return Some(0xc);
        }
        if pred_13 {
            return Some(0x13);
        }
        if pred_15 {
            return Some(0x15);
        }
        if hud_flags != 4 {
            return Some(2);
        }
        return Some(8);
    }
    None
}

// Mode-change dispatch for mode 5.
pub fn mode5_dispatch(active: i32) -> i32 {
    match active {
        0x3f1 => 6,
        0x420 => 7,
        1 | 0x13 | 0x3ea | 0x3eb | 0x3f6 | 0x3ff => 3,
        0x3f0 => 9,
        0x3ef => 5,
        0x403 | 0x418 => 0xe,
        0x3e9 => 0x11,
        0x41f => 0xf,
        0x421 => 0x10,
        0x424 => 0x12,
        _ => 4,
    }
}

// Held-time accumulation.
pub fn held_accum(current: f32, held: bool, dt: f32) -> f32 {
    if held {
        current + dt
    } else {
        0.0
    }
}

// Console wheel index wrap (in the keyboard/wheel tail of 0x006275f0).
pub fn wheel_wrap(current: i32, dir_up: bool, list_len: u32) -> i32 {
    let mut idx = current + if dir_up { 1 } else { -1 };
    let last = list_len.wrapping_sub(1);
    if idx < -1 {
        idx = last as i32;
    } else if (idx as u32) > last {
        idx = -1;
    }
    idx
}

// ---- 0x0062b620 console text editor core ----

pub const KEY_ENTER: i32 = 0x80000008u32 as i32;
pub const KEY_BACKSPACE: i32 = 0x80000000u32 as i32;
pub const KEY_DELETE: i32 = 0x80000007u32 as i32;
pub const KEY_LEFT: i32 = 0x80000001u32 as i32;
pub const KEY_RIGHT: i32 = 0x80000002u32 as i32;
pub const KEY_HIST_UP: i32 = 0x80000003u32 as i32;
pub const KEY_HIST_DOWN: i32 = 0x80000004u32 as i32;
pub const KEY_HOME: i32 = 0x80000005u32 as i32;
pub const KEY_END: i32 = 0x80000006u32 as i32;
pub const KEY_PAGE_A: i32 = 0x80000009u32 as i32;
pub const KEY_PAGE_B: i32 = 0x8000000au32 as i32;

// Strip a trailing cursor marker and locate the cursor, as the canon prologue.
// Returns (text without marker handling applied, cursor, length incl. marker).
pub fn console_prepare(captured: &[u8]) -> (Vec<u8>, usize, usize) {
    let mut text = captured.to_vec();
    let mut length = text.len();
    if length > 0 && text[length - 1] == b'|' {
        length -= 1;
        if length < text.len() {
            text[length] = 0;
        }
    }
    let mut cursor = 0usize;
    while cursor < length {
        if text[cursor] == b'|' {
            break;
        }
        cursor += 1;
    }
    if cursor == length {
        if text.len() <= length {
            text.push(b'|');
        } else {
            text[length] = b'|';
        }
        length += 1;
    }
    (text, cursor, length)
}

// Enter-path newline fix-up loop.
pub fn console_newline_fix(text: &mut Vec<u8>, length: &mut usize) {
    let mut i = 0usize;
    while i < *length {
        if text[i] == b'\n' {
            if i > 0 && text[i - 1] == b'-' {
                let mut j = i - 1;
                while j < *length {
                    text[j] = if j + 2 < text.len() { text[j + 2] } else { 0 };
                    j += 1;
                }
                *length = length.saturating_sub(2);
            } else {
                text[i] = b' ';
            }
            if i < *length && text[i] == b'\n' {
                text[i] = b' ';
            }
        }
        i += 1;
    }
}

// Non-enter editing keys. text is the prepared buffer (with '|' cursor).
pub fn console_edit(text: &mut Vec<u8>, length: &mut usize, cursor: &mut usize, key: i32, history: &[String], history_index: &mut i32) -> bool {
    if key == KEY_BACKSPACE {
        if *length > 0 && *cursor > 0 {
            *length -= 1;
            let mut i = *cursor;
            while i < *length {
                text[i] = text[i + 1];
                i += 1;
            }
            if *length < text.len() {
                text[*length] = 0;
            }
            text[*cursor - 1] = b'|';
        }
        true
    } else if key == KEY_DELETE {
        if *cursor < *length {
            *length -= 1;
            let mut i = *cursor;
            while i < *length {
                text[i] = text[i + 1];
                i += 1;
            }
            if *length < text.len() {
                text[*length] = 0;
            }
            text[*cursor] = b'|';
        }
        true
    } else if key == KEY_HIST_UP {
        if !history.is_empty() {
            *history_index += 1;
            let max = history.len() as i32 - 1;
            if *history_index > max {
                *history_index = max;
            }
            let s = history[*history_index as usize].clone();
            *text = s.into_bytes();
            *length = text.len();
            *cursor = *length;
        }
        true
    } else if key == KEY_HIST_DOWN {
        if !history.is_empty() {
            *history_index -= 1;
            if *history_index < 0 {
                *history_index = 0;
            }
            let s = if *history_index > 0 {
                history.get(*history_index as usize).cloned().unwrap_or_default()
            } else {
                String::new()
            };
            *text = s.into_bytes();
            *length = text.len();
            *cursor = *length;
        }
        true
    } else if key == KEY_LEFT {
        if *length > 0 && *cursor > 0 {
            text[*cursor] = text[*cursor - 1];
            text[*cursor - 1] = b'|';
            *cursor -= 1;
        }
        true
    } else if key == KEY_RIGHT {
        if *length > 0 && *cursor + 1 < *length {
            text[*cursor] = text[*cursor + 1];
            text[*cursor + 1] = b'|';
            *cursor += 1;
        }
        true
    } else if key == KEY_HOME {
        if *length > 0 && *cursor > 0 {
            while *cursor > 0 {
                text[*cursor] = text[*cursor - 1];
                *cursor -= 1;
            }
            text[0] = b'|';
        }
        true
    } else if key == KEY_END {
        if *length > 0 && *cursor + 1 < *length {
            let mut i = *cursor;
            while i < *length - 1 {
                text[i] = text[i + 1];
                i += 1;
            }
            text[*length - 1] = b'|';
            *cursor = *length - 1;
        }
        true
    } else if key == KEY_PAGE_A || key == KEY_PAGE_B {
        true
    } else if key > 0 {
        // insert a printable character at the cursor
        *length += 1;
        while text.len() <= *length {
            text.push(0);
        }
        let mut i = *length;
        while i > *cursor {
            text[i] = text[i - 1];
            i -= 1;
        }
        text[*cursor] = key as u8;
        text[*cursor + 1] = b'|';
        *cursor += 1;
        true
    } else {
        false
    }
}

// Gate for the whole handler.
pub fn console_gate(active: i32, manager_field: i32, player_present: bool, player_check: bool, key: i32) -> bool {
    if active > 0 && (manager_field != 1 || (player_present && player_check)) {
        return key != 0;
    }
    false
}
