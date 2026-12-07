// WV-D3 bundle B batch 17: six routines (0x0079cba0, 0x0079da70,
// 0x0079de80, 0x0079dea0, 0x0079ded0, 0x0079dfb0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const HEAP_FREE7: u32 = 0x0086_ba60;
pub const FACTORY_SIBLING: u32 = 0x0079_da70;
pub const OBJ_CALL_M1: u32 = 0x0079_d110;
pub const SRC_CALL_M1: u32 = 0x004e_ea80;
pub const RESET_S: u32 = 0xFFFF_01bf;

/// 0x0079cba0 - free the lazy global: the heap free (0x0086ba60
/// with the global state) runs and the global is zeroed.
pub fn und_79cba0(seam: Seam, heap: &mut Obj, global: &mut i64) {
    seam_call(seam, HEAP_FREE7, heap, &[*global]);
    *global = 0;
}

/// 0x0079da70 - the factory: the type selects a constructor
/// (each is a seam callee id on the heap, called with the type,
/// returning the fresh object id); unknown types give 0.
pub fn und_79da70(seam: Seam, heap: &mut Obj, ty: i64) -> i64 {
    let ctor: u32 = match ty {
        14 => 0x0079_d210,
        12 => 0x0079_d290,
        3 => 0x0079_d320,
        2 => 0x0079_d3b0,
        4 => 0x0079_d450,
        1 => 0x0079_d4e0,
        11 => 0x0079_d560,
        10 => 0x0079_d5e0,
        9 => 0x0079_d660,
        5 => 0x0079_d6e0,
        8 => 0x0079_d760,
        6 => 0x0079_d7e0,
        7 => 0x0079_d860,
        15 => 0x0079_d8e0,
        13 => 0x0079_d960,
        0 => 0x0079_d9f0,
        _ => return 0,
    };
    seam_call(seam, ctor, heap, &[ty])
}

/// 0x0079de80 - fill the factory table: for i in 0..0x10, the
/// table entry (modelled array) takes the factory result (the
/// sibling 0x0079da70, modelled as a seam on the heap).
pub fn und_79de80(seam: Seam, heap: &mut Obj, table: &mut [i64]) {
    for i in 0..0x10i64 {
        table[i as usize] = seam_call(seam, FACTORY_SIBLING, heap, &[i]);
    }
}

/// 0x0079dea0 - drain the factory table: for each of the
/// sixteen entries: a set entry runs its call (0x0079d110) and
/// is freed (0x0086ba60).
pub fn und_79dea0(seam: Seam, heap: &mut Obj, objs: &mut [Obj], table: &[i64]) {
    for i in 0..0x10usize {
        let o = table[i];
        if o != 0 {
            seam_call(seam, OBJ_CALL_M1, &mut objs[(o - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE7, heap, &[o]);
        }
    }
}

/// 0x0079ded0 - reset the record: the four quads (premise base
/// offsets 0x00, 0x14, 0x28, 0x3c) each take the premise default
/// point in their first three floats and zero their parent
/// word (at +0x0c within the quad); the six floats at +0x4c
/// through +0x60 are zeroed.
pub fn und_79ded0(this: &mut Obj, default_point: [f32; 3]) {
    for base in [0x00usize, 0x14, 0x28, 0x3c] {
        for k in 0..3 {
            this.set_f32(base + 4 * k, default_point[k]);
        }
        this.set_word(base + 0x0c, 0);
    }
    for off in [0x4cusize, 0x50, 0x54, 0x58, 0x5c, 0x60] {
        this.set_f32(off, 0.0);
    }
}

/// 0x0079dfb0 - construct from a source: the word at +0x04 is
/// zeroed; the source word (premise offset) takes the source
/// id; the four vectors at +0x08, +0x18, +0x28, +0x38 each take
/// the premise default point and a zero fourth word; the short
/// at +0x4a is zeroed and the mode short at +0x4c takes m; the
/// member reset runs (modelled seam, folded with its premise
/// offset); the bytes at +0x64 and +0x65 are zeroed; finally
/// the first vector is overwritten with the source's call
/// result (0x004eea80; the four floats are a premise).
pub fn und_79dfb0(
    seam: Seam,
    this: &mut Obj,
    srcs: &mut [Obj],
    source: i64,
    mode: i64,
    source_off: usize,
    reset_off: i64,
    default_point: [f32; 3],
    src_vec: [f32; 4],
) {
    this.set_word(0x04, 0);
    this.set_word(source_off, source as u32);
    for base in [0x08usize, 0x18, 0x28, 0x38] {
        for k in 0..3 {
            this.set_f32(base + 4 * k, default_point[k]);
        }
        this.set_word(base + 0x0c, 0);
    }
    this.set_u16(0x4a, 0);
    this.set_u16(0x4c, mode as u16);
    seam_call(seam, RESET_S, this, &[reset_off]);
    this.set_byte(0x64, 0);
    this.set_byte(0x65, 0);
    if source != 0 {
        seam_call(seam, SRC_CALL_M1, &mut srcs[(source - 1) as usize], &[]);
    }
    for k in 0..4 {
        this.set_f32(0x08 + 4 * k, src_vec[k]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn da70_unknown() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 5 };
        let mut heap = Obj::new(None);
        assert_eq!(und_79da70(&mut seam, &mut heap, 99), 0);
        assert_eq!(und_79da70(&mut seam, &mut heap, 3), 5);
    }
}
