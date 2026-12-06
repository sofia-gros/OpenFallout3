//! World-operation, MOPP mediator, action and utility bodies
//! from the residual pool. Callees that are separate work rows
//! are reached through seam closures; guards, argument order
//! and store order follow the original bodies element for
//! element.

// ----------------------------------------------------------------
// CPU agent sector job counters.

/// Sector job state proven by the counter bodies: the count
/// word at offset 0x18 and the value word at offset 0x1c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SectorJobCounters {
    _pad_0x00: [u8; 0x18],
    /// Count word at offset 0x18.
    pub count: i32,
    /// Value word at offset 0x1c.
    pub value: i32,
}

impl SectorJobCounters {
    /// Increments the count word by one, then stores the
    /// argument into the value word.
    pub fn update_constraint(&mut self, v: i32) {
        self.count = self.count.wrapping_add(1);
        self.value = v;
    }

    /// Decrements the count word by one, then stores the
    /// argument into the value word.
    pub fn release_constraint(&mut self, a: i32) {
        self.count = self.count.wrapping_sub(1);
        self.value = a;
    }
}

// ----------------------------------------------------------------
// AABB tree world manager.

/// AABB manager forward: asks the sub-object for a record with
/// the constant 0x20, then calls the worker with that result
/// and the manager's own get result for (self, 0), in that
/// order.
pub fn aabb_tree_manager_forward(
    object_address: usize,
    sub_method: &mut dyn FnMut(i32) -> i32,
    get: &mut dyn FnMut(usize, i32) -> i32,
    worker: &mut dyn FnMut(i32, i32),
) {
    let r = sub_method(0x20);
    worker(r, get(object_address, 0));
}

// ----------------------------------------------------------------
// World agent / operation util.

/// Selector target proven by the offset body: its first word
/// selects the offset.
#[derive(Debug, Clone, Copy, Default)]
pub struct SelectorTarget {
    /// Selector word at offset 0.
    pub word_0x00: i32,
}

/// Returns the target's address plus 0x30 when its first word
/// equals 4, otherwise its address plus 0x20.
pub fn selector_target_offset_address(target: &SelectorTarget, target_address: usize) -> usize {
    if target.word_0x00 == 4 {
        target_address + 0x30
    } else {
        target_address + 0x20
    }
}

/// World operation pair: calls the first worker with both
/// arguments, then the second worker with both arguments.
pub fn world_operation_pair(
    first_arg: i32,
    second_arg: i32,
    first_worker: &mut dyn FnMut(i32, i32),
    second_worker: &mut dyn FnMut(i32, i32),
) {
    first_worker(first_arg, second_arg);
    second_worker(first_arg, second_arg);
}

/// World operation context proven by the detach body: the
/// target-list pointer at offset 0x118.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WorldOperationContext {
    _pad_0x00: [u8; 0x118],
    /// Target-list pointer at offset 0x118; zero means none.
    pub targets: usize,
}

/// World operation detach: when the context has a target
/// list, notifies the targets with the context and the record;
/// then always detaches the record.
pub fn world_operation_detach(
    context: &WorldOperationContext,
    context_address: usize,
    record: usize,
    notify: &mut dyn FnMut(usize, usize),
    detach: &mut dyn FnMut(usize),
) {
    if context.targets != 0 {
        notify(context_address, record);
    }
    detach(record);
}

/// World operation state proven by the lookup body: the words
/// at offsets 0 and 8.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldOperationLookup {
    /// Word at offset 0.
    pub word_0x00: i32,
    _pad_0x04: [u8; 4],
    /// Word at offset 8.
    pub word_0x08: i32,
}

impl WorldOperationLookup {
    /// Returns the word at offset 0 when `value + 1` equals the
    /// word at offset 8; otherwise returns 0x200.
    pub fn lookup(&self, value: i32) -> i32 {
        if value.wrapping_add(1) == self.word_0x08 {
            return self.word_0x00;
        }
        0x200
    }
}

// ----------------------------------------------------------------
// MOPP cached-shape mediator.

/// Cached-shape mediator state proven by the destructor body:
/// its extra word.
#[derive(Debug, Clone, Copy, Default)]
pub struct CachedShapeMediator {
    /// Extra word, cleared by the destructor body.
    pub extra: i32,
}

impl CachedShapeMediator {
    /// Destructor body: stores 0 into the extra word.
    pub fn run_destructor_body(&mut self) {
        self.extra = 0;
    }
}

/// Stores 0 into the pointed-to integer and returns 1. The
/// first argument is never read.
pub fn mopp_init_int_to_zero(_unused: i32, value: &mut i32) -> i32 {
    *value = 0;
    1
}

/// Cached-shape mediator built by the constructor body: the
/// observed-source member is initialized from the argument,
/// then the item count is set from the source's count query.
#[derive(Debug, Clone, Copy, Default)]
pub struct ObservedSourceMediator {
    /// The observed source pointer.
    pub observed_source: usize,
    /// Item count read from the source.
    pub item_count: u32,
}

/// Constructs the mediator: stores the source pointer, then
/// queries the source's count through the seam and stores it.
pub fn new_observed_source_mediator(
    source: usize,
    get_count: &mut dyn FnMut(usize) -> u32,
) -> ObservedSourceMediator {
    ObservedSourceMediator {
        observed_source: source,
        item_count: get_count(source),
    }
}

/// Reads the integer field 4 bytes into the record into the
/// output and returns 1. The field read goes through the read
/// seam.
pub fn mopp_read_int_field(record: usize, out: &mut i32, read_word: &dyn Fn(usize) -> i32) -> i32 {
    *out = read_word(record + 4);
    1
}

// ----------------------------------------------------------------
// MOPP virtual machine solve.

/// Solve-with-solver: a local solver record is constructed and
/// its solve step is called with the three arguments, in
/// order. The solver is a separate work row, reached through
/// the seam.
pub fn mopp_solve_with_solver(a: usize, b: usize, c: usize, solve: &mut dyn FnMut(usize, usize, usize)) {
    solve(a, b, c);
}

// ----------------------------------------------------------------
// Default TOI resource manager.

/// Placeholder identity for the TOI manager's method-table
/// global the constructor installs.
static TOI_MANAGER_TABLE: u32 = 0;

/// TOI resource manager built by the constructor body: the
/// byte at offset 6 is set to 1, the method-table word is set
/// to the table global's address, and the word at offset 0x0c
/// is set to 0x20000, in that order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToiResourceManager {
    /// Byte at offset 6: 1.
    pub byte_0x06: u8,
    /// Method-table word.
    pub method_table: usize,
    /// Word at offset 0x0c: 0x20000.
    pub field_0x0c: i32,
}

/// Constructs a TOI resource manager with its constructor
/// stores applied in order.
pub fn new_toi_resource_manager() -> ToiResourceManager {
    ToiResourceManager {
        byte_0x06: 1,
        method_table: &TOI_MANAGER_TABLE as *const u32 as usize,
        field_0x0c: 0x20000,
    }
}

/// Placeholder identity for the argument global the TOI
/// manager's cleanup passes to its first table call.
static TOI_CLEANUP_ARG: u32 = 0;

/// TOI manager cleanup: reads the function word 0x18 bytes
/// into the object's table and calls it with the object and
/// the cleanup-argument global's address; then reads the
/// function word 0x1c bytes into the table and calls it with
/// the object. The integer argument is never read. Table reads
/// go through the read seam; the calls go through the call
/// seams.
pub fn toi_manager_cleanup(
    object_address: usize,
    _unused: i32,
    read_word: &dyn Fn(usize) -> usize,
    call_with_arg: &mut dyn FnMut(usize, usize, usize),
    call_plain: &mut dyn FnMut(usize, usize),
) {
    let table = read_word(object_address);
    let first = read_word(table + 0x18);
    call_with_arg(first, object_address, &TOI_CLEANUP_ARG as *const u32 as usize);
    let second = read_word(table + 0x1c);
    call_plain(second, object_address);
}

// ----------------------------------------------------------------
// Mouse spring action.

/// Mouse-spring state proven by the method body: the word at
/// offset 0x18.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MouseSpringState {
    _pad_0x00: [u8; 0x18],
    /// Word at offset 0x18.
    pub word_0x18: i32,
}

impl MouseSpringState {
    /// Calls the entity-removed callback with the value, then
    /// stores 0 into the word at offset 0x18.
    pub fn method(&mut self, value: i32, entity_removed: &mut dyn FnMut(i32)) {
        entity_removed(value);
        self.word_0x18 = 0;
    }
}

// ----------------------------------------------------------------
// Spring action construction.

/// Spring action object: its zeroing range in the original is
/// the member block whose begin and end pointers are the same
/// address, so the constructor's guarded memset never runs.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpringAction {
    /// The member block the (empty) range covers.
    pub block: [u8; 16],
}

/// Constructs a spring action. The original computes begin
/// and end pointers that are equal (both point at the same
/// member), so the `begin < end` guard is false and no memory
/// is written.
pub fn new_spring_action() -> SpringAction {
    SpringAction::default()
}

// ----------------------------------------------------------------
// Character proxy reverse notify.

/// Reverse notify sweep: walks the listener array from its
/// last element down to its first and calls each listener's
/// notify step with the two arguments, in that order.
pub fn character_proxy_reverse_notify(
    listeners: &[usize],
    first: usize,
    second: usize,
    notify: &mut dyn FnMut(usize, usize, usize),
) {
    for index in (0..listeners.len()).rev() {
        notify(listeners[index], first, second);
    }
}

// ----------------------------------------------------------------
// Constraint chain util search.

/// Chain-util search query: calls the search target with the
/// three arguments (as signed words) and the constant 1, and
/// returns the target's result as a signed word.
pub fn chain_util_search_query(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    target(arg0 as i32, arg1 as i32, arg2 as i32, 1) as i32
}

// ----------------------------------------------------------------
// Disable-entity collision filter.

/// Disable-entity filter application: when the entity pointer
/// is non-null, calls the register step with the entity, then
/// calls the entity's attach step with this object's address.
pub fn disable_entity_apply(
    entity: usize,
    object_address: usize,
    register: &mut dyn FnMut(usize),
    attach: &mut dyn FnMut(usize, usize),
) {
    if entity != 0 {
        register(entity);
        attach(entity, object_address);
    }
}

// ----------------------------------------------------------------
// Group collision filter (deprecated h1 group).

/// Ray-cast input record proven by the filter body: its
/// filter-info word.
#[derive(Debug, Clone, Copy, Default)]
pub struct GroupFilterInput {
    /// The input's filter-info word.
    pub filter_info: u32,
}

/// Group filter ray query: asks the container for the filter
/// info of the key, then returns the combination of the
/// input's filter info and that info, in that order. The shape
/// argument is never read.
pub fn group_filter_ray_query(
    input: &GroupFilterInput,
    _shape: usize,
    container: usize,
    key: i32,
    get_filter_info: &mut dyn FnMut(usize, i32) -> u32,
    combine: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_b = get_filter_info(container, key);
    combine(input.filter_info, info_b)
}

/// Group filter pair query: asks the first container for the
/// filter info of the first key and the second container for
/// the filter info of the second key, then returns their
/// combination. The input and body arguments are never read.
pub fn group_filter_pair_query(
    _input: usize,
    _body_a: usize,
    _body_b: usize,
    container_a: usize,
    container_b: usize,
    key_a: u32,
    key_b: u32,
    get_filter_info: &mut dyn FnMut(usize, u32) -> u32,
    combine: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_a = get_filter_info(container_a, key_a);
    let info_b = get_filter_info(container_b, key_b);
    combine(info_a, info_b)
}

// ----------------------------------------------------------------
// Inertia tensor computer pieces.

/// Inertia output record proven by the basis body: the scalar
/// at offset 0, the scalar at offset 4 and the vector at
/// offset 0x10.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct InertiaBasisOut {
    /// Scalar at offset 0.
    pub scalar_0x00: f32,
    /// Scalar at offset 4.
    pub scalar_0x04: f32,
    _pad_0x08: [u8; 8],
    /// Vector at offset 0x10.
    pub vector_0x10: [f32; 4],
}

/// Inertia basis computation: zeroes the output vector first,
/// then stores `a * b` into the scalar at 0 and `a + b` into
/// the scalar at 4, in that order.
pub fn inertia_compute_basis(a: f32, b: f32, out: &mut InertiaBasisOut) {
    out.vector_0x10 = [0.0; 4];
    out.scalar_0x00 = a * b;
    out.scalar_0x04 = a + b;
}

/// Inertia scale forward: computes `*source * scale`, then
/// calls the worker with the source pointer, the result and
/// the destination, in that order.
pub fn inertia_scale_forward(
    source: &f32,
    source_address: usize,
    scale: f32,
    destination: usize,
    worker: &mut dyn FnMut(usize, f32, usize),
) {
    let result = *source * scale;
    worker(source_address, result, destination);
}

// ----------------------------------------------------------------
// Save-contact-points placement construction.

/// Contact entry record constructed in place by the placement
/// body; default construction zeroes it.
#[derive(Debug, Clone, Copy, Default)]
pub struct SaveContactEntry {
    /// Opaque entry words.
    pub words: [u32; 4],
}

/// Placement construction: default-constructs a contact entry
/// in the provided storage and returns the storage address.
/// The second argument is never read. The original asserts
/// the storage is non-null; the reference parameter carries
/// that guarantee here.
pub fn save_contact_placement_new(storage: &mut SaveContactEntry, _unused: usize) -> usize {
    *storage = SaveContactEntry::default();
    storage as *mut SaveContactEntry as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sector_counters() {
        let mut c = SectorJobCounters::default();
        c.update_constraint(7);
        assert_eq!((c.count, c.value), (1, 7));
        c.release_constraint(9);
        assert_eq!((c.count, c.value), (0, 9));
    }

    #[test]
    fn selector_offsets() {
        let t = SelectorTarget { word_0x00: 4 };
        assert_eq!(selector_target_offset_address(&t, 0x100), 0x130);
        let t2 = SelectorTarget { word_0x00: 1 };
        assert_eq!(selector_target_offset_address(&t2, 0x100), 0x120);
    }

    #[test]
    fn world_lookup() {
        let s = WorldOperationLookup { word_0x00: 55, word_0x08: 10, ..Default::default() };
        assert_eq!(s.lookup(9), 55);
        assert_eq!(s.lookup(8), 0x200);
    }

    #[test]
    fn inertia_basis() {
        let mut out = InertiaBasisOut::default();
        inertia_compute_basis(2.0, 3.0, &mut out);
        assert_eq!(out.scalar_0x00, 6.0);
        assert_eq!(out.scalar_0x04, 5.0);
        assert_eq!(out.vector_0x10, [0.0; 4]);
    }

    #[test]
    fn reverse_notify_order() {
        let mut order = Vec::new();
        let mut n = |l: usize, _: usize, _: usize| order.push(l);
        character_proxy_reverse_notify(&[10, 20, 30], 1, 2, &mut n);
        assert_eq!(order, [30, 20, 10]);
    }

    #[test]
    fn toi_ctor() {
        let m = new_toi_resource_manager();
        assert_eq!(m.byte_0x06, 1);
        assert_eq!(m.field_0x0c, 0x20000);
        assert_ne!(m.method_table, 0);
    }
}

impl Default for WorldOperationContext {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
