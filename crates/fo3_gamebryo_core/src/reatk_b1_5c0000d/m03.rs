//! Distance-gated ground probe query (address in MAPPING.md).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl P3 {
    /// Planar (XY) length of the difference, as in the original Length2D call.
    pub fn planar_len_to(self, o: P3) -> f32 {
        let dx = o.x - self.x;
        let dy = o.y - self.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// 005cdad0: build the query point from the parameter seam, read the stored
/// point from the settings seam, and take the planar distance. Only when the
/// distance is NOT strictly below the threshold field seam does the body run:
/// a checker object is constructed (position plus the parameter's mesh seam
/// result) and tested against the settings' field seam; on success, if a probe
/// seam exists and the point is below it, return false, otherwise return true.
/// Every other path returns false. Checker/probe are closure seams so their
/// call order and short-circuiting match the original.
pub fn v005cdad0(
    param_pos: P3,
    stored_pos: P3,
    threshold: f32,
    mut check: impl FnMut(P3) -> bool,
    probe: Option<&mut dyn FnMut(P3) -> bool>,
) -> bool {
    let dist = stored_pos.planar_len_to(param_pos);
    if !(dist < threshold) {
        if check(param_pos) {
            if let Some(is_below) = probe {
                if !is_below(param_pos) {
                    return false;
                }
            }
            return true;
        }
    }
    false
}
