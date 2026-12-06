// Group 1: actor-value remap family (9 rows).
// Canon trace (all nine): read the flags word of the global actor-value
// table entry for `index` (table base 0x01073eb8, entry flags at +0x44);
// when bit 10 is set the index is replaced by 45 (0x2d) before the callee
// is invoked with the remaining arguments unchanged, in order.
// The flags word is supplied by the caller (global read premise, MAPPING).

use crate::process_model::{Obj, Seam, seam_call};

pub fn remap_index(entry_flags: u32, index: i64) -> i64 {
    if (entry_flags >> 10) & 1 != 0 { 45 } else { index }
}

/// 0x00729e40 - callee 0x006f4f00(index)
pub fn f_00729e40(seam: Seam, obj: &mut Obj, entry_flags: u32, id: u32) -> i64 {
    let id = remap_index(entry_flags, id as i64);
    seam_call(seam, 0x006f4f00, obj, &[id])
}
/// 0x00729e70 - callee 0x006f4f30(index, unused)
pub fn f_00729e70(seam: Seam, obj: &mut Obj, entry_flags: u32, index: i32, unused: i32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006f4f30, obj, &[index, unused as i64])
}
/// 0x00729ed0 - callee 0x006f4fb0(index, value)
pub fn f_00729ed0(seam: Seam, obj: &mut Obj, entry_flags: u32, index: u32, value: f32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006f4fb0, obj, &[index, value.to_bits() as i64])
}
/// 0x00729f00 - callee 0x006fab20(index, value, flags)
pub fn f_00729f00(seam: Seam, obj: &mut Obj, entry_flags: u32, index: i32, value: i32, flags: i32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006fab20, obj, &[index, value as i64, flags as i64])
}
/// 0x00729f70 - callee 0x006fac20(index, delta)
pub fn f_00729f70(seam: Seam, obj: &mut Obj, entry_flags: u32, index: u32, delta: i32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006fac20, obj, &[index, delta as i64])
}
/// 0x00729fa0 - callee 0x006f5220(index, value, arg)
pub fn f_00729fa0(seam: Seam, obj: &mut Obj, entry_flags: u32, index: u32, value: f32, arg: i32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006f5220, obj, &[index, value.to_bits() as i64, arg as i64])
}
/// 0x00729fe0 - callee 0x006fad30(index)
pub fn f_00729fe0(seam: Seam, obj: &mut Obj, entry_flags: u32, index: u32) -> i64 {
    let index = remap_index(entry_flags, index as i64);
    seam_call(seam, 0x006fad30, obj, &[index])
}
/// 0x0072a010 - callee 0x006f5330(id, value, flags); replacement literal 0x2d = 45
pub fn f_0072a010(seam: Seam, obj: &mut Obj, entry_flags: u32, id: i32, value: f32, flags: i32) -> i64 {
    let id = remap_index(entry_flags, id as i64);
    seam_call(seam, 0x006f5330, obj, &[id, value.to_bits() as i64, flags as i64])
}
/// 0x0072a080 - callee 0x006f5450(id, value)
pub fn f_0072a080(seam: Seam, obj: &mut Obj, entry_flags: u32, id: i32, value: f32) -> i64 {
    let id = remap_index(entry_flags, id as i64);
    seam_call(seam, 0x006f5450, obj, &[id, value.to_bits() as i64])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;
    use std::cell::RefCell;

    fn run(f: impl Fn(Seam, &mut Obj) -> i64, flags: u32) -> (u32, Vec<i64>) {
        let log = RefCell::new((0u32, Vec::new()));
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { *log.borrow_mut() = (c, a.to_vec()); 0 };
        let mut o = Obj::new(None);
        let _ = flags;
        f(&mut seam, &mut o);
        log.into_inner()
    }
    #[test]
    fn remap_boundaries() {
        // bit10: flags 0x3ff -> no remap; 0x400 -> remap; 0x401 -> remap (bit0 irrelevant)
        assert_eq!(remap_index(0x3ff, 7), 7);
        assert_eq!(remap_index(0x400, 7), 45);
        assert_eq!(remap_index(0x401, 7), 45);
        assert_eq!(remap_index(0x000, 0), 0);
        assert_eq!(remap_index(0x400, 0), 45);
    }
    #[test]
    fn remap_calls() {
        let (c, a) = run(|s, o| f_00729e40(s, o, 0x400, 9), 0);
        assert_eq!((c, a), (0x006f4f00, vec![45]));
        let (c, a) = run(|s, o| f_00729e40(s, o, 0x000, 9), 0);
        assert_eq!((c, a), (0x006f4f00, vec![9]));
        let (c, a) = run(|s, o| f_00729f00(s, o, 0x400, 3, 11, 13), 0);
        assert_eq!((c, a), (0x006fab20, vec![45, 11, 13]));
        let (c, a) = run(|s, o| f_0072a010(s, o, 0x000, 3, 1.5, 2), 0);
        assert_eq!((c, a), (0x006f5330, vec![3, 1.5f32.to_bits() as i64, 2]));
    }
}
