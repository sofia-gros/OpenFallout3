// Group H1: the big serialiser 0x00738430 (HighProcess slot 338).
// Derivation and expected values: MAPPING.md section 2.1.
// Write seam 0x006db460 takes (value-or-field-offset, size, kind)
// with kind 0 = field read from the object, 1 = immediate value.
// Reference-id seam 0x006defa0 takes (id, 4, 1). Direct u16 back-patching
// into the stream buffer is the named seam tag 9 (position, value).

use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

pub const WRITE: u32 = 0x006db460;
pub const WRITE_ID: u32 = 0x006defa0;
pub const TAG_DIRECT_U16: i64 = 9;

pub struct ItemRec {
    pub record_id: u32, // 0 when the item has no record
    pub f04: u32,
    pub f1e: u8,
    pub f08: u32,
}

pub struct NodeRec {
    pub has_next: bool,
    pub item: Option<ItemRec>,
}

pub struct SerializeInputs {
    pub version: u32,
    pub tracking: bool,
    pub trace_enabled: bool,
    pub trace_present: bool,
    /// Reference ids in canon use order: fields 0x304, 0x29c, 0x3e4,
    /// then (version >= 0x5a) 0x40c, then (version >= 0x6a) 0x368.
    /// An entry is consumed only when its version gate is reached.
    pub ptr_ids: [u32; 5],
    pub nodes: Vec<NodeRec>,
    pub equip_present: bool,
    pub equip_words: [u32; 8], // equipment words at (k + 0x38) * 4 for k in 0..8 after mapping
}

fn write_field(seam: Seam, stream: &mut Obj, off: usize, size: i64) {
    seam_call(seam, WRITE, stream, &[off as i64, size, 0]);
}
fn write_value(seam: Seam, stream: &mut Obj, value: i64, size: i64) {
    seam_call(seam, WRITE, stream, &[value, size, 1]);
}
fn write_id(seam: Seam, stream: &mut Obj, id: u32) {
    seam_call(seam, WRITE_ID, stream, &[id as i64, 4, 1]);
}

/// 0x00738430: serialise in canon order. The stream position is the word
/// at 0x14 of `stream`; the write seam's owner advances it by each size.
pub fn serialize_high(
    seam: Seam,
    obj: &mut Obj,
    stream: &mut Obj,
    flags: u32,
    ctx: i64,
    input: &SerializeInputs,
) {
    seam_call(seam, 0x0075a650, obj, &[flags as i64, ctx]);
    let mut start = stream.word(0x14);
    if input.trace_enabled {
        start = stream.word(0x14);
    }
    let mut header_position = 0u32;
    if input.tracking {
        write_value(seam, stream, 0x424c4f4b, 4);
        header_position = stream.word(0x14);
        write_value(seam, stream, 0, 2);
    }
    // Fixed field sequence (offset, size), canon order.
    for &(off, size) in &[
        (0x324usize, 1i64), (0x338, 1), (0x36c, 1), (0x36d, 1),
    ] {
        write_field(seam, stream, off, size);
    }
    // Reserved 4 bytes: the canon body writes an uninitialised local;
    // the value is indeterminate and is not reproduced (see MAPPING 6).
    write_value(seam, stream, 0, 4);
    for &(off, size) in &[
        (0x2e4usize, 2i64), (0x2f4, 2), (0x2e0, 4), (0x2ac, 4), (0x2f0, 4),
        (0x308, 4), (0x328, 4), (0x32c, 4), (0x330, 4), (0x344, 4),
        (0x28c, 4), (0x2b0, 4), (0x2b4, 4),
    ] {
        write_field(seam, stream, off, size);
    }
    if input.version >= 0x32 {
        write_field(seam, stream, 0x290, 4);
    }
    for &(off, size) in &[
        (0x2b8usize, 2i64), (0x2ba, 2), (0x2bc, 2), (0x341, 1), (0x2f8, 12),
        (0x364, 4), (0x3dc, 4), (0x3e0, 4), (0x334, 4), (0x2a0, 4), (0x370, 4),
    ] {
        write_field(seam, stream, off, size);
    }
    if input.version >= 63 {
        write_field(seam, stream, 0x398, 1);
        write_field(seam, stream, 0x394, 4);
    }
    if input.version >= 66 {
        write_field(seam, stream, 0x3a0, 1);
        write_field(seam, stream, 0x39c, 4);
    }
    write_id(seam, stream, input.ptr_ids[0]);
    write_id(seam, stream, input.ptr_ids[1]);
    write_id(seam, stream, input.ptr_ids[2]);
    // Item list: placeholder count, per-node writes, then back-patch.
    let list_position = stream.word(0x14);
    write_value(seam, stream, 0, 2);
    let mut count: u32 = 0;
    let mut idx = 0usize;
    loop {
        let node = match input.nodes.get(idx) {
            Some(n) => n,
            None => break,
        };
        if !(node.has_next || node.item.is_some()) {
            break;
        }
        if let Some(item) = &node.item {
            write_id(seam, stream, item.record_id);
            seam_call(seam, WRITE, stream, &[item.f04 as i64, 4, 1]);
            seam_call(seam, WRITE, stream, &[item.f1e as i64, 1, 1]);
            seam_call(seam, WRITE, stream, &[item.f08 as i64, 4, 1]);
        }
        count += 1;
        idx += 1;
    }
    tagged(seam, stream, TAG_DIRECT_U16, &[list_position as i64, count as i64]);
    if (flags & 0x10000000) != 0 {
        let mut index: u8 = 0xff;
        if input.equip_present && obj.word(0x2e8) != 0 {
            for k in 0..8usize {
                let mapped = match k {
                    20 => 1usize,
                    21 => 4usize,
                    _ => k,
                };
                if input.equip_words[mapped] == obj.word(0x2e8) {
                    index = k as u8;
                }
            }
        }
        write_value(seam, stream, index as i64, 1);
    }
    let equip_count = seam_call(seam, 0x00754f40, obj, &[ctx]);
    write_value(seam, stream, equip_count, 2);
    if (equip_count as u16) != 0 {
        seam_call(seam, 0x00754fc0, obj, &[ctx]);
    }
    let mut id_idx = 3usize;
    if input.version >= 0x5a {
        write_id(seam, stream, input.ptr_ids[id_idx]);
        id_idx += 1;
        write_field(seam, stream, 0x410, 1);
    }
    if input.version >= 0x5d {
        write_field(seam, stream, 0x3b4, 4);
        write_field(seam, stream, 0x3b8, 4);
    }
    if input.version >= 0x6a {
        write_id(seam, stream, input.ptr_ids[id_idx]);
    }
    if input.version >= 0x71 {
        for &(off, size) in &[
            (0x2beusize, 1i64), (0x2c8, 4), (0x2cc, 4), (0x2d0, 4), (0x3b0, 1),
            (0x2d4, 1), (0x2d8, 4), (0x33c, 4), (0x3b0, 1),
        ] {
            write_field(seam, stream, off, size);
        }
    }
    if input.trace_enabled && input.trace_present {
        seam_call(seam, 0x00455190, obj, &[]);
        let pos = stream.word(0x14);
        seam_call(seam, 0x00c24b70, obj, &[(pos.wrapping_sub(start)) as i64, 0x3047]);
    }
    if input.tracking {
        let pos = stream.word(0x14);
        tagged(
            seam,
            stream,
            TAG_DIRECT_U16,
            &[header_position as i64, (pos.wrapping_sub(header_position)) as i64],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Rec {
        calls: RefCell<Vec<(u32, Vec<i64>)>>,
    }
    fn run(input: &SerializeInputs, flags: u32, equip_ret: i64) -> Vec<(u32, Vec<i64>)> {
        let rec = Rec { calls: RefCell::new(Vec::new()) };
        let mut obj = Obj::new(None);
        obj.set_word(0x2e8, 42);
        let mut stream = Obj::new(None);
        let mut seam = |callee: u32, o: &mut Obj, args: &[i64]| -> i64 {
            rec.calls.borrow_mut().push((callee, args.to_vec()));
            if callee == WRITE {
                // stream owner advances position by size (args[1])
                let p = o.word(0x14);
                o.set_word(0x14, p.wrapping_add(args[1] as u32));
                0
            } else if callee == WRITE_ID {
                let p = o.word(0x14);
                o.set_word(0x14, p.wrapping_add(4));
                0
            } else if callee == 0x00754f40 {
                equip_ret
            } else {
                0
            }
        };
        serialize_high(&mut seam, &mut obj, &mut stream, flags, 0, input);
        rec.calls.into_inner()
    }
    fn base_input(version: u32) -> SerializeInputs {
        SerializeInputs {
            version,
            tracking: false,
            trace_enabled: false,
            trace_present: false,
            ptr_ids: [10, 20, 30, 40, 50],
            nodes: vec![],
            equip_present: false,
            equip_words: [0; 8],
        }
    }

    #[test]
    fn version0_call_count_is_38() {
        // MAPPING 2.1 recomputation: 1 + 29 + 3 + 1 + 1 + 1 + 1 + 1 = 38.
        let calls = run(&base_input(0), 0, 3);
        assert_eq!(calls.len(), 38);
        assert_eq!(calls[0].0, 0x0075a650);
    }

    #[test]
    fn version_steps_add_fields() {
        let c31 = run(&base_input(0x31), 0, 0);
        let c32 = run(&base_input(0x32), 0, 0);
        assert_eq!(c32.len(), c31.len() + 1); // the 0x290 write
        let c62 = run(&base_input(62), 0, 0);
        let c63 = run(&base_input(63), 0, 0);
        assert_eq!(c63.len(), c62.len() + 2);
        let c65 = run(&base_input(65), 0, 0);
        let c66 = run(&base_input(66), 0, 0);
        assert_eq!(c66.len(), c65.len() + 2);
        let full = run(&base_input(0x71), 0, 0);
        let v70 = run(&base_input(0x70), 0, 0);
        assert_eq!(full.len(), v70.len() + 9); // the 0x71 block incl. repeated 0x3b0
    }

    #[test]
    fn full_house_call_count_is_60() {
        let mut input = base_input(0x71);
        input.tracking = true;
        input.equip_present = true;
        input.equip_words[2] = 42; // matches obj word at 0x2e8
        let calls = run(&input, 0x10000000, 0);
        assert_eq!(calls.len(), 60);
        // index byte written is 2 (the matching k)
        let idx_write = calls.iter().find(|(c, a)| *c == WRITE && a[1] == 1 && a[2] == 1 && a[0] == 2);
        assert!(idx_write.is_some());
    }

    #[test]
    fn nodes_stop_on_empty_node() {
        let mut input = base_input(0);
        input.nodes = vec![
            NodeRec { has_next: true, item: Some(ItemRec { record_id: 7, f04: 1, f1e: 2, f08: 3 }) },
            NodeRec { has_next: false, item: None },
            NodeRec { has_next: true, item: Some(ItemRec { record_id: 9, f04: 0, f1e: 0, f08: 0 }) },
        ];
        let calls = run(&input, 0, 0);
        // back-patch carries count 1
        let bp = calls.iter().find(|(c, a)| *c == 0 && a[0] == TAG_DIRECT_U16).unwrap();
        assert_eq!(bp.1[2], 1);
    }

    #[test]
    fn equip_count_zero_skips_extra_call() {
        let calls = run(&base_input(0), 0, 0);
        assert!(calls.iter().all(|(c, _)| *c != 0x00754fc0));
        let calls = run(&base_input(0), 0, 1);
        assert!(calls.iter().any(|(c, _)| *c == 0x00754fc0));
    }
}
