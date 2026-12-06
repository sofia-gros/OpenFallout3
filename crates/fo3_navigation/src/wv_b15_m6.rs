//! Sixth group of the 005e0000 block: float-array insert, obstacle
//! collection, point-in-box, remove-with-shrink, the spawn position,
//! the queue push, and the dual-map input processing.

use crate::wv_b15_m1::TokenLists;
use crate::wv_b15_m2::grow_slot;

/// A float array with explicit capacity.
#[derive(Default)]
pub struct FloatArray {
    pub data: Vec<f32>,
    pub capacity: u32,
}

/// 0x005f4460: inserts an item into the float array. At the end
/// (index == size) the grow body (0x005e5350 trace) makes room and
/// the item lands at the old size. In the middle, a full array
/// reallocates through the allocate seam (new capacity: +1024 above
/// 1024, else doubled) copying both halves around the gap; otherwise
/// the tail shifts in place. The size grows and the item is stored.
pub fn insert_float(
    array: &mut FloatArray,
    index: u32,
    item: f32,
    events: &mut Vec<(&'static str, u32)>,
) {
    let size = array.data.len() as u32;
    if index == size {
        let mut s = size;
        let mut c = array.capacity;
        grow_slot(&mut s, &mut c, &|_| 0, &|_, _| {}, events);
        array.capacity = c;
        array.data.push(item);
        return;
    }
    if size == array.capacity {
        let new_cap = if array.capacity > 0x400 {
            array.capacity + 0x400
        } else {
            array.capacity * 2
        };
        events.push(("allocate", new_cap));
        events.push(("copy_head", index));
        events.push(("copy_tail", size - index));
        events.push(("deallocate", 0));
        array.capacity = new_cap;
    } else {
        events.push(("shift_tail", size - index));
    }
    array.data.insert(index as usize, item);
    events.push(("store", index));
}

/// Append trace shared by the obstacle buffers: grow when full
/// (capacity +1024 above 1024, else doubled; zero capacity allocates
/// 4), then the value lands at the old size.
pub fn append_u16(buffer: &mut Vec<u16>, capacity: &mut u32, value: u16, events: &mut Vec<(&'static str, u32)>) {
    let old_size = buffer.len() as u32;
    if old_size == *capacity {
        if *capacity == 0 {
            events.push(("allocate", 4));
            *capacity = 4;
        } else {
            let grown = if *capacity <= 1024 {
                *capacity * 2
            } else {
                *capacity + 1024
            };
            events.push(("reserve", grown));
            *capacity = grown;
        }
    }
    buffer.push(value);
}

/// 0x005e2690: collects obstacle vertices: for each vertex flagged
/// on-obstacle, its index is appended to both the mesh buffer and
/// the undo buffer, in vertex order.
pub fn collect_obstacle_vertices(
    vertices: &[(bool, u16)],
    mesh: &mut Vec<u16>,
    mesh_capacity: &mut u32,
    undo: &mut Vec<u16>,
    undo_capacity: &mut u32,
    events: &mut Vec<(&'static str, u32)>,
) {
    for (on_obstacle, index) in vertices {
        if *on_obstacle {
            append_u16(mesh, mesh_capacity, *index, events);
            append_u16(undo, undo_capacity, *index, events);
        }
    }
}

/// 0x005e4620: point-in-box test: the point is translated, inverse
/// rotated (with the canon summation order), and checked against the
/// c/fz z-range, then the x bounds, then the y bounds.
pub fn point_in_box(
    point: [f32; 3],
    translate: [f32; 3],
    m: [[f32; 3]; 3],
    min_bounds: [f32; 3],
    max_bounds: [f32; 3],
    c: f32,
    fz: f32,
) -> bool {
    let d = [
        point[0] - translate[0],
        point[1] - translate[1],
        point[2] - translate[2],
    ];
    let r = [
        d[1] * m[1][0] + m[0][0] * d[0] + m[2][0] * d[2],
        d[0] * m[0][1] + d[1] * m[1][1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + d[2] * m[2][2],
    ];
    if r[2] < -c || r[2] > fz {
        return false;
    }
    if r[0] < min_bounds[0] || r[0] > max_bounds[0] {
        return false;
    }
    if r[1] < min_bounds[1] || r[1] > max_bounds[1] {
        return false;
    }
    true
}

/// An element array for the remove-with-shrink body.
#[derive(Default)]
pub struct RemovableArray {
    pub data: Vec<i32>,
    pub capacity: u32,
}

/// 0x005ea3b0: removes the element at index. When shrinking applies
/// (count at most capacity - 0x800 for capacity above 0x400, else at
/// most capacity / 4), the shrink path runs: new capacity is
/// capacity - 0x400 above 0x800, else capacity / 2; the head copies,
/// the element is destroyed, the tail copies into the new buffer,
/// and the old buffer is freed. Otherwise the element is destroyed
/// and the tail shifts down in place. The count drops by one.
pub fn remove_at_shrink(
    array: &mut RemovableArray,
    index: u32,
    shrink: bool,
    events: &mut Vec<(&'static str, u32)>,
) {
    let count = array.data.len() as u32;
    let capacity = array.capacity;
    let do_shrink = shrink
        && if capacity > 0x400 {
            count <= capacity.wrapping_sub(0x800)
        } else {
            count <= (capacity >> 2)
        };
    if do_shrink {
        let new_capacity = if capacity > 0x800 {
            capacity - 0x400
        } else {
            capacity >> 1
        };
        events.push(("allocate", new_capacity));
        events.push(("copy_head", index));
        events.push(("destroy", index));
        events.push(("copy_tail", count - 1));
        events.push(("free", 0));
        array.data.remove(index as usize);
        array.capacity = new_capacity;
    } else {
        events.push(("destroy", index));
        events.push(("shift", count - index - 1));
        array.data.remove(index as usize);
    }
}

/// 0x005f6700: computes a spawn position: the preset seam may supply
/// it directly. Otherwise two random draws (the source is fetched
/// twice, as in the original) give the angle and the radius between
/// the min/max fields; the offset is (cos * r, sin * r, 0) added to
/// the position; the ground seam, when present and answering,
/// replaces the z.
pub fn spawn_position(
    preset: &dyn Fn() -> Option<[f32; 3]>,
    next_random: &dyn Fn() -> u32,
    min_r: f32,
    max_r: f32,
    position: [f32; 3],
    finder: &dyn Fn() -> Option<u64>,
    ground_query: &dyn Fn(u64, [f32; 3]) -> Option<f32>,
) -> [f32; 3] {
    if let Some(out) = preset() {
        return out;
    }
    let angle = (next_random() as f32 as f64 * 1.462918119976564e-09) as f32;
    // canon order: (maxR - minR) * (float)draw happens in float first,
    // then the product is scaled by the double constant and added.
    let radius = (min_r as f64
        + ((max_r - min_r) * (next_random() as f32)) as f64 * 2.3283064365386963e-10)
        as f32;
    let mut out = [
        position[0] + (angle as f64).cos() as f32 * radius,
        position[1] + (angle as f64).sin() as f32 * radius,
        position[2],
    ];
    if let Some(ground) = finder() {
        if let Some(z) = ground_query(ground, out) {
            out[2] = z;
        }
    }
    out
}

/// 0x005e9bc0: queue push: a present input with present data forwards
/// the data token to the state's list: the list comes from the TLS
/// seam for the owner's index, or from the create seam when the TLS
/// lookup misses; the push seam receives the data token.
pub fn queue_push(
    input_data: Option<u64>,
    tls_index: u32,
    tls_get: &dyn Fn(u32) -> Option<u64>,
    create_list: &dyn Fn() -> u64,
    events: &mut Vec<(&'static str, u64)>,
) {
    if let Some(data) = input_data {
        events.push(("get_state", 0));
        let list = match tls_get(tls_index) {
            Some(l) => l,
            None => {
                events.push(("create_list", 0));
                create_list()
            }
        };
        events.push(("push", data));
        let _ = list;
    }
}

/// 0x005e6670: the dual-map input processing: the form gate runs the
/// process seam as in 0x005e6780. The first map is probed with the
/// input's id; on a miss, the id is removed from the third list when
/// present. The second map is probed with the same id; on a miss,
/// the input token is added to the second list when absent. A held
/// map result is released on scope exit (event).
pub fn process_input_dual(
    form_type: u8,
    form_flag: &dyn Fn() -> bool,
    input_token: u64,
    input_id: u64,
    first_find: &dyn Fn(u64) -> bool,
    second_find: &dyn Fn(u64) -> bool,
    lists: &mut TokenLists,
    events: &mut Vec<&'static str>,
) {
    if form_type == 0x1c && !form_flag() {
        events.push("process_form");
    }
    let mut held = false;
    if first_find(input_id) {
        held = true;
    } else if let Some(pos) = lists.list_c.iter().position(|t| *t == input_id) {
        lists.list_c.remove(pos);
        events.push("remove_from_c");
    }
    if second_find(input_id) {
        held = true;
    } else if !lists.list_b.contains(&input_token) {
        lists.list_b.push(input_token);
        events.push("add_to_b");
    }
    if held {
        events.push("release_result");
    }
}
