//! Broadphase bit operations, filter-list lifetime bodies,
//! shape getters and misc small bodies from the residual pool.
//! Callees that are separate work rows are reached through
//! seam closures; guards, argument order and store order
//! follow the original bodies element for element.

// ----------------------------------------------------------------
// List agent3 factory entry.

/// Placeholder identity for the list-agent3 type-name global
/// the factory passes to the registration call. Only its
/// identity is handed over, exactly as the original passes the
/// global's address.
static LIST_AGENT3_TYPE_NAME: u32 = 0;

/// List-agent3 factory: registers the type name on the object
/// through its slot-0x18 method, calls the worker with the
/// second and third arguments and the object's address, and
/// returns the object's slot-0x1c result.
pub fn list_agent3_factory(
    _a1: i32,
    a2: i32,
    a3: i32,
    object_address: usize,
    register_name: &mut dyn FnMut(usize),
    worker: &mut dyn FnMut(i32, i32, usize),
    slot1c: &mut dyn FnMut() -> u32,
) -> u32 {
    register_name(&LIST_AGENT3_TYPE_NAME as *const u32 as usize);
    worker(a2, a3, object_address);
    slot1c()
}

// ----------------------------------------------------------------
// Agent 1N machine.

/// Placeholder identity for the process-entry-pair callback
/// the machine entry passes to its worker. Only its identity
/// is handed over, exactly as the original passes the
/// function's address.
pub fn agent_machine_process_entry_pair(_a: i32, _b: i32) {}

/// Agent-machine pair entry: calls its worker with the two
/// arguments in (b, a) order — the entry's own parameters
/// arrive as (b, a) — and the process-entry-pair callback
/// identity.
pub fn agent_machine_pair_entry(
    b: i32,
    a: i32,
    worker: &mut dyn FnMut(i32, i32, usize),
) {
    worker(b, a, agent_machine_process_entry_pair as usize);
}

// ----------------------------------------------------------------
// Agent machine util.

/// Machine-util dispatch: when the third argument is null it
/// is first replaced by the result of the slot-0x250 call on
/// the object (through the seam); then the second member's
/// worker is called with all three arguments and its result
/// returned.
pub fn agent_machine_dispatch(
    a1: i32,
    a2: f32,
    a3: usize,
    slot250: &mut dyn FnMut() -> usize,
    worker: &mut dyn FnMut(i32, f32, usize) -> i32,
) -> i32 {
    let a3 = if a3 == 0 { slot250() } else { a3 };
    worker(a1, a2, a3)
}

// ----------------------------------------------------------------
// 3-axis sweep bit operations and entry thunk.

/// Tests one bit of the broadphase bit array: builds the mask
/// `1 << (index & 31)` and returns the masked word
/// `bits[index >> 5]`. The self pointer is never read.
pub fn axis_sweep_test_bit(_self: usize, index: i32, bits: &[u32]) -> i32 {
    let mask = 1u32 << (index & 31);
    (mask & bits[(index >> 5) as usize]) as i32
}

/// Clears one bit of the broadphase bit array: the word
/// `bits[index >> 5]` is ANDed with the complement of
/// `1 << (index & 0x1f)`.
pub fn axis_sweep_clear_bit(index: i32, bits: &mut [u32]) {
    let mask = 1u32 << (index & 0x1f);
    let w = (index >> 5) as usize;
    bits[w] &= !mask;
}

/// Broadphase owner state proven by the entry thunk: the
/// entry-array base word at offset 0xa0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AxisSweepOwner {
    _pad_0x00: [u8; 0xa0],
    /// Entry-array base address word at offset 0xa0.
    pub entry_base: usize,
}

/// Handle record proven by the entry thunk: its first word is
/// the entry index.
#[derive(Debug, Clone, Copy, Default)]
pub struct AxisSweepHandle {
    /// Entry index word at offset 0.
    pub index: i32,
}

/// Sweep entry thunk: calls the worker with the object's own
/// address, the handle's address, and the entry address — the
/// entry base advanced by the handle's index at the 16-byte
/// entry stride.
pub fn axis_sweep_entry_thunk(
    owner: &AxisSweepOwner,
    owner_address: usize,
    handle: &AxisSweepHandle,
    handle_address: usize,
    worker: &mut dyn FnMut(usize, usize, usize),
) {
    worker(
        owner_address,
        handle_address,
        owner.entry_base + (handle.index as usize) * 16,
    );
}

// ----------------------------------------------------------------
// Collision dispatcher.

/// Dispatcher quality-info forward: calls the dispatcher
/// member's init-quality-info step with the source record
/// (carried by address).
pub fn dispatcher_init_quality_info(src: usize, init: &mut dyn FnMut(usize)) {
    init(src);
}

// ----------------------------------------------------------------
// Group filter should-collide forwards.

/// Group-filter argument record, first form: the word at
/// offset 0x24 is read by the forward.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GroupFilterArgWide {
    _pad_0x00: [u8; 0x24],
    /// Word at offset 0x24.
    pub word_0x24: i32,
}

/// Group-filter argument record, narrow form: the word at
/// offset 0x1c is read by the forwards.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GroupFilterArgNarrow {
    _pad_0x00: [u8; 0x1c],
    /// Word at offset 0x1c.
    pub word_0x1c: i32,
}

/// Group-filter forward, wide form: on the outer object 0x14
/// bytes before this one, calls should-collide with the value
/// pointer, the first argument's word at 0x24 and the second
/// argument's word at 0x1c; then returns the value pointer
/// unchanged.
pub fn group_filter_should_collide_wide<'a>(
    outer_address: usize,
    value: &'a mut i32,
    arg1: &GroupFilterArgWide,
    arg2: &GroupFilterArgNarrow,
    should_collide: &mut dyn FnMut(usize, usize, i32, i32),
) -> &'a mut i32 {
    should_collide(
        outer_address,
        value as *mut i32 as usize,
        arg1.word_0x24,
        arg2.word_0x1c,
    );
    value
}

/// Group-filter forward, narrow form: on the outer object 8
/// bytes before this one, calls should-collide with the value
/// pointer and both arguments' words at 0x1c; then returns the
/// value pointer unchanged.
pub fn group_filter_should_collide_narrow<'a>(
    outer_address: usize,
    value: &'a mut i32,
    first: &GroupFilterArgNarrow,
    second: &GroupFilterArgNarrow,
    should_collide: &mut dyn FnMut(usize, usize, i32, i32),
) -> &'a mut i32 {
    should_collide(
        outer_address,
        value as *mut i32 as usize,
        first.word_0x1c,
        second.word_0x1c,
    );
    value
}

// ----------------------------------------------------------------
// Collision filter list lifetime.

/// One filter reference in a filter list: its size/flags word
/// and its reference count.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterRef {
    /// Size/flags word; nonzero means the reference is counted.
    pub size_flags: i32,
    /// Reference count, incremented by the copy constructor.
    pub references: i32,
}

/// Filter list built by the copy constructor: the type word is
/// set to 3, the array is assigned from the source, and every
/// element whose size/flags word is nonzero gets its
/// reference count incremented, in index order.
#[derive(Debug, Clone, Default)]
pub struct CollisionFilterList {
    /// Type word: 3 for this list class.
    pub filter_type: i32,
    /// The filter references, in list order.
    pub filters: Vec<FilterRef>,
}

/// Copy-constructs a filter list: sets the type word to 3,
/// assigns the array from the source through the assign seam,
/// then walks the elements in order incrementing the reference
/// count of each element whose size/flags word is nonzero.
pub fn copy_collision_filter_list(
    source: &[FilterRef],
    assign: &dyn Fn(&[FilterRef]) -> Vec<FilterRef>,
) -> CollisionFilterList {
    let mut list = CollisionFilterList {
        filter_type: 3,
        filters: assign(source),
    };
    for r in &mut list.filters {
        if r.size_flags != 0 {
            r.references += 1;
        }
    }
    list
}

/// Filter-list array state after the default constructor: the
/// data pointer is 0, the size is 0 and the
/// capacity-and-flags word is 0x80000000. The constructor body
/// itself is empty; all of this is member initialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilterListArray {
    /// Data pointer: 0.
    pub data: usize,
    /// Element count: 0.
    pub size: i32,
    /// Capacity-and-flags word: 0x80000000.
    pub capacity_and_flags: u32,
}

impl Default for FilterListArray {
    fn default() -> Self {
        Self {
            data: 0,
            size: 0,
            capacity_and_flags: 0x8000_0000,
        }
    }
}

/// Releases every filter in the list in index order, calling
/// each filter's remove-reference step.
pub fn filter_list_release_all(filters: &mut [&mut dyn FnMut()]) {
    for remove_reference in filters {
        remove_reference();
    }
}

// ----------------------------------------------------------------
// Point collector sort gate.

/// Sortable array state proven by the sort body: the data
/// address and the element count.
#[derive(Debug, Clone, Copy, Default)]
pub struct SortableArrayState {
    /// Address of the element array.
    pub data_address: usize,
    /// Number of elements.
    pub length: i32,
}

/// Sort gate: only when the array holds more than one element,
/// calls the sort worker with the data address, 0, the last
/// index (length - 1) and a freshly default-constructed byte
/// tag (modeled as the zero byte).
pub fn sortable_array_sort(state: &SortableArrayState, sort: &mut dyn FnMut(usize, i32, i32, u8)) {
    if state.length > 1 {
        sort(state.data_address, 0, state.length - 1, 0);
    }
}

// ----------------------------------------------------------------
// List shape getter.

/// List-shape element getter: reads the shape-array pointer
/// stored 8 bytes into the object, then returns the pointer
/// stored at `index * 16` bytes into that array. The buffer
/// argument is never read. Pointer reads go through the read
/// seam.
pub fn list_shape_element(
    object_address: usize,
    index: i32,
    _buffer: usize,
    read_pointer: &dyn Fn(usize) -> usize,
) -> usize {
    let shapes = read_pointer(object_address + 8);
    read_pointer(shapes + ((index << 4) as usize))
}

// ----------------------------------------------------------------
// Simple mesh shape stores.

/// Simple-mesh state proven by the byte store: its stored byte
/// value.
#[derive(Debug, Clone, Copy, Default)]
pub struct SimpleMeshByte {
    /// The stored byte value.
    pub value: u8,
}

impl SimpleMeshByte {
    /// Stores the argument byte into the value.
    pub fn set_value(&mut self, arg: u8) {
        self.value = arg;
    }
}

/// Simple-mesh indexed store: reads the integer-array pointer
/// stored at offset 0x24 of the object, then stores the
/// 16-bit value at the integer slot `(index * 4 + 3)` of that
/// array — the store lands on the low halfword of that integer
/// (little-endian layout). The write goes through the write
/// seam with the computed byte address.
pub fn simple_mesh_indexed_store(
    object_address: usize,
    index: i32,
    value: u16,
    read_pointer: &dyn Fn(usize) -> usize,
    write_halfword: &mut dyn FnMut(usize, u16),
) {
    let array = read_pointer(object_address + 0x24);
    let slot = (index * 4 + 3) as usize;
    write_halfword(array + slot * 4, value);
}

// ----------------------------------------------------------------
// MOPP modifier temporary and constructor.

/// Temporary-object construction: a temporary record is
/// constructed, its init step is called with the three
/// arguments, and the temporary is destroyed at the end of the
/// scope. The init step is a separate work row, reached
/// through the seam.
pub fn construct_temporary_object(a1: i32, a2: i32, a3: i32, init: &mut dyn FnMut(i32, i32, i32)) {
    init(a1, a2, a3);
}

/// MOPP modifier state proven by the constructor body: the
/// value word at offset 0x0c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MoppModifierState {
    _pad_0x00: [u8; 0x0c],
    /// Value word at offset 0x0c.
    pub value_0x0c: usize,
}

impl MoppModifierState {
    /// Constructor shape: stores the context pointer into the
    /// word at 0x0c, calls the temporary-object construction
    /// with the two pointer arguments and this object's
    /// address, then stores 0 into the word at 0x0c.
    pub fn new_with_context(
        first: usize,
        second: usize,
        context: usize,
        object_address: usize,
        init: &mut dyn FnMut(i32, i32, i32),
    ) -> Self {
        let mut state = Self { value_0x0c: context, ..Default::default() };
        construct_temporary_object(first as i32, second as i32, object_address as i32, init);
        state.value_0x0c = 0;
        state
    }
}

// ----------------------------------------------------------------
// Box shape AABB.

/// Box shape state proven by the AABB body: the half extents
/// vector and the sphere radius.
#[derive(Debug, Clone, Copy, Default)]
pub struct BoxShapeState {
    /// Half extents vector.
    pub half_extents: [f32; 4],
    /// Sphere radius.
    pub sphere_radius: f32,
}

impl BoxShapeState {
    /// Computes the AABB through the seam: the transform, the
    /// half extents, the sphere radius plus the tolerance, and
    /// the output record, in that order.
    pub fn get_aabb(
        &self,
        transform: usize,
        tolerance: f32,
        out: usize,
        compute: &mut dyn FnMut(usize, [f32; 4], f32, usize),
    ) {
        compute(transform, self.half_extents, self.sphere_radius + tolerance, out);
    }
}

// ----------------------------------------------------------------
// Convex translate shape.

/// Calls the child object's slot-0x2c method (no arguments).
pub fn convex_translate_call_child(child: &mut dyn FnMut()) {
    child();
}

/// Placeholder identity for the attribute-table global the
/// attach body passes to its second call. Only its identity is
/// handed over, exactly as the original passes the global's
/// address.
static ATTACH_ATTRIBUTE_TABLE: u32 = 0;

/// Convex-translate attach: calls the object's slot-0x0c
/// method with the literal name "Child", this object's child
/// pointer and 0; then calls the register step with the object
/// and the attribute-table global's address. The second
/// argument of the entry is never read.
pub fn convex_translate_attach_child(
    object: usize,
    _unused: i32,
    child: usize,
    slot0c: &mut dyn FnMut(&str, usize, i32),
    register: &mut dyn FnMut(usize, usize),
) {
    slot0c("Child", child, 0);
    register(object, &ATTACH_ATTRIBUTE_TABLE as *const u32 as usize);
}

// ----------------------------------------------------------------
// Convex vertices connectivity.

/// Connectivity state proven by the clear body: the element
/// counts of the vertex-index array and the
/// vertices-per-face array.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConnectivityCounts {
    /// Vertex-index array element count.
    pub vertex_index_count: i32,
    /// Vertices-per-face array element count.
    pub vertices_per_face_count: i32,
}

impl ConnectivityCounts {
    /// Sets both element counts to 0, vertex indices first.
    pub fn clear(&mut self) {
        self.vertex_index_count = 0;
        self.vertices_per_face_count = 0;
    }
}

// ----------------------------------------------------------------
// Triangle shape welding info.

/// Extracts one edge's welding info: shifts the welding-info
/// word right by `edge * 5` bits and masks with 31.
pub fn triangle_welding_info(welding_info: u16, edge: i32) -> i32 {
    let shift = (edge * 5) as u32;
    ((welding_info >> shift) & 31) as i32
}

// ----------------------------------------------------------------
// Convex-list shape key walk.

/// Convex-list shape state proven by the key body: the count
/// word at offset 0x34.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConvexListShapeKeys {
    _pad_0x00: [u8; 0x34],
    /// Count word at offset 0x34.
    pub count: i32,
}

impl ConvexListShapeKeys {
    /// Returns the next key: the key incremented by one, or -1
    /// when the incremented key reaches the count.
    pub fn next_key(&self, key: i32) -> i32 {
        let mut key = key;
        key += 1;
        if key >= self.count {
            key = -1;
        }
        key
    }
}

// ----------------------------------------------------------------
// Convex-piece mesh / shape.

/// Explicit destructor call: calls the object's destructor
/// step once. The destructor body is a separate work row,
/// reached through the seam.
pub fn convex_piece_run_destructor(destructor: &mut dyn FnMut()) {
    destructor();
}

/// Convex-piece owner state proven by the dispatch body: the
/// item table the dispatch indexes.
#[derive(Debug, Clone, Default)]
pub struct ConvexPieceItems {
    /// Item words, indexed by the dispatch argument.
    pub items: Vec<i32>,
}

impl ConvexPieceItems {
    /// Dispatches to the inner runner with the item at
    /// `index` and the value, in that order.
    pub fn dispatch_to_inner(&self, index: i32, value: i32, run: &mut dyn FnMut(i32, i32)) {
        run(self.items[index as usize], value);
    }
}

/// Convex-piece shape state proven by the next-index body: its
/// capacity.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConvexPieceCapacity {
    /// The capacity the next index is compared against.
    pub capacity: i32,
}

impl ConvexPieceCapacity {
    /// Returns `index + 1` when that is below the capacity,
    /// otherwise -1.
    pub fn next_index(&self, index: i32) -> i32 {
        let next = index + 1;
        if next < self.capacity {
            return next;
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_ops() {
        let bits = [0b1010u32, 0];
        assert_eq!(axis_sweep_test_bit(0, 1, &bits), 0b10);
        assert_eq!(axis_sweep_test_bit(0, 0, &bits), 0);
        let mut b = [0xffu32];
        axis_sweep_clear_bit(3, &mut b);
        assert_eq!(b[0], 0xf7);
    }

    #[test]
    fn filter_list_copy_counts_refs() {
        let src = [
            FilterRef { size_flags: 1, references: 10 },
            FilterRef { size_flags: 0, references: 20 },
        ];
        let list = copy_collision_filter_list(&src, &|s| s.to_vec());
        assert_eq!(list.filter_type, 3);
        assert_eq!(list.filters[0].references, 11);
        assert_eq!(list.filters[1].references, 20);
    }

    #[test]
    fn welding_and_keys() {
        assert_eq!(triangle_welding_info(0b11111_00000, 1), 31);
        let keys = ConvexListShapeKeys { count: 3, ..Default::default() };
        assert_eq!(keys.next_key(1), 2);
        assert_eq!(keys.next_key(2), -1);
        let cap = ConvexPieceCapacity { capacity: 4 };
        assert_eq!(cap.next_index(2), 3);
        assert_eq!(cap.next_index(3), -1);
    }

    #[test]
    fn mopp_ctor_sequence() {
        let mut seen = Vec::new();
        let mut init = |a: i32, b: i32, c: i32| seen.push((a, b, c));
        let state = MoppModifierState::new_with_context(1, 2, 0x999, 0x500, &mut init);
        assert_eq!(seen, [(1, 2, 0x500)]);
        assert_eq!(state.value_0x0c, 0);
    }
}

impl Default for AxisSweepOwner {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for GroupFilterArgWide {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for ConvexListShapeKeys {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
