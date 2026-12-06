//! Band group 6: POV pair creation (x2), record read, location distance.
use crate::reatk_b1_5c0000b::{cross, mul, sqr, sub, swap32, P3};

#[derive(Debug, PartialEq)]
pub struct Pov5810 { pub kind: i32, pub center: P3, pub weight: f32, pub radius: f32, pub ref_index: u32 }
fn pov_pair(base: P3, edge_loc: P3, radius: f32, axis: P3, out: &mut Vec<Pov5810>) {
    let perp = cross(axis, sub(base, edge_loc));
    for s in [1.0f32, -1.0] {
        out.push(Pov5810 { kind: 4, center: crate::reatk_b1_5c0000b::add(base, mul(perp, radius * 1.01 * s)), weight: 1.0, radius, ref_index: 0xffffffff });
    }
}
/// 005d5810: when the locate seam succeeds for the start, two type-4 POV points are added to both
/// lists: centres = start +/- perp * radius * 1.01 where perp = cross(axis seam, start - edge
/// location), weight 1, radius = request radius seam, reference index all-ones, both edge vectors
/// zero. The same block then repeats for the goal with its own locate seam and difference.
pub fn v005d5810(start: P3, start_edge: Option<P3>, goal: P3, goal_edge: Option<P3>, radius: f32, axis: P3) -> Vec<Pov5810> {
    let mut out = Vec::new();
    if let Some(e) = start_edge { pov_pair(start, e, radius, axis, &mut out); }
    if let Some(e) = goal_edge { pov_pair(goal, e, radius, axis, &mut out); }
    out
}

/// 005c3590: identifier = first word, byte-swapped when the file swaps; then the reference seam
/// is set from the lookup seam applied to (file, data + 1). Returns (identifier, lookup result).
pub fn v005c3590(data: &[u32], swap: bool, lookup: impl FnOnce(&[u32]) -> u32) -> (u32, u32) {
    let id = if swap { swap32(data[0]) } else { data[0] };
    (id, lookup(&data[1..]))
}

/// 005cc190: target index = (u16) index, target mesh = mesh seam; vertex seam fills the centre;
/// distance = |centre - here| * scale seam constant (supplied, not invented).
pub fn v005cc190(index: u32, centre: P3, here: P3, scale_seam: f32) -> (u16, P3, f32) {
    (index as u16, centre, sqr(sub(centre, here)).sqrt() * scale_seam)
}
