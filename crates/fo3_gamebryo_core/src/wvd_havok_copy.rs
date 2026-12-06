// Havok-side copy-and-scale family (DX3, 8 rows).
//
// Canon trace: copy the source vectors/scalars into the destination,
// scale both vectors only when the process scale differs from 1.0
// (component multiplication order preserved from the canon bodies),
// then run the shared continuation call. A null destination is created
// first. Source objects are fields of `this` or parameters, modelled as
// their own Obj blocks bound by the caller (MAPPING.md premises).

use crate::wvd_model::{seam_call, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Sized context allocation entry (used by one create-on-null path).
pub const CONTEXT_ALLOC: u32 = 0x008f_6d30;

fn scale_vec4(obj: &mut Obj, off: usize, k: f32) {
    for i in 0..4 {
        let v = obj.f32_at(off + i * 4);
        obj.set_f32(off + i * 4, v * k);
    }
}

fn copy_vec4(dst: &mut Obj, dst_off: usize, src: &Obj, src_off: usize) {
    for i in 0..4 {
        let v = src.f32_at(src_off + i * 4);
        dst.set_f32(dst_off + i * 4, v);
    }
}

/// 0x00946080 - result from the virtual at byte offset 0xb4; when the
/// result exists and the argument scale (+0x10) is not 1.0, both result
/// vectors (+0x10, +0x20) are scaled; then the base call 0x008fb680.
pub fn copy_946080(
    seam: Seam,
    obj: &mut Obj,
    result: &mut Obj,
    arg_obj: &Obj,
    arg1: i64,
    arg2: i64,
) {
    let result_id = crate::wvd_model::vdispatch(seam, obj, 0xb4, &[0]);
    if result_id != 0 {
        let scale = arg_obj.f32_at(0x10);
        if scale != 1.0 {
            scale_vec4(result, 0x10, scale);
            scale_vec4(result, 0x20, scale);
        }
    }
    seam_call(seam, 0x008f_b680, obj, &[arg1, arg2]);
}

/// 0x00950390 - same shape as 0x00946080 with the base call 0x00c84df0.
pub fn copy_950390(
    seam: Seam,
    obj: &mut Obj,
    result: &mut Obj,
    arg_obj: &Obj,
    arg1: i64,
    arg2: i64,
) {
    let result_id = crate::wvd_model::vdispatch(seam, obj, 0xb4, &[0]);
    if result_id != 0 {
        let scale = arg_obj.f32_at(0x10);
        if scale != 1.0 {
            scale_vec4(result, 0x10, scale);
            scale_vec4(result, 0x20, scale);
        }
    }
    seam_call(seam, 0x00c8_4df0, obj, &[arg1, arg2]);
}

/// 0x00948390 - source at this +0x04; copy vectors at +0x50/+0x90 and
/// scalars +0xa4/+0xa8/+0xb0/+0xb4; scale (+0x10 of the process object)
/// applies to the first vector as a whole and to the second vector
/// component-wise; continuation 0x008fc3f0.
pub fn copy_948390(
    seam: Seam,
    obj: &mut Obj,
    src: &Obj,
    dst: &mut Obj,
    dst_id: i64,
    proc_obj: &Obj,
    proc_id: i64,
    dst_size: i64,
) -> i64 {
    let mut dst_id = dst_id;
    if dst_id == 0 {
        dst_id = seam_call(seam, CONTEXT_ALLOC, obj, &[dst_size, 0x2c]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[dst_id]);
    }
    copy_vec4(dst, 0x50, src, 0x50);
    copy_vec4(dst, 0x90, src, 0x90);
    for off in [0xa4usize, 0xa8, 0xb0, 0xb4] {
        let v = src.f32_at(off);
        dst.set_f32(off, v);
    }
    let k = proc_obj.f32_at(0x10);
    if k != 1.0 {
        scale_vec4(dst, 0x50, k);
        for i in 0..4 {
            let v = dst.f32_at(0x90 + i * 4);
            dst.set_f32(0x90 + i * 4, v * k);
        }
    }
    seam_call(seam, 0x008f_c3f0, obj, &[dst_id, proc_id]);
    dst_id
}

/// 0x00948db0 - source at this +0x04; copy vectors at +0x20/+0x30 and
/// the damping scalar at +0x44; scale order on the second vector is
/// x: k*x, y: y*k, z: k*z, w: w*k exactly as the canon body writes it;
/// continuation 0x008fc3f0.
pub fn copy_948db0(
    seam: Seam,
    obj: &mut Obj,
    src: &Obj,
    dst: &mut Obj,
    dst_id: i64,
    proc_obj: &Obj,
    proc_id: i64,
    dst_size: i64,
) -> i64 {
    let mut dst_id = dst_id;
    if dst_id == 0 {
        dst_id = seam_call(seam, CONTEXT_ALLOC, obj, &[dst_size, 0x2c]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[dst_id]);
    }
    copy_vec4(dst, 0x20, src, 0x20);
    copy_vec4(dst, 0x30, src, 0x30);
    let damping = src.f32_at(0x44);
    dst.set_f32(0x44, damping);
    let k = proc_obj.f32_at(0x10);
    if k != 1.0 {
        scale_vec4(dst, 0x20, k);
        let x = dst.f32_at(0x30);
        dst.set_f32(0x30, k * x);
        let y = dst.f32_at(0x34);
        dst.set_f32(0x34, y * k);
        let z = dst.f32_at(0x38);
        dst.set_f32(0x38, k * z);
        let w = dst.f32_at(0x3c);
        dst.set_f32(0x3c, w * k);
    }
    seam_call(seam, 0x008f_c3f0, obj, &[dst_id, proc_id]);
    dst_id
}

/// 0x0094cff0 - source at this +0x04; copy the eight floats at
/// +0x20..+0x40; when the parameter scale (+0x10) is not 1.0 the scale
/// helper 0x0094cda0 runs on the destination; continuation 0x008fc3f0.
pub fn copy_94cff0(
    seam: Seam,
    obj: &mut Obj,
    src: &Obj,
    dst: &mut Obj,
    dst_id: i64,
    param: &Obj,
    param_id: i64,
    dst_size: i64,
) -> i64 {
    let mut dst_id = dst_id;
    if dst_id == 0 {
        dst_id = seam_call(seam, CONTEXT_ALLOC, obj, &[dst_size, 0x2c]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[dst_id]);
    }
    for i in 0..8 {
        let v = src.f32_at(0x20 + i * 4);
        dst.set_f32(0x20 + i * 4, v);
    }
    let s = param.f32_at(0x10);
    if s != 1.0 {
        seam_call(seam, 0x0094_cda0, obj, &[s.to_bits() as i64, dst_id]);
    }
    seam_call(seam, 0x008f_c3f0, obj, &[dst_id, param_id]);
    dst_id
}

/// 0x00947c10 - source at this +0x04 (owner pointer at +0x18, scale at
/// +0x20, flag byte at +0x24). When the source has an owner, clone it
/// through 0x0097a980, hand it to the destination via 0x009479e0 and
/// release the clone (named seam); copy scale and flag; continuation
/// 0x008fc3f0 returns its result.
pub fn copy_947c10(
    seam: Seam,
    obj: &mut Obj,
    src: &Obj,
    dst: &mut Obj,
    dst_id: i64,
    arg: i64,
    dst_size: i64,
) -> i64 {
    let mut dst_id = dst_id;
    if dst_id == 0 {
        dst_id = seam_call(seam, CONTEXT_ALLOC, obj, &[dst_size, 0x2c]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[dst_id]);
    }
    let owner = src.word(0x18);
    if owner != 0 {
        let cloned = seam_call(seam, 0x0097_a980, obj, &[owner as i64, arg]);
        if cloned != 0 {
            seam_call(seam, 0x0094_79e0, obj, &[dst_id, cloned]);
            seam_call(seam, SEAM_UNRESOLVED, obj, &[cloned]);
        }
    }
    let f = src.f32_at(0x20);
    dst.set_f32(0x20, f);
    let c = src.byte(0x24);
    dst.set_byte(0x24, c);
    seam_call(seam, 0x008f_c3f0, obj, &[dst_id, arg])
}

/// 0x0094e800 - block from the virtual Get at byte offset 0xb0; when it
/// exists and the input scale is not 1.0, scale both block vectors
/// (+0x20, +0x30); then the continuation 0x008f7580.
pub fn copy_94e800(seam: Seam, obj: &mut Obj, block: &mut Obj, scale: f32, x: i64, input: i64) {
    let block_id = crate::wvd_model::vdispatch(seam, obj, 0xb0, &[0]);
    if block_id != 0 && scale != 1.0 {
        scale_vec4(block, 0x20, scale);
        scale_vec4(block, 0x30, scale);
    }
    seam_call(seam, 0x008f_7580, obj, &[x, input]);
}

/// 0x00950700 - when the source exists, copy its two vectors (first at
/// +0x20, second at +0x10) into locals and run 0x009504f0 with
/// (second, first, value at +0x30); then the table base function
/// (function pointer read from the table object: caller premise
/// `base_target`) runs with (this, source). The local vectors travel in
/// the seam args as their eight component bit patterns.
pub fn copy_950700(
    seam: Seam,
    obj: &mut Obj,
    src: &Obj,
    src_id: i64,
    base_target: u32,
) {
    if src_id != 0 {
        let mut args: Vec<i64> = Vec::new();
        for i in 0..4 {
            args.push(src.f32_at(0x10 + i * 4).to_bits() as i64);
        }
        for i in 0..4 {
            args.push(src.f32_at(0x20 + i * 4).to_bits() as i64);
        }
        args.push(src.f32_at(0x30).to_bits() as i64);
        seam_call(seam, 0x0095_04f0, obj, &args);
    }
    seam_call(seam, base_target, obj, &[src_id]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn copy_948db0_scale_order_and_skip_at_one() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            0
        };
        let mut this = Obj::new(None);
        let mut src = Obj::new(None);
        let mut dst = Obj::new(None);
        let mut proc = Obj::new(None);
        for i in 0..4 {
            src.set_f32(0x20 + i * 4, 1.0 + i as f32);
            src.set_f32(0x30 + i * 4, 2.0 + i as f32);
        }
        src.set_f32(0x44, 0.5);
        proc.set_f32(0x10, 3.0);
        copy_948db0(&mut seam, &mut this, &src, &mut dst, 0x900, &proc, 0x901, 0x60);
        assert_eq!(dst.f32_at(0x20), 3.0);
        assert_eq!(dst.f32_at(0x30), 6.0);
        assert_eq!(dst.f32_at(0x44), 0.5);
        assert_eq!(log.borrow().len(), 1);
        assert_eq!(log.borrow()[0].0, 0x008f_c3f0);
        // scale 1.0: no scaling applied
        let mut dst2 = Obj::new(None);
        proc.set_f32(0x10, 1.0);
        copy_948db0(&mut seam, &mut this, &src, &mut dst2, 0x900, &proc, 0x901, 0x60);
        assert_eq!(dst2.f32_at(0x20), 1.0);
        assert_eq!(dst2.f32_at(0x30), 2.0);
    }

    #[test]
    fn copy_946080_skips_scale_when_result_missing() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut result = Obj::new(None);
        let mut arg = Obj::new(None);
        arg.set_f32(0x10, 4.0);
        result.set_f32(0x10, 9.0);
        copy_946080(&mut seam, &mut this, &mut result, &arg, 1, 2);
        assert_eq!(result.f32_at(0x10), 9.0, "null result must not be scaled");
    }
}
