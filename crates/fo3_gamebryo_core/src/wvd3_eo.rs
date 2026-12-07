// WV-D3 bundle B batch 41: six routines (0x00957d70,
// 0x00957eb0, 0x00957f00, 0x00957f50, 0x00957fb0, 0x00958030).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BLEND_CALL22: u32 = 0x0095_9600;
pub const MEMBER_CALL22: u32 = 0x004e_5c20;

/// 0x00957d70 - copy the active transforms: over the list's
/// count (premise) of items (their active byte at a premise
/// offset): an active item's quad copies from the source
/// array to the destination array at the same index.
pub fn und_957d70(objs: &[Obj], items: &[i64], src: &[[f32; 4]], dst: &mut [[f32; 4]], active_off: usize) {
    for (i, &item) in items.iter().enumerate() {
        if objs[(item - 1) as usize].byte(active_off) != 0 {
            dst[i] = src[i];
        }
    }
}

/// 0x00957eb0 - blend each pair: the sibling blend
/// (0x00959600 with (the index, the weight)) runs for each
/// of the n elements (the transform objects are
/// premise-indexed).
pub fn und_957eb0(seam: Seam, heap: &mut Obj, weights: &[f32]) {
    for (i, &w) in weights.iter().enumerate() {
        seam_call(seam, BLEND_CALL22, heap, &[i as i64, w.to_bits() as i64]);
    }
}

/// 0x00957f00 - blend each pair at t: the sibling blend
/// (0x00959600 with (the index, t)) runs for each of the n
/// elements.
pub fn und_957f00(seam: Seam, heap: &mut Obj, n: usize, t: f32) {
    for i in 0..n {
        seam_call(seam, BLEND_CALL22, heap, &[i as i64, t.to_bits() as i64]);
    }
}

/// 0x00957f50 - blend at indexed offsets: for each index,
/// the byte offset is the index value times 48 and the
/// sibling blend (0x00959600 with (the offset, the scale))
/// runs.
pub fn und_957f50(seam: Seam, heap: &mut Obj, indices: &[i16], scale: f32) {
    for &idx in indices {
        let offset = idx as i64 * 48;
        seam_call(seam, BLEND_CALL22, heap, &[offset, scale.to_bits() as i64]);
    }
}

/// 0x00957fb0 - accumulate the scale up the chain: the out
/// quad starts as the premise global quad; while the bone is
/// not -1, it is multiplied componentwise by the pose quad
/// for that bone (premise quads) and the bone becomes its
/// parent (premise parent indices, -1 ends).
pub fn und_957fb0(parents: &[i64], scales: &[[f32; 4]], bone: i64, global: [f32; 4]) -> [f32; 4] {
    let mut out = global;
    let mut bone = bone;
    while bone != -1 {
        let s = scales[bone as usize];
        for i in 0..4 {
            out[i] = s[i] * out[i];
        }
        bone = parents[bone as usize];
    }
    out
}

/// 0x00958030 - run each item's member call (0x004e5c20
/// folded onto the item with the member offset) for the n
/// premise items.
pub fn und_958030(seam: Seam, objs: &mut [Obj], items: &[i64], member_off: i64) {
    for &item in items {
        seam_call(seam, MEMBER_CALL22, &mut objs[(item - 1) as usize], &[member_off]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fb0_chain() {
        let parents = vec![-1, 0];
        let scales = vec![[2.0, 2.0, 2.0, 2.0], [3.0, 3.0, 3.0, 3.0]];
        let out = und_957fb0(&parents, &scales, 1, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(out, [6.0, 6.0, 6.0, 6.0]);
    }
}
