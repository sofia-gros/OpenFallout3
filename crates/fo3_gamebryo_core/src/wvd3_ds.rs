// WV-D3 bundle B batch 26 (part 1): five routines (0x007acba0,
// 0x007accf0, 0x007acdf0, 0x007ad2f0, 0x007ae0f0). The large
// save 0x007ad900 lives in wvd3_dt.rs.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE9: u32 = 0x0086_ba60;
pub const SUB_CALL_V: u32 = 0x0079_9260;
pub const SIBLING_V1: u32 = 0x007a_ccf0;
pub const POS_CALL_V: u32 = 0x004e_ea80;
pub const FREE_CALL_V1: u32 = 0x007a_d1e0;
pub const GROW_CALL_V: u32 = 0x007a_d4b0;
pub const CONSTRUCT_CALL_V: u32 = 0x007a_d460;
pub const RNG_S: u32 = 0xFFFF_01d5;

/// 0x007acba0 - the timed random flags (the word at +0x188
/// holds the flags; the premise globals are parameters): when
/// the elapsed value (premise now minus the float at +0x1dc)
/// exceeds the float at +0x1e0: clear the byte at +0x189; draw
/// r = the random call (modelled seam, -1) times the premise
/// scale as a float; when r is at most the premise half, set
/// flag 0x100; the stamp becomes now and the interval 5.0.
/// When the second elapsed (minus the float at +0x1e4) exceeds
/// the float at +0x1e8: clear the flags word; with x a premise
/// (a chained member value): r as above; t = x over the
/// premise hundred; when r is at most t, set flag 1; when x is
/// positive, set flag 2; the stamp becomes now and the
/// interval 10.0.
pub fn und_7acba0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    now: f32,
    half: f32,
    scale: f32,
    hundred: f32,
    x: f32,
) {
    if now - this.f32_at(0x1dc) > this.f32_at(0x1e0) {
        this.set_byte(0x189, 0);
        let next = seam_call(seam, RNG_S, heap, &[-1]);
        let r = (next as f32) * scale;
        if r <= half {
            let f = this.word(0x188);
            this.set_word(0x188, f | 0x100);
        }
        this.set_f32(0x1dc, now);
        this.set_f32(0x1e0, 5.0);
    }
    if now - this.f32_at(0x1e4) > this.f32_at(0x1e8) {
        this.set_word(0x188, 0);
        let next = seam_call(seam, RNG_S, heap, &[-1]);
        let r = (next as f32) * scale;
        let t = x / hundred;
        if r <= t {
            let f = this.word(0x188);
            this.set_word(0x188, f | 1);
        }
        if x > 0.0 {
            let f = this.word(0x188);
            this.set_word(0x188, f | 2);
        }
        this.set_f32(0x1e4, now);
        this.set_f32(0x1e8, 10.0);
    }
}

/// 0x007accf0 - purge slots by key: the five slots (premise
/// base offset on this) are scanned: an item whose key word
/// (premise offset) equals the key is freed (0x0086ba60) and
/// its slot zeroed. When not preserving and slots 3 or 4
/// changed: both are freed (even if already zeroed, as
/// written) and zeroed. The member at +0xbc, when its owner
/// word (premise offset) equals the key, is freed and zeroed;
/// likewise the member at +0x184 by its value word (premise
/// offset). The word at +0x1b8 equal to the key is zeroed.
pub fn und_7accf0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    items: &[Obj],
    slots_off: usize,
    key: i64,
    preserve: bool,
    key_off: usize,
    owner_off: usize,
    value_off: usize,
) {
    let old3 = this.word(slots_off + 12);
    let old4 = this.word(slots_off + 16);
    for i in 0..5usize {
        let item = this.word(slots_off + 4 * i) as i64;
        if item != 0 && items[(item - 1) as usize].word(key_off) as i64 == key {
            seam_call(seam, HEAP_FREE9, heap, &[item]);
            this.set_word(slots_off + 4 * i, 0);
        }
    }
    if !preserve && (old3 != this.word(slots_off + 12) || old4 != this.word(slots_off + 16)) {
        let s3 = this.word(slots_off + 12) as i64;
        seam_call(seam, HEAP_FREE9, heap, &[s3]);
        this.set_word(slots_off + 12, 0);
        let s4 = this.word(slots_off + 16) as i64;
        seam_call(seam, HEAP_FREE9, heap, &[s4]);
        this.set_word(slots_off + 16, 0);
    }
    let m = this.word(0xbc) as i64;
    if m != 0 && items[(m - 1) as usize].word(owner_off) as i64 == key {
        seam_call(seam, HEAP_FREE9, heap, &[m]);
        this.set_word(0xbc, 0);
    }
    let m = this.word(0x184) as i64;
    if m != 0 && items[(m - 1) as usize].word(value_off) as i64 == key {
        seam_call(seam, HEAP_FREE9, heap, &[m]);
        this.set_word(0x184, 0);
    }
    if this.word(0x1b8) as i64 == key {
        this.set_word(0x1b8, 0);
    }
}

/// 0x007acdf0 - conditional reset then purge: when the entry
/// (premise id) exists and its value word (premise offset)
/// equals p, the sub member (premise id) runs its call
/// (0x00799260). Then the sibling purge (0x007accf0 with
/// (p, true)) runs on this.
pub fn und_7acdf0(
    seam: Seam,
    this: &mut Obj,
    subs: &mut [Obj],
    entries: &[Obj],
    entry: i64,
    sub: i64,
    p: i64,
    value_off: usize,
) {
    if entry != 0 && entries[(entry - 1) as usize].word(value_off) as i64 == p {
        if sub != 0 {
            seam_call(seam, SUB_CALL_V, &mut subs[(sub - 1) as usize], &[]);
        }
    }
    seam_call(seam, SIBLING_V1, this, &[p, 1]);
}

/// 0x007ad2f0 - the delayed action: with a byte member
/// (premise id): its kind word (premise offset) must be 3 and
/// the flag must be set, else return. With the context's
/// holder value (premise) positive: the free call (0x007ad1e0
/// with the actor's position call result - 0x004eea80 on the
/// premise actor with (3, value times the premise constant,
/// value)) runs.
pub fn und_7ad2f0(
    seam: Seam,
    heap: &mut Obj,
    actors: &mut [Obj],
    kinds: &[Obj],
    byte_member: i64,
    kind_off: usize,
    flag: bool,
    holder_value: f32,
    actor: i64,
    const_f: f32,
) {
    if byte_member != 0 {
        if kinds[(byte_member - 1) as usize].word(kind_off) != 3 {
            return;
        }
        if !flag {
            return;
        }
    }
    if holder_value > 0.0 {
        let scaled = holder_value * const_f;
        let pos = seam_call(
            seam,
            POS_CALL_V,
            &mut actors[(actor - 1) as usize],
            &[3, scaled.to_bits() as i64, holder_value.to_bits() as i64],
        );
        seam_call(seam, FREE_CALL_V1, heap, &[pos]);
    }
}

/// 0x007ae0f0 - resize the array (data, size at +0x08 and
/// capacity at +0x0c are modelled state on this): for count 0:
/// with data, when the flag byte is set, run the release
/// virtual (byte offset 0x08 on this) with the data and clear
/// data and capacity; the size clears either way. For count
/// above capacity: with an empty capacity, the data comes from
/// the alloc virtual (byte offset 0x04 on this) with the count;
/// else the grow helper (0x007ad4b0 with (count, size)) runs on
/// this; the capacity becomes count; the new range is
/// constructed (0x007ad460 with (size, count - size), folded
/// onto this); the size becomes count. For count below size:
/// the size drops; with the flag set and count at most
/// capacity / 4, the grow helper (0x007ad4b0 with (count,
/// count)) runs and the capacity becomes count. Otherwise
/// construct the range and set the size.
pub fn und_7ae0f0(seam: Seam, this: &mut Obj, data: &mut i64, count: i64, flag: i64) {
    let mut size = this.word(0x08) as i64;
    let mut capacity = this.word(0x0c) as i64;
    if count == 0 {
        if *data != 0 {
            if (flag as u8) != 0 {
                vdispatch(seam, this, 0x08, &[*data]);
                *data = 0;
                capacity = 0;
            }
            size = 0;
        }
        this.set_word(0x08, size as u32);
        this.set_word(0x0c, capacity as u32);
        return;
    }
    if count > capacity {
        if capacity == 0 {
            *data = vdispatch(seam, this, 0x04, &[count]);
        } else {
            seam_call(seam, GROW_CALL_V, this, &[count, size]);
        }
        capacity = count;
        seam_call(seam, CONSTRUCT_CALL_V, this, &[size, count - size]);
        size = count;
        this.set_word(0x08, size as u32);
        this.set_word(0x0c, capacity as u32);
        return;
    }
    if count < size {
        size = count;
        if (flag as u8) != 0 && count <= (capacity >> 2) {
            seam_call(seam, GROW_CALL_V, this, &[count, count]);
            capacity = count;
        }
        this.set_word(0x08, size as u32);
        this.set_word(0x0c, capacity as u32);
        return;
    }
    seam_call(seam, CONSTRUCT_CALL_V, this, &[size, count - size]);
    size = count;
    this.set_word(0x08, size as u32);
    this.set_word(0x0c, capacity as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e0f0_zero() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut data = 0i64;
        und_7ae0f0(&mut seam, &mut this, &mut data, 0, 0);
        assert_eq!(data, 0);
    }
}
