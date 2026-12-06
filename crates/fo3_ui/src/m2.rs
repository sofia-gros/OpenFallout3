// 0x00be81c0: binding-state query over three byte arrays and two scalar fields.
// tail[0] models the owner byte at +0x1b30; the three arrays sit at relative
// offsets 0x00 (current), 0x14 (previous) and 0x28 (extra), 1 byte per element.

pub struct BindingState {
    pub axis_value: i32, // field at +0x1b2c
    pub swap_field: u32, // field at +0x1b4c
    pub tail: Vec<u8>,
}

pub fn binding_query(state: &BindingState, a: i32, b: i32) -> i32 {
    let mut result: i32 = 0;
    if a != 8 && a != 9 {
        let mut idx: u32 = a as u32;
        if a == 0 {
            if state.swap_field != result as u32 {
                idx = 1;
            }
        } else if a == 1 {
            if state.swap_field != result as u32 {
                idx = 0;
            }
        }
        let i = idx as usize;
        match b {
            0 => {
                if state.tail[0x00 + i] & 0x80 != 0 {
                    result = 1;
                }
            }
            1 => {
                if state.tail[0x14 + i] & 0x80 == 0 {
                    if state.tail[0x00 + i] & 0x80 != 0 {
                        result = 1;
                    }
                }
            }
            2 => {
                if state.tail[0x00 + i] & 0x80 == 0 {
                    if state.tail[0x14 + i] & 0x80 != 0 {
                        result = 1;
                    }
                }
            }
            3 => {
                if (state.tail[0x14 + i] ^ state.tail[0x00 + i]) & 0x80 != 0 {
                    result = 1;
                }
            }
            4 => {
                if idx <= 7 && state.tail[0x28 + i] != 0 {
                    result = 1;
                }
            }
            _ => {}
        }
        return result;
    }
    if a == 8 {
        if state.axis_value > result {
            return 1;
        }
    } else {
        if state.axis_value < result {
            return 1;
        }
    }
    0
}
