// Band C models: next seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x0056a180: size-class singleton pool lookup.
pub fn pool_for_size(size: f32, create: bool, slots: &mut [Option<f32>; 2]) -> Option<f32> {
    if size > 32.0 {
        if slots[1].is_none() && create {
            slots[1] = Some(256.0);
        }
        slots[1]
    } else {
        if slots[0].is_none() && create {
            slots[0] = Some(32.0);
        }
        slots[0]
    }
}
