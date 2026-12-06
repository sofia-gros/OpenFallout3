//! Eighth group of the 005e0000 block: the entry bind, the locked
//! slot store, the queue push variant, the location set, the track
//! lookup, the map load, and the list clear.

use crate::wv_b15_m1::Lock;
use crate::wv_b15_m2::{grow_slot_b, ReadCursor};
use crate::wv_b15_m6::queue_push;

/// 0x005ff490: binds the entry to a source: the source is cached;
/// when bit 4 of the flags (after shifting) is clear, the resolve
/// seam produces the object and success is its presence. On failure
/// the cache is cleared and the body returns. On success the bind
/// seam runs with the object, which is released on scope exit
/// (event). Returns the cached source token (0 on failure).
pub fn bind_entry(
    source: u64,
    source_flags: u32,
    resolve: &dyn Fn() -> Option<u64>,
    events: &mut Vec<&'static str>,
) -> u64 {
    let mut cached = source;
    let mut ok = false;
    let mut object = None;
    if ((source_flags >> 4) as u8) & 1 == 0 {
        object = resolve();
        ok = object.is_some();
    }
    if !ok {
        cached = 0;
        return cached;
    }
    events.push("bind_object");
    events.push("release_object");
    cached
}

/// 0x005e6b60: locked slot store: the monitor lock seam runs; the
/// grow body (0x005e5350 trace) yields the slot; the value is stored
/// at that slot; the monitor unlocks (decrement, compare-exchange
/// seam at zero).
pub fn locked_slot_store(
    lock: &mut Lock,
    items: &mut Vec<i32>,
    size: &mut u32,
    capacity: &mut u32,
    value: i32,
    events: &mut Vec<&'static str>,
) {
    events.push("lock");
    let mut grow_events = vec![];
    let slot = grow_slot_b(size, capacity, &mut grow_events);
    if items.len() <= slot as usize {
        items.resize(slot as usize + 1, 0);
    }
    items[slot as usize] = value;
    lock.unlock(events);
}

/// 0x005e9b70: the queue push trace of 0x005e9bc0 (see m6).
pub fn queue_push_b(
    input_data: Option<u64>,
    tls_index: u32,
    tls_get: &dyn Fn(u32) -> Option<u64>,
    create_list: &dyn Fn() -> u64,
    events: &mut Vec<(&'static str, u64)>,
) {
    queue_push(input_data, tls_index, tls_get, create_list, events);
}

/// Fields set by the location set body.
pub struct SetLocation {
    pub world: Option<u64>,
    pub cell: Option<u64>,
    pub key: u32,
    pub mesh: Option<u64>,
    pub meshes: Option<u64>,
    pub state: u8,
    pub triangle: u16,
}

/// 0x005fcac0: sets the location from a point and optional world:
/// the state clears; with a world, the key comes from the point
/// seam, the cell clears, and the meshes come from the world seam.
/// Without a world, the meshes come from the cell seam; a present
/// cell whose flags bit 0 is clear yields its world and pair key and
/// clears the cell; otherwise the cell is kept, the world clears,
/// and the key is 0xdeaddead. A single-mesh set collapses into the
/// mesh field with state bit 0 set; otherwise the mesh clears and
/// the bit stays clear. The triangle becomes 0xffff.
pub fn set_location(
    input_world: Option<u64>,
    input_cell: Option<u64>,
    cell_flags: u8,
    key_from_point: &dyn Fn() -> u32,
    meshes_for_world: &dyn Fn(u64, u32) -> Option<(u32, u64, u64)>,
    meshes_for_cell: &dyn Fn(Option<u64>) -> Option<(u32, u64, u64)>,
    cell_world: &dyn Fn() -> u64,
    key_from_pair: &dyn Fn() -> u32,
) -> SetLocation {
    let mut state = 0u8;
    let mut world;
    let mut cell;
    let key;
    let meshes;
    if let Some(w) = input_world {
        world = Some(w);
        key = key_from_point();
        cell = None;
        meshes = meshes_for_world(w, key);
    } else {
        meshes = meshes_for_cell(input_cell);
        if input_cell.is_some() && (cell_flags & 1) == 0 {
            world = Some(cell_world());
            key = key_from_pair();
            cell = None;
        } else {
            cell = input_cell;
            world = None;
            key = 0xdead_dead;
        }
    }
    let (mut mesh, mut meshes_out) = (None, None);
    match meshes {
        Some((1, first, token)) => {
            state |= 1;
            mesh = Some(first);
            let _ = token;
        }
        Some((_, _, token)) => {
            state &= !1;
            meshes_out = Some(token);
        }
        None => {
            state &= !1;
        }
    }
    SetLocation { world, cell, key, mesh, meshes: meshes_out, state, triangle: 0xffff }
}

/// 0x005ffe50: track lookup by time: an empty track returns None.
/// Each key's start is read through the map seam (a miss returns
/// None); the first start exceeding the time yields the offset
/// (time - previous, truncated to u16) and the previous key. When
/// the loop completes, the offset is against the last start and the
/// key is the last one. The previous key of the first element is
/// read out of bounds in the original; it is modelled as None here.
pub fn track_lookup(
    time: u32,
    keys: &[u64],
    start_of: &dyn Fn(u64) -> Option<u32>,
) -> Option<(u16, Option<u64>)> {
    if keys.is_empty() {
        return None;
    }
    let mut previous = 0u32;
    for (i, key) in keys.iter().enumerate() {
        let start = start_of(*key)?;
        if start > time {
            let offset = time.wrapping_sub(previous) as u16;
            let out = if i == 0 { None } else { Some(keys[i - 1]) };
            return Some((offset, out));
        }
        previous = start;
    }
    let offset = time.wrapping_sub(previous) as u16;
    Some((offset, Some(keys[keys.len() - 1])))
}

/// 0x005ff330: loads the map entries: the count comes through the
/// count seam; each entry is created (event), its key read, and the
/// entry loaded (event); a nonzero key inserts into the map seam,
/// a zero key deletes the entry (event). Then three words are read
/// into the trailing fields and the member load seam runs.
pub fn load_map_entries(
    cursor: &mut ReadCursor,
    read_count: &dyn Fn(&mut ReadCursor) -> u32,
    events: &mut Vec<(&'static str, u32)>,
) -> [u32; 3] {
    let count = read_count(cursor);
    for _ in 0..count {
        events.push(("create_entry", 0));
        let key = cursor.read_u32();
        events.push(("load_entry", key));
        if key != 0 {
            events.push(("insert", key));
        } else {
            events.push(("delete_entry", 0));
        }
    }
    let fields = [cursor.read_u32(), cursor.read_u32(), cursor.read_u32()];
    events.push(("load_member", 0));
    fields
}

/// A list node for the clear body.
#[derive(Clone, Copy, Default)]
pub struct ClearNode {
    pub next: Option<usize>,
    pub item: Option<usize>,
}

/// 0x005e3010: clears the list tail: each following node is unlinked
/// (its next is read, then cleared), its contents destroyed and the
/// node freed through the seams (events in order). Finally the head
/// item is released through the assignment trace: the old item's
/// count decrements and its destroy seam runs at zero.
pub fn clear_list(
    nodes: &mut [ClearNode],
    head: usize,
    item_counts: &mut [i32],
    events: &mut Vec<(&'static str, usize)>,
) {
    while let Some(cur) = nodes[head].next {
        let next = nodes[cur].next;
        nodes[cur].next = None;
        events.push(("destroy_contents", cur));
        events.push(("free_node", cur));
        nodes[head].next = next;
    }
    if let Some(item) = nodes[head].item.take() {
        item_counts[item] -= 1;
        if item_counts[item] == 0 {
            events.push(("destroy_item", item));
        }
    }
}
