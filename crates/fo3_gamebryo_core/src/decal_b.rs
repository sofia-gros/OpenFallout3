//! VA 0x005b2560: limb decal builder — computable core (strip cursor walk,
//! opacity, compaction). Streams/matrices are seams.
use crate::decal_a::{decode_part_id, P3};

/// Opacity factor of the limb variant: dot(normal, localDir) seam value times
/// (1 - |res.z| * falloff seam).
pub fn limb_opacity(normal_dot_local: f32, res_z: f32, falloff: f32) -> f32 {
    normal_dot_local * (1.0 - res_z.abs() * falloff)
}

pub fn limb_coord(res: P3, extent: f32, opacity: f32) -> P3 {
    P3 { x: res.x / extent + 0.5, y: res.y / extent + 0.5, z: opacity }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CursorStep { Degenerate, Tested(bool) }

/// One triangle of the strip/list walk in 0x005b2560.
/// `strip` is the original's per-part strip flag. Degenerate triangles toggle
/// the flip flag only in strip mode and advance the cursor by 1 (strip) or 3.
/// Returns (cursor_advance, flip_after, accepted).
pub fn walk_triangle(strip: bool, degenerate: bool, accepted_test: bool, flip: bool) -> (usize, bool, bool) {
    if degenerate {
        let flip = if strip { !flip } else { flip };
        return (if strip { 1 } else { 3 }, flip, false);
    }
    let accepted = accepted_test;
    let flip = if strip { !flip } else { flip };
    (if strip { 1 } else { 3 }, flip, accepted)
}

/// Whether an accepted triangle's indices need the parity swap: strip mode
/// with flip set at insertion time (caller passes the pre-toggle flip state
/// as in the body, where the swap test reads the flag before the end-of-
/// triangle toggle — modelled here as the flag value at acceptance).
pub fn needs_swap(strip: bool, flip_at_accept: bool) -> bool { strip && flip_at_accept }

/// Selection pass identical in shape to the other decal builder: returns
/// (triangle_index_total as u16 accumulation, any, kept count).
pub fn limb_select(parts: &[(bool, u16, u16)], mask: u32) -> (u16, bool, u32) {
    let mut a: u16 = 0;
    let mut any = false;
    let mut keep = 0u32;
    for &(enabled, id, tri) in parts {
        let decoded = decode_part_id(id);
        if enabled && (mask & (1u32 << (decoded + 1))) != 0 {
            any = true;
            a = a.wrapping_add(tri);
            keep += 1;
        }
    }
    (a, any, keep)
}

/// Compaction of bone weights: keep entries whose vertex survives the map.
pub fn compact_weights(weights: &[(u16, f32)], map: &[i32]) -> Vec<(u16, f32)> {
    let mut out = Vec::new();
    for &(idx, w) in weights {
        if map[idx as usize] != -1 {
            out.push((map[idx as usize] as u16, w));
        }
    }
    out
}
