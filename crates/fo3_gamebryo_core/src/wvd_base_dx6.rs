// Base-mechanism family (DX6, 11 rows): small dispatch, queue, stream
// writer and audio-control bodies. Objects other than `this` are
// caller-bound Obj blocks; global objects (renderer, list heads, the
// TLS heap) are premises recorded in MAPPING.md.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_UNRESOLVED};

/// Global heap allocation entry on the global heap object.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Pool allocation entry used by the audio/batch family.
pub const POOL_ALLOC: u32 = 0x0086_c710;
/// Named seam for the imported interlocked-increment entry point.
pub const SEAM_INTERLOCKED_INCREMENT: u32 = 0xFFFF_0010;

/// 0x0054dbf0 - sum of two virtual getters: the getter at vtable byte
/// offset 0x18 is called first, then the one at byte offset 0x04; the
/// double sum is truncated to float.
pub fn base_54dbf0(seam: Seam, obj: &mut Obj, index: i64) -> f32 {
    let first = f64::from_bits(vdispatch(seam, obj, 0x18, &[index]) as u64);
    let second = f64::from_bits(vdispatch(seam, obj, 0x04, &[index]) as u64);
    (second + first) as f32
}

/// 0x00550330 - the table getter at vtable byte offset 0x08 of the
/// owner, its integer result converted to float.
pub fn base_550330(seam: Seam, obj: &mut Obj, key: i64) -> f32 {
    vdispatch(seam, obj, 0x08, &[key]) as i32 as f32
}

/// 0x00550380 - total = the embedded resolver's value (virtual at byte
/// offset 0x08 of the resolver sub-object at this +0x100) plus the
/// caller's addend; the result is applied through the owner vtable at
/// byte offset 0x194 with (key, total).
pub fn base_550380(seam: Seam, obj: &mut Obj, resolver: &mut Obj, key: i64, add: i64) {
    let total = vdispatch(seam, resolver, 0x08, &[key]) + add;
    vdispatch(seam, obj, 0x194, &[key, total]);
}

/// 0x005503c0 - value = the embedded values object's getter (virtual
/// at byte offset 0x0c of the values sub-object at this +0x100) plus
/// delta; the sum is stored through the owner vtable setter at byte
/// offset 0x190 with (index, value).
pub fn base_5503c0(seam: Seam, obj: &mut Obj, values: &mut Obj, index: i64, delta: f32) {
    let got = f32::from_bits(vdispatch(seam, values, 0x0c, &[index]) as u32);
    let value = got + delta;
    vdispatch(seam, obj, 0x190, &[index, value.to_bits() as i64]);
}

/// 0x00607900 - bounded queue insert: when the count at +0x408 is
/// below 256, copy the item's reference pointer into the entry slot at
/// +0x08 + 4*writeIndex (writeIndex at +0x40c), add a reference to it
/// (the interlocked increment of the reference count word at +0x04 of
/// the reference block), advance writeIndex modulo 256 and increment
/// the count. Returns whether the insert happened.
pub fn base_607900(seam: Seam, obj: &mut Obj, item: &Obj, reference: &mut Obj) -> bool {
    let mut can_insert = obj.word(0x408) < 256;
    if can_insert {
        let write_index = obj.word(0x40c) as usize;
        let value = item.word(0x00);
        obj.set_word(0x08 + write_index * 4, value);
        if value != 0 {
            seam_call(seam, SEAM_INTERLOCKED_INCREMENT, reference, &[]);
            let count = reference.word(0x04);
            reference.set_word(0x04, count.wrapping_add(1));
        }
        obj.set_word(0x40c, (obj.word(0x40c) + 1) & 0xff);
        let count = obj.word(0x408);
        obj.set_word(0x408, count + 1);
    } else {
        can_insert = false;
    }
    can_insert
}

/// 0x006f9080 - read a float through the vtable object that starts 4
/// bytes before this (virtual at byte offset 0x0c, argument 0x19);
/// when the holder read from this -0x40 exists and its sub-object at
/// +0x2c exists, store the value at sub +0x24 and set the 0x100 flag
/// bit at sub +0x40. Returns the value.
pub fn base_6f9080(
    seam: Seam,
    vobj: &mut Obj,
    holder: &Obj,
    sub: &mut Obj,
    holder_present: bool,
) -> f32 {
    let value = f32::from_bits(vdispatch(seam, vobj, 0x0c, &[0x19]) as u32);
    if holder_present {
        let sub_id = holder.word(0x2c);
        if sub_id != 0 {
            sub.set_f32(0x24, value);
            let flags = sub.word(0x40);
            sub.set_word(0x40, flags | 0x100);
        }
    }
    value
}

/// 0x00bc8620 - forward to the virtual at byte offset 0x40 with
/// (0, value); the second parameter is unused.
pub fn base_bc8620(seam: Seam, obj: &mut Obj, value: i64) {
    vdispatch(seam, obj, 0x40, &[0, value]);
}

/// 0x00bcdc60 - write a wide string through the writer: the byte count
/// is (length + (terminator ? 1 : 0)) * 2, where the length is the
/// string's stored length at +0x04 unless it is 0xffff, in which case
/// the length is measured through the named length seam. The write
/// goes through the callback pointer stored at writer +0x0c with
/// component size 1 and one component; the writer's absolute position
/// at +0x04 advances by the written count, the file position at
/// +0x154 advances by the write result, and the result is returned
/// divided by 2.
pub fn base_bcdc60(
    seam: Seam,
    obj: &mut Obj,
    string: &Obj,
    string_id: i64,
    terminator: bool,
) -> i64 {
    let stored = string.u16_at(0x04);
    let length = if stored == 0xffff {
        seam_call(seam, SEAM_UNRESOLVED, obj, &[string_id])
    } else {
        stored as i64
    };
    let bytes = (length + terminator as i64) * 2;
    let callback = obj.word(0x0c) as u32;
    let written = seam_call(seam, callback, obj, &[string_id, bytes, 1, 1]);
    let pos = obj.word(0x04) as i64 + written;
    obj.set_word(0x04, pos as u32);
    let result = written;
    let file_pos = obj.word(0x154) as i64 + result;
    obj.set_word(0x154, file_pos as u32);
    result / 2
}

/// 0x00bd8170 - when the target pointer at +0x48 exists, call its
/// virtual at byte offset 0x3c with (amount, 1).
pub fn base_bd8170(seam: Seam, obj: &mut Obj, target: &mut Obj, amount: f32) {
    if obj.word(0x48) != 0 {
        vdispatch(seam, target, 0x3c, &[amount.to_bits() as i64, 1]);
    }
}

/// 0x00bd87a0 - scaled sink update: v = (unsigned)((float)(u16 at
/// +0x34) * scale); when v - 100 (unsigned) is at most 0x30cdc and
/// both the sink at +0x19c and the guard pointer at +0x198 exist, the
/// status is the sink setter result (virtual at byte offset 0x44 of
/// the sink). Returns status >= 0 inside the range, false outside.
/// The initial status is the failure code 0x80004005.
pub fn base_bd87a0(seam: Seam, obj: &mut Obj, sink: &mut Obj, scale: f32) -> bool {
    let mut hr: i64 = 0x8000_4005u32 as i32 as i64;
    let base = obj.u16_at(0x34) as f32;
    let v = (base * scale) as u32;
    if v.wrapping_sub(100) <= 0x30cdc {
        if obj.word(0x19c) != 0 && obj.word(0x198) != 0 {
            hr = vdispatch(seam, sink, 0x44, &[v as i64]);
        }
        return hr >= 0;
    }
    false
}

/// 0x00bd8c80 - audio stop/reset: when the buffer at +0x19c and the
/// audio pointer at +0x198 both exist: when either of the flag bits
/// 0x4000000 / 0x2000000 at +0x08 is set and the status pointer at
/// +0x228 exists with a value other than 5 and 6, the status becomes
/// 4; otherwise (flag clear or no status pointer) the buffer is
/// stopped (virtual byte offset 0x4c) and rewound (byte offset 0x3c),
/// the 3D buffer at +0x1a0 is stopped and rewound the same way when
/// present, and a successful stop clears the 0x20 state bit at
/// +0x10. The 0x40 state bit is then cleared unconditionally (inside
/// the outer guard). Returns status >= 0; the initial status is the
/// failure code 0x80004005.
pub fn base_bd8c80(
    seam: Seam,
    obj: &mut Obj,
    buffer: &mut Obj,
    buffer3d: &mut Obj,
    status: &mut Obj,
) -> bool {
    let mut hr: i64 = 0x8000_4005u32 as i32 as i64;
    if obj.word(0x19c) != 0 && obj.word(0x198) != 0 {
        let flags = obj.word(0x08);
        let flagged = (flags & 0x400_0000) != 0 || (flags & 0x200_0000) != 0;
        let has_status = obj.word(0x228) != 0;
        if flagged && has_status && status.word(0x00) != 5 && status.word(0x00) != 6 {
            status.set_word(0x00, 4);
        } else if !flagged || !has_status {
            hr = vdispatch(seam, buffer, 0x4c, &[]);
            vdispatch(seam, buffer, 0x3c, &[0]);
            if obj.word(0x1a0) != 0 {
                vdispatch(seam, buffer3d, 0x4c, &[]);
                vdispatch(seam, buffer3d, 0x3c, &[0]);
            }
            if hr >= 0 {
                let state = obj.word(0x10);
                obj.set_word(0x10, state & !0x20);
            }
        }
        if obj.word(0x10) & 0x40 != 0 {
            let state = obj.word(0x10);
            obj.set_word(0x10, state & !0x40);
        }
    }
    hr >= 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn queue_insert_wraps_and_refcounts() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let mut q = Obj::new(None);
        let mut item = Obj::new(None);
        item.set_word(0x00, 0x777);
        let mut reference = Obj::new(None);
        assert!(base_607900(&mut seam, &mut q, &item, &mut reference));
        assert_eq!(q.word(0x08), 0x777);
        assert_eq!(q.word(0x408), 1);
        assert_eq!(q.word(0x40c), 1);
        assert_eq!(reference.word(0x04), 1);
        q.set_word(0x408, 256);
        assert!(!base_607900(&mut seam, &mut q, &item, &mut reference));
        assert_eq!(q.word(0x408), 256);
    }

    #[test]
    fn bd87a0_range_gate() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut o = Obj::new(None);
        let mut sink = Obj::new(None);
        o.set_u16(0x34, 1000);
        // v = 500: inside [100, 100+0x30cdc]; no sink -> hr stays failure
        assert!(!base_bd87a0(&mut seam, &mut o, &mut sink, 0.5));
        o.set_word(0x19c, 1);
        o.set_word(0x198, 1);
        assert!(base_bd87a0(&mut seam, &mut o, &mut sink, 0.5));
        // v = 50: below range
        assert!(!base_bd87a0(&mut seam, &mut o, &mut sink, 0.05));
    }

    #[test]
    fn bd8c80_status_path_and_stop_path() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let mut o = Obj::new(None);
        let mut buf = Obj::new(None);
        let mut buf3 = Obj::new(None);
        let mut status = Obj::new(None);
        o.set_word(0x19c, 1);
        o.set_word(0x198, 1);
        o.set_word(0x08, 0x400_0000);
        o.set_word(0x228, 1);
        status.set_word(0x00, 3);
        // status path: hr keeps the failure code, so the result is false
        assert!(!base_bd8c80(&mut seam, &mut o, &mut buf, &mut buf3, &mut status));
        assert_eq!(status.word(0x00), 4);
        // flag clear: stop path
        o.set_word(0x08, 0);
        o.set_word(0x10, 0x60);
        assert!(base_bd8c80(&mut seam, &mut o, &mut buf, &mut buf3, &mut status));
        assert_eq!(o.word(0x10), 0, "0x20 and 0x40 state bits cleared");
    }
}
