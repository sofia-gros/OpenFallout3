//! Tenth group of the 005e0000 block: the add-with-retry, the map
//! clear, the rebuild-from-node, the owner reset, the height query,
//! and the acquire body.

use crate::wv_b15_m1::Lock;
use crate::wv_b15_m2::grow_slot_b;

/// 0x005e6bb0: adds a value with submission retry: the job is
/// created (event); under the lock the grow body yields a slot and
/// the value is stored; the submit seam is retried — each failure
/// sleeps (event) — until 100 tries, when under the lock the value
/// is found through the find seam and removed (shrink) when present,
/// and the body returns false. Success returns true. The job is
/// destroyed on exit (event).
pub fn add_with_retry(
    lock: &mut Lock,
    items: &mut Vec<i32>,
    size: &mut u32,
    capacity: &mut u32,
    value: i32,
    submit: &dyn Fn() -> bool,
    find: &dyn Fn(i32) -> i32,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("job_create");
    events.push("lock");
    let mut grow_events = vec![];
    let slot = grow_slot_b(size, capacity, &mut grow_events);
    if items.len() <= slot as usize {
        items.resize(slot as usize + 1, 0);
    }
    items[slot as usize] = value;
    lock.unlock(events);
    let mut tries = 0u32;
    while !submit() {
        tries += 1;
        if tries >= 100 {
            events.push("lock");
            let i = find(value);
            if i != -1 {
                events.push("remove_found");
                if (i as usize) < items.len() {
                    items.remove(i as usize);
                    *size -= 1;
                }
            }
            lock.unlock(events);
            events.push("job_destroy");
            return false;
        }
        events.push("sleep");
    }
    events.push("job_destroy");
    true
}

/// 0x005ff580: clears the map under its lock (seam events): each
/// iterated item is destroyed (event) and freed (event) when
/// present; the map is then cleared through its seam.
pub fn clear_map(
    items: &[Option<u64>],
    events: &mut Vec<(&'static str, u64)>,
) {
    events.push(("lock", 0));
    for item in items {
        if let Some(v) = item {
            events.push(("destroy_item", *v));
            events.push(("free_item", *v));
        }
    }
    events.push(("clear_map", 0));
    events.push(("unlock", 0));
}

/// An element array for the rebuild body.
#[derive(Default)]
pub struct RebuildArray {
    pub data: Vec<(u64, u32)>,
    pub capacity: u32,
    pub has_data: bool,
    pub cached: Option<u64>,
}

/// 0x005ff1d0: rebuilds the array from a node's values: with a
/// cached node and a matching size nothing happens. Otherwise the
/// size resets when data exists; the capacity is set to the node
/// count through the reserve seam (clamping size first when
/// shrinking); each element is created (event) from the node's
/// value seam with its index and appended through the grow trace;
/// the cache takes a final value-seam result.
pub fn rebuild_from_node(
    array: &mut RebuildArray,
    node_count: u32,
    node_value: &dyn Fn() -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    if array.cached.is_some() && array.data.len() as u32 == node_count {
        return;
    }
    if array.has_data {
        array.data.clear();
    }
    if node_count != array.capacity {
        if node_count < array.data.len() as u32 {
            let keep = node_count as usize;
            array.data.truncate(keep);
        }
        events.push(("reserve", node_count));
        array.capacity = node_count;
        array.has_data = true;
    }
    // After the capacity is set to the node count, the append trace
    // never grows: each element is created and stored in order.
    for i in 0..node_count {
        let value = node_value();
        events.push(("create_element", i));
        array.data.push((value, i));
    }
    array.cached = Some(node_value());
}

/// A node chain for the reset body.
#[derive(Clone, Copy, Default)]
pub struct ResetNode {
    pub next: Option<usize>,
    pub item: Option<u64>,
}

/// 0x005e8c20: resets the owner under the tag guard (events): the
/// table's count is read, the table is deleted (event), the table
/// pointer and the trailing field clear; every chain node has its
/// item cleared and is deleted (events); when not keeping, a fresh
/// node becomes head and tail and a new table is built with the
/// saved count (events).
pub fn reset_owner(
    nodes: &mut [ResetNode],
    head: &mut Option<usize>,
    table_count: u32,
    keep: bool,
    events: &mut Vec<(&'static str, u32)>,
) -> Option<usize> {
    events.push(("tag_enter", 6));
    events.push(("delete_table", table_count));
    let mut current = *head;
    while let Some(idx) = current {
        let next = nodes[idx].next;
        nodes[idx].item = None;
        events.push(("delete_node", idx as u32));
        current = next;
    }
    *head = None;
    let mut tail = None;
    if !keep {
        events.push(("create_node", 0));
        events.push(("create_table", table_count));
        tail = Some(usize::MAX);
    }
    events.push(("tag_exit", 0));
    tail
}

/// 0x005f2290: height query: the check and accept seams gate the
/// fetch; on any failure the output is the subject position's z and
/// the result false. The query seam receives the position and the
/// range constant (an input here) and may supply the height; its
/// failure also falls back to the position z. The fetched resource
/// is released on scope exit (event).
pub fn height_query(
    position: [f32; 3],
    range: f32,
    check: &dyn Fn(i32) -> bool,
    accept: &dyn Fn() -> bool,
    fetch: &dyn Fn() -> Option<(u64, i32)>,
    query: &dyn Fn(u64, i32, [f32; 3], f32) -> Option<f32>,
    events: &mut Vec<&'static str>,
) -> (bool, f32) {
    if !check(0) {
        return (false, position[2]);
    }
    if !accept() {
        return (false, position[2]);
    }
    let (resource, index) = match fetch() {
        Some(v) => v,
        None => return (false, position[2]),
    };
    let result = match query(resource, index, position, range) {
        Some(out) => (true, out),
        None => (false, position[2]),
    };
    events.push("release_resource");
    result
}

/// 0x005fc8f0: the acquire body: a missing entry, the 0xffff index,
/// or the entry's busy bit (bit 4 of its flags) returns failure.
/// The assign seam resolves the entry's payload; success copies the
/// index out and returns true.
pub fn acquire_entry(
    entry: Option<(u32, u64)>,
    index: u16,
    assign: &dyn Fn(u64) -> Option<u64>,
) -> (bool, Option<u64>, Option<u16>) {
    let (flags, payload) = match entry {
        Some(e) => e,
        None => return (false, None, None),
    };
    if index == 0xffff {
        return (false, None, None);
    }
    if ((flags >> 4) & 1) != 0 {
        return (false, None, None);
    }
    let out = assign(payload);
    if out.is_some() {
        (true, out, Some(index))
    } else {
        (false, out, None)
    }
}
