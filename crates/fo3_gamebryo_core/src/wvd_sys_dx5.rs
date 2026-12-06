// Game-system family (DX5, 14 rows): skill/topic/form helpers, map
// and list maintenance, stream save, log reporting, and the two large
// planner/projectile bodies. Caller-bound blocks and premises are
// recorded in MAPPING.md.

use crate::wvd_model::{aligned_block, seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

/// Global heap allocation entry on the global heap object.
pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Global heap free entry on the global heap object.
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Pool allocation entry used by the planner body.
pub const POOL_ALLOC: u32 = 0x0086_c710;
/// Runtime cast entry (form to derived form).
pub const RUNTIME_CAST: u32 = 0x00c0_050a;

/// 0x00563920 - copy a skill form into this stand-in: the form is cast
/// to the skill layout through the runtime cast entry (descriptor
/// premises `src_desc` / `dst_desc`); when the cast fails nothing
/// happens. Otherwise the base copy call 0x00454480 runs with the
/// form, the five words at +0x2c..+0x40 are copied from the skill, and
/// each of the four entries (entry size 8, first at +0x40 in both
/// layouts) receives the virtual call at byte offset 0x08 with the
/// matching skill entry.
pub fn sys_563920(
    seam: Seam,
    obj: &mut Obj,
    skill: &mut Obj,
    entries: &mut [Obj],
    skill_entries: &[Obj],
    form_id: i64,
    src_desc: i64,
    dst_desc: i64,
) {
    let skill_id = seam_call(seam, RUNTIME_CAST, obj, &[form_id, 0, src_desc, dst_desc, 0]);
    if skill_id == 0 {
        return;
    }
    seam_call(seam, 0x0045_4480, obj, &[form_id]);
    for off in [0x2cusize, 0x30, 0x34, 0x38, 0x3c] {
        let v = skill.word(off);
        obj.set_word(off, v);
    }
    for i in 0..4 {
        if let (Some(entry), Some(src)) = (entries.get_mut(i), skill_entries.get(i)) {
            let _ = src;
            vdispatch(seam, entry, 0x08, &[skill_id + 0x40 + (i * 8) as i64]);
        }
    }
}

/// 0x005639a0 - skill difference test: cast the form through
/// 0x00c0050a with the two type descriptors; a failed cast is a
/// difference. The base difference call 0x00454550 with the other
/// skill decides next; then the data blocks at +0x2c (five words) are
/// compared word by word; then each of the four ranks (rank size 8,
/// first at +0x40) is asked through its virtual at byte offset 0x0c,
/// stopping at the first difference. Returns the difference flag.
pub fn sys_5639a0(
    seam: Seam,
    obj: &mut Obj,
    other: &mut Obj,
    ranks: &mut [Obj],
    form_id: i64,
) -> bool {
    let other_id = seam_call(
        seam,
        RUNTIME_CAST,
        obj,
        &[form_id, 0, 0x00f4_6078, 0x00f4_99b0, 0],
    );
    if other_id == 0 {
        return true;
    }
    if seam_call(seam, 0x0045_4550, obj, &[other_id]) != 0 {
        return true;
    }
    let mut same = true;
    for i in 0..5 {
        if obj.word(0x2c + i * 4) != other.word(0x2c + i * 4) {
            same = false;
        }
    }
    if !same {
        return true;
    }
    let mut different = false;
    for i in 0..4 {
        if let Some(rank) = ranks.get_mut(i) {
            different = vdispatch(seam, rank, 0x0c, &[other_id + 0x40 + (i * 8) as i64]) != 0;
            if different {
                return true;
            }
        }
    }
    different
}

/// 0x00563c00 - tail call through the vtable at byte offset 0x28.
pub fn sys_563c00(seam: Seam, obj: &mut Obj) -> i64 {
    vdispatch(seam, obj, 0x28, &[])
}

/// 0x00563dc0 - write the object tree: run the prepare virtual at
/// byte offset 0x2c, then the stream store call 0x00448900 with this;
/// walk the node chain starting at the embedded head node (this
/// +0x2c; caller binds the chain in list order): for each node, take
/// its array (word at +0x00); a null array ends the walk; for each of
/// the array's items (count at array +0x10, item words from array
/// +0x08) that is non-null, call the global manager entry 0x0043bb60
/// with the item and the stream's value from 0x00446f00. Always
/// returns true.
pub fn sys_563dc0(
    seam: Seam,
    obj: &mut Obj,
    stream: &mut Obj,
    manager: &mut Obj,
    nodes: &[Obj],
    arrays: &[Obj],
    this_id: i64,
    stream_id: i64,
) -> bool {
    vdispatch(seam, obj, 0x2c, &[]);
    seam_call(seam, 0x0044_8900, stream, &[this_id]);
    let _ = stream_id;
    for (node, array) in nodes.iter().zip(arrays.iter()) {
        if node.word(0x00) == 0 {
            break;
        }
        let count = array.word(0x10) as usize;
        for i in 0..count {
            let item = array.word(0x08 + i * 4);
            if item != 0 {
                let value = seam_call(seam, 0x0044_6f00, stream, &[]);
                seam_call(seam, 0x0043_bb60, manager, &[item as i64, value]);
            }
        }
    }
    true
}

/// 0x005659a0 - topic info chain: when flag bit 14 (at +0x08) is
/// clear, the argument is true and flag bit 3 is set, resolve the
/// linked info through the free call 0x005643c0 with this and, when
/// it exists, dispatch the same body on it (virtual at byte offset
/// 0xc8) with true. The base call 0x00455c50 with the argument always
/// runs last.
pub fn sys_5659a0(
    seam: Seam,
    obj: &mut Obj,
    target: &mut Obj,
    this_id: i64,
    arg: bool,
) {
    let flags = obj.word(0x08);
    if (flags >> 14) & 1 == 0 && arg && (flags >> 3) & 1 != 0 {
        let target_id = seam_call(seam, 0x0056_43c0, obj, &[this_id]);
        if target_id != 0 {
            vdispatch(seam, target, 0xc8, &[1]);
        }
    }
    seam_call(seam, 0x0045_5c50, obj, &[arg as i64]);
}

/// 0x005679f0 - decrement every map value, then repeatedly remove
/// zero-valued entries: the map sits at this +0x18 (count at map
/// +0x08 = bucket count, buckets at map +0x0c; caller binds bucket
/// head ids and the item blocks in an id-indexed slice, id 0 = null;
/// item layout: next +0x00, key +0x04, value +0x08; key block layout:
/// payload pointer at +0x1c). First pass: pos = first item; while
/// pos: advance through the iterator call 0x0089a5d0 (the seam owner
/// writes pos/key/value into the iterator cell words 0/1/2), store
/// value - 1 through 0x00880f70 with the key. Second pass: scan from
/// the first item using the inline next-step (hash index through the
/// map virtual at byte offset 0x04); on a zero value remove it
/// through 0x00899cf0, free its key payload through 0x006bd6f0, and
/// restart the scan; stop after a clean scan.
#[allow(clippy::too_many_arguments)]
pub fn sys_5679f0(
    seam: Seam,
    obj: &mut Obj,
    map: &mut Obj,
    buckets: &[u32],
    items: &[Obj],
    keys: &[Obj],
    iter_cell: &mut Obj,
) {
    let first = |buckets: &[u32]| -> usize {
        for (i, b) in buckets.iter().enumerate() {
            let _ = i;
            if *b != 0 {
                return *b as usize;
            }
        }
        0
    };
    // First pass: decrement every value.
    let mut pos = first(buckets);
    while pos != 0 {
        seam_call(seam, 0x0089_a5d0, map, &[pos as i64]);
        let new_pos = iter_cell.word(0x00) as usize;
        let key_id = iter_cell.word(0x04);
        let value = iter_cell.word(0x08) as i32;
        seam_call(seam, 0x0088_0f70, map, &[key_id as i64, (value - 1) as i64]);
        pos = new_pos;
    }
    // Second pass: remove zero-valued entries, restarting per removal.
    loop {
        let mut again = false;
        let mut it = first(buckets);
        while it != 0 {
            let item = &items[it - 1];
            let key_id = item.word(0x04);
            let value = item.word(0x08) as i32;
            // inline next-step
            let next = if item.word(0x00) != 0 {
                item.word(0x00) as usize
            } else {
                let key_block = &keys[(key_id - 1) as usize];
                let _ = key_block;
                let hash = vdispatch(seam, map, 0x04, &[key_id as i64]) as usize;
                let mut found = 0usize;
                for i in (hash + 1)..buckets.len() {
                    if buckets[i] != 0 {
                        found = buckets[i] as usize;
                        break;
                    }
                }
                found
            };
            it = next;
            if value == 0 {
                seam_call(seam, 0x0089_9cf0, map, &[key_id as i64]);
                let payload = keys[(key_id - 1) as usize].word(0x1c);
                seam_call(seam, 0x006b_d6f0, obj, &[payload as i64]);
                again = true;
                break;
            }
        }
        if !again {
            break;
        }
    }
    let _ = obj;
}

/// 0x005680e0 - insert a node into the owner's list (head word at
/// +0x14; chain bound in list order, node layout: key at +0x2c, link
/// at +0x14): when a node with the key already exists, nothing
/// happens. Otherwise allocate 0x60 bytes through the heap entry,
/// align the block (the pad byte lands in the block header, outside
/// the object model), construct the node through the construct seam
/// (its writes: vtable premise `node_vtable` at +0x00, key at +0x2c,
/// the second argument at +0x28, flags and link cleared, the two
/// vectors zeroed, the word at +0x50 set to 0x20), set the node's
/// vtable word, OR the flags into the node flags word at +0x10, link
/// it at the head.
pub fn sys_5680e0(
    seam: Seam,
    obj: &mut Obj,
    chain: &[Obj],
    node: &mut Obj,
    key: i64,
    arg2: i64,
    flags: i64,
    node_vtable: u32,
) {
    for entry in chain {
        if entry.word(0x2c) as i32 as i64 == key {
            return;
        }
    }
    let raw = seam_call(seam, HEAP_ALLOC, obj, &[0x60]);
    let block = aligned_block(raw);
    seam_call(seam, SEAM_CONSTRUCT, node, &[key, arg2]);
    node.set_word(0x00, node_vtable);
    let current = node.word(0x10);
    node.set_word(0x10, current | flags as u32);
    node.set_word(0x14, obj.word(0x14));
    obj.set_word(0x14, block as u32);
}

/// 0x005693a0 - resolve the record value behind the child at +0x08:
/// with a null this or a null child the result is 0; the child's
/// virtual at byte offset 0x14 yields a pointer; when non-null, the
/// record 16 bytes before it (caller binds the record block) provides
/// the value word at +0x08.
pub fn sys_5693a0(
    seam: Seam,
    obj: &mut Obj,
    child: &mut Obj,
    record: &Obj,
    this_present: bool,
) -> i64 {
    if this_present {
        let target_id = obj.word(0x08);
        if target_id == 0 {
            return 0;
        }
        let value = vdispatch(seam, child, 0x14, &[]);
        if value != 0 {
            return record.word(0x08) as i64;
        }
    }
    0
}

/// 0x0056b790 - save a byte buffer through the owner's stream at
/// +0x08: the stream write goes through the function pointer stored
/// at stream +0x0c with (buffer, length * 1, component size 1, one
/// component); the stream's absolute position at +0x04 advances by
/// the written count.
pub fn sys_56b790(
    seam: Seam,
    obj: &mut Obj,
    stream: &mut Obj,
    stream_id: i64,
    buffer_id: i64,
    length: i64,
) {
    let _ = obj;
    let write_fn = stream.word(0x0c) as u32;
    let written = seam_call(seam, write_fn, stream, &[stream_id, buffer_id, length, 1, 1]);
    let pos = stream.word(0x04) as i64 + written;
    stream.set_word(0x04, pos as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sys_563c00_dispatches_at_28() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 42 };
        let mut o = Obj::new(None);
        assert_eq!(sys_563c00(&mut seam, &mut o), 42);
    }

    #[test]
    fn sys_5680e0_existing_key_is_noop_and_insert_links_head() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_ALLOC {
                0x1000
            } else {
                0
            }
        };
        let mut owner = Obj::new(None);
        owner.set_word(0x14, 0x55);
        let mut existing = Obj::new(None);
        existing.set_word(0x2c, 7);
        let chain = vec![existing];
        let mut node = Obj::new(None);
        sys_5680e0(&mut seam, &mut owner, &chain, &mut node, 7, 1, 2, 0xAA);
        assert_eq!(owner.word(0x14), 0x55, "existing key: no insert");
        sys_5680e0(&mut seam, &mut owner, &chain, &mut node, 9, 1, 2, 0xAA);
        // canon pad arithmetic: pad = 0x10 - (0x1000 & 0xf) = 0x10
        assert_eq!(owner.word(0x14), 0x1010, "aligned block becomes head");
        assert_eq!(node.word(0x14), 0x55, "node links to the old head");
        assert_eq!(node.word(0x00), 0xAA);
    }

    #[test]
    fn sys_5659a0_flag_gating() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0x99
        };
        let mut o = Obj::new(None);
        let mut t = Obj::new(None);
        // bit3 set, bit14 clear, arg true -> chain + base
        o.set_word(0x08, 0x08);
        sys_5659a0(&mut seam, &mut o, &mut t, 1, true);
        assert_eq!(log.borrow().len(), 3);
        // bit14 set -> base only
        log.borrow_mut().clear();
        o.set_word(0x08, 0x4008);
        sys_5659a0(&mut seam, &mut o, &mut t, 1, true);
        assert_eq!(log.borrow().clone(), vec![0x0045_5c50]);
    }
}
