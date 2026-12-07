// WV-D3 bundle B batch 44: five routines (0x0095b530,
// 0x0095bac0, 0x0095bbb0, 0x0095d250, 0x00c5cce0). The last
// row 0x11060602 is handled separately (its canon body is in
// the twins file).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const BASE_CALL25: u32 = 0x00c1_be40;
pub const HELPER_CALL25: u32 = 0x00a3_03a0;
pub const REMOVEREF_S25: u32 = 0xFFFF_0204;

/// 0x0095b530 - the destructor: the reference member (premise
/// word offset) removes its reference (modelled seam).
pub fn und_95b530(seam: Seam, this: &Obj, objs: &mut [Obj], ref_off: usize) {
    let r = this.word(ref_off) as i64;
    if r != 0 {
        seam_call(seam, REMOVEREF_S25, &mut objs[(r - 1) as usize], &[]);
    }
}

/// Premise constants for 0x0095bac0.
pub struct ConstsBac0 {
    pub c5c: f32,
    pub c60: f32,
    pub c64: f32,
    pub c6c: f32,
    pub c70: f32,
}

/// 0x0095bac0 - the constructor: the word at +0x00 takes 0;
/// the i16 fields at +0x04, +0x06 and +0x08 take -1; the four
/// quads at +0x0c..+0x4c take the premise global quad; the
/// floats at +0x50, +0x54 and +0x58 take 0; the floats at
/// +0x5c, +0x60, +0x64, +0x6c and +0x70 take the premise
/// constants; the float at +0x68 takes 1.0; the byte at +0x74
/// takes 0.
pub fn und_95bac0(this: &mut Obj, quad: [f32; 4], c: &ConstsBac0) {
    this.set_word(0x00, 0);
    this.set_u16(0x04, (-1i16) as u16);
    this.set_u16(0x06, (-1i16) as u16);
    this.set_u16(0x08, (-1i16) as u16);
    for q in 0..4usize {
        for i in 0..4usize {
            this.set_f32(0x0c + 16 * q + 4 * i, quad[i]);
        }
    }
    this.set_f32(0x58, 0.0);
    this.set_f32(0x54, 0.0);
    this.set_f32(0x50, 0.0);
    this.set_f32(0x5c, c.c5c);
    this.set_f32(0x60, c.c60);
    this.set_f32(0x64, c.c64);
    this.set_f32(0x68, 1.0);
    this.set_f32(0x6c, c.c6c);
    this.set_f32(0x70, c.c70);
    this.set_byte(0x74, 0);
}

/// 0x0095bbb0 - the constructor: the word at +0x60 takes 1;
/// the float at +0x68 takes the premise tau (a double cast to
/// float, as written); the word at +0x64 takes 0; the floats
/// at +0x6c..+0x7c take 1.0.
pub fn und_95bbb0(this: &mut Obj, tau: f64) {
    this.set_word(0x60, 1);
    this.set_f32(0x68, tau as f32);
    this.set_word(0x64, 0);
    for i in 0..5usize {
        this.set_f32(0x6c + 4 * i, 1.0);
    }
}

/// 0x0095d250 - the quaternion multiply-assign, exactly as
/// written: the result's vector part is the cross product
/// plus w times the other vector plus the other's w times
/// this vector; the result's w is w times the other's w,
/// then plus the other's w times w; the final stored w is
/// the other's w times w minus the dot of the vectors (the
/// result's w is overwritten by it, as written).
pub fn und_95d250(q: &mut [f32; 4], other: [f32; 4]) {
    let [x, y, z, w] = *q;
    let [ox, oy, oz, ow] = other;
    let mut result = [0.0f32; 4];
    result[0] = y * oz - oy * z;
    result[1] = z * ox - x * oz;
    result[2] = x * oy - ox * y;
    let mut scalar = w;
    result[0] += scalar * ox;
    result[1] += scalar * oy;
    result[2] += scalar * oz;
    result[3] = scalar * ow + 0.0;
    scalar = ow;
    result[0] += scalar * x;
    result[1] += scalar * y;
    result[2] += scalar * z;
    result[3] += scalar * w;
    let dot = ox * x + oy * y + z * oz;
    scalar = ow * w - dot;
    *q = result;
    q[3] = scalar;
}

/// 0x00c5cce0 - the stream load: the base call (0x00c1be40
/// with the stream marker) runs on this; the helper
/// (0x00a303a0 with (the stream, this +0x60)) runs; the
/// stream's virtual at byte offset 0x30 runs with (the
/// stream, this word at +0x5c).
pub fn und_c5cce0(seam: Seam, this: &mut Obj, heap: &mut Obj, stream: &mut Obj) {
    seam_call(seam, BASE_CALL25, this, &[0]);
    seam_call(seam, HELPER_CALL25, heap, &[0, 0x60]);
    let v = this.word(0x5c) as i64;
    vdispatch(seam, stream, 0x30, &[v]);
}

pub const LOOKUP_CALL26: u32 = 0x0088_e740;
pub const SIBLING_CALL26: u32 = 0x0088_ee90;
pub const SIBLING_CALL27: u32 = 0x0088_fb00;

/// 0x11060602 - the dispatch routine (the row's canon body
/// is the twins file function): this holds type (+0x00), id
/// (+0x04), a8 (+0x08) and o10 (+0x10). When the id is below
/// the premise limit: the lookup (0x0088e740 on o10 with
/// (0xb) - its value out and flag out are premises) gives w
/// (the value when it succeeds, else the id); the first
/// premise global's virtual at byte offset 0xc0 runs with
/// (the global, the id, 0xb, w, 0). r starts 0; with a8, the
/// second global's member object's virtual at byte offset
/// 0x0c runs with (a8) - its return and its flag and value
/// outs are premises. The first global's virtual at 0xdc runs
/// with (the id, r). With r nonzero: when the flag out is
/// clear, the virtual at 0xcc runs with (the id, 7, 0, 0);
/// the siblings (0x0088ee90 with the value out, 0x0088fb00)
/// run on this. When the type is 6, the third global's
/// virtual at byte offset 0x114 runs with (the id, 0xa, the
/// premise global value).
#[allow(clippy::too_many_arguments)]
pub fn und_11060602(
    seam: Seam,
    this: &mut Obj,
    objs: &mut [Obj],
    globals: &mut [Obj],
    g1: i64,
    g2_member: i64,
    g3: i64,
    limit: i64,
    lookup_ok: bool,
    lookup_v: i64,
    pc_result: i64,
    pc_flagc: bool,
    pc_d: i64,
    global_value: i64,
) {
    let id = this.word(0x04) as i64;
    if id < limit {
        let o10 = this.word(0x10) as i64;
        seam_call(seam, LOOKUP_CALL26, &mut objs[(o10 - 1) as usize], &[0xb]);
        let w = if lookup_ok { lookup_v } else { id };
        vdispatch(seam, &mut globals[(g1 - 1) as usize], 0xc0, &[id, 0xb, w, 0]);
    }
    let mut r = 0i64;
    let a8 = this.word(0x08) as i64;
    if a8 != 0 {
        r = vdispatch(seam, &mut objs[(g2_member - 1) as usize], 0x0c, &[a8]);
        let _ = pc_result;
        r = pc_result;
    }
    vdispatch(seam, &mut globals[(g1 - 1) as usize], 0xdc, &[id, r]);
    if r != 0 {
        if !pc_flagc {
            vdispatch(seam, &mut globals[(g1 - 1) as usize], 0xcc, &[id, 7, 0, 0]);
        }
        seam_call(seam, SIBLING_CALL26, this, &[pc_d]);
        seam_call(seam, SIBLING_CALL27, this, &[]);
    }
    if this.word(0x00) == 6 {
        vdispatch(seam, &mut globals[(g3 - 1) as usize], 0x114, &[id, 0xa, global_value]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quat_identity() {
        let mut q = [0.0, 0.0, 0.0, 1.0];
        und_95d250(&mut q, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);
    }
}
