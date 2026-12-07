// WV-D3 continuation: two routines (0x0078db90, 0x0072ecc0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ENTRY_CALL: u32 = 0x00c2_4b70;
pub const SOURCE_Z: u32 = 0x004e_9080;
pub const SOURCE_INNER: u32 = 0x004e_8880;
pub const SOURCE_BUILD: u32 = 0x006f_8ba0;
pub const SOURCE_APPLY: u32 = 0x0070_2d60;

/// 0x0078db90 - for each entry in the premise array (count word
/// at +0x24): when its bool virtual (index 64, byte offset
/// 0x100, reading the canon's decimal slot numbers) passes and
/// its second virtual (index 139, byte offset 0x22c, with 0)
/// fails, run the entry call (0x00c24b70).
pub fn und_78db90(seam: Seam, this: &Obj, entries: &mut [Obj], array: &[i64]) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let e_id = array[i as usize];
        i += 1;
        if e_id == 0 {
            continue;
        }
        let e = &mut entries[(e_id - 1) as usize];
        if vdispatch(seam, e, 0x100, &[]) != 0 && vdispatch(seam, e, 0x22c, &[0]) == 0 {
            seam_call(seam, ENTRY_CALL, e, &[]);
        }
    }
}

/// 0x0072ecc0 - build a local from the source: without a source,
/// nothing happens. The point starts as the source's point
/// (premise, from its virtual at byte offset 0x1f4); its z
/// becomes the source's height call (0x004e9080) plus the
/// premise global float A. A fresh local block is built by the
/// source's build call (0x006f8ba0 with (local, point, the
/// source's flag-data word at +0x3c, the source's inner call
/// 0x004e8880 result, the premise global float B, 0)). The
/// local's float at +0x70 becomes global B and its byte at +0xa1
/// becomes 1. The source applies the local (0x00702d60), and
/// this object's virtual at byte offset 0x210 runs.
pub fn und_72ecc0(
    seam: Seam,
    this: &mut Obj,
    source: Option<&mut Obj>,
    point: [f32; 3],
    global_a: f32,
    global_b: f32,
) {
    let source = match source {
        Some(s) => s,
        None => return,
    };
    let mut pt = point;
    let z = seam_call(seam, SOURCE_Z, source, &[]);
    pt[2] = f32::from_bits(z as u32) + global_a;
    let fd = source.word(0x3c) as i64;
    let inner = seam_call(seam, SOURCE_INNER, source, &[]);
    let mut local = Obj::new(None);
    seam_call(
        seam,
        SOURCE_BUILD,
        source,
        &[
            pt[0].to_bits() as i64,
            pt[1].to_bits() as i64,
            pt[2].to_bits() as i64,
            fd,
            inner,
            global_b.to_bits() as i64,
            0,
        ],
    );
    local.set_f32(0x70, global_b);
    local.set_byte(0xa1, 1);
    seam_call(seam, SOURCE_APPLY, source, &[local.word(0x70) as i64]);
    vdispatch(seam, this, 0x210, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_source() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_72ecc0(&mut seam, &mut this, None, [0.0; 3], 0.0, 0.0);
    }
}
