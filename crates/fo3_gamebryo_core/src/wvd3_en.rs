// WV-D3 bundle B batch 40: six routines (0x00955070,
// 0x00955ab0, 0x00955fc0, 0x00956120, 0x00957ad0, 0x00957c00).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const COPY_CALL20: u32 = 0x00cb_1260;
pub const PREP_CALL20: u32 = 0x0095_5810;
pub const SIBLING_CALL20: u32 = 0x0095_4fc0;
pub const RESET_CALL20: u32 = 0x0095_4ef0;
pub const RESET_CALL21: u32 = 0x0095_4f40;
pub const RESERVE_CALL20: u32 = 0x0090_1e90;

/// 0x00955070 - copy and reset: the copy call (0x00cb1260
/// with (this word at a premise offset, the source object's
/// src word, its count times 0x30)) runs; the states
/// (modelled state vector) fill with 2 over the count; the
/// byte at +0x28 clears and +0x29 sets; the floats (modelled
/// state vector) zero over the source's second count
/// (premise word offset), which is also the return value
/// (0 when it is not positive).
pub fn und_955070(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    objs: &[Obj],
    states: &mut [i64],
    floats: &mut [f32],
    p04_off: usize,
    a_off: usize,
    src_off: usize,
    count_off: usize,
    n34_off: usize,
) -> i64 {
    let a = this.word(a_off) as i64;
    let src = objs[(a - 1) as usize].word(src_off) as i64;
    let count = objs[(a - 1) as usize].word(count_off) as i64;
    let p04 = this.word(p04_off) as i64;
    seam_call(seam, COPY_CALL20, heap, &[p04, src, count * 0x30]);
    for e in states.iter_mut().take(count.max(0) as usize) {
        *e = 2;
    }
    this.set_byte(0x28, 0);
    this.set_byte(0x29, 1);
    let n34 = objs[(a - 1) as usize].word(n34_off) as i64;
    let mut result = 0i64;
    if n34 > 0 {
        for f in floats.iter_mut().take(n34 as usize) {
            *f = 0.0;
            result += 1;
        }
    }
    result
}

/// 0x00955ab0 - the pose array: the prepare (0x00955810 on
/// this) runs, then the sibling reset (0x00954fc0 on this)
/// result is returned.
pub fn und_955ab0(seam: Seam, this: &mut Obj) -> i64 {
    seam_call(seam, PREP_CALL20, this, &[]);
    seam_call(seam, SIBLING_CALL20, this, &[])
}

/// 0x00955fc0 - compute the bounds: the minimum starts at
/// +3.40282e38 and the maximum at -3.40282e38 (all four
/// components); the count is the info object's count
/// (premise offsets); the prepare (0x00955810 on this) runs;
/// each premise point quad folds into the componentwise
/// minimum and maximum.
pub fn und_955fc0(
    seam: Seam,
    this: &mut Obj,
    objs: &[Obj],
    points: &[[f32; 4]],
    info_off: usize,
    count_off: usize,
) -> ([f32; 4], [f32; 4]) {
    let mut minimum = [3.40282e38f32; 4];
    let mut maximum = [-3.40282e38f32; 4];
    let info = this.word(info_off) as i64;
    let count = objs[(info - 1) as usize].word(count_off) as usize;
    seam_call(seam, PREP_CALL20, this, &[]);
    for p in points.iter().take(count) {
        for i in 0..4 {
            if p[i] < minimum[i] {
                minimum[i] = p[i];
            }
            if p[i] > maximum[i] {
                maximum[i] = p[i];
            }
        }
    }
    (minimum, maximum)
}

/// The modelled array sizes for 0x00956120.
pub struct State56120 {
    pub a04: i64,
    pub a10: i64,
    pub a1c: i64,
    pub a2c: Vec<f32>,
}

/// 0x00956120 - the constructor (the row's canon body in the
/// Havok block): the source is stored (premise word offset);
/// n is the source's word at +0x10: the three arrays size to
/// n (their reserve call 0x00901e90 with the array marker and
/// stride is a modelled seam, fired only when the modelled
/// capacity (premise, starting flagged-empty) is short -
/// simplified here to always reserving when n is positive,
/// a verification-phase note); mode 1 runs the first reset
/// sibling (0x00954ef0 with the argument), else the second
/// (0x00954f40); the float array sizes to the source's word
/// at +0x20 with a 0.0 fill.
pub fn und_956120(
    seam: Seam,
    this: &mut Obj,
    objs: &[Obj],
    state: &mut State56120,
    mode: i64,
    source: i64,
    arg: i64,
    src_off: usize,
) {
    this.set_word(src_off, source as u32);
    let n = objs[(source - 1) as usize].word(0x10) as i64;
    if n > 0 {
        for stride in [0x30i64, 0x30, 4] {
            seam_call(seam, RESERVE_CALL20, this, &[n, stride]);
        }
    }
    state.a10 = n;
    state.a04 = n;
    state.a1c = n;
    if mode == 1 {
        seam_call(seam, RESET_CALL20, this, &[arg]);
    } else {
        seam_call(seam, RESET_CALL21, this, &[arg]);
    }
    let n2 = objs[(source - 1) as usize].word(0x20) as usize;
    state.a2c.clear();
    state.a2c.resize(n2, 0.0);
}

/// 0x00957ad0 - mark the items: over the table's count (its
/// word at +0x10) of weights (premise i16 slice) and items
/// (premise ids): when the weight is positive or the flag is
/// 0, the item's word at +0x04 takes 1.
pub fn und_957ad0(objs: &mut [Obj], weights: &[i16], items: &[i64], flag: i64) {
    for (i, &w) in weights.iter().enumerate() {
        if w > 0 || flag == 0 {
            let item = items[i];
            objs[(item - 1) as usize].set_word(0x04, 1);
        }
    }
}

/// 0x00957c00 - copy the used bones' transforms: over the
/// count (premise) of bones (their used byte at a premise
/// offset) and data quads (premise): a used bone's quad
/// copies into the out array at the same index.
pub fn und_957c00(
    objs: &[Obj],
    bones: &[i64],
    data: &[[f32; 4]],
    out: &mut [[f32; 4]],
    used_off: usize,
) {
    for (i, &bone) in bones.iter().enumerate() {
        if objs[(bone - 1) as usize].byte(used_off) != 0 {
            out[i] = data[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_word(0x00, 1);
        let mut info = Obj::new(None);
        info.set_word(0x00, 0);
        let (mn, mx) = und_955fc0(&mut seam, &mut this, &[info], &[], 0x00, 0x00);
        assert!(mn[0] > 3.0e38);
        assert!(mx[0] < -3.0e38);
    }
}
