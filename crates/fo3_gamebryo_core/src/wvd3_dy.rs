// WV-D3 bundle B batch 28 (part 1): five routines (0x007b6160,
// 0x007b6300, 0x007b6aa0, 0x007b7070, 0x007b7b40). The large
// 0x007b4de0 lives in wvd3_dz.rs. The shared state layout for
// the first three (premise): timestamp float +0x00, vector
// triple +0x04, identity word +0x10, node word +0x14, speed
// float +0x18, actor factor float +0x1c, window floats +0x20
// and +0x24.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const SPECIAL_CALL: u32 = 0x0076_4ea0;
pub const FILL_CALL: u32 = 0x0059_fb50;
pub const LOOKUP_CALL: u32 = 0x0047_7d90;
pub const NODE_CALL: u32 = 0x0042_4d50;
pub const NODE_FILL: u32 = 0x004e_9330;
pub const FLAGS_CALL2: u32 = 0x004a_4bc0;
pub const CALC_CALL2: u32 = 0x0058_3840;
pub const APPLY_CALL3: u32 = 0x007b_6620;
pub const VAL_CALL3: u32 = 0x006f_b050;
pub const VAL_CALL4: u32 = 0x006f_5de0;
pub const GETVALUE_S: u32 = 0xFFFF_01df;
pub const ISFLAGGED_S: u32 = 0xFFFF_01e0;
pub const ABOVE_S: u32 = 0xFFFF_01e1;
pub const BELOW_S: u32 = 0xFFFF_01e2;

fn vlen(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn get_vec(this: &Obj, off: usize) -> [f32; 3] {
    [this.f32_at(off), this.f32_at(off + 4), this.f32_at(off + 8)]
}

fn set_vec(this: &mut Obj, off: usize, v: [f32; 3]) {
    this.set_f32(off, v[0]);
    this.set_f32(off + 4, v[1]);
    this.set_f32(off + 8, v[2]);
}

/// 0x007b6160 - the cached direction point: when the time
/// since the stamp is under 0.33, return the stored vector.
/// The owner's identity (premise id): when present: when the
/// owner is special (premise): its special object (0x00764ea0
/// on the owner, premise result): when present, it fills the
/// vector (0x0059fb50 - the filled triple is a premise),
/// restamps and returns; when absent and the owner's flag bit
/// 3 (premise) is set, the vector takes the premise zero
/// point, restamps and returns. When the identity changed:
/// store it; the lookup (0x00477d90 with the id, a seam
/// result) with a value word (premise offset on the found
/// object) gives the node through the node call (0x00424d50
/// with the value, a seam result). Then the node fills the
/// vector (0x004e9330 - premise triple) or, without a node,
/// the zero point fills it; restamp and return. Without an
/// identity: restamp and return the zero point.
#[allow(clippy::too_many_arguments)]
pub fn und_7b6160(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    owners: &mut [Obj],
    specials: &mut [Obj],
    founds: &[Obj],
    nodes: &mut [Obj],
    now: f32,
    identity: i64,
    is_special: bool,
    flag3: bool,
    zero: [f32; 3],
    special_vec: [f32; 3],
    node_vec: [f32; 3],
    found_value_off: usize,
) -> [f32; 3] {
    let elapsed = now - this.f32_at(0x00);
    if elapsed < 0.33 {
        return get_vec(this, 0x04);
    }
    if identity != 0 {
        if is_special {
            let sp = seam_call(seam, SPECIAL_CALL, &mut owners[0], &[]);
            if sp != 0 {
                seam_call(seam, FILL_CALL, &mut specials[(sp - 1) as usize], &[0x04]);
                set_vec(this, 0x04, special_vec);
                this.set_f32(0x00, now);
                return get_vec(this, 0x04);
            }
            if flag3 {
                set_vec(this, 0x04, zero);
                this.set_f32(0x00, now);
                return get_vec(this, 0x04);
            }
        }
        if this.word(0x10) as i64 != identity {
            this.set_word(0x10, identity as u32);
            let found = seam_call(seam, LOOKUP_CALL, heap, &[identity]);
            if found != 0 {
                let val = founds[(found - 1) as usize].word(found_value_off) as i64;
                if val != 0 {
                    let node = seam_call(seam, NODE_CALL, heap, &[val]);
                    this.set_word(0x14, node as u32);
                }
            }
        }
        let node = this.word(0x14) as i64;
        if node != 0 {
            seam_call(seam, NODE_FILL, &mut nodes[(node - 1) as usize], &[0x04]);
            set_vec(this, 0x04, node_vec);
        } else {
            set_vec(this, 0x04, zero);
        }
        this.set_f32(0x00, now);
        return get_vec(this, 0x04);
    }
    this.set_f32(0x00, now);
    zero
}

/// The projection result of 0x007b6300.
pub struct Proj6300 {
    pub first: [f32; 3],
    pub second: [f32; 3],
    pub mode: i64,
    pub speed: f32,
    pub actor_scale: f32,
}

/// 0x007b6300 - build the projection: the direction is the
/// sibling result (premise). The threshold is the premise
/// constant times the speed; the actor value (modelled seam
/// on the actor with 0x10, float bits; 0 without an actor)
/// gives the actor scale (factor plus factor) over the value
/// (as written, even when the value is 0). The length is the
/// vector length; the offset is direction times length times
/// 0.5; the first point is the owner position (premise) plus
/// the offset. Below the threshold the mode is 0. Otherwise
/// the mode is 1: the step is length times 0 minus the speed;
/// the first point advances by direction times the step; the
/// second step is the premise constant times the length plus
/// twice the speed; the second point is the first plus
/// direction times that step. The speed copies; the actor
/// scale is scaled by the premise constant.
pub fn und_7b6300(
    seam: Seam,
    actors: &mut [Obj],
    this: &Obj,
    direction: [f32; 3],
    actor: i64,
    position: [f32; 3],
    c_threshold: f32,
    c_span: f32,
    c_scale: f32,
) -> Proj6300 {
    let speed = this.f32_at(0x18);
    let factor = this.f32_at(0x1c);
    let threshold = c_threshold * speed;
    let actor_value = if actor != 0 {
        let b = seam_call(seam, GETVALUE_S, &mut actors[(actor - 1) as usize], &[0x10]);
        f32::from_bits(b as u32)
    } else {
        0.0
    };
    let actor_scale = (factor + factor) / actor_value;
    let length = vlen(direction);
    let scaled = [
        direction[0] * length,
        direction[1] * length,
        direction[2] * length,
    ];
    let offset = [scaled[0] * 0.5, scaled[1] * 0.5, scaled[2] * 0.5];
    let mut first = [
        offset[0] + position[0],
        offset[1] + position[1],
        offset[2] + position[2],
    ];
    let mut result = Proj6300 {
        first,
        second: [0.0; 3],
        mode: 0,
        speed,
        actor_scale: c_scale * actor_scale,
    };
    if length < threshold {
        result.first = first;
        result.mode = 0;
    } else {
        let length = vlen(direction);
        let step = length * 0.0 - speed;
        result.mode = 1;
        let off = [
            direction[0] * step,
            direction[1] * step,
            direction[2] * step,
        ];
        first = [first[0] + off[0], first[1] + off[1], first[2] + off[2]];
        result.first = first;
        let step = (c_span - 0.0) * length + speed * 2.0;
        let off = [
            direction[0] * step,
            direction[1] * step,
            direction[2] * step,
        ];
        result.second = [off[0] + first[0], off[1] + first[1], off[2] + first[2]];
    }
    result
}

/// 0x007b6aa0 - the falloff factor: outside the time window
/// (the state floats at +0x20 and +0x24; a negative time
/// always passes) the result is 0. The radius is the speed
/// plus the extra; the direction is the sibling result
/// (premise); with its length below the premise constant
/// times the radius, the distance squared is from the first
/// point (as in 0x007b6300) to the target; otherwise the
/// segment test runs: the start advances by direction times
/// (length times 0 minus the radius), the second step is the
/// premise span constant times the length plus twice the
/// radius, its square bounds the dot product of the delta and
/// the segment - outside, the distance squared is the premise
/// big constant; inside, it is the delta length squared minus
/// dot squared over the segment square. When the distance
/// squared is below the radius squared, the factor is the
/// actor value (modelled seam; the default factor without an
/// actor), the scale is twice the actor factor over it, and
/// the result is (1 minus distance over radius squared) times
/// the scale.
#[allow(clippy::too_many_arguments)]
pub fn und_7b6aa0(
    seam: Seam,
    actors: &mut [Obj],
    this: &Obj,
    target: [f32; 3],
    actor: i64,
    time: f32,
    extra: f32,
    default_factor: f32,
    direction: [f32; 3],
    position: [f32; 3],
    c_threshold: f32,
    c_span: f32,
    big: f32,
) -> f32 {
    let mut result = 0.0f32;
    let start_t = this.f32_at(0x20);
    let end_t = this.f32_at(0x24);
    if time < 0.0 || (time >= start_t && time <= end_t) {
        let speed = this.f32_at(0x18);
        let factor_f = this.f32_at(0x1c);
        let radius = speed + extra;
        let threshold = c_threshold * radius;
        let length = vlen(direction);
        let scaled = [
            direction[0] * length,
            direction[1] * length,
            direction[2] * length,
        ];
        let offset = [scaled[0] * 0.5, scaled[1] * 0.5, scaled[2] * 0.5];
        let first = [
            position[0] + offset[0],
            position[1] + offset[1],
            position[2] + offset[2],
        ];
        let dist_sq;
        if length < threshold {
            let diff = [
                first[0] - target[0],
                first[1] - target[1],
                first[2] - target[2],
            ];
            dist_sq = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
        } else {
            let adv = length * 0.0 - radius;
            let start = [
                first[0] + direction[0] * adv,
                first[1] + direction[1] * adv,
                first[2] + direction[2] * adv,
            ];
            let step2 = (c_span - 0.0) * length + radius * 2.0;
            let seg_sq = step2 * step2;
            let seg = [
                direction[0] * step2,
                direction[1] * step2,
                direction[2] * step2,
            ];
            let delta = [
                target[0] - start[0],
                target[1] - start[1],
                target[2] - start[2],
            ];
            let dot = delta[0] * seg[0] + delta[1] * seg[1] + delta[2] * seg[2];
            if dot < 0.0 || dot > seg_sq {
                dist_sq = big;
            } else {
                let d2 = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
                dist_sq = d2 - dot * dot / seg_sq;
            }
        }
        if dist_sq < radius * radius {
            let factor = if actor != 0 {
                let b = seam_call(seam, GETVALUE_S, &mut actors[(actor - 1) as usize], &[0x10]);
                f32::from_bits(b as u32)
            } else {
                default_factor
            };
            let scale = factor_f * 2.0 / factor;
            result = (1.0 - dist_sq / (radius * radius)) * scale;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_early() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_f32(0x00, 1.0);
        set_vec(&mut this, 0x04, [1.0, 2.0, 3.0]);
        let v = und_7b6160(
            &mut seam, &mut this, &mut Obj::new(None), &mut [Obj::new(None)], &mut [], &[],
            &mut [], 1.1, 0, false, false, [0.0; 3], [0.0; 3], [0.0; 3], 0x00,
        );
        assert_eq!(v, [1.0, 2.0, 3.0]);
    }
}
