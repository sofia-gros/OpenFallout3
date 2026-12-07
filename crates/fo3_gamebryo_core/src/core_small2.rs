//! Game-side small bodies: input notification, save/load forwards,
//! file-access handler installation and version-gated dispatch.

/// The global event-state object: an enabled byte at offset 0 and
/// a pending byte as the last field.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EventState {
    pub enabled: u8,
    pub pad_0x01: [u8; 0x03],
    pub pad_0x04: [u8; 0xe8],
    pub pending: u8,
}

/// When the global event state exists and is enabled, mark it
/// pending and run the notification clear.
pub fn xinput_notification_check(
    state: Option<&mut EventState>,
    clear: &mut dyn FnMut(i32),
) {
    if let Some(state) = state {
        if state.enabled != 0 {
            state.pending = 1;
            clear(0);
        }
    }
}

/// The argument block for the save/load name call: a string pointer
/// and an int.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct NameCallArg {
    pub text: usize,
    pub value: i32,
}

/// Calls the member object's name setter with the object itself and
/// the argument fields, then passes the result to the member's
/// follow-up call.
pub fn save_load_name_forward(
    object: usize,
    member: usize,
    arg: &NameCallArg,
    name_call: &mut dyn FnMut(usize, usize, usize, i32) -> i32,
    follow_up: &mut dyn FnMut(usize, i32),
) {
    let r = name_call(member, object, arg.text, arg.value);
    follow_up(member, r);
}

/// Resets the subobject at offset 0x168, then returns the value
/// table entry (at offset 0x16c) indexed by the float argument's
/// bit pattern.
pub fn decal_value_lookup(
    object: usize,
    bits: u32,
    reset: &mut dyn FnMut(usize),
    read_entry: &mut dyn FnMut(usize, u32) -> u32,
) -> u32 {
    reset(object + 0x168);
    read_entry(object + 0x16c, bits)
}

/// The cached distant-tree block size: zero until first computed,
/// then 40 plus 74 when the particle shader renderer level is at
/// least 2.
pub fn distant_tree_block_size(cache: &mut u32, renderer_level: i32) -> u32 {
    if *cache == 0 {
        *cache = 40 + if renderer_level < 2 { 0 } else { 74 };
    }
    *cache
}

/// A navmesh obstacle object under construction: the class table
/// is installed first, then the base constructor runs.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NavmeshObstacle {
    pub table: usize,
    pub pad_0x04: [u8; 0xdc],
    pub link: usize,
}

pub fn navmesh_obstacle_table_address() -> usize {
    static TABLE: u8 = 0;
    &TABLE as *const u8 as usize
}

pub fn new_navmesh_obstacle(
    a: u16,
    b: i32,
    base_ctor: &mut dyn FnMut(&mut NavmeshObstacle, u16, i32, i32),
) -> NavmeshObstacle {
    let mut object = NavmeshObstacle::default();
    object.table = navmesh_obstacle_table_address();
    base_ctor(&mut object, a, b, 0);
    object
}

/// The array-holder singleton: capacity word 0x25 at offset 4, a
/// 148-byte zero-filled buffer at offset 8, a count at offset 12
/// and a live flag at offset 16. Construction runs once, on first
/// access.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ArrayHolderState {
    pub table: usize,
    pub capacity: i32,
    pub buffer: usize,
    pub count: u32,
    pub live: bool,
}

pub fn array_holder_singleton(
    allocate: &mut dyn FnMut(i32) -> usize,
    zero_fill: &mut dyn FnMut(usize, i32, i32),
) -> ArrayHolderState {
    let mut holder = ArrayHolderState::default();
    holder.capacity = 0x25;
    holder.count = 0;
    holder.buffer = allocate(holder.capacity * 4);
    zero_fill(holder.buffer, 0, holder.capacity * 4);
    holder.live = true;
    holder
}

/// Tree-node membership test: a global predicate runs first; only
/// on success does the walk through the node's level chain run,
/// ending in the leaf virtual call when every link exists.
pub fn tree_node_contains(
    node: usize,
    value: i32,
    predicate: &mut dyn FnMut(usize) -> bool,
    level1_of: &mut dyn FnMut(usize) -> usize,
    level2_of: &mut dyn FnMut(usize) -> usize,
    target_of: &mut dyn FnMut(usize) -> usize,
    leaf_call: &mut dyn FnMut(usize, i32) -> bool,
) -> bool {
    let mut r = predicate(value as usize);
    if r {
        let l = level1_of(node);
        if l != 0 {
            let l2 = level2_of(l);
            if l2 != 0 {
                let t = target_of(l2);
                if t != 0 {
                    r = leaf_call(t, value);
                }
            }
        }
    }
    r
}

/// When the child pointer and its flag field are both set, fill a
/// 0x34-byte buffer from the child and pass it to the follower call.
pub fn tree_node_guarded_fill(
    child: usize,
    child_flag: i32,
    fill: &mut dyn FnMut(usize, &mut [u8; 0x34]),
    follow: &mut dyn FnMut(&[u8; 0x34]),
) {
    if child != 0 && child_flag != 0 {
        let mut buffer = [0u8; 0x34];
        fill(child, &mut buffer);
        follow(&buffer);
    }
}

/// Version-gated link: streams at version 0x15 or newer take the
/// new path; older streams take the legacy collision link.
pub fn legacy_link_dispatch(
    version: u32,
    new_path: &mut dyn FnMut(),
    legacy_path: &mut dyn FnMut(),
) {
    if version >= 0x15 {
        new_path();
    } else {
        legacy_path();
    }
}

/// A temp-effect geometry object being destroyed: frees the
/// pointer at offset 0x14, then asks the global renderer (when
/// present) to purge this skin instance.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct TempEffectGeometry {
    pub table: usize,
    pub ref_count: u32,
    pub pointer_0x08: usize,
    pub pointer_0x0c: usize,
    pub field_0x10: i32,
    pub pointer_0x14: usize,
}

impl TempEffectGeometry {
    pub fn destroy(
        &mut self,
        renderer: usize,
        free_pointer: &mut dyn FnMut(usize),
        purge: &mut dyn FnMut(usize, usize),
    ) {
        free_pointer(self.pointer_0x14);
        if renderer != 0 {
            purge(renderer, self as *mut Self as usize);
        }
    }
}

/// Calls the per-element function on every element of the range.
pub fn range_apply(first: usize, last: usize, value: i32, apply: &mut dyn FnMut(usize, i32)) {
    let mut current = first;
    while current != last {
        apply(current, value);
        current += 1;
    }
}

/// Packed additional-geometry equality: the base comparison must
/// pass and both the shader declaration index and the unknown value
/// must match.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PackedGeometryFields {
    pub shader_declaration_index: u32,
    pub unknown_value: u32,
}

pub fn packed_geometry_equal(
    this: &PackedGeometryFields,
    other: &PackedGeometryFields,
    base_equal: &mut dyn FnMut() -> bool,
) -> bool {
    if base_equal()
        && this.shader_declaration_index == other.shader_declaration_index
        && this.unknown_value == other.unknown_value
    {
        return true;
    }
    false
}

/// The file-system handler slots: an existence predicate and a
/// file factory, each replaceable.
pub type ExistsHandler = fn(usize, i32) -> bool;
pub type CreateHandler = fn(usize, i32, u32) -> usize;

/// The default existence check: builds a short-lived access object
/// and reports its good flag.
pub fn default_file_exists(name: usize, mode: i32, probe: &mut dyn FnMut(usize, i32, i32) -> bool) -> bool {
    probe(name, mode, 0)
}

/// Installs the existence handler: the default is installed first,
/// then replaced when a handler is supplied.
pub fn install_exists_handler(slot: &mut usize, default: usize, handler: usize) {
    *slot = default;
    if handler != 0 {
        *slot = handler;
    }
}

/// Installs the factory handler the same way.
pub fn install_create_handler(slot: &mut usize, default: usize, replacement: usize) {
    *slot = default;
    if replacement != 0 {
        *slot = replacement;
    }
}

/// Calls through the installed existence handler slot.
pub fn file_open_forward(handler: ExistsHandler, name: usize, mode: i32) -> bool {
    handler(name, mode)
}

/// Relative seek: forwards the distance with the shared origin
/// constant to the seek implementation.
pub fn relative_seek(distance: i32, origin: i32, seek_from: &mut dyn FnMut(i32, i32)) {
    seek_from(distance, origin);
}

/// The default file factory: allocates 0x30 bytes from the global
/// allocator and constructs the file in place, or returns null.
pub fn default_create_file(
    filename: usize,
    mode: i32,
    buffer_size: u32,
    allocate: &mut dyn FnMut(u32) -> usize,
    construct: &mut dyn FnMut(usize, usize, i32, u32) -> usize,
) -> usize {
    let storage = allocate(0x30);
    if storage != 0 {
        return construct(storage, filename, mode, buffer_size);
    }
    0
}

/// Forwards to the wavelet sampling worker with an inserted zero
/// argument.
pub fn wavelet_sample_forward(
    object: usize,
    time: f32,
    second: i32,
    fourth: i32,
    fifth: i32,
    worker: &mut dyn FnMut(usize, f32, i32, i32, i32, i32),
) {
    worker(object, time, 0, second, fourth, fifth);
}

/// The wavelet byte-decode formula.
pub fn wavelet_decode(value: i32, bytes: &[u8]) -> i32 {
    let x = bytes[1] as i32;
    let y = bytes[0] as i32;
    ((value - x) * y + 7) / 8 + x * 4
}

/// Forwards the four skeleton-utils arguments to the local-frame
/// computation, with the shared root pointer inserted in the
/// middle.
pub fn skeleton_local_frames_forward(
    count: usize,
    parents: usize,
    root: usize,
    world: usize,
    local_out: usize,
    compute: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    compute(count, parents, root, world, local_out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_size_levels() {
        let mut cache = 0;
        assert_eq!(distant_tree_block_size(&mut cache, 1), 40);
        let mut cache2 = 0;
        assert_eq!(distant_tree_block_size(&mut cache2, 2), 114);
    }

    #[test]
    fn decode_formula() {
        assert_eq!(wavelet_decode(10, &[2, 3]), ((10 - 3) * 2 + 7) / 8 + 12);
    }

    #[test]
    fn install_overrides_default() {
        let mut slot = 0;
        install_exists_handler(&mut slot, 11, 0);
        assert_eq!(slot, 11);
        install_exists_handler(&mut slot, 11, 22);
        assert_eq!(slot, 22);
    }
}

impl Default for EventState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for NavmeshObstacle {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
