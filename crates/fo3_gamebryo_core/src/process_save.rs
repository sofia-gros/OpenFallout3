// Group 4: save/stream serialisation bodies.
// Stream operations are seams; the order, sizes and version gates are the
// canon trace. Stream write seam: 0x006e1830 (read-style) / 0x006e0750
// (write-style), arguments (byte offset of field, size, flag).

use crate::process_model::{seam_call, Obj, Seam};

/// 0x00727410: the entry-add receives (object, id) where the id is computed
/// first by the object's own seam call with the context.
pub fn queue_actor_entry(seam: Seam, obj: &mut Obj, object: &mut Obj, context: i64) {
    let id = seam_call(seam, 0x005a5100, object, &[context]);
    seam_call(seam, 0x00723710, obj, &[id]);
}

/// 0x00727920: forward arg to the part member seam; then, if the child word
/// at byte offset 0x30 is set, clear the child's word at byte offset 0x40.
pub fn forward_and_clear_child(seam: Seam, obj: &mut Obj, arg: i64, child: Option<&mut Obj>) {
    seam_call(seam, 0x00723ba0, obj, &[arg]);
    if obj.word(0x30) != 0 {
        if let Some(c) = child {
            c.set_word(0x40, 0);
        }
    }
}

/// 0x007277e0: forward only (first, second) to the list seam; third is dropped.
pub fn forward_pair(seam: Seam, obj: &mut Obj, first: i64, second: i64) {
    seam_call(seam, 0x00723910, obj, &[first, second]);
}

/// 0x00727870: forward the value pointer to the inner member seam.
pub fn forward_value(seam: Seam, obj: &mut Obj, value: i64) {
    seam_call(seam, 0x0078c030, obj, &[value]);
}

/// 0x00727880: read-style stream writes of the words at 0x1c, 0x20, 0x24
/// (size 4, flag 0) in order, then the member handler seam.
pub fn write_three_words_then_member(seam: Seam, obj: &mut Obj, stream: &mut Obj) {
    for off in [0x1c, 0x20, 0x24] {
        seam_call(seam, 0x006e1830, stream, &[off, 4, 0]);
    }
    seam_call(seam, 0x00723940, obj, &[]);
}

/// 0x007278d0: write-style stream write of word at 0x1c (size 4);
/// if the stream version (seam query, unsigned byte) is >= 6, also write
/// the words at 0x20 and 0x24; the tail handler seam runs on every path.
pub fn write_with_version_gate(seam: Seam, obj: &mut Obj, stream: &mut Obj) {
    seam_call(seam, 0x006e0750, stream, &[0x1c, 4]);
    let version = seam_call(seam, 0x006e0750, stream, &[-1]) as u32 as u8;
    if version >= 6 {
        seam_call(seam, 0x006e0750, stream, &[0x20, 4]);
        seam_call(seam, 0x006e0750, stream, &[0x24, 4]);
    }
    seam_call(seam, 0x00723a40, obj, &[]);
}

/// 0x00727450: size = (active ? 6 : 0) + (sub-size + 4), all in u16
/// (derivation and wrap boundary in MAPPING 2.2).
/// The diagnostic branch only emits seam calls; it does not change the result.
pub fn block_size(seam: Seam, obj: &mut Obj, arg: i64, stream_active: bool, trace_enabled: bool, record_present: bool) -> u16 {
    let mut result: u16 = 0;
    if stream_active {
        result = 6;
    }
    let sub = seam_call(seam, 0x007237c0, obj, &[arg]) as u32;
    result = result.wrapping_add((sub.wrapping_add(4)) as u16);
    if trace_enabled && record_present {
        seam_call(seam, 0x00455190, obj, &[]);
        seam_call(seam, 0x00c24b70, obj, &[result as i64, 0xe8]);
    }
    result
}

/// 0x007274f0: block write. Order: if the stream is active, write the tag
/// 0x424C4F4B (4 bytes; little-endian byte order 4B 4F 4C 42 — see MAPPING 4)
/// and reserve the 2-byte size; call the sub-handler; write the value word
/// (4 bytes); if the trace flag is set and a current entry exists, emit the
/// diagnostic seam; if the stream is active, patch the size as
/// (cursor - size_pos) truncated to u16 at the reserved position.
pub fn write_block(
    seam: Seam,
    obj: &mut Obj,
    stream: &mut Obj,
    arg: i64,
    stream_active: bool,
    trace_enabled: bool,
    entry_present: bool,
) {
    let mut size_pos: i64 = 0;
    if stream_active {
        seam_call(seam, 0x006db460, stream, &[0x424C4F4B, 4]);
        size_pos = seam_call(seam, 0x006db460, stream, &[-1]); // cursor query
        seam_call(seam, 0x006db460, stream, &[0, 2]);
    }
    seam_call(seam, 0x007237e0, obj, &[arg]);
    seam_call(seam, 0x006db460, stream, &[obj.word(0) as i64, 4]);
    if trace_enabled && entry_present {
        seam_call(seam, 0x00c24b70, stream, &[0xf9]);
    }
    if stream_active {
        let cursor = seam_call(seam, 0x006db460, stream, &[-1]);
        let patched = (cursor - size_pos) as u16;
        seam_call(seam, 0x006db460, stream, &[size_pos, patched as i64, -2]); // patch marker
    }
}

/// 0x007275e0: block load with size verification.
/// Phase 1 (only when the stream reports data): read the 4-byte tag; when it
/// differs from 0x424C4F4B and info exists, emit the diagnostic seam; record
/// start = stream position word; read the 2-byte block size.
/// Phase 2 (always): sub-handler seam, then read the word at 0x1c (4 bytes).
/// Phase 3 (only when the stream reports data): compare current position
/// against start + block_size and emit the matching diagnostic seam variant
/// (info present/absent x over/under), with the difference computed in the
/// canon direction for each side.
pub fn load_block(seam: Seam, obj: &mut Obj, stream: &mut Obj, a2: i64, a3: i64) {
    let mut block_size: u16 = 0;
    let mut start_offset: u32 = 0;
    let has_data = seam_call(seam, 0x006daa00, stream, &[]) != 0;
    if has_data {
        let tag = seam_call(seam, 0x006db490, stream, &[4]) as u32;
        if tag != 0x424C4F4B {
            let info = seam_call(seam, 0x006db490, stream, &[-3]); // info query
            if info != 0 {
                seam_call(seam, 0x00455190, stream, &[info]);
                seam_call(seam, 0x00887da0, stream, &[260, info]);
            }
        }
        start_offset = seam_call(seam, 0x006db490, stream, &[-4]) as u32; // position query
        block_size = seam_call(seam, 0x006db490, stream, &[2]) as u16;
    }
    seam_call(seam, 0x00723840, obj, &[a2, a3]);
    seam_call(seam, 0x006db490, stream, &[4]);
    if seam_call(seam, 0x006daa00, stream, &[]) == 0 {
        return;
    }
    let info = seam_call(seam, 0x006db490, stream, &[-3]);
    let current_pos = seam_call(seam, 0x006db490, stream, &[-4]) as u32;
    let end = start_offset + block_size as u32;
    if info != 0 {
        seam_call(seam, 0x00455190, stream, &[info]);
        if current_pos > end {
            seam_call(seam, 0x00887da0, stream, &[(current_pos - block_size as u32 - start_offset) as i64, 265, info]);
        } else if current_pos < end {
            seam_call(seam, 0x00887da0, stream, &[(end - current_pos) as i64, 265, info]);
        }
    } else {
        if current_pos > end {
            seam_call(seam, 0x00887da0, stream, &[(current_pos - block_size as u32 - start_offset) as i64, 265, -1]);
        } else if current_pos < end {
            seam_call(seam, 0x00887da0, stream, &[(end - current_pos) as i64, 265, -1]);
        }
    }
}

/// 0x00727960: word at 0x20 = -1.0_f32 (bits), word at 0x24 = 0; the search
/// member seam is called with `which`; then, if the user word at 0x2c is
/// set, clear the user's word at byte offset 0x40.
pub fn reset_search(seam: Seam, obj: &mut Obj, which: u32, user: Option<&mut Obj>) {
    obj.set_f32(0x20, -1.0_f32);
    obj.set_word(0x24, 0);
    seam_call(seam, 0x00727960, obj, &[which as i64]);
    if obj.word(0x2c) != 0 {
        if let Some(u) = user {
            u.set_word(0x40, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn block_size_cases() {
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            if addr == 0x007237c0 {
                10
            } else {
                0
            }
        };
        let mut obj = Obj::new(None);
        assert_eq!(block_size(&mut seam, &mut obj, 0, false, false, false), 14);
        assert_eq!(block_size(&mut seam, &mut obj, 0, true, false, false), 20);
    }

    #[test]
    fn block_size_wrap_boundary() {
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            if addr == 0x007237c0 {
                0xFFFC
            } else {
                0
            }
        };
        let mut obj = Obj::new(None);
        assert_eq!(block_size(&mut seam, &mut obj, 0, false, false, false), 0);
        assert_eq!(block_size(&mut seam, &mut obj, 0, true, false, false), 6);
    }

    #[test]
    fn version_gate_boundary() {
        for (version, expected_writes) in [(5u8, 1usize), (6, 3), (7, 3)] {
            let writes = RefCell::new(0usize);
            let mut seam = |addr: u32, _: &mut Obj, args: &[i64]| -> i64 {
                if addr == 0x006e0750 {
                    if args[0] == -1 {
                        return version as i64;
                    }
                    *writes.borrow_mut() += 1;
                }
                0
            };
            let mut obj = Obj::new(None);
            let mut stream = Obj::new(None);
            write_with_version_gate(&mut seam, &mut obj, &mut stream);
            assert_eq!(*writes.borrow(), expected_writes);
        }
    }

    #[test]
    fn reset_search_order() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_word(0x2c, 5);
        let mut user = Obj::new(None);
        user.set_word(0x40, 9);
        reset_search(&mut seam, &mut obj, 3, Some(&mut user));
        assert_eq!(obj.f32_at(0x20), -1.0_f32);
        assert_eq!(obj.word(0x24), 0);
        assert_eq!(user.word(0x40), 0);
    }
}
