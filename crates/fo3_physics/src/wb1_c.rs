//! Continuation bundle WB1, agent-side bodies: QS set-from-input,
//! quaternion helpers, sized stores, collector builders, item
//! loops and registration tables.

/// Sets the three vectors from the computed result and returns
/// whether the result's flag byte at 0x31 is zero.
pub fn qs_set_from_input(
    input: usize,
    vectors: &mut [[f32; 4]; 3],
    compute: &mut dyn FnMut(usize, &mut [[f32; 4]; 3]) -> u8,
) -> bool {
    let flag = compute(input, vectors);
    flag == 0
}

/// The quaternion helper: multiply the first two points, pass
/// through the clobber call, add the sixth point, store to the
/// global sink, and zero the object when over the threshold.
pub fn quaternion_point_helper(
    points: &[f32],
    sink: &mut f32,
    object_word: &mut i32,
    clobber: &mut dyn FnMut(f32) -> f32,
) {
    let mut s = points[0] * points[1];
    s = clobber(s);
    s += points[5];
    *sink = s;
    if s > 1.0e9 {
        *object_word = 0;
    }
}

/// The axis-angle quaternion: all four components are scaled by
/// the sine of the half angle, then the fourth is overwritten
/// with the cosine.
pub fn quaternion_from_axis_angle(axis: &[f32; 4], angle: f32, sin: &mut dyn FnMut(f32) -> f32, cos: &mut dyn FnMut(f32) -> f32) -> [f32; 4] {
    let half = angle * 0.5;
    let s = sin(half);
    let mut q = [axis[0] * s, axis[1] * s, axis[2] * s, axis[3] * s];
    q[3] = cos(half);
    q
}

/// The sized store: writes the value as a byte, short or int
/// depending on the size code (1, 2, 4); other sizes write
/// nothing.
pub fn sized_store(target: &mut [u8; 4], value: i32, size_code: i32) {
    match size_code {
        1 => target[0] = value as u8,
        2 => target[0..2].copy_from_slice(&(value as i16).to_le_bytes()),
        4 => target.copy_from_slice(&value.to_le_bytes()),
        _ => {}
    }
}

/// The AABB-tree construction values: two global vectors, the
/// (1,1,1,0) vector in two slots, and the scalar defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AabbTreeValues {
    pub field_0x10: i32,
    pub field_0x14: u32,
    pub field_0x18: i32,
    pub pad_0x1c: [u8; 0x24],
    pub vec_0x40: [f32; 4],
    pub vec_0x50: [f32; 4],
    pub vec_0x60: [f32; 4],
    pub vec_0x70: [f32; 4],
}

impl Default for AabbTreeValues {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

pub fn new_aabb_tree_values(global: [f32; 4]) -> AabbTreeValues {
    let mut s = AabbTreeValues::default();
    s.vec_0x40 = global;
    s.vec_0x50 = global;
    s.field_0x10 = 0;
    s.field_0x18 = 0;
    s.field_0x14 = 0x7fff_ffff;
    s.vec_0x60 = [1.0, 1.0, 1.0, 0.0];
    s.vec_0x70 = [1.0, 1.0, 1.0, 0.0];
    s
}

/// The geometry-processing deleting destructor: install the
/// table, free with size 0x40 when flag bit 0 is set.
pub fn geometry_destroy(object: usize, table: usize, flags: u8, set_table: &mut dyn FnMut(usize, usize), free: &mut dyn FnMut(usize, i32)) -> usize {
    set_table(object, table);
    if flags & 1 != 0 {
        free(object, 0x40);
    }
    object
}

/// Frees every block, zeroes the count, then clears and releases.
pub fn array_free_all_blocks(blocks: &[usize], free_block: &mut dyn FnMut(usize), clear_release: &mut dyn FnMut()) {
    for block in blocks {
        free_block(*block);
    }
    clear_release();
}

/// The mesh destructor loop: every item is freed with size 0x388
/// through the holder allocator.
pub fn mesh_items_destroy(items: &[usize], free: &mut dyn FnMut(usize, i32)) {
    for item in items {
        free(*item, 0x388);
    }
}

/// Notifies every entry with a listener through slot 0x1c, then
/// deletes this object.
pub fn bvtree_listener_notify_and_delete(entries: &[(usize, usize)], arg: usize, notify: &mut dyn FnMut(usize, usize), delete: &mut dyn FnMut()) {
    for (entry, listener) in entries {
        let _ = entry;
        if *listener != 0 {
            notify(*listener, arg);
        }
    }
    delete();
}

/// The flip collector: wraps the original collector with flip
/// flag zero and the shared table, then calls with the bodies
/// swapped.
pub fn flip_collector_call(
    body_a: usize,
    body_b: usize,
    arg3: usize,
    orig_collector: usize,
    table: usize,
    call: &mut dyn FnMut(usize, usize, usize, usize, i32, usize),
) {
    call(body_b, body_a, arg3, orig_collector, 0, table);
}

/// Builds the flag temporary (value, zero flag, shared table) and
/// dispatches with the first two arguments swapped.
pub fn dispatch_with_flag_tmp(
    object: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: u32,
    table: usize,
    call: &mut dyn FnMut(usize, usize, usize, usize, u32, i32, usize),
) {
    call(object, a2, a1, a3, a4, 0, table);
}

/// The symmetric flip collector: the threshold is the shared
/// global value and the object is the fourth argument; the call
/// swaps the first two arguments.
pub fn symmetric_flip_call(
    first: usize,
    second: usize,
    third: usize,
    fourth: usize,
    threshold: f32,
    call: &mut dyn FnMut(usize, usize, usize, usize, f32),
) {
    call(second, first, third, fourth, threshold);
}

/// The list-agent call-args block.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ListCallArgs {
    pub word_0x00: i32,
    pub word_0x04: i32,
    pub word_0x08: i32,
    pub word_0x0c: i32,
    pub word_0x10: i32,
    pub word_0x14: i32,
    pub word_0x18: i32,
}

/// Builds the call args (including the virtual result from the
/// second argument) and calls the worker at +0x10.
pub fn list_agent_build_args(
    object: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    member_0x08: i32,
    virtual14: &mut dyn FnMut(usize) -> i32,
    call: &mut dyn FnMut(usize, &ListCallArgs),
) {
    let mut args = ListCallArgs::default();
    args.word_0x00 = a1 as i32;
    args.word_0x04 = a2 as i32;
    args.word_0x10 = a3 as i32;
    args.word_0x14 = member_0x08;
    args.word_0x18 = a4 as i32;
    args.word_0x0c = virtual14(a2);
    call(object + 0x10, &args);
}

/// Calls slot 9 on every entry's data with the argument
/// (do-while over the item count).
pub fn shape_items_call(entries: &[usize], arg: i32, call: &mut dyn FnMut(usize, i32)) {
    let mut i = 0;
    if !entries.is_empty() {
        loop {
            call(entries[i], arg);
            i += 1;
            if i >= entries.len() {
                break;
            }
        }
    }
}

/// Calls slot 0x10 on every entry's data with the three
/// arguments.
pub fn shape_items_dispatch(entries: &[usize], f1: f32, f2: f32, i3: i32, call: &mut dyn FnMut(usize, f32, f32, i32)) {
    let mut i = 0;
    if !entries.is_empty() {
        loop {
            call(entries[i], f1, f2, i3);
            i += 1;
            if i >= entries.len() {
                break;
            }
        }
    }
}

/// The box-agent registration: build the function table (with
/// both bytes zeroed), initialize it, then register with (2, 2).
pub fn box_agent_register(
    registry: usize,
    init_table: &mut dyn FnMut(&mut [usize; 4], &mut [u8; 2]),
    register: &mut dyn FnMut(usize, &[usize; 4], i32, i32),
) {
    let mut funcs = [0usize; 4];
    let mut bytes = [0u8; 2];
    init_table(&mut funcs, &mut bytes);
    register(registry, &funcs, 2, 2);
}

/// Fills the agent function table with the four entry points and
/// zeroes both bytes.
pub fn box_agent_table_init(table: &mut [usize; 6], entries: [usize; 4]) {
    table[0] = entries[0];
    table[1] = entries[1];
    table[2] = entries[2];
    table[3] = entries[3];
    table[4] = 0;
    table[5] = 0;
}

/// Invokes the callback for each of the three ids that is not
/// the sentinel, then releases this object when it exists.
pub fn capsule_callbacks_and_release(
    ids: &[u16; 3],
    member: usize,
    value: i32,
    object_exists: bool,
    invoke: &mut dyn FnMut(usize, u16, i32),
    release: &mut dyn FnMut(i32),
) {
    for id in ids {
        if *id != 0xffff {
            invoke(member, *id, value);
        }
    }
    if object_exists {
        release(1);
    }
}

/// The capsule-capsule closest point: record the first event,
/// build the hit pair, add it to the collector on success, then
/// record the second event.
pub fn capsule_capsule_point(
    body_a: usize,
    body_b: usize,
    options: usize,
    collector: usize,
    event_a: usize,
    event_b: usize,
    record: &mut dyn FnMut(usize),
    get_point: &mut dyn FnMut(usize, usize, usize) -> bool,
    add_point: &mut dyn FnMut(usize, usize, usize),
) {
    record(event_a);
    if get_point(body_a, body_b, options) {
        add_point(collector, body_a, body_b);
    }
    record(event_b);
}

/// Dispatches to each of the three receiver ids that is not the
/// sentinel, then releases when this object exists.
pub fn dispatch_to_receivers(
    ids: &[u16; 3],
    dispatcher: usize,
    value: usize,
    object_exists: bool,
    dispatch: &mut dyn FnMut(usize, u32, usize),
    release: &mut dyn FnMut(i32),
) {
    for id in ids {
        let current = *id as u32;
        if (current as u16) != 0xFFFF {
            dispatch(dispatcher, current, value);
        }
    }
    if object_exists {
        release(1);
    }
}

/// The capsule-triangle agent table: four entry points, then the
/// bytes 1 and 0 at offsets 0x10 and 0x11.
pub fn capsule_triangle_table_init(table: &mut [usize; 4], tail: &mut [u8; 2], entries: [usize; 4]) {
    *table = entries;
    tail[0] = 1;
    tail[1] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sized_stores() {
        let mut t = [0u8; 4];
        sized_store(&mut t, 0x12345678, 1);
        assert_eq!(t[0], 0x78);
        sized_store(&mut t, 0x12345678, 2);
        assert_eq!(&t[0..2], &[0x78, 0x56]);
        sized_store(&mut t, 0x12345678, 4);
        assert_eq!(t, [0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn axis_angle_quat() {
        let mut sin = |x: f32| x.sin();
        let mut cos = |x: f32| x.cos();
        let q = quaternion_from_axis_angle(&[1.0, 0.0, 0.0, 0.0], std::f32::consts::PI, &mut sin, &mut cos);
        assert!((q[0] - 1.0).abs() < 1e-6);
        assert!(q[3].abs() < 1e-6);
    }
}
