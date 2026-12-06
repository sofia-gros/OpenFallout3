//! Shape, welding, heightfield and action small bodies.

/// Attaches the child: the object's slot-0x0c call receives the
/// "Child" name, the subobject and zero, then the shared helper
/// runs with the object and the global name-table address.
pub fn attach_child_and_attribute(
    object: usize,
    sub: usize,
    name_table: usize,
    attach: &mut dyn FnMut(usize, &str, usize, i32),
    helper: &mut dyn FnMut(usize, usize),
) {
    attach(object, "Child", sub, 0);
    helper(object, name_table);
}

/// The connectivity stand-in's two array counts, both cleared.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ConnectivityCounts {
    pub vertex_index_count: i32,
    pub face_vertex_count: i32,
}

impl ConnectivityCounts {
    pub fn clear(&mut self) {
        self.vertex_index_count = 0;
        self.face_vertex_count = 0;
    }
}

/// Extracts one edge's five-bit welding value.
pub fn welding_info_for_edge(welding_info: u16, edge: i32) -> i32 {
    let shift = (edge * 5) as u32;
    ((welding_info >> shift) & 31) as i32
}

/// Next key: increments, wrapping to −1 at the count at offset
/// 0x34.
pub fn next_key(key: i32, count: i32) -> i32 {
    let mut key = key + 1;
    if key >= count {
        key = -1;
    }
    key
}

/// Next index: index + 1 when below capacity, else −1.
pub fn next_index(index: i32, capacity: i32) -> i32 {
    let next = index + 1;
    if next < capacity {
        return next;
    }
    -1
}

/// A body that only runs the destructor.
pub fn destroy_only(object: usize, destructor: &mut dyn FnMut(usize)) {
    destructor(object);
}

/// Dispatches to the inner runner with the indexed value.
pub fn dispatch_to_inner(inner: usize, values: &[i32], index: i32, value: i32, run: &mut dyn FnMut(usize, i32, i32)) {
    run(inner, values[index as usize], value);
}

/// Copies a four-float vector value into the scaling field.
pub fn set_scaling(scaling: &mut [f32; 4], value: &[f32; 4]) {
    *scaling = *value;
}

/// Collects subpart statistics: adds the named array, then runs
/// the base collection with the shared class address.
pub fn collect_subpart_stats(
    collector: usize,
    array: usize,
    class_address: usize,
    add_array: &mut dyn FnMut(usize, &str, usize),
    base_collect: &mut dyn FnMut(usize, usize),
) {
    add_array(collector, "SubParts", array);
    base_collect(collector, class_address);
}

/// Collects ray statistics the same way, with the "Rays" name.
pub fn collect_ray_stats(
    collector: usize,
    array: usize,
    class_address: usize,
    add_array: &mut dyn FnMut(usize, &str, usize),
    base_collect: &mut dyn FnMut(usize, usize),
) {
    add_array(collector, "Rays", array);
    base_collect(collector, class_address);
}

/// The compressed heightfield table value: the table entry scaled
/// and offset.
pub fn heightfield_table_value(table: &[u16], stride: i32, scale: f32, offset: f32, col: i32, row: i32) -> f32 {
    let v = table[(stride * row + col) as usize];
    v as f32 * scale + offset
}

/// Builds a collector from the info, runs the query with a false
/// flag and zero tolerance, and returns the collector's hit flag.
pub fn sampled_heightfield_query(
    this_object: usize,
    object: usize,
    info: usize,
    make_collector: &mut dyn FnMut(usize) -> usize,
    query: &mut dyn FnMut(usize, usize, i32, bool, f32, usize),
    has_hit: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let collector = make_collector(info);
    query(this_object, object, 0, false, 0.0, collector);
    has_hit(collector)
}

/// Forwards to the shape's seventh method.
pub fn dispatch_shape_method7(shape: usize, value: i32, time: f32, filter: usize, method: &mut dyn FnMut(usize, i32, f32, usize)) {
    method(shape, value, time, filter);
}

/// Zeroes the output byte and returns the output pointer.
pub fn multiray_write_zero(out: &mut u8) -> usize {
    *out = 0;
    out as *mut u8 as usize
}

/// Builds a packed transform from the value and the stored
/// quaternion, then dispatches it with the factor and flags.
pub fn transform_shape_dispatch(
    dispatch: usize,
    quaternion: usize,
    a: i32,
    factor: f32,
    flags: i32,
    build: &mut dyn FnMut(&mut [u8; 0x20], i32, usize),
    call: &mut dyn FnMut(usize, &[u8; 0x20], f32, i32),
) {
    let mut transformed = [0u8; 0x20];
    build(&mut transformed, a, quaternion);
    call(dispatch, &transformed, factor, flags);
}

/// Splices elements with an inserted zero argument.
pub fn splice_elements(a: i32, b: i32, c: i32, d: i32, splice: &mut dyn FnMut(i32, i32, i32, i32, i32)) {
    splice(a, b, 0, c, d);
}

/// Forwards three arguments to the splice wrapper with a trailing
/// one (which the wrapper turns into the inserted-zero splice).
pub fn splice_forward(a: i32, b: i32, c: i32, forward: &mut dyn FnMut(i32, i32, i32, i32)) {
    forward(a, b, c, 1);
}

/// Copies one byte and returns the destination.
pub fn copy_one_byte(dst: &mut u8, src: u8) -> usize {
    *dst = src;
    dst as *mut u8 as usize
}

/// When the pointer at offset 8 is set, processes this object
/// through it.
pub fn binary_action_process(object: usize, member: usize, process: &mut dyn FnMut(usize, usize)) {
    if member != 0 {
        process(member, object);
    }
}

/// The world clears its value for this callback object.
pub fn end_of_step_clear(world: usize, object: usize, clear: &mut dyn FnMut(usize, usize)) {
    clear(world, object);
}

/// Passes the object to the target's handler.
pub fn pass_object_to_target(object: usize, target: usize, handler: &mut dyn FnMut(usize, usize)) {
    handler(target, object);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welding_extract() {
        assert_eq!(welding_info_for_edge(0b11111_00000, 1), 31);
        assert_eq!(welding_info_for_edge(0b11111_00000, 0), 0);
        assert_eq!(welding_info_for_edge(0b11111, 0), 31);
    }

    #[test]
    fn key_wrap() {
        assert_eq!(next_key(3, 5), 4);
        assert_eq!(next_key(4, 5), -1);
        assert_eq!(next_index(0, 1), -1);
    }
}
