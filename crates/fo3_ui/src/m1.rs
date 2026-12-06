// 0x00be8410 and 0x00be8170: button-state query and axis-field getter.
// Byte offsets are the owner-object offsets from the canon layout.

// current at +0x18f8 (256 bytes, 1 byte per button), previous at +0x19f8.
pub struct ButtonStates {
    pub current: [u8; 256],
    pub previous: [u8; 256],
}

// 0x00be8410: mode selects the edge/level test on bit 0x80.
pub fn query_button(states: &ButtonStates, button: i32, mode: i32) -> i32 {
    let mut result: i32 = 0;
    let idx = button as usize;
    match mode {
        0 => {
            if states.current[idx] & 0x80 != 0 {
                result = 1;
            }
        }
        1 => {
            if (states.previous[idx] & 0x80) == 0 && (states.current[idx] & 0x80) != 0 {
                result = 1;
            }
        }
        2 => {
            if (states.current[idx] & 0x80) == 0 && (states.previous[idx] & 0x80) != 0 {
                result = 1;
            }
        }
        3 => {
            if (states.current[idx] & 0x80) != (states.previous[idx] & 0x80) {
                result = 1;
            }
        }
        _ => {}
    }
    result
}

// Fields at +0x1b24, +0x1b28, +0x1b2c (4 bytes each).
pub struct AxisFields {
    pub at_1b24: i32,
    pub at_1b28: i32,
    pub at_1b2c: i32,
}

// 0x00be8170
pub fn axis_value(fields: &AxisFields, a: i32) -> i32 {
    match a {
        1 => fields.at_1b24,
        2 => fields.at_1b28,
        3 => fields.at_1b2c,
        _ => 0,
    }
}
