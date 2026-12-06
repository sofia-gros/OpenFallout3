//! Ninth group of the 005e0000 block: the owner drain, the cell
//! collection, the entry clear, the request dispatch, the lock-free
//! enqueue, the dual clear, and the map-probe input variant.

use crate::wv_b15_m1::TokenLists;
use crate::wv_b15_m2::grow_slot_b;
use crate::wv_b15_m3::boxes_overlap;

/// 0x005e7750: drains every entry node: while a node's count is
/// nonzero its process seam runs (the seam reduces the count); the
/// node is then deallocated. Afterwards the entry array itself is
/// deallocated and the TLS index is freed (events in order).
pub fn drain_owner(
    nodes: &mut [(u64, u32)],
    process: &dyn Fn(&mut u32),
    tls_index: u32,
    events: &mut Vec<(&'static str, u64)>,
) {
    for (token, count) in nodes.iter_mut() {
        while *count != 0 {
            process(count);
        }
        events.push(("deallocate_node", *token));
    }
    events.push(("deallocate_array", 0));
    events.push(("tls_free", tls_index as u64));
}

/// An output array with grow-slot adds.
#[derive(Default)]
pub struct CollectArray {
    pub items: Vec<u64>,
    pub size: u32,
    pub capacity: u32,
}

impl CollectArray {
    pub fn clear(&mut self, has_data: bool) {
        if has_data {
            self.size = 0;
            self.items.clear();
        }
    }
    pub fn add(&mut self, value: u64, events: &mut Vec<(&'static str, u32)>) {
        let slot = grow_slot_b(&mut self.size, &mut self.capacity, events);
        if self.items.len() <= slot as usize {
            self.items.resize(slot as usize + 1, 0);
        }
        self.items[slot as usize] = value;
    }
}

/// 0x005e6fa0: collects cells around the reference: the output is
/// cleared; a missing world returns false. A world with flag bit 0
/// is added whole. Otherwise the reference's cell coordinates
/// (float fields cast to int, shifted right 12) center a 3x3 scan;
/// each present cell of kind 6 whose cell box overlaps the reference
/// box (the 0x005f1280 test) is added. Returns true.
pub fn collect_cells(
    world: Option<(u64, u8)>,
    ref_x: f32,
    ref_y: f32,
    ref_min: [f32; 3],
    ref_max: [f32; 3],
    cell_at: &dyn Fn(i32, i32) -> Option<(u64, u8)>,
    out: &mut CollectArray,
    out_has_data: bool,
    events: &mut Vec<(&'static str, u32)>,
) -> bool {
    out.clear(out_has_data);
    let (world_token, world_flags) = match world {
        Some(w) => w,
        None => return false,
    };
    if world_flags & 1 != 0 {
        out.add(world_token, events);
        return true;
    }
    let cx = (ref_x as i32) >> 12;
    let cy = (ref_y as i32) >> 12;
    for x in (cx - 1)..=(cx + 1) {
        for y in (cy - 1)..=(cy + 1) {
            if let Some((cell, kind)) = cell_at(x, y) {
                if kind == 6 {
                    let a = [
                        (x << 12) as f32,
                        (y << 12) as f32,
                        -f32::MAX,
                    ];
                    let b = [a[0] + 4096.0, a[1] + 4096.0, f32::MAX];
                    if boxes_overlap(a, b, ref_min, ref_max) {
                        out.add(cell, events);
                    }
                }
            }
        }
    }
    true
}

/// 0x005f3bc0: clears the entry array: each entry is reset through
/// the reset seam (counted); when freeing, the buffer is released
/// and the data/last fields clear. The size always ends at zero.
pub fn clear_entries(
    has_data: bool,
    size: u32,
    free: bool,
    events: &mut Vec<&'static str>,
) -> (bool, u32, u32) {
    let mut data = has_data;
    let mut last = size;
    if data {
        for _ in 0..size {
            events.push("reset_entry");
        }
        if free {
            events.push("release_data");
            data = false;
            last = 0;
        }
    }
    (data, 0, last)
}

/// 0x005fe6a0: dispatches a request: the acquire seam yields a
/// finder; its index seam maps the request key; an in-range index
/// runs the handler seam. The finder is released on scope exit
/// (event) whenever it was acquired.
pub fn dispatch_request(
    handler_count: u32,
    acquire: &dyn Fn() -> Option<u64>,
    index_of: &dyn Fn(u64) -> u32,
    handler: &dyn Fn(u32) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    let finder = match acquire() {
        Some(f) => f,
        None => return false,
    };
    let index = index_of(finder);
    let result = if index < handler_count { handler(index) } else { false };
    events.push("release_finder");
    result
}

/// A queue node for the enqueue body.
#[derive(Clone, Copy, Default)]
pub struct QueueNode {
    pub next: Option<usize>,
    pub data: u64,
}

/// Queue state for the enqueue body.
pub struct QueueState {
    pub nodes: Vec<QueueNode>,
    pub tail: Option<usize>,
}

/// The compare-exchange seam: swaps the slot to `new` when it equals
/// `expected`, returning the previous value.
pub type CasFn<'a> = dyn Fn(&mut Option<usize>, Option<usize>, Option<usize>) -> Option<usize> + 'a;

/// 0x005e5070: lock-free enqueue: under the tag guard (events), a
/// fresh node takes the payload; the loop observes the tail,
/// publishes it as the hazard, re-checks, then either helps swing
/// the tail past a lagging next, links the node (a compare-exchange
/// whose previous value is non-null means a lost race: retry), and
/// on success runs the enqueue hook and swings the tail. The hazard
/// clears at the end.
pub fn enqueue(
    queue: &mut QueueState,
    hazard: &mut Option<usize>,
    payload: u64,
    cas: &CasFn,
    events: &mut Vec<&'static str>,
) {
    events.push("tag_enter");
    queue.nodes.push(QueueNode { next: None, data: payload });
    let node = queue.nodes.len() - 1;
    loop {
        let observed = queue.tail;
        *hazard = observed;
        if observed != queue.tail {
            continue;
        }
        let next = queue.nodes[observed.unwrap()].next;
        if observed != queue.tail {
            continue;
        }
        let last = observed;
        if next.is_some() {
            cas(&mut queue.tail, next, last);
            continue;
        }
        let mut slot = queue.nodes[last.unwrap()].next;
        let previous = cas(&mut slot, Some(node), None);
        queue.nodes[last.unwrap()].next = slot;
        if previous.is_some() {
            continue;
        }
        events.push("on_enqueue");
        cas(&mut queue.tail, Some(node), observed);
        break;
    }
    *hazard = None;
    events.push("tag_exit");
}

/// An object array for the dual clear.
#[derive(Default)]
pub struct ObjectArray {
    pub data: Vec<Option<u64>>,
    pub capacity: u32,
}

fn clear_object_array(array: &mut ObjectArray, events: &mut Vec<&'static str>) {
    if !array.data.is_empty() || array.capacity != 0 {
        events.push("release_array");
    }
    array.data.clear();
    array.capacity = 0;
}

/// 0x005e5de0: destroys every present object in the second array
/// (destroy seam with argument 1, in order), clears the second
/// array, then clears the first. Returns true.
pub fn clear_owner_arrays(
    first: &mut ObjectArray,
    second: &mut ObjectArray,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    let count = second.data.len();
    for i in 0..count {
        if let Some(object) = second.data[i] {
            events.push(("destroy_object", object));
        }
    }
    let mut plain = vec![];
    clear_object_array(second, &mut plain);
    for e in plain {
        events.push((e, 0));
    }
    let mut plain = vec![];
    clear_object_array(first, &mut plain);
    for e in plain {
        events.push((e, 0));
    }
    true
}

/// 0x005e6560: the second map-probe input variant: the form gate
/// runs the process seam. The second map is probed first in field
/// order (the map at the later offset is probed first in the body):
/// on a miss, a contained input is removed from the second list.
/// The first map is probed next: on a miss, an absent id is added
/// to the third list. A held result is released on scope exit.
pub fn process_input_probes(
    form_type: u8,
    form_flag: &dyn Fn() -> bool,
    input_token: u64,
    input_id: u64,
    probe_late: &dyn Fn(u64) -> bool,
    probe_early: &dyn Fn(u64) -> bool,
    lists: &mut TokenLists,
    events: &mut Vec<&'static str>,
) {
    if form_type == 0x1c && !form_flag() {
        events.push("process_form");
    }
    let mut held = false;
    if probe_late(input_id) {
        held = true;
    } else if let Some(pos) = lists.list_b.iter().position(|t| *t == input_token) {
        lists.list_b.remove(pos);
        events.push("remove_from_b");
    }
    if probe_early(input_id) {
        held = true;
    } else if !lists.list_c.contains(&input_id) {
        lists.list_c.push(input_id);
        events.push("add_to_c");
    }
    if held {
        events.push("release_result");
    }
}
