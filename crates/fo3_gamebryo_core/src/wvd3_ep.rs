// WV-D3 bundle B batch 42: six routines (0x00959600,
// 0x009597d0, 0x00959db0, 0x00959e00, 0x00959e60, 0x00959f00).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const RESERVE_CALL23: u32 = 0x0090_1e90;

/// A transform for 0x00959600: three quads (first, rotation,
/// last).
#[derive(Clone, Copy)]
pub struct Transform59600 {
    pub first: [f32; 4],
    pub rotation: [f32; 4],
    pub last: [f32; 4],
}

fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

fn dot4(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// 0x00959600 - blend two transforms: the first and last
/// quads lerp directly. The rotation: when the dot of the two
/// rotations is negative, the second rotation is scaled by
/// the premise constant (the negation constant); the output
/// rotation lerps toward it; when its squared length is below
/// 1.1920928955078125e-7, it becomes (0, 0, 0, 1), else it is
/// normalized (computed for real).
pub fn und_959600(a: &Transform59600, b: &Transform59600, t: f32, neg: f32) -> Transform59600 {
    let first = lerp4(a.first, b.first, t);
    let mut rotation = b.rotation;
    if dot4(a.rotation, b.rotation) < 0.0 {
        for v in rotation.iter_mut() {
            *v *= neg;
        }
    }
    let mut dest = lerp4(a.rotation, rotation, t);
    let length = dot4(dest, dest);
    if length < 1.1920928955078125e-7 {
        dest = [0.0, 0.0, 0.0, 1.0];
    } else {
        let inv = 1.0 / length.sqrt();
        for v in dest.iter_mut() {
            *v *= inv;
        }
    }
    Transform59600 {
        first,
        rotation: dest,
        last: lerp4(a.last, b.last, t),
    }
}

/// 0x009597d0 - insert shorts at the index: the modelled
/// array (a vector and a capacity state): when the masked
/// capacity is below the new size, it reserves (0x00901e90
/// with (the doubled-or-needed capacity, 2)) and the capacity
/// updates; the tail shifts up and the new values copy in
/// (both are the source's backward copies, equal to a slice
/// insert).
pub fn und_9597d0(
    seam: Seam,
    this: &mut Obj,
    data: &mut Vec<i16>,
    capacity: &mut i64,
    index: usize,
    values: &[i16],
) {
    let new_size = data.len() as i64 + values.len() as i64;
    let cap = *capacity & 0x3fff_ffff;
    if cap < new_size {
        let cap2 = 2 * cap;
        let new_cap = if new_size < cap2 { cap2 } else { new_size };
        seam_call(seam, RESERVE_CALL23, this, &[new_cap, 2]);
        *capacity = (*capacity & !0x3fff_ffff) | new_cap;
    }
    let tail: Vec<i16> = data.drain(index..).collect();
    data.extend_from_slice(values);
    data.extend_from_slice(&tail);
}

/// 0x00959db0 - copy the twelve values (this floats at
/// +0x20, per the source layout) to the out array.
pub fn und_959db0(this: &Obj, out: &mut [f32; 12]) {
    for i in 0..12usize {
        out[i] = this.f32_at(0x20 + 4 * i);
    }
}

/// 0x00959e00 - copy the twelve values (this floats at a
/// premise offset) to the out array.
pub fn und_959e00(this: &Obj, out: &mut [f32; 12], values_off: usize) {
    for i in 0..12usize {
        out[i] = this.f32_at(values_off + 4 * i);
    }
}

/// 0x00959e60 - copy the twelve floats from the source object
/// (premise) into this data member (premise offset).
pub fn und_959e60(this: &mut Obj, objs: &[Obj], source: i64, data_off: usize) {
    for i in 0..12usize {
        let v = objs[(source - 1) as usize].f32_at(4 * i);
        this.set_f32(data_off + 4 * i, v);
    }
}

/// 0x00959f00 - read the rotation: the twelve floats at the
/// premise offset are returned.
pub fn und_959f00(this: &Obj, rot_off: usize) -> [f32; 12] {
    let mut out = [0.0f32; 12];
    for i in 0..12usize {
        out[i] = this.f32_at(rot_off + 4 * i);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_identity() {
        let a = Transform59600 {
            first: [0.0; 4],
            rotation: [0.0, 0.0, 0.0, 1.0],
            last: [0.0; 4],
        };
        let out = und_959600(&a, &a, 0.5, -1.0);
        assert_eq!(out.rotation, [0.0, 0.0, 0.0, 1.0]);
    }
}
