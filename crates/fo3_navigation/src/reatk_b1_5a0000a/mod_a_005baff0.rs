// ---------- 0x005baff0 ----------
pub struct NavAction {
    pub descriptor_matches: bool,
    pub action: u32,
    pub triangle_index: u32,
}

pub fn dispatch_nav_action(
    action: Option<&NavAction>,
    enabled: u8,
    option: u8,
    triangle_valid: impl Fn(u32) -> bool,
    dispatch: impl Fn(&NavAction, u8, u8) -> u8,
) -> u8 {
    let mut result: u8 = 0;
    if let Some(a) = action {
        if a.descriptor_matches {
            match a.action {
                6 => {
                    if enabled == 0 {
                        result = 0;
                    } else {
                        // fallthrough into the 8/9 group
                        let valid = if triangle_valid(a.triangle_index) { 1u8 } else { 0 };
                        if valid != 0 {
                            result = 1; // action 6 is not 8 -> default of inner switch
                        }
                    }
                }
                8 | 9 => {
                    let valid = if triangle_valid(a.triangle_index) { 1u8 } else { 0 };
                    if valid != 0 {
                        result = if a.action == 8 { 0 } else { 1 };
                    }
                }
                _ => {
                    if enabled != 0 {
                        result = dispatch(a, enabled, option);
                    }
                }
            }
        }
    }
    result
}

