// Group 6: size computation, the big serialiser, the copy matrix and
// assorted decision bodies.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// 0x007382e0: saved-size computation (derivation in MAPPING 2.1).
/// `version` and `stream_active` are seam/global reads supplied by the
/// caller; `item_count` is the number of non-null items in the list at
/// byte offset 0x254 (counted by the caller in canon order).
pub fn saved_size(
    seam: Seam,
    obj: &mut Obj,
    flags: u32,
    ctx: i64,
    stream_active: bool,
    version: u32,
    item_count: u32,
    trace_enabled: bool,
    trace_present: bool,
) -> u16 {
    let base = seam_call(seam, 0x0075a4c0, obj, &[flags as i64, ctx]) as u16;
    let start = base;
    let mut size = base;
    if stream_active {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(0x38);
    if version >= 0x32 {
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(0x2b);
    if version >= 0x3f {
        size = size.wrapping_add(5);
    }
    if version >= 0x42 {
        size = size.wrapping_add(5);
    }
    size = size.wrapping_add(0xe);
    size = size.wrapping_add((item_count * 13) as u16);
    if (flags & 0x10000000) != 0 {
        size = size.wrapping_add(1);
    }
    let extra = seam_call(seam, 0x00754f40, obj, &[ctx]) as u16;
    size = size.wrapping_add(extra).wrapping_add(2);
    if version >= 0x5a {
        size = size.wrapping_add(5);
    }
    if version >= 0x5d {
        size = size.wrapping_add(8);
    }
    if version >= 0x6a {
        size = size.wrapping_add(4);
    }
    if version >= 0x71 {
        size = size.wrapping_add(0x18);
    }
    if trace_enabled && trace_present {
        seam_call(seam, 0x00455190, obj, &[]);
        seam_call(seam, 0x00c24b70, obj, &[(size.wrapping_sub(start)) as i64, 0x2f99]);
    }
    size
}

/// Field-write sequence of 0x00738b20, in canon order: (byte offset, size).
/// The canon body writes the word at 0x2d4 three times; the repetitions are
/// part of the trace and are kept.
pub const SERIALIZE_FIELDS: &[(usize, i64)] = &[
    (0x324, 1), (0x338, 1), (0x36c, 1), (0x36d, 1), (0x2f4, 2), (0x2ac, 4),
    (0x2f0, 4), (0x308, 4), (0x328, 4), (0x32c, 4), (0x330, 4), (0x344, 4),
    (0x28c, 4), (0x2b0, 4), (0x2b4, 4), (0x290, 4), (0x2b8, 2), (0x2ba, 2),
    (0x2bc, 2), (0x341, 1), (0x2f8, 12), (0x364, 4), (0x3dc, 4), (0x3e0, 4),
    (0x334, 4), (0x2a0, 4), (0x370, 4), (0x398, 1), (0x394, 4), (0x3a0, 1),
    (0x39c, 4), (0x410, 1), (0x3b4, 4), (0x3b8, 4), (0x2be, 1), (0x2c8, 4),
    (0x2cc, 4), (0x2d0, 4), (0x3b0, 1), (0x2d4, 1), (0x2d8, 4), (0x33c, 4),
    (0x2d4, 1), (0x2d4, 1), (0x3d0, 4), (0x438, 4), (0x295, 1), (0x2a8, 4),
    (0x2c0, 4), (0x408, 4), (0x42c, 4), (0x430, 4), (0x434, 1), (0x435, 1),
    (0x440, 4), (0x448, 1), (0x420, 4), (0x3d8, 1), (0x449, 1), (0x298, 4),
    (0x3c8, 1), (0x3c9, 1), (0x340, 1),
];
/// Pointer-form writes of 0x00738b20 after the flag byte, in canon order.
pub const SERIALIZE_POINTERS: &[usize] = &[0x304, 0x29c, 0x3e4, 0x40c, 0x368, 0x348, 0x2a4];

/// Counts the canon body computes through its checkpoint pairs.
pub struct SerializeCounts {
    pub list_a: u32,   // list at 0x384
    pub list_b: u32,   // list at 0x38c
    pub list_c: u32,   // list at 0x25c
    pub items_a: u32,  // items at 0x43c (with per-item field writes)
    pub items_b: u32,  // items at 0x254
    pub items_c: u32,  // items at 0x258
    pub has_extra: bool,   // word at 0x360
    pub has_anchor: bool,  // word at 0x3d4
}

/// 0x00738b20: full serialise. Write seam 0x006e1830 (offset, size, 0);
/// pointer seam 0x006e17e0 (offset, 0); checkpoint seams 0x006e16c0 /
/// 0x006e16e0 bracket each counted section exactly as the canon body does.
pub fn serialize_process(seam: Seam, obj: &mut Obj, stream: &mut Obj, counts: &SerializeCounts) {
    seam_call(seam, 0x0075b130, obj, &[]);
    for &(off, size) in SERIALIZE_FIELDS {
        seam_call(seam, 0x006e1830, stream, &[off as i64, size, 0]);
    }
    // flag byte derived from word at 0x3c4
    let flag = (obj.word(0x3c4) != 0) as i64;
    seam_call(seam, 0x006e1830, stream, &[flag, 1, 0]);
    for &off in SERIALIZE_POINTERS {
        seam_call(seam, 0x006e17e0, stream, &[off as i64, 0]);
    }
    for i in 0..6usize {
        seam_call(seam, 0x006e17e0, stream, &[(0x3e8 + i * 4) as i64, 0]);
        seam_call(seam, 0x006e1830, stream, &[(0x400 + i) as i64, 1, 0]);
    }
    for count in [counts.list_a, counts.list_b, counts.list_c] {
        let mark = seam_call(seam, 0x006e16c0, stream, &[]);
        for _ in 0..count {
            seam_call(seam, 0x006e17e0, stream, &[0, 0]);
        }
        seam_call(seam, 0x006e16e0, stream, &[count as i64, mark]);
    }
    let flag2 = counts.has_extra as i64;
    seam_call(seam, 0x006e1830, stream, &[flag2, 1, 0]);
    if counts.has_extra {
        seam_call(seam, 0x006c71a0, stream, &[]);
    }
    let mark = seam_call(seam, 0x006e16c0, stream, &[]);
    for _ in 0..counts.items_a {
        seam_call(seam, 0x005fc040, stream, &[]);
        seam_call(seam, 0x006e1830, stream, &[0x24, 4, 0]);
        seam_call(seam, 0x006e1830, stream, &[0x2c, 4, 0]);
        seam_call(seam, 0x006e17e0, stream, &[0x28, 0]);
        seam_call(seam, 0x006e17e0, stream, &[0x30, 0]);
    }
    seam_call(seam, 0x006e16e0, stream, &[counts.items_a as i64, mark]);
    for (count, _) in [(counts.items_b, 0), (counts.items_c, 0)] {
        let mark = seam_call(seam, 0x006e16c0, stream, &[]);
        for _ in 0..count {
            seam_call(seam, 0x0072b0b0, stream, &[]);
        }
        seam_call(seam, 0x006e16e0, stream, &[count as i64, mark]);
    }
    let flag3 = counts.has_anchor as i64;
    seam_call(seam, 0x006e1830, stream, &[flag3, 1, 0]);
    if counts.has_anchor {
        seam_call(seam, 0x006e1830, stream, &[0, 4, 0]);
        seam_call(seam, 0x006e1830, stream, &[4, 12, 0]);
        seam_call(seam, 0x007b7650, stream, &[]);
        seam_call(seam, 0x006e1830, stream, &[0x14, 4, 0]);
        seam_call(seam, 0x006e17e0, stream, &[0x18, 0]);
    }
    let mark = seam_call(seam, 0x006e16c0, stream, &[]);
    let before = seam_call(seam, 0x00738b20, stream, &[]); // stream position query
    seam_call(seam, 0x00755170, stream, &[]);
    let after = seam_call(seam, 0x00738b20, stream, &[1]);
    seam_call(seam, 0x006e16e0, stream, &[after - before, mark]);
}

/// Cast results for 0x00727220, in the canon body's cast evaluation order:
/// [this->High, source->MiddleHigh, this->MiddleLow, source->Low,
///  this->MiddleHigh, source->High, source->MiddleLow, this->Low]
/// (variable names in the canon body are permuted; the order above follows
/// the body's own assignment sequence.)
pub struct CopyCasts {
    pub this_third: bool,
    pub source_low: bool,
    pub this_middle_high: bool,
    pub source_middle_high: bool,
    pub this_second: bool,
    pub source_second: bool,
    pub source_third: bool,
    pub this_low: bool,
    pub cached_self: bool,
    pub cached_source: bool,
}

/// 0x00727220: cross-type copy. A null source returns at once.
/// The two >0.0f checks read through vtable byte offset 0x1dc; the follow-up
/// calls use byte offsets 0x210 and 0x12c. All pair copies are seams.
pub fn copy_between_processes(seam: Seam, obj: &mut Obj, source_present: bool, casts: &CopyCasts) {
    if !source_present {
        return;
    }
    if casts.this_third {
        let v = vdispatch(seam, obj, 0x1dc, &[]);
        if v > 0 {
            vdispatch(seam, obj, 0x210, &[]);
            vdispatch(seam, obj, 0x12c, &[0]);
        }
    }
    if casts.this_second {
        let v = vdispatch(seam, obj, 0x1dc, &[]);
        if v > 0 {
            vdispatch(seam, obj, 0x210, &[]);
            vdispatch(seam, obj, 0x12c, &[0]);
        }
    }
    if casts.this_second && casts.this_third {
        seam_call(seam, 0x0073bda0, obj, &[]);
    }
    if casts.source_second && casts.source_low {
        seam_call(seam, 0x0075d440, obj, &[]);
    }
    if casts.source_third && casts.this_middle_high {
        seam_call(seam, 0x00763860, obj, &[]);
    }
    if casts.this_low && casts.source_middle_high {
        seam_call(seam, 0x00749f00, obj, &[]);
    }
    if casts.cached_self && casts.cached_source {
        seam_call(seam, 0x006e2700, obj, &[]);
    }
}

/// 0x00727800: resolve p through the runtime cast seam; when the result is
/// non-null, is not the global player object, and both self queries pass
/// (byte offset 0x228 returns 0, byte offset 0x27c returns -1), call self
/// byte offset 0x280 with 0 and the target's seam with (1, 1).
pub fn resolve_and_activate(seam: Seam, obj: &mut Obj, p: i64, player_id: i64) {
    let t = seam_call(seam, 0x00c0050a, obj, &[p]);
    if t != 0 && t != player_id {
        if vdispatch(seam, obj, 0x228, &[]) == 0 && vdispatch(seam, obj, 0x27c, &[]) == -1 {
            vdispatch(seam, obj, 0x280, &[0]);
            seam_call(seam, 0x00709630, obj, &[t, 1, 1]);
        }
    }
}

/// 0x00736c60: three-way reference pair update over the words at
/// 0x34c (first), 0x350 (second-owned), 0x354 (second-mirror), 0x358 (token).
pub fn update_reference_pair(seam: Seam, obj: &mut Obj, a: i64, b: i64) {
    if a == 0 && b == 0 {
        let token = obj.word(0x350);
        seam_call(seam, 0x008e9600, obj, &[token as i64]);
        let mirror = obj.word(0x358);
        obj.set_word(0x354, mirror);
        seam_call(seam, 0x008e9650, obj, &[0]);
        obj.set_word(0x358, 0);
    } else if obj.word(0x34c) != 0 && a != 0 {
        seam_call(seam, 0x008e9650, obj, &[a]);
        seam_call(seam, 0x00424a60, obj, &[b]);
    } else {
        obj.set_word(0x34c, a as u32);
        obj.set_word(0x354, b as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_recalculation_from_mapping() {
        // MAPPING 2.1 self-check values: 225 and 313.
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match addr {
                0x0075a4c0 => 100,
                0x00754f40 => 10,
                _ => 0,
            }
        };
        let mut obj = Obj::new(None);
        assert_eq!(saved_size(&mut seam, &mut obj, 0, 0, false, 0, 0, false, false), 225);
        assert_eq!(saved_size(&mut seam, &mut obj, 0x10000000, 0, true, 0x71, 2, false, false), 313);
    }

    #[test]
    fn size_version_steps() {
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match addr {
                0x0075a4c0 => 0,
                _ => 0,
            }
        };
        let mut obj = Obj::new(None);
        // version just below / at / above the 0x32 step
        assert_eq!(saved_size(&mut seam, &mut obj, 0, 0, false, 0x31, 0, false, false), 56 + 43 + 14 + 2);
        assert_eq!(saved_size(&mut seam, &mut obj, 0, 0, false, 0x32, 0, false, false), 56 + 4 + 43 + 14 + 2);
        assert_eq!(saved_size(&mut seam, &mut obj, 0, 0, false, 0x33, 0, false, false), 56 + 4 + 43 + 14 + 2);
    }

    #[test]
    fn serialize_field_count() {
        assert_eq!(SERIALIZE_FIELDS.len(), 63);
        assert_eq!(SERIALIZE_POINTERS.len(), 7);
    }

    #[test]
    fn pair_update_branches() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_word(0x358, 9);
        update_reference_pair(&mut seam, &mut obj, 0, 0);
        assert_eq!(obj.word(0x354), 9);
        assert_eq!(obj.word(0x358), 0);
        update_reference_pair(&mut seam, &mut obj, 3, 4);
        assert_eq!(obj.word(0x34c), 3);
        assert_eq!(obj.word(0x354), 4);
    }

    #[test]
    fn copy_null_source_returns() {
        let calls = std::cell::RefCell::new(0);
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 {
            *calls.borrow_mut() += 1;
            0
        };
        let mut obj = Obj::new(None);
        let casts = CopyCasts {
            this_third: true, source_low: true, this_middle_high: true,
            source_middle_high: true, this_second: true, source_second: true,
            source_third: true, this_low: true, cached_self: true, cached_source: true,
        };
        copy_between_processes(&mut seam, &mut obj, false, &casts);
        assert_eq!(*calls.borrow(), 0);
    }
}
