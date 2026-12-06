// 0056ccd0: three-way position resolution then containment re-check.
// Branch order: ground-height seam hit -> out=current with z=height;
// else actor with saved cell == this cell -> saved position; else non-actor
// ref with starting transform and its cell state==6 -> that position. If
// found: build bounds from two plane AABB corners (hi of plane2, lo of
// plane5) after havok conversion seam; found = contains. If not found:
// fallback seam writes out.
pub fn resolve_bound_0056ccd0(ground: Option<f32>, is_actor: bool, saved_same_cell: bool,
    saved_pos: [f32; 3], start: Option<([f32; 3], Option<u8>)>, current: [f32; 3],
    bounds_contains: bool, fallback: [f32; 3]) -> [f32; 3] {
    let mut out = current; let mut found = false;
    if let Some(h) = ground { out = current; out[2] = h; found = true; }
    else if is_actor && saved_same_cell { out = saved_pos; found = true; }
    else if !is_actor {
        if let Some((pos, state)) = start {
            if state == Some(6) { out = pos; found = true; }
        }
    }
    if found { found = bounds_contains; }
    if !found { out = fallback; }
    out
}
