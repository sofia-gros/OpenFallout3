// WV-D3 bundle B batch 28 (part 1b): 0x007b7070 and
// 0x007b7b40, split out of wvd3_dy.rs for the file-size limit.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const FLAGS_CALL2: u32 = 0x004a_4bc0;
pub const CALC_CALL2: u32 = 0x0058_3840;
pub const APPLY_CALL3: u32 = 0x007b_6620;
pub const VAL_CALL3: u32 = 0x006f_b050;
pub const VAL_CALL4: u32 = 0x006f_5de0;
pub const ISFLAGGED_S: u32 = 0xFFFF_01e0;
pub const ABOVE_S: u32 = 0xFFFF_01e1;
pub const BELOW_S: u32 = 0xFFFF_01e2;

/// 0x007b7070 - apply the scaled value: with the object's
/// value float (premise offset) at least the premise
/// threshold: its flags object (0x004a4bc0 on the object,
/// premise result in the pool) - when its flags word lacks
/// bit 0, the object's scale (premise double) is multiplied
/// by the premise constant; the calculation (0x00583840 with
/// (the scale, the value, the threshold), float bits result)
/// is applied (0x007b6620 on this with (first, the result,
/// 0.0, third, the value)).
pub fn und_7b7070(
    seam: Seam,
    this: &mut Obj,
    objects: &mut [Obj],
    flags_pool: &[Obj],
    object: i64,
    first: i64,
    third: f32,
    value_off: usize,
    obj_scale: f64,
    threshold: f32,
    scale_c: f64,
) {
    let value = objects[(object - 1) as usize].f32_at(value_off);
    if value >= threshold {
        let fl = seam_call(seam, FLAGS_CALL2, &mut objects[(object - 1) as usize], &[]);
        let mut scale = obj_scale;
        if flags_pool[(fl - 1) as usize].word(0x00) & 1 == 0 {
            scale *= scale_c;
        }
        let rb = seam_call(
            seam,
            CALC_CALL2,
            this,
            &[
                scale.to_bits() as i64,
                value.to_bits() as i64,
                threshold.to_bits() as i64,
            ],
        );
        let result = f32::from_bits(rb as u32);
        seam_call(
            seam,
            APPLY_CALL3,
            this,
            &[
                first,
                result.to_bits() as i64,
                0.0f32.to_bits() as i64,
                third.to_bits() as i64,
                value.to_bits() as i64,
            ],
        );
    }
}

/// 0x007b7b40 - the height value (a free function): when the
/// object's virtual 64 (byte offset 0x100) passes: when it is
/// flagged (modelled seam) and the flag byte is 0, the value
/// is its call (0x006fb050 with 0), else its other call
/// (0x006f5de0); the result is the value times the premise
/// constant. Otherwise the result is the difference of the
/// z values from virtuals 119 and 118 (byte offsets 0x1dc and
/// 0x1d8; their z results are modelled seams, float bits)
/// times the premise constant.
pub fn und_7b7b40(
    seam: Seam,
    objects: &mut [Obj],
    object: i64,
    flag: i64,
    c1: f32,
    c2: f32,
) -> f32 {
    let o = &mut objects[(object - 1) as usize];
    if vdispatch(seam, o, 0x100, &[]) != 0 {
        let value = if seam_call(seam, ISFLAGGED_S, o, &[]) != 0 && (flag as u8) == 0 {
            let b = seam_call(seam, VAL_CALL3, o, &[0]);
            f32::from_bits(b as u32)
        } else {
            let b = seam_call(seam, VAL_CALL4, o, &[]);
            f32::from_bits(b as u32)
        };
        return value * c1;
    }
    let zb = seam_call(seam, ABOVE_S, o, &[]);
    let za = f32::from_bits(zb as u32);
    let zb2 = seam_call(seam, BELOW_S, o, &[]);
    let zbv = f32::from_bits(zb2 as u32);
    (za - zbv) * c2
}

