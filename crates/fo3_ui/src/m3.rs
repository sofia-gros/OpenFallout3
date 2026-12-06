// 0x00be9590: force one logical control's state bit from the control table.
// Layout: control table [4][0x1c] bytes (row stride 0x1c, 1 byte per element);
// joystick axes at +0x54 (4 x i32, 4 bytes each), joystick buttons at +0x64
// (32 bytes), keyboard state at +0x18f8 (256 bytes), mouse buttons at +0x1b30
// (8 bytes), swap flag at +0x1b4c (i32).

pub struct ForceState {
    pub controls: [[u8; 0x1c]; 4],
    pub keyboard: [u8; 256],
    pub mouse_buttons: [u8; 8],
    pub swap_mouse: i32,
    pub joy_buttons: [u8; 32],
    pub joy_axis: [i32; 4],
    // Seam: global flag that forces the slot-3 route.
    pub force_slot3: bool,
    // Seam: calls to the slot-3 callee, in order.
    pub slot3_calls: Vec<u8>,
}

impl Default for ForceState {
    fn default() -> Self {
        ForceState {
            controls: [[0; 0x1c]; 4],
            keyboard: [0; 256],
            mouse_buttons: [0; 8],
            swap_mouse: 0,
            joy_buttons: [0; 32],
            joy_axis: [0; 4],
            force_slot3: false,
            slot3_calls: Vec::new(),
        }
    }
}

pub fn force_control(state: &mut ForceState, control: i32) {
    if control >= 0x0d {
        return;
    }
    let c = control as usize;
    let mut slot: usize = 0;
    if state.controls[slot][c] == 0xff {
        slot += 1;
    }
    if state.controls[slot][c] == 0xff {
        slot += 1;
    }
    if state.controls[slot][c] == 0xff {
        return;
    }
    if state.force_slot3 {
        slot = 3;
    }
    match slot {
        0 => {
            let key = state.controls[0][c] as usize;
            state.keyboard[key] |= 0x80;
        }
        1 => {
            let mut btn = state.controls[1][c];
            if btn == 0 && state.swap_mouse != 0 {
                btn = 1;
            } else if btn == 1 && state.swap_mouse != 0 {
                btn = 0;
            }
            state.mouse_buttons[btn as usize] |= 0x80;
        }
        3 => {
            let v = state.controls[3][c];
            state.slot3_calls.push(v);
        }
        _ => {
            let byte = state.controls[slot][c];
            if byte < 0x20 {
                state.joy_buttons[byte as usize] |= 0x80;
            } else {
                let axis_idx = (((byte as u32) >> 16) & 0xffff) as usize;
                let prev = state.joy_axis[axis_idx];
                let mut value: i32 = ((byte as u16 as i32) - 0x20) * 0x1194;
                if prev != -1 {
                    let delta: i32 = prev - value;
                    if delta.abs() == 9000 {
                        value += (delta as f32 * 0.5) as i32;
                    } else if delta.abs() == 27000 {
                        value = 31500;
                    }
                }
                state.joy_axis[axis_idx] = value;
            }
        }
    }
}
