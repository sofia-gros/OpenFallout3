// WV-D3 bundle B batch 29: six geometric routines (0x007b7d60,
// 0x007b8070, 0x007b8510, 0x007b8c10, 0x007b9e10, 0x007ba310).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const INIT_CALL4: u32 = 0x007b_7bf0;
pub const ANGLE_CALL4: u32 = 0x0076_5430;
pub const OWNER_CALL4: u32 = 0x0076_4ea0;
pub const POINT_CALL4: u32 = 0x0091_dda0;
pub const STATE_CALL4: u32 = 0x0060_2060;
pub const MODE_CALL4: u32 = 0x0079_95b0;
pub const HEIGHT_CALL4: u32 = 0x007b_7eb0;
pub const FINAL_CALL4: u32 = 0x007b_9440;
pub const CHECK_CALL4: u32 = 0x007b_a040;
pub const SCALE_CALL4: u32 = 0x007b_8e70;
pub const FACTOR_S3: u32 = 0xFFFF_01e5;

/// 0x007b7d60 - adjust the out point against the actor's
/// facing: the sibling (0x007b7bf0 with the out point) fills
/// it first. When the actor's virtual 40 (byte offset 0xa0)
/// passes: the position is its virtual 125 (byte offset
/// 0x1f4, premise triple); the sine/cosine (computed for real)
/// of its virtual 175 (byte offset 0x2bc, premise angle) plus
/// 1.5707964 projects the delta (out minus position, 2D) onto
/// the facing: the position advances by (s, c) times the dot;
/// the sine/cosine of its angle call (0x00765430, premise)
/// then gives the height: the new delta's length times s over
/// c is added to out z, with out x/y taking the advanced
/// position.
pub fn und_7b7d60(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    out: &mut [f32; 3],
    actor: i64,
    pos: [f32; 3],
    angle1: f32,
    angle2: f32,
) {
    seam_call(seam, INIT_CALL4, heap, &[actor]);
    if vdispatch(seam, &mut actors[(actor - 1) as usize], 0xa0, &[]) != 0 {
        let mut p = pos;
        let a = angle1 + 1.5707964;
        let (s, c) = (a.sin(), a.cos());
        let delta = [out[0] - p[0], out[1] - p[1]];
        let d = delta[0] * s + delta[1] * c;
        p[0] += s * d;
        p[1] += c * d;
        let (s2, c2) = (angle2.sin(), angle2.cos());
        let _ = seam_call(seam, ANGLE_CALL4, &mut actors[(actor - 1) as usize], &[]);
        let delta = [out[0] - p[0], out[1] - p[1]];
        out[0] = p[0];
        out[1] = p[1];
        let len = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
        out[2] += len * s2 / c2;
    }
}

/// 0x007b8070 - the scaled point: starts at the premise zero
/// point. When the object's virtual at byte offset 0x100
/// passes: its owner (0x00764ea0, a seam result): with an
/// owner whose word at +0x08 is set, that object's point
/// (0x0091dda0 - premise double triple) times the premise
/// constant, each cast to float, is the result.
pub fn und_7b8070(
    seam: Seam,
    objects: &mut [Obj],
    points: &[[f64; 3]],
    object: i64,
    zero: [f32; 3],
    scale: f64,
) -> [f32; 3] {
    let mut r = zero;
    if vdispatch(seam, &mut objects[(object - 1) as usize], 0x100, &[]) != 0 {
        let owner = seam_call(seam, OWNER_CALL4, &mut objects[(object - 1) as usize], &[]);
        if owner != 0 {
            let inner = objects[(owner - 1) as usize].word(0x08) as i64;
            if inner != 0 {
                seam_call(seam, POINT_CALL4, &mut objects[(inner - 1) as usize], &[]);
                let v = points[(inner - 1) as usize];
                r = [
                    (v[0] * scale) as f32,
                    (v[1] * scale) as f32,
                    (v[2] * scale) as f32,
                ];
            }
        }
    }
    r
}

/// 0x007b8510 - compute the two out points (either may be
/// absent): with both absent, return. s is the negated scale
/// plus 16; a is the direction times s; b is the direction
/// crossed with the premise axis triple; f is (data b2 times
/// 0.5 plus data b3) times data b0 (premise data floats); q is
/// the position plus b times f plus a. When the object's state
/// call (0x00602060, premise result) fails: out A takes q;
/// out B takes q when ((the object's byte premise is clear or
/// the state call passes) and data b4 is clear), else (the
/// position minus b times the premise constant) plus a when
/// data b5 is set, else (b times the constant plus the
/// object's vector at a premise offset) plus a. When the
/// state call passes: out B takes q; out A takes the
/// direction times the premise constant plus q.
#[allow(clippy::too_many_arguments)]
pub fn und_7b8510(
    seam: Seam,
    objects: &mut [Obj],
    object: i64,
    scale: f32,
    dir: [f32; 3],
    pos: [f32; 3],
    vec34: [f32; 3],
    axis: [f32; 3],
    data: [f32; 3],
    data_b4: bool,
    data_b5: bool,
    unk4e: bool,
    c_side: f32,
    c_fwd: f32,
    out_a: Option<&mut [f32; 3]>,
    out_b: Option<&mut [f32; 3]>,
) {
    if out_a.is_none() && out_b.is_none() {
        return;
    }
    let mut out_a = out_a;
    let mut out_b = out_b;
    let s = -(scale + 16.0);
    let a = [dir[0] * s, dir[1] * s, dir[2] * s];
    let b = [
        dir[1] * axis[2] - dir[2] * axis[1],
        dir[2] * axis[0] - dir[0] * axis[2],
        dir[0] * axis[1] - dir[1] * axis[0],
    ];
    let f = (data[2] * 0.5 + data[1]) * data[0];
    let q = [
        pos[0] + b[0] * f + a[0],
        pos[1] + b[1] * f + a[1],
        pos[2] + b[2] * f + a[2],
    ];
    let state = seam_call(seam, STATE_CALL4, &mut objects[(object - 1) as usize], &[]) != 0;
    if !state {
        if let Some(o) = out_a.as_deref_mut() {
            *o = q;
        }
        if let Some(o) = out_b.as_deref_mut() {
            if (!unk4e || state) && !data_b4 {
                *o = q;
            } else if data_b5 {
                *o = [
                    pos[0] - b[0] * c_side + a[0],
                    pos[1] - b[1] * c_side + a[1],
                    pos[2] - b[2] * c_side + a[2],
                ];
            } else {
                *o = [
                    b[0] * c_side + vec34[0] + a[0],
                    b[1] * c_side + vec34[1] + a[1],
                    b[2] * c_side + vec34[2] + a[2],
                ];
            }
        }
    } else {
        if let Some(o) = out_b.as_deref_mut() {
            *o = q;
        }
        if let Some(o) = out_a.as_deref_mut() {
            let t = [dir[0] * c_fwd, dir[1] * c_fwd, dir[2] * c_fwd];
            *o = [t[0] + q[0], t[1] + q[1], t[2] + q[2]];
        }
    }
}

/// 0x007b8c10 - the global height write: the value z is the
/// premise node's z when the global object and its node
/// exist, else the premise default z; the result is the
/// negation of z times 6.999040126800537 (computed in double,
/// as written).
pub fn und_7b8c10(node_z: Option<f32>, default_z: f32) -> f32 {
    let z = node_z.unwrap_or(default_z);
    (-(z as f64 * 6.999040126800537)) as f32
}

/// 0x007b9e10 - build the final point: the mode starts at 1;
/// when the actor's virtual at byte offset 0x100 passes, its
/// combat object (virtual at byte offset 0x41c, a vdispatch
/// result): when present, the mode is its call (0x007995b0).
/// When the flags byte is set and the settings factor
/// (modelled seam, float bits) is nonzero, the mode is 2.
/// Else: the far flag is the settings flags word bit 0 or its
/// factor field above the premise constant; with a source
/// (premise id): its length is its field (premise) - scaled by
/// the premise constant when its flags object's bit 0 (the
/// flags call 0x004a4bc0 result's word, premise) is clear -
/// and when the length reaches the premise minimum, not far,
/// and its other field exceeds its premise constant, the mode
/// is 4. The position is the target's (premise) with z raised
/// by the height call (0x007b7eb0 with (the target, the mode,
/// 0), float bits). The other point is the sibling result
/// (premise; see 0x007b8070). The final call (0x007b9440 with
/// (the actor, the position, the other point, the direction
/// marker, the settings, the amount, the flags)) runs.
#[allow(clippy::too_many_arguments)]
pub fn und_7b9e10(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    settings: &mut Obj,
    sources: &[Obj],
    actor: i64,
    target_pos: [f32; 3],
    other: [f32; 3],
    amount: f32,
    flags: i64,
    settings_flags: i64,
    settings_factor68: f32,
    source: i64,
    source_len: f32,
    source_other: f32,
    source_flags_set: bool,
    c_far: f32,
    c_scale: f32,
    c_min: f32,
    c_other: f32,
) {
    let mut mode = 1i64;
    if vdispatch(seam, &mut actors[(actor - 1) as usize], 0x100, &[]) != 0 {
        let combat = vdispatch(seam, &mut actors[(actor - 1) as usize], 0x41c, &[]);
        if combat != 0 {
            mode = seam_call(seam, MODE_CALL4, &mut actors[(combat - 1) as usize], &[]);
        }
    }
    let factor_b = seam_call(seam, FACTOR_S3, settings, &[]);
    if flags != 0 && factor_b != 0 {
        mode = 2;
    } else {
        let mut far = (settings_flags & 1) != 0 || settings_factor68 > c_far;
        let _ = &mut far;
        if source != 0 {
            let length = if source_flags_set {
                source_len
            } else {
                source_len * c_scale
            };
            if length >= c_min && !far && source_other > c_other {
                mode = 4;
            }
        }
        let _ = sources;
    }
    let mut pos = target_pos;
    let hb = seam_call(seam, HEIGHT_CALL4, heap, &[mode, 0]);
    pos[2] += f32::from_bits(hb as u32);
    seam_call(
        seam,
        FINAL_CALL4,
        heap,
        &[
            actor,
            pos[0].to_bits() as i64,
            pos[1].to_bits() as i64,
            pos[2].to_bits() as i64,
            other[0].to_bits() as i64,
            amount.to_bits() as i64,
            flags,
        ],
    );
}

/// 0x007ba310 - the path point: the direction starts as the
/// premise zero point. The target actor is the target when
/// its virtual at byte offset 0x100 passes; the process is
/// the actor's virtual at byte offset 0x41c. When both exist
/// and the check (0x007ba040 with (the target actor, the
/// actor)) passes: the degrees are the process field (premise
/// float), clamped below at 0; the sine/cosine (computed for
/// real) of degrees times the premise constant fill the
/// direction x/y. Otherwise the difference from the actor's
/// position (premise) to the position is normalized by its
/// call (0x00468d00) - as written in the source, the
/// normalized difference is not assigned to the direction
/// (kept literal; a verification-phase note). The scale call
/// (0x007b8e70 with (the actor, the target, the distance),
/// float bits) scales the direction; the result is the
/// position plus the direction.
#[allow(clippy::too_many_arguments)]
pub fn und_7ba310(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    actor: i64,
    target: i64,
    position: [f32; 3],
    distance: f32,
    self_pos: [f32; 3],
    proc_degrees: f32,
    zero: [f32; 3],
    c_deg: f64,
) -> [f32; 3] {
    let mut dir = zero;
    let target_actor = if vdispatch(seam, &mut actors[(target - 1) as usize], 0x100, &[]) != 0 {
        target
    } else {
        0
    };
    let process = vdispatch(seam, &mut actors[(actor - 1) as usize], 0x41c, &[]);
    if process != 0
        && target_actor != 0
        && seam_call(seam, CHECK_CALL4, heap, &[target_actor, actor]) != 0
    {
        let degrees = if proc_degrees < 0.0 { 0.0 } else { proc_degrees };
        let a = (degrees as f64 * c_deg) as f32;
        dir[0] = a.sin();
        dir[1] = a.cos();
    } else {
        let mut diff = [
            self_pos[0] - position[0],
            self_pos[1] - position[1],
            self_pos[2] - position[2],
        ];
        let len = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt();
        if len != 0.0 {
            diff = [diff[0] / len, diff[1] / len, diff[2] / len];
        }
        let _ = diff;
    }
    let db = seam_call(
        seam,
        SCALE_CALL4,
        heap,
        &[actor, target, distance.to_bits() as i64],
    );
    let d = f32::from_bits(db as u32);
    dir = [dir[0] * d, dir[1] * d, dir[2] * d];
    [
        position[0] + dir[0],
        position[1] + dir[1],
        position[2] + dir[2],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c10_default() {
        assert_eq!(und_7b8c10(None, 1.0), -6.999040126800537f32);
    }
}
