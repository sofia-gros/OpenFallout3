// WV-D3 bundle B batch 34: six routines (0x00944a70,
// 0x00944d50, 0x009462c0, 0x009465d0, 0x00946c30, 0x009476b0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const READ_CALL11: u32 = 0x0097_95b0;
pub const BASE_CALL11: u32 = 0x008f_8840;
pub const BASE_CALL12: u32 = 0x008f_b630;
pub const READER_S: u32 = 0xFFFF_01f6;
pub const PIVOT_S: u32 = 0xFFFF_01f7;
pub const MAX_S: u32 = 0xFFFF_01f8;
pub const MIN_S: u32 = 0xFFFF_01f9;
pub const WRITE_S11: u32 = 0xFFFF_01fa;

/// 0x00944a70 - the subset check: every name in the other
/// array (premise string lists) must appear in this array
/// (exact string equality); the result is false at the first
/// missing name.
pub fn und_944a70(mine: &[String], other: &[String]) -> bool {
    let mut result = true;
    for name in other {
        if !result {
            break;
        }
        let mut found = false;
        for entry in mine {
            if found {
                break;
            }
            if name == entry {
                found = true;
            }
        }
        if !found {
            result = false;
        }
    }
    result
}

/// 0x00944d50 - read the array: the context's reader reads
/// this (modelled seam); the count (this word at a premise
/// offset): when positive, the data array is allocated
/// (modelled as the premise vector resized to the count);
/// each element is read (0x009795b0 with (the context marker,
/// the index)).
pub fn und_944d50(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    data: &mut Vec<i64>,
    count_off: usize,
) {
    seam_call(seam, READER_S, heap, &[]);
    let count = this.word(count_off) as usize;
    if count > 0 {
        data.resize(count, 0);
    }
    for i in 0..count {
        seam_call(seam, READ_CALL11, heap, &[i as i64]);
    }
}

/// 0x009462c0 - the constructor: the words at +0x00, +0x04
/// and +0x08 zero; the eight floats at +0x10..+0x2c zero -
/// twice, as written; the float at +0x30 takes 1.0, +0x34
/// takes 1000.0, +0x38 takes 0.1; the bytes at +0x3c and +0x3d
/// take 1.
pub fn und_9462c0(this: &mut Obj) {
    for off in [0x00usize, 0x04, 0x08] {
        this.set_word(off, 0);
    }
    for _ in 0..2 {
        for i in 0..8usize {
            this.set_f32(0x10 + 4 * i, 0.0);
        }
    }
    this.set_f32(0x30, 1.0);
    this.set_f32(0x34, 1000.0);
    this.set_f32(0x38, 0.1);
    this.set_byte(0x3c, 1);
    this.set_byte(0x3d, 1);
}

/// 0x009465d0 - fill the info: the base call (0x008f8840 with
/// the info marker) runs; the info's stream flag byte
/// (premise offset) sets; its pivot (premise offset) takes
/// the pivot getter result (modelled seam, premise triple);
/// its maximum and minimum (premise offsets) take the getter
/// results (modelled seams, float bits).
pub fn und_9465d0(
    seam: Seam,
    heap: &mut Obj,
    infos: &mut [Obj],
    info: i64,
    flag_off: usize,
    pivot_off: usize,
    max_off: usize,
    min_off: usize,
    pivot: [f32; 3],
) {
    seam_call(seam, BASE_CALL11, heap, &[info]);
    let io = &mut infos[(info - 1) as usize];
    io.set_byte(flag_off, 1);
    for i in 0..3 {
        io.set_f32(pivot_off + 4 * i, pivot[i]);
    }
    let mx = seam_call(seam, MAX_S, heap, &[]);
    infos[(info - 1) as usize].set_f32(max_off, f32::from_bits(mx as u32));
    let mn = seam_call(seam, MIN_S, heap, &[]);
    infos[(info - 1) as usize].set_f32(min_off, f32::from_bits(mn as u32));
    seam_call(seam, PIVOT_S, heap, &[]);
}

/// 0x00946c30 - write the pair: the base call (0x008fb630
/// with the output marker) runs. Two vectors start cleared;
/// with data (premise id), they read the data's two quads
/// (premise). Both write to the output (modelled seam with
/// the quad). The limits are the data's (premise floats) or
/// 0 without data, stored at the output's premise offsets.
pub fn und_946c30(
    seam: Seam,
    heap: &mut Obj,
    outputs: &mut [Obj],
    output: i64,
    data: i64,
    quad_a: [f32; 4],
    quad_b: [f32; 4],
    limit_a: f32,
    limit_b: f32,
    limit_a_off: usize,
    limit_b_off: usize,
) {
    seam_call(seam, BASE_CALL12, heap, &[output]);
    let (a, b) = if data != 0 {
        (quad_a, quad_b)
    } else {
        ([0.0; 4], [0.0; 4])
    };
    for q in [a, b] {
        seam_call(
            seam,
            WRITE_S11,
            &mut outputs[(output - 1) as usize],
            &[
                q[0].to_bits() as i64,
                q[1].to_bits() as i64,
                q[2].to_bits() as i64,
                q[3].to_bits() as i64,
            ],
        );
    }
    let (la, lb) = if data != 0 {
        (limit_a, limit_b)
    } else {
        (0.0, 0.0)
    };
    outputs[(output - 1) as usize].set_f32(limit_a_off, la);
    outputs[(output - 1) as usize].set_f32(limit_b_off, lb);
}

/// 0x009476b0 - the constructor: the words at +0x00, +0x04
/// and +0x08 zero; the four floats at +0x10 zero, then take
/// the premise global quad; the floats at +0x20 and +0x24
/// take 0.1 and 0.01.
pub fn und_9476b0(this: &mut Obj, quad: [f32; 4]) {
    for off in [0x00usize, 0x04, 0x08] {
        this.set_word(off, 0);
    }
    for i in 0..4usize {
        this.set_f32(0x10 + 4 * i, 0.0);
    }
    for i in 0..4usize {
        this.set_f32(0x10 + 4 * i, quad[i]);
    }
    this.set_f32(0x20, 0.1);
    this.set_f32(0x24, 0.01);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_check() {
        let a = vec!["x".to_string(), "y".to_string()];
        let b = vec!["y".to_string()];
        assert!(und_944a70(&a, &b));
        assert!(!und_944a70(&b, &a));
    }
}
