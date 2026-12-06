// 0x0056c910: indexed singleton lookup; only indices 0 and 1 exist.
pub fn indexed_singleton(
    index: i32,
    create: bool,
    param_a: f32,
    param_b: f32,
    slots: &mut [Option<f32>; 2],
) -> Option<f32> {
    match index {
        0 => {
            if slots[0].is_none() && create {
                slots[0] = Some(param_a);
            }
            slots[0]
        }
        1 => {
            if slots[1].is_none() && create {
                slots[1] = Some(param_b);
            }
            slots[1]
        }
        _ => None,
    }
}
