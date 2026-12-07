//! String-array appends, box points init, guarded global lookups, the
//! box mesh build, a worker construct, a global state tick, and the
//! random pick of the 00aa0000 block.

/// A growable string array header.
#[derive(Default)]
pub struct StrArray {
    pub size: usize,
    pub max_size: usize,
    pub grow_by: usize,
    pub values: Vec<usize>,
}

/// Shared shape of the three append bodies (00aaafd0, 00aa2430,
/// 00ab98d0): the base seam runs first, the string is duplicated
/// through the seam, the array grows when full, and the value is
/// inserted at the current size.
pub fn string_append(
    array: &mut StrArray,
    base_event: &'static str,
    duplicate: &dyn Fn() -> usize,
    events: &mut Vec<&'static str>,
) {
    events.push(base_event);
    let value = duplicate();
    let index = array.size;
    if index >= array.max_size {
        events.push("grow");
        array.max_size = index + array.grow_by;
    }
    array.values.push(value);
    array.size += 1;
    events.push("insert");
}

/// 00aaafd0: append with the viewer-strings base seam.
pub fn append_viewer(array: &mut StrArray, duplicate: &dyn Fn() -> usize, events: &mut Vec<&'static str>) {
    string_append(array, "base_reset", duplicate, events);
}

/// 00aa2430: append with the clear seam.
pub fn append_clear(array: &mut StrArray, duplicate: &dyn Fn() -> usize, events: &mut Vec<&'static str>) {
    string_append(array, "base_clear", duplicate, events);
}

/// 00ab98d0: append with the release seam.
pub fn append_release(array: &mut StrArray, duplicate: &dyn Fn() -> usize, events: &mut Vec<&'static str>) {
    string_append(array, "base_release", duplicate, events);
}

/// Box corner points: a scalar plus two arrays of eight points.
#[derive(Clone, Copy)]
pub struct BoxPoints {
    pub head: u32,
    pub a: [[f32; 3]; 8],
    pub b: [[f32; 3]; 8],
}

/// 00ab93e0: zeroes the head field and sets all sixteen points to the
/// zero point.
pub fn box_points_init(zero: [f32; 3]) -> BoxPoints {
    BoxPoints { head: 0, a: [zero; 8], b: [zero; 8] }
}

/// Shared shape of 00ab03d0 / 00ab0ef0: with a null source the result
/// is null; otherwise the lookup seam runs on the source's acquired
/// handle for the global key.
pub fn guarded_lookup(
    has_source: bool,
    acquire: &dyn Fn() -> usize,
    lookup: &dyn Fn(usize) -> usize,
) -> usize {
    if !has_source {
        return 0;
    }
    lookup(acquire())
}

/// 00ab03d0: guarded lookup against the word-sized global key.
pub fn lookup_word(has_source: bool, acquire: &dyn Fn() -> usize, lookup: &dyn Fn(usize) -> usize) -> usize {
    guarded_lookup(has_source, acquire, lookup)
}

/// 00ab0ef0: guarded lookup against the byte-sized global key.
pub fn lookup_byte(has_source: bool, acquire: &dyn Fn() -> usize, lookup: &dyn Fn(usize) -> usize) -> usize {
    guarded_lookup(has_source, acquire, lookup)
}

/// The unit box corners, in body order.
pub const BOX_CORNERS: [[f32; 3]; 8] = [
    [0.5, 0.5, 0.5],
    [0.5, 0.5, -0.5],
    [0.5, -0.5, 0.5],
    [0.5, -0.5, -0.5],
    [-0.5, 0.5, 0.5],
    [-0.5, 0.5, -0.5],
    [-0.5, -0.5, 0.5],
    [-0.5, -0.5, -0.5],
];

/// 00ab10c0: builds a box mesh: vertices are the unit corners scaled
/// per axis, colours are eight copies of the colour when one is
/// given, indices come from the static table through the alloc/copy
/// seams, and the mesh is constructed and updated through seams.
pub fn box_mesh_build(
    size: [f32; 3],
    color: Option<[f32; 4]>,
    events: &mut Vec<&'static str>,
) -> ([[f32; 3]; 8], Option<[[f32; 4]; 8]>) {
    let mut vertices = [[0.0; 3]; 8];
    for (i, corner) in BOX_CORNERS.iter().enumerate() {
        vertices[i] = [corner[0] * size[0], corner[1] * size[1], corner[2] * size[2]];
    }
    let colors = color.map(|c| [c; 8]);
    events.push("alloc_indices");
    events.push("copy_indices");
    events.push("construct_mesh");
    events.push("update_mesh");
    (vertices, colors)
}

/// Worker state built by 00aae280.
#[derive(Default)]
pub struct WorkerState {
    pub count: u32,
    pub data: Vec<i32>,
    pub task: Option<u32>,
}

/// 00aae280: constructs the worker: base construct with zero (event),
/// count 10, a 40-byte data buffer filled with -1 through the seam
/// (modelled as ten i32 slots), and a task object whose value is
/// zeroed when its allocation succeeds; the task chain then runs.
pub fn worker_construct(task_allocates: bool, events: &mut Vec<&'static str>) -> WorkerState {
    events.push("base_construct");
    let mut state = WorkerState { count: 10, data: vec![0; 10], task: None };
    events.push("alloc_data");
    for slot in state.data.iter_mut() {
        *slot = -1;
    }
    events.push("fill_data");
    events.push("alloc_task");
    if task_allocates {
        state.task = Some(0);
    }
    events.push("task_chain");
    state
}

/// Global counters for the 00aaae80 tick.
#[derive(Default)]
pub struct TickGlobals {
    pub field_a: u32,
    pub counter: i32,
    pub value: u32,
}

/// 00aaae80: ticks the global state: the first object's method runs
/// with zero, the second object updates, its field is clamped to 100
/// through the resize seam when above, the counter decrements, and
/// reaching zero fires the global callback seam with the first
/// object's value.
pub fn global_tick(state: &mut TickGlobals, events: &mut Vec<&'static str>) {
    events.push("object_method_zero");
    events.push("object_update");
    if state.field_a > 100 {
        events.push("resize_100");
        state.field_a = 100;
    }
    state.counter -= 1;
    if state.counter == 0 {
        events.push("global_callback");
    }
}

/// 00ab8a10: picks a random element: with a nonzero count the index
/// is `(rand / divisor) * count` truncated, clamped down from count;
/// the pick (or null) is dispatched to one of two handlers by mode.
pub fn random_pick(
    count: usize,
    data: &[usize],
    mode: bool,
    rand_value: i32,
    divisor: f64,
    a: i32,
    b: i32,
    events: &mut Vec<(&'static str, usize, i32, i32)>,
) {
    let selected = if count != 0 {
        let f = (rand_value as f64 / divisor) as f32;
        let mut index = (f * count as f32) as usize;
        if index == count {
            index -= 1;
        }
        data[index]
    } else {
        0
    };
    if mode {
        events.push(("dispatch_a", selected, a, b));
    } else {
        events.push(("dispatch_b", selected, a, b));
    }
}
