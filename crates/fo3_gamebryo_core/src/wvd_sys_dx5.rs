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

/// 0x0056bbd0 - error report assembly: the message buffer (premise id
/// `msg_buf`) receives the prefix through the copy entry 0x00c007fc
/// (or its first byte is cleared), then the separator string premise
/// and the message through the append entry 0x00c00fcc. When the
/// handler's path buffer at +0x20 is non-empty, the report file is
/// located by searching the file string for the two marker premises
/// through 0x00c01ef0; a found marker rebuilds the report path in the
/// file buffer (premise id `file_buf`) from the handler path plus the
/// found tail, and a leading ".." in the file string rebuilds it
/// from the handler path plus the third marker premise plus the file
/// string from offset 3. Without a rebuilt path the file string and
/// line are used as-is. When the global log's report virtual (byte
/// offset 0x0c) returns 5, the handler's raise virtual (byte offset
/// 0x10) runs with (sound id, false).
#[allow(clippy::too_many_arguments)]
pub fn sys_56bbd0(
    seam: Seam,
    obj: &mut Obj,
    log: &mut Obj,
    msg_buf: &mut Obj,
    prefix_id: i64,
    sound_id: i64,
    message_id: i64,
    file_id: i64,
    line: i64,
    msg_buf_id: i64,
    file_buf_id: i64,
    separator_id: i64,
    marker_a_id: i64,
    marker_b_id: i64,
    marker_c_id: i64,
    sdk_path_id: i64,
    file_starts_dotdot: bool,
    file_tail_id: i64,
) {
    if prefix_id != 0 {
        seam_call(seam, 0x00c0_07fc, obj, &[msg_buf_id, 0x400, prefix_id]);
    } else {
        msg_buf.set_byte(0x00, 0);
    }
    if message_id != 0 {
        seam_call(seam, 0x00c0_0fcc, obj, &[msg_buf_id, 0x400, separator_id]);
        seam_call(seam, 0x00c0_0fcc, obj, &[msg_buf_id, 0x400, message_id]);
    }
    let mut line_no = line;
    let mut report_file = 0i64;
    if obj.byte(0x20) != 0 {
        report_file = seam_call(seam, 0x00c0_1ef0, obj, &[file_id, marker_a_id]);
        if report_file == 0 {
            report_file = seam_call(seam, 0x00c0_1ef0, obj, &[file_id, marker_b_id]);
        }
        if report_file != 0 {
            seam_call(seam, 0x00c0_07fc, obj, &[file_buf_id, 0x104, sdk_path_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, report_file]);
            report_file = file_buf_id;
        } else if file_starts_dotdot {
            seam_call(seam, 0x00c0_07fc, obj, &[file_buf_id, 0x104, sdk_path_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, marker_c_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, file_tail_id]);
            report_file = file_buf_id;
        }
    }
    if report_file == 0 {
        report_file = file_id;
        line_no = line;
    }
    let result = vdispatch(seam, log, 0x0c, &[report_file, line_no, msg_buf_id]);
    if result == 5 {
        vdispatch(seam, obj, 0x10, &[sound_id, 0]);
    }
}

/// 0x00570d50 - codex pair check: resolve both input pointers (words
/// at input +0x28 and +0x20) through the free call 0x0056fbf0; when
/// both resolve and the second's virtual at byte offset 0x100 answers
/// true, register through the owner (this -8, caller binds it) call
/// 0x00568540 with (input word at +0x28, second) and answer true.
pub fn sys_570d50(
    seam: Seam,
    obj: &mut Obj,
    owner: &mut Obj,
    input: &Obj,
    second: &mut Obj,
) -> bool {
    let mut result = false;
    let a = seam_call(seam, 0x0056_fbf0, obj, &[input.word(0x28) as i64]);
    let b = seam_call(seam, 0x0056_fbf0, obj, &[input.word(0x20) as i64]);
    if a != 0 && b != 0 && vdispatch(seam, second, 0x100, &[]) != 0 {
        seam_call(seam, 0x0056_8540, owner, &[input.word(0x28) as i64, b]);
        result = true;
    }
    result
}

/// 0x00570df0 - notify the node chain: the first node is at this
/// +0x14; each node is notified through its virtual at byte offset
/// 0x00 with this, then the walk follows the link word at node +0x14
/// (the next node starts 16 bytes before its link; caller binds the
/// chain in list order) and stops when the link word is null.
pub fn sys_570df0(seam: Seam, obj: &mut Obj, nodes: &mut [Obj], this_id: i64) {
    for node in nodes.iter_mut() {
        vdispatch(seam, node, 0x00, &[this_id]);
        if node.word(0x14) == 0 {
            break;
        }
    }
    let _ = obj;
}

// ---- 0x007aa5f0: planner expansion -------------------------------------
//
// Layout premises (MAPPING.md): input block { cost +0x00, state
// +0x08, parent +0x10 }; state block (batch layout) { pair item ids
// at +0x5c + 8*i, pair source ids at +0x60 + 8*i, remap table at
// +0x50, count at +0xdc, flag word at +0xe0 }; pair item block
// { key +0x00, value +0x04 }; goal block { flags byte +0x28 };
// node block { cost +0x04, state +0x08, record +0x0c }; record block
// { goal +0x00, source +0x04, param +0x08, scratch +0x0c }; output
// array block { data premise, size +0x08, capacity +0x0c } with its
// elements in the caller-bound `out_items` slice. Goal links and the
// three goal item lists are bound as slices in list order.

fn remap_index(v: i64) -> Option<usize> {
    let shifted = (v as u32).wrapping_add(0xffea);
    if shifted <= 2 {
        Some(shifted as usize)
    } else {
        None
    }
}

fn batch_add(state: &mut Obj, item_id: i64, source_id: i64) {
    let count = state.word(0xdc) as usize;
    state.set_word(0x5c + count * 8, item_id as u32);
    state.set_word(0x60 + count * 8, source_id as u32);
    state.set_word(0xdc, (count + 1) as u32);
}

fn array_set_capacity(
    seam: Seam,
    output: &mut Obj,
    out_items: &mut [i64],
    count: i64,
) {
    if count as u32 != output.word(0x0c) {
        if (count as u32) < output.word(0x08) {
            output.set_word(0x08, count as u32);
        }
        let keep = output.word(0x08) as i64;
        seam_call(seam, 0x0079_9ae0, output, &[count, keep]);
        output.set_word(0x0c, count as u32);
        let _ = out_items;
    }
}

fn array_append(seam: Seam, output: &mut Obj, out_items: &mut [i64], item: i64) {
    if output.word(0x08) == output.word(0x0c) {
        if output.word(0x0c) == 0 {
            vdispatch(seam, output, 0x04, &[4]);
            output.set_word(0x0c, 4);
        } else {
            let capacity = output.word(0x0c);
            let grown = if capacity > 0x400 {
                capacity + 0x400
            } else {
                capacity * 2
            };
            let keep = output.word(0x08) as i64;
            seam_call(seam, 0x0079_9ae0, output, &[grown as i64, keep]);
            output.set_word(0x0c, grown);
        }
    }
    let size = output.word(0x08);
    if let Some(slot) = out_items.get_mut(size as usize) {
        *slot = item;
    }
    output.set_word(0x08, size + 1);
}

fn array_clear(output: &mut Obj, has_data: bool) {
    if has_data {
        output.set_word(0x08, 0);
    }
}

/// 0x007aa5f0 - planner expansion (see the layout premises above):
/// for every pair of the input state, walk the goal links for the
/// pair key (global table premise: caller binds the link slice);
/// skip flagged goals on non-initial inputs; test eligibility
/// through 0x007bb290 on the goal's first list, remap the pair value
/// through the input state's remap table when it falls in the
/// -0x16..-0x14 window, publish the scratch cell through the
/// target's scratch pointer at +0xa4, test the goal through its
/// virtual at byte offset 0x00 and its cost through byte offset
/// 0x0c (costs at or above the float maximum are rejected); build a
/// new state (pool allocation of 0xe4 with the tag premise, batch
/// construction), fold the goal's first/second/requirement items and
/// the input pairs into it (allocating 8-byte pair items when
/// missing), hash it through 0x007a9b80, and insert through
/// 0x005dbc20: result 0 stores the state and zeroes the node cost
/// and falls into result 1, which records (goal, pair source,
/// param, scratch) and appends the node to the output. A pair with
/// no successful goal clears the output and fails the call.
#[allow(clippy::too_many_arguments)]
pub fn sys_7aa5f0(
    seam: Seam,
    obj: &mut Obj,
    input: &Obj,
    input_state: &Obj,
    pair_items: &[Obj],
    links: &[Obj],
    goals: &mut [Obj],
    first_items: &[Obj],
    second_items: &[Obj],
    requirement_items: &[Obj],
    new_state: &mut Obj,
    new_item: &mut Obj,
    record: &mut Obj,
    node: &mut Obj,
    output: &mut Obj,
    out_items: &mut [i64],
    pool: &mut Obj,
    target: &mut Obj,
    target_scratch: &mut Obj,
    scratch_cell: &mut Obj,
    ctx_id: i64,
    target_id: i64,
    pool_tag: i64,
    output_has_data: bool,
    scratch_ptr_id: i64,
    node_id: i64,
) -> bool {
    let base_cost = input.f32_at(0x00);
    let initial = input.word(0x10) == 0;
    if initial {
        array_set_capacity(seam, output, out_items, 16);
    }
    let pair_count = input_state.word(0xdc) as usize;
    for i in 0..pair_count {
        let item_id = input_state.word(0x5c + i * 8);
        let item = &pair_items[i];
        let key = item.word(0x00) as i32 as i64;
        let mut any = false;
        for (link, goal) in links.iter().zip(goals.iter_mut()) {
            let goal_id = link.word(0x00);
            if goal_id == 0 {
                break;
            }
            if goal.byte(0x28) & 1 != 0 && !initial {
                continue;
            }
            let value = item.word(0x04) as i32 as i64;
            let eligible = seam_call(seam, 0x007b_b290, goal, &[key, value]) != 0;
            let mut param = value;
            if let Some(idx) = remap_index(param) {
                param = input_state.word(0x50 + idx * 4) as i32 as i64;
            }
            scratch_cell.set_word(0x00, (-1i32) as u32);
            target_scratch.set_word(0x04, scratch_ptr_id as u32);
            let _ = target;
            if !eligible {
                continue;
            }
            if vdispatch(seam, goal, 0x00, &[target_id, ctx_id, param]) == 0 {
                continue;
            }
            let cost = f32::from_bits(vdispatch(seam, goal, 0x0c, &[target_id, param]) as u32);
            if !(cost < 3.4028234663852886e38_f32) {
                continue;
            }
            let state_id = seam_call(seam, POOL_ALLOC, pool, &[0xe4, pool_tag]);
            seam_call(seam, SEAM_CONSTRUCT, new_state, &[ctx_id]);
            new_state.set_word(0xdc, 0);
            new_state.set_word(0xe0, (-1i32) as u32);
            for list in [first_items, second_items] {
                for it in list {
                    let mut ty = it.word(0x04) as i32 as i64;
                    if ty == -1 {
                        ty = param;
                    }
                    if let Some(idx) = remap_index(ty) {
                        ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                    }
                    let k1 = it.word(0x00) as i32 as i64;
                    seam_call(seam, 0x007b_b0f0, new_state, &[k1, ty]);
                }
            }
            for j in 0..pair_count {
                let src = &pair_items[j];
                let mut ty = src.word(0x04) as i32 as i64;
                if ty == -1 {
                    ty = param;
                }
                if let Some(idx) = remap_index(ty) {
                    ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                }
                let k1 = src.word(0x00) as i32 as i64;
                if seam_call(seam, 0x007b_b0b0, new_state, &[k1, ty]) == 0 {
                    let new_id = seam_call(seam, POOL_ALLOC, pool, &[8, pool_tag]);
                    seam_call(seam, SEAM_CONSTRUCT, new_item, &[k1, ty]);
                    new_item.set_word(0x00, k1 as u32);
                    new_item.set_word(0x04, ty as u32);
                    let source = input_state.word(0x60 + j * 8) as i64;
                    batch_add(new_state, new_id, source);
                }
            }
            for it in requirement_items {
                let mut ty = it.word(0x04) as i32 as i64;
                if ty == -1 {
                    ty = param;
                }
                if let Some(idx) = remap_index(ty) {
                    ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                }
                let k1 = it.word(0x00) as i32 as i64;
                if seam_call(seam, 0x007b_b0b0, new_state, &[k1, ty]) == 0 {
                    let new_id = seam_call(seam, POOL_ALLOC, pool, &[8, pool_tag]);
                    seam_call(seam, SEAM_CONSTRUCT, new_item, &[k1, ty]);
                    new_item.set_word(0x00, k1 as u32);
                    new_item.set_word(0x04, ty as u32);
                    batch_add(new_state, new_id, state_id);
                }
            }
            any = true;
            let hash = seam_call(seam, 0x007a_9b80, new_state, &[]);
            let total_cost = cost + base_cost;
            let result = seam_call(
                seam,
                0x005d_bc20,
                obj,
                &[hash, total_cost.to_bits() as i64],
            );
            match result {
                0 => {
                    node.set_word(0x08, state_id as u32);
                    node.set_f32(0x04, 0.0);
                    let record_id = seam_call(seam, POOL_ALLOC, pool, &[0x10, pool_tag]);
                    let source = input_state.word(0x60 + i * 8) as i64;
                    seam_call(seam, SEAM_CONSTRUCT, record, &[goal_id as i64, source, param]);
                    record.set_word(0x00, goal_id);
                    record.set_word(0x04, source as u32);
                    record.set_word(0x08, param as u32);
                    record.set_word(0x0c, scratch_cell.word(0x00));
                    node.set_word(0x0c, record_id as u32);
                    array_append(seam, output, out_items, node_id);
                }
                1 => {
                    let record_id = seam_call(seam, POOL_ALLOC, pool, &[0x10, pool_tag]);
                    let source = input_state.word(0x60 + i * 8) as i64;
                    seam_call(seam, SEAM_CONSTRUCT, record, &[goal_id as i64, source, param]);
                    record.set_word(0x00, goal_id);
                    record.set_word(0x04, source as u32);
                    record.set_word(0x08, param as u32);
                    record.set_word(0x0c, scratch_cell.word(0x00));
                    node.set_word(0x0c, record_id as u32);
                    array_append(seam, output, out_items, node_id);
                }
                _ => {}
            }
            let _ = item_id;
        }
        if !any {
            array_clear(output, output_has_data);
            return false;
        }
    }
    true
}

// ---- 0x007bf770: projectile update -------------------------------------
//
// Premises (MAPPING.md): the many global objects and constants of the
// canon body are caller-bound blocks / scalar premises. `pos_first`
// and `pos_second` are the position blocks returned by the position
// virtual (byte offset 0x1f4) on this and on the global character
// object; each later re-call of that virtual returns the same block.
// The scene chain blocks, the notify target's dispatch entry, and the
// list globals (head at +0x00, tail at +0x04, count in the allocator
// block at +0x00) are premises of the same kind.

#[allow(clippy::too_many_arguments)]
pub struct ProjBlocks<'a> {
    pub other: &'a mut Obj,
    pub owner: &'a mut Obj,
    pub ref_obj: &'a mut Obj,
    pub scene: &'a mut Obj,
    pub parent_scene: &'a mut Obj,
    pub scene_a: &'a mut Obj,
    pub scene_a2: &'a mut Obj,
    pub region: &'a mut Obj,
    pub mid: &'a mut Obj,
    pub world: &'a mut Obj,
    pub manager: &'a mut Obj,
    pub flags_data: &'a Obj,
    pub data_obj: &'a Obj,
    pub target_obj: &'a mut Obj,
    pub parent_chain: &'a Obj,
    pub debug_node: &'a mut Obj,
    pub handle_block: &'a mut Obj,
    pub handle_global: &'a mut Obj,
    pub rot: &'a mut Obj,
    pub register_obj: &'a mut Obj,
    pub list_alloc: &'a mut Obj,
    pub list_node: &'a mut Obj,
    pub head_node: &'a mut Obj,
    pub list_globals: &'a mut Obj,
    pub sound_cache: &'a mut Obj,
    pub pos_first: &'a Obj,
    pub pos_second: &'a Obj,
    pub slot_a: &'a mut Obj,
    pub slot_b: &'a mut Obj,
}

#[allow(clippy::too_many_arguments)]
pub struct ProjGlobals {
    pub this_id: i64,
    pub skip: bool,
    pub threshold: f32,
    pub scale_factor: f32,
    pub size_factor: f32,
    pub size_divisor: f32,
    pub effect_value: f32,
    pub debug_count: i64,
    pub list_flag: bool,
    pub notify_fn: u32,
    pub desc_a: i64,
    pub desc_b: i64,
    pub name_id: i64,
    pub color_id: i64,
    pub str_a: i64,
    pub str_b: i64,
}

/// 0x007bf770 - projectile update (field offsets are the canon
/// projectile layout: owner +0x1c, anchor +0x20, reference +0x3c,
/// timer sub-object +0x40, created object +0x60, stored value +0x88,
/// radius +0x8c, slots +0xa4/+0xb0, mark +0xc4, flag bytes +0xd0).
/// The full call order follows the canon body; see MAPPING.md for
/// the premise list.
pub fn sys_7bf770(seam: Seam, obj: &mut Obj, b: ProjBlocks, g: ProjGlobals) {
    let ProjBlocks {
        other,
        owner,
        ref_obj,
        scene,
        parent_scene,
        scene_a,
        scene_a2,
        region,
        mid,
        world,
        manager,
        flags_data,
        data_obj,
        target_obj,
        parent_chain,
        debug_node,
        handle_block,
        handle_global,
        rot,
        register_obj,
        list_alloc,
        list_node,
        head_node,
        list_globals,
        sound_cache,
        pos_first,
        pos_second,
        slot_a,
        slot_b,
    } = b;
    let fresh = obj.word(0x60) == 0;
    if fresh {
        let raw = seam_call(seam, SEAM_UNRESOLVED, obj, &[]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[raw]);
        obj.set_word(0x60, raw as u32);
    }
    let first_id = vdispatch(seam, obj, 0x1f4, &[]);
    let second_id = vdispatch(seam, other, 0x1f4, &[]);
    let _ = (first_id, second_id);
    let dx = pos_second.f32_at(0x00) - pos_first.f32_at(0x00);
    let dy = pos_second.f32_at(0x04) - pos_first.f32_at(0x04);
    let dz = pos_second.f32_at(0x08) - pos_first.f32_at(0x08);
    let radius = obj.f32_at(0x8c);
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let amount = f32::from_bits(
        seam_call(
            seam,
            0x0058_3800,
            obj,
            &[radius.to_bits() as i64, distance.to_bits() as i64],
        ) as u32,
    );
    if amount > g.threshold && obj.byte(0xd0) == 0 {
        if sound_cache.word(0x00) == 0 {
            let found = seam_call(seam, 0x0045_5190, obj, &[0x166]);
            let cast = seam_call(seam, RUNTIME_CAST, obj, &[found, 0, g.desc_a, g.desc_b, 0]);
            sound_cache.set_word(0x00, cast as u32);
        }
        let cache_id = sound_cache.word(0x00) as i64;
        seam_call(seam, 0x004c_2700, obj, &[cache_id, 1.0f32.to_bits() as i64, 0]);
    }
    seam_call(seam, 0x007b_e5c0, obj, &[]);
    seam_call(seam, 0x007b_e880, obj, &[]);
    let mut ref_id = obj.word(0x3c);
    if ref_id == 0 {
        let scene_id = vdispatch(seam, obj, 0x1d0, &[]);
        if scene_id != 0 {
            let r_id = seam_call(seam, 0x00b3_5640, world, &[]);
            if r_id != 0 {
                let mid_id = seam_call(seam, 0x0050_1cc0, region, &[]);
                let _ = mid_id;
                let parent_id = mid.word(0x08);
                if parent_id != 0 {
                    vdispatch(seam, parent_scene, 0xdc, &[scene_id, 1]);
                }
            }
        }
    } else {
        if !g.skip {
            let data_id = owner.word(0x70);
            if data_id != 0 {
                let a = seam_call(seam, 0x004e_8880, obj, &[0, 0, 0]);
                let pos_id = vdispatch(seam, obj, 0x1f4, &[]);
                seam_call(
                    seam,
                    0x0043_def0,
                    manager,
                    &[data_id as i64, pos_id, g.this_id + 0x20, ref_id as i64, a],
                );
            }
            let flags_id = seam_call(seam, 0x004a_4bc0, owner, &[]);
            let _ = flags_id;
            let flags = flags_data.word(0x00);
            let scale = if flags & 1 != 0 {
                owner.f32_at(0xa0)
            } else {
                owner.f32_at(0xa0) * g.scale_factor
            };
            if scale > 0.0 && owner.f32_at(0x98) > 0.0 {
                seam_call(seam, 0x007b_bcb0, obj, &[]);
                let tick = f32::from_bits(seam_call(seam, 0x007b_bf30, owner, &[]) as u32);
                seam_call(seam, 0x0040_db80, obj, &[tick.to_bits() as i64]);
                vdispatch(seam, obj, 0x48, &[0x4000_0000]);
            }
        }
        seam_call(seam, 0x007b_ca40, obj, &[]);
        vdispatch(seam, obj, 0x1c4, &[]);
        ref_id = obj.word(0x3c);
        if ref_id != 0 {
            if !g.skip {
                seam_call(seam, 0x004d_e880, ref_obj, &[g.this_id]);
            }
            seam_call(seam, 0x004e_52d0, ref_obj, &[g.this_id, 0]);
        }
        let scene_id = vdispatch(seam, obj, 0x1d0, &[]);
        if scene_id != 0 {
            if amount > g.threshold && obj.byte(0xd0) == 0 {
                let f = scene.word(0x30);
                scene.set_word(0x30, f | 1);
            } else {
                let f = scene.word(0x30);
                scene.set_word(0x30, f & !1);
            }
            let r_id = seam_call(seam, 0x004d_5230, ref_obj, &[]);
            if r_id != 0 && parent_chain.word(0x10) != 0 {
                vdispatch(seam, parent_scene, 0xdc, &[scene_id, 1]);
            }
            let a_id = vdispatch(seam, scene, 0x0c, &[]);
            if a_id != 0 {
                let a2_id = vdispatch(seam, scene_a, 0x10, &[]);
                if a2_id != 0 {
                    let f = scene_a2.word(0x30);
                    scene_a2.set_word(0x30, f | 0x4000);
                    scene_a2.set_f32(0xb4, 1.0);
                    scene_a2.set_f32(0xb8, 1.0);
                }
            }
        }
        let stored = seam_call(seam, 0x0047_84f0, obj, &[scene_id, g.str_a, g.str_b]);
        obj.set_f32(0x88, f32::from_bits(stored as u32));
    }
    if !g.skip {
        let pointee_id = vdispatch(seam, obj, 0x168, &[]);
        if pointee_id != 0 {
            let target_id = data_obj.word(0x60);
            if target_id != 0 {
                let a = obj.word(0xc4) as i64;
                let pos_id = vdispatch(seam, obj, 0x1f4, &[]);
                let _ = pos_id;
                let notify_arg = seam_call(seam, 0x004a_52b0, owner, &[]);
                seam_call(
                    seam,
                    g.notify_fn,
                    target_obj,
                    &[
                        pointee_id,
                        pos_first.f32_at(0x00).to_bits() as i64,
                        pos_first.f32_at(0x04).to_bits() as i64,
                        pos_first.f32_at(0x08).to_bits() as i64,
                        notify_arg,
                        2,
                        a,
                    ],
                );
            }
        }
        seam_call(seam, 0x007b_c9b0, obj, &[]);
        let slot_hit = seam_call(seam, 0x00bd_0390, slot_a, &[]) != 0
            || seam_call(seam, 0x00bd_0390, slot_b, &[]) != 0;
        if slot_hit {
            vdispatch(seam, obj, 0x1f4, &[]);
            let size = g.size_factor * obj.f32_at(0x8c);
            seam_call(seam, 0x0072_7dd0, obj, &[size.to_bits() as i64, first_id]);
        }
        if obj.word(0x3c) != 0 && obj.byte(0xd1) != 0 {
            vdispatch(seam, obj, 0x1f4, &[]);
            let px = pos_first.f32_at(0x00);
            let py = pos_first.f32_at(0x04);
            let pz = f32::from_bits(seam_call(seam, 0x004d_5350, ref_obj, &[]) as u32);
            let size = obj.f32_at(0x8c) / g.size_divisor;
            let seed = seam_call(seam, 0x0046_8fd0, obj, &[]);
            seam_call(seam, 0x0046_8d80, rot, &[seed]);
            seam_call(
                seam,
                0x005b_4ef0,
                obj,
                &[
                    other.word(0x3c) as i64,
                    1.0f32.to_bits() as i64,
                    g.effect_value.to_bits() as i64,
                    0,
                    px.to_bits() as i64,
                    py.to_bits() as i64,
                    pz.to_bits() as i64,
                    size.to_bits() as i64,
                    7,
                    0,
                ],
            );
            let handle_id = seam_call(seam, 0x00bc_fcd0, handle_global, &[g.name_id, 0x102]);
            let _ = handle_id;
            if seam_call(seam, 0x00bd_0390, handle_block, &[]) != 0 {
                seam_call(
                    seam,
                    0x00bd_0290,
                    handle_block,
                    &[
                        px.to_bits() as i64,
                        py.to_bits() as i64,
                        pz.to_bits() as i64,
                    ],
                );
                seam_call(seam, 0x00bd_00c0, handle_block, &[0]);
            }
        }
    }
    if g.debug_count > 0 {
        let node_id = seam_call(
            seam,
            0x0047_9c00,
            obj,
            &[2.5f32.to_bits() as i64, g.color_id, 1],
        );
        seam_call(seam, 0x0082_68a0, debug_node, &[]);
        vdispatch(seam, obj, 0x1f4, &[]);
        debug_node.set_f32(0x58, pos_first.f32_at(0x00));
        debug_node.set_f32(0x5c, pos_first.f32_at(0x04));
        debug_node.set_f32(0x60, pos_first.f32_at(0x08));
        seam_call(seam, 0x0043_3df0, world, &[node_id, 10.0f32.to_bits() as i64]);
    }
    if fresh {
        seam_call(seam, 0x0078_bce0, register_obj, &[g.this_id, 0, 0, 0, 0]);
    }
    if g.list_flag {
        let node_id = seam_call(seam, 0x0042_3640, list_alloc, &[]);
        list_node.set_word(0x00, g.this_id as u32);
        list_node.set_word(0x04, 0);
        list_node.set_word(0x08, list_globals.word(0x00));
        if list_globals.word(0x00) != 0 {
            head_node.set_word(0x04, node_id as u32);
        } else {
            list_globals.set_word(0x04, node_id as u32);
        }
        let count = list_alloc.word(0x00);
        list_alloc.set_word(0x00, count + 1);
        list_globals.set_word(0x00, node_id as u32);
    }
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
