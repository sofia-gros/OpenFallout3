// WV-D3 bundle B batch 39: six state routines (0x00954ec0,
// 0x00954ef0, 0x00954f40, 0x00954f90, 0x00954fc0, 0x00954ff0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const RESET_CALL19: u32 = 0x0092_34e0;

/// 0x00954ec0 - reset the entries to 3: the count is the info
/// object's count word (premise offsets); the entry array
/// (modelled state vector) is filled with 3; the bytes at
/// +0x28 and +0x29 clear.
pub fn und_954ec0(this: &mut Obj, objs: &[Obj], entries: &mut [i64], info_off: usize, count_off: usize) {
    let info = this.word(info_off) as i64;
    let count = objs[(info - 1) as usize].word(count_off) as usize;
    for e in entries.iter_mut().take(count) {
        *e = 3;
    }
    this.set_byte(0x28, 0);
    this.set_byte(0x29, 0);
}

/// 0x00954ef0 - reset with the pool call: n is the vtable
/// count (premise; the source reads slot 4 of this vtable);
/// the pool call (0x009234e0 with (the pool word (premise
/// offset), a, n * 48)) runs; the data array (modelled state
/// vector) fills with 2; the byte at +0x28 clears and +0x29
/// sets.
pub fn und_954ef0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    data: &mut [i64],
    a: i64,
    vt_n: i64,
    pool_off: usize,
) {
    let pool = this.word(pool_off) as i64;
    seam_call(seam, RESET_CALL19, heap, &[pool, a, vt_n * 48]);
    for e in data.iter_mut().take(vt_n.max(0) as usize) {
        *e = 2;
    }
    this.set_byte(0x28, 0);
    this.set_byte(0x29, 1);
}

/// 0x00954f40 - reset the other layout: the count is the
/// vtable value at +0x10 (premise); the pool call (0x009234e0
/// with (this word at +0x10, *p, count * 3 * 16)) runs; the
/// array (modelled state vector) fills with 1; the byte at
/// +0x29 clears, then +0x28 sets.
pub fn und_954f40(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    data: &mut [i64],
    p_value: i64,
    vt_count: i64,
) {
    let pool = this.word(0x10) as i64;
    seam_call(seam, RESET_CALL19, heap, &[pool, p_value, vt_count * 3 * 16]);
    for e in data.iter_mut().take(vt_count.max(0) as usize) {
        *e = 1;
    }
    this.set_byte(0x29, 0);
    this.set_byte(0x28, 1);
}

/// 0x00954f90 - reset the states to 2: the count is the
/// source's length word (premise offsets); the states
/// (modelled state vector) fill with 2; the byte at +0x28
/// clears and +0x29 sets; returns the part marker (premise).
pub fn und_954f90(
    this: &mut Obj,
    objs: &[Obj],
    states: &mut [i64],
    source_off: usize,
    len_off: usize,
    part: i64,
) -> i64 {
    let source = this.word(source_off) as i64;
    let count = objs[(source - 1) as usize].word(len_off) as usize;
    for e in states.iter_mut().take(count) {
        *e = 2;
    }
    this.set_byte(0x28, 0);
    this.set_byte(0x29, 1);
    part
}

/// 0x00954fc0 - reset the flags to 1: the count is the shared
/// object's count word (premise offsets); the flags
/// (modelled state vector) fill with 1; the byte at +0x29
/// clears and +0x28 sets; returns the value marker (premise).
pub fn und_954fc0(
    this: &mut Obj,
    objs: &[Obj],
    flags: &mut [i64],
    shared_off: usize,
    count_off: usize,
    value: i64,
) -> i64 {
    let shared = this.word(shared_off) as i64;
    let count = objs[(shared - 1) as usize].word(count_off) as usize;
    for e in flags.iter_mut().take(count) {
        *e = 1;
    }
    this.set_byte(0x29, 0);
    this.set_byte(0x28, 1);
    value
}

/// 0x00954ff0 - validate the flags: over the owner's count
/// (premise) of flag words (premise slice): any entry with
/// bits 0 and 1 both set fails; with this byte at +0x29 set,
/// any bit 0 fails; with the byte at +0x28 set, any bit 1
/// fails. The result is written through the out state and
/// also returned.
pub fn und_954ff0(this: &Obj, flags: &[u32], count: usize) -> bool {
    let mut result = true;
    for &v in flags.iter().take(count) {
        if (v & 1) != 0 && (v & 2) != 0 {
            result = false;
            break;
        }
    }
    if result && this.byte(0x29) != 0 {
        for &v in flags.iter().take(count) {
            if (v & 1) != 0 {
                result = false;
                break;
            }
        }
    }
    if result && this.byte(0x28) != 0 {
        for &v in flags.iter().take(count) {
            if (v & 2) != 0 {
                result = false;
                break;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ff0_checks() {
        let mut this = Obj::new(None);
        this.set_byte(0x29, 1);
        assert!(!und_954ff0(&this, &[1, 0], 2));
        assert!(und_954ff0(&this, &[2, 0], 2));
    }
}
