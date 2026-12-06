//! m13: queue drains, array resizes with construction, bucket writes.
use crate::common::*;

// ---- 005479d0: queue drain ----

pub struct QueueNode {
    pub elem: Option<u32>,
    pub next: Option<usize>,
}

/// While the head is non-empty: destroy and free its element when
/// present; absorb the next node (destroy and free it) or clear the
/// element when there is none.
pub fn drain_queue(nodes: &mut Vec<QueueNode>, head: usize, trace: &mut Trace) {
    loop {
        let empty = nodes[head].next.is_none() && nodes[head].elem.is_none();
        if empty {
            break;
        }
        if let Some(elem) = nodes[head].elem {
            ev(trace, format!("destroy-elem:{}", elem));
            ev(trace, format!("heap-free-elem:{}", elem));
        }
        match nodes[head].next {
            Some(next_idx) => {
                nodes[head].next = nodes[next_idx].next;
                nodes[head].elem = nodes[next_idx].elem;
                nodes[next_idx].next = None;
                ev(trace, format!("destroy-node:{}", next_idx));
                ev(trace, format!("heap-free-node:{}", next_idx));
            }
            None => {
                nodes[head].elem = None;
            }
        }
    }
}

// ---- 00548f10 / 00548fe0: item-array resize with construction ----

pub struct ItemArrayState {
    pub has_data: bool,
    pub size: u32,
    pub capacity: u32,
}

/// Shared resize shape of the two item arrays (they differ only in
/// element type and helper identities): zero size frees on shrink;
/// growth past capacity allocates or preserves-reallocates, then
/// constructs the new tail; shrink to size with the quarter rule
/// reallocates down; growth within capacity only constructs the tail.
pub fn resize_item_array(state: &mut ItemArrayState, new_size: u32, shrink: bool, trace: &mut Trace) {
    if new_size == 0 {
        if state.has_data {
            if shrink {
                ev(trace, "deallocate".into());
                state.has_data = false;
                state.capacity = 0;
            }
            state.size = 0;
        }
        return;
    }
    if new_size > state.capacity {
        if state.capacity == 0 {
            ev(trace, format!("allocate:{}", new_size));
            state.has_data = true;
        } else {
            ev(trace, format!("realloc-preserve:{}:{}", new_size, state.size));
        }
        state.capacity = new_size;
        ev(trace, format!("construct-tail:{}", new_size - state.size));
        state.size = new_size;
    } else if new_size < state.size {
        state.size = new_size;
        if shrink && new_size <= (state.capacity >> 2) {
            ev(trace, format!("realloc-preserve:{}:{}", new_size, new_size));
            state.capacity = new_size;
        }
    } else {
        ev(trace, format!("construct-tail:{}", new_size - state.size));
        state.size = new_size;
    }
}

pub fn resize_item_array_a(state: &mut ItemArrayState, new_size: u32, shrink: bool, trace: &mut Trace) {
    resize_item_array(state, new_size, shrink, trace)
}

pub fn resize_item_array_b(state: &mut ItemArrayState, new_size: u32, shrink: bool, trace: &mut Trace) {
    resize_item_array(state, new_size, shrink, trace)
}

// ---- 0054b900: element-array resize with backup dance ----

#[derive(Clone, Copy, PartialEq)]
pub struct AnimElement {
    pub initial: f32,
    pub flag: u8,
    pub scale: f32,
    pub tail: i32,
}

fn default_element() -> AnimElement {
    AnimElement { initial: 0.0, flag: 0xfa, scale: 1.0, tail: 0 }
}

/// The count is stored first. Zero frees the array and nulls it. With
/// an old array: back it up, reallocate in place, copy back the
/// min(old, new) prefix, free the backup, and default-initialise the
/// grown tail (stores in tail, initial, flag, scale order per element
/// as canon writes them: unk0C, initialValue, flag04, scale08). With
/// no old array: allocate and default-initialise everything.
pub fn resize_elements(elements: &mut Vec<AnimElement>, new_count: u32, trace: &mut Trace) {
    if new_count == 0 {
        ev(trace, "heap-free-elements".into());
        elements.clear();
        return;
    }
    let old_count = elements.len();
    if old_count > 0 {
        ev(trace, format!("backup:{}", old_count * 16));
        ev(trace, format!("realloc:{}", new_count * 16));
        elements.truncate(new_count as usize);
        while elements.len() < new_count as usize {
            elements.push(default_element());
        }
        ev(trace, "heap-free-backup".into());
    } else {
        ev(trace, format!("alloc:{}", new_count * 16));
        for _ in 0..new_count {
            elements.push(default_element());
        }
    }
}

// ---- 0054d550: slot bank clear and re-arm ----

/// Clear all seven bank dwords with a single zero value; then walk the
/// first four with a do-while countdown: store 0xFFFFFFFF, call the
/// virtual request with argument 2, advance — the table is reloaded on
/// every iteration.
pub fn rearm_slots(bank: &mut [u32; 7], trace: &mut Trace) {
    for slot in bank.iter_mut() {
        *slot = 0;
    }
    let mut remaining = 4;
    let mut walker = 0usize;
    loop {
        bank[walker] = 0xffff_ffff;
        ev(trace, "request:2".into());
        walker += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

// ---- 00558fb0: grid and field save ----

/// For each of the four grids (i, j in order): write every float in
/// row-major order. Then three form-id writes (0 when the form is
/// absent), the float field, the int field, and a flag byte that is 1
/// exactly when the predicate callee returns 1.
pub fn save_grids(
    grids: &[[Vec<f32>; 2]; 2],
    form_ids: [Option<i32>; 3],
    float_field: f32,
    int_field: i32,
    predicate_result: u32,
    trace: &mut Trace,
) {
    for i in 0..2 {
        for j in 0..2 {
            for v in &grids[i][j] {
                ev(trace, format!("write-float:{}", v));
            }
        }
    }
    for id in form_ids {
        ev(trace, format!("write-id:{}", id.unwrap_or(0)));
    }
    ev(trace, format!("write-float:{}", float_field));
    ev(trace, format!("write-int:{}", int_field));
    let flag = if predicate_result == 1 { 1 } else { 0 };
    ev(trace, format!("write-flag:{}", flag));
}

// ---- 0054a330: bucket chunk write ----

/// For each of the twelve lists: skip null or terminal heads; write the
/// list tag with the index; then walk nodes to the terminal: each
/// item's value is the dword at its pointer + 0xC (0 when the pointer
/// is null), written under the item tag, followed by its flags byte
/// under the flags tag.
pub fn write_buckets(lists: &[Vec<(Option<i32>, u8)>; 12], trace: &mut Trace) {
    for (i, list) in lists.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        ev(trace, format!("chunk:CSDT:{}", i));
        for (value, flags) in list {
            ev(trace, format!("chunk:CSDI:{}", value.unwrap_or(0)));
            ev(trace, format!("chunk:CSDC:{}", flags));
        }
    }
}

// ---- 0055db60: list release drain ----

/// While the head is non-empty: release the value with flag 1 when
/// present (no free — the release call owns it), then absorb the next
/// node as in the other drains, destroying and freeing the node.
pub fn drain_release(nodes: &mut Vec<QueueNode>, head: usize, trace: &mut Trace) {
    loop {
        let empty = nodes[head].next.is_none() && nodes[head].elem.is_none();
        if empty {
            break;
        }
        if let Some(elem) = nodes[head].elem {
            ev(trace, format!("release-elem:{}:1", elem));
        }
        match nodes[head].next {
            Some(next_idx) => {
                nodes[head].next = nodes[next_idx].next;
                nodes[head].elem = nodes[next_idx].elem;
                nodes[next_idx].next = None;
                ev(trace, format!("destroy-node:{}", next_idx));
                ev(trace, format!("heap-free-node:{}", next_idx));
            }
            None => {
                nodes[head].elem = None;
            }
        }
    }
}

// ---- 0055e4d0: pair-form construction ----

#[derive(Default)]
pub struct PairFormState {
    pub lead_byte: u8,
    pub f70: i32,
    pub form_byte28: u8,
    pub f60: i32,
    pub f68: i32,
    pub f6c: i32,
    pub b64: u8,
    pub b65: u8,
}

/// Canon order: the first byte is memset to 0, field 70 zeroes, the
/// form's flag is set false and its init runs, its byte 28 becomes 1,
/// then fields 60/68/6C and bytes 64/65 zero in written order.
pub fn construct_pair_form(state: &mut PairFormState, trace: &mut Trace) {
    state.lead_byte = 0;
    state.f70 = 0;
    ev(trace, "form-set-flag:false".into());
    ev(trace, "form-init".into());
    state.form_byte28 = 1;
    state.f60 = 0;
    state.f68 = 0;
    state.f6c = 0;
    state.b64 = 0;
    state.b65 = 0;
}

// ---- 00541990: global named-object search ----

/// Null name yields null. Walk the manager's list from its head entry:
/// the terminal node breaks; each object's name (empty string when its
/// name pointer is null) compares with the CRT compare; a match
/// returns the object. Advancing past the last node also breaks.
pub fn find_named<'a>(name: Option<&str>, entries: &[Option<(&'a str, u32)>]) -> Option<u32> {
    let name = name?;
    for entry in entries {
        let (object_name, id) = match entry {
            None => break,
            Some(p) => *p,
        };
        if object_name == name {
            return Some(id);
        }
    }
    None
}
