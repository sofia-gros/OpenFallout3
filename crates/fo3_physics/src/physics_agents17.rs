//! World-util, MOPP mediator, TOI manager and utility small
//! bodies.

/// The sector job counters at offsets 0x18 and 0x1c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SectorJobCounters {
    pub pad_0x00: [u8; 0x18],
    pub counter: i32,
    pub value: i32,
}

impl SectorJobCounters {
    pub fn update_constraint(&mut self, v: i32) {
        self.counter += 1;
        self.value = v;
    }

    pub fn release_constraint(&mut self, a: i32) {
        self.counter -= 1;
        self.value = a;
    }
}

/// Computes the sub-result with 0x20, then calls the worker with
/// it and this object's zeroth element.
pub fn aabb_tree_world_build(
    object: usize,
    sub_call: &mut dyn FnMut(usize, i32) -> i32,
    get_first: &mut dyn FnMut(usize, i32) -> usize,
    worker: &mut dyn FnMut(i32, usize),
) {
    let r = sub_call(object, 0x20);
    worker(r, get_first(object, 0));
}

/// The selector target offset: type 4 selects +0x30, anything else
/// +0x20.
pub fn selector_target_offset(p: usize, first_word: i32) -> usize {
    if first_word == 4 {
        return p + 0x30;
    }
    p + 0x20
}

/// Runs both world-operation passes with the same arguments.
pub fn world_operation_pair(first: i32, second: i32, pass_a: &mut dyn FnMut(i32, i32), pass_b: &mut dyn FnMut(i32, i32)) {
    pass_a(first, second);
    pass_b(first, second);
}

/// When the context flag at 0x118 is set, notify the targets; the
/// record is always detached.
pub fn world_operation_detach(
    flag_0x118: i32,
    context: usize,
    record: usize,
    notify: &mut dyn FnMut(usize, usize),
    detach: &mut dyn FnMut(usize),
) {
    if flag_0x118 != 0 {
        notify(context, record);
    }
    detach(record);
}

/// Returns the first word when value + 1 equals the word at
/// offset 8, else 0x200.
pub fn world_operation_lookup(first_word: i32, word_0x08: i32, value: i32) -> i32 {
    if value + 1 == word_0x08 {
        return first_word;
    }
    0x200
}

/// The MOPP cached-shape mediator destructor body: the extra
/// field is zeroed.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MoppMediatorState {
    pub extra: i32,
}

impl MoppMediatorState {
    pub fn destroy(&mut self) {
        self.extra = 0;
    }
}

/// Zeroes the pointed int and returns 1.
pub fn init_int_to_zero(value: &mut i32) -> i32 {
    *value = 0;
    1
}

/// Reads the int field at offset 4 into the output and returns 1.
pub fn read_int_field(bytes: &[u8], out: &mut i32) -> i32 {
    *out = i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    1
}

/// The mediator construction: the source is observed and the item
/// count is read from it.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MediatorState {
    pub observed_source: usize,
    pub item_count: u32,
}

pub fn new_mediator(source: usize, get_count: &mut dyn FnMut(usize) -> u32) -> MediatorState {
    MediatorState { observed_source: source, item_count: get_count(source) }
}

/// Solves with a fresh local solver object.
pub fn solve_with_solver(a: usize, b: usize, c: usize, make_solver: &mut dyn FnMut() -> usize, solve: &mut dyn FnMut(usize, usize, usize, usize)) {
    let solver = make_solver();
    solve(solver, a, b, c);
}

/// The default TOI resource manager construction: the byte at
/// offset 6 is 1, the table is installed, and the field at 0x0c
/// is 0x20000.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ToiResourceManagerState {
    pub table: usize,
    pub pad_0x04: [u8; 0x02],
    pub flag_0x06: u8,
    pub pad_0x07: [u8; 0x05],
    pub field_0x0c: i32,
}

pub fn toi_manager_table_address() -> usize {
    static TABLE: u8 = 0;
    &TABLE as *const u8 as usize
}

pub fn new_toi_resource_manager() -> ToiResourceManagerState {
    ToiResourceManagerState {
        table: toi_manager_table_address(),
        flag_0x06: 1,
        field_0x0c: 0x20000,
        ..Default::default()
    }
}

/// The TOI manager teardown calls: slot 0x18 with the shared
/// argument address, then slot 0x1c.
pub fn toi_manager_teardown(
    object: usize,
    shared_arg: usize,
    call_with_arg: &mut dyn FnMut(usize, usize),
    call_plain: &mut dyn FnMut(usize),
) {
    call_with_arg(object, shared_arg);
    call_plain(object);
}

/// The mouse-spring removal: the entity-removed callback runs,
/// then the word at offset 0x18 is zeroed.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MouseSpringState {
    pub pad_0x00: [u8; 0x18],
    pub field_0x18: i32,
}

impl MouseSpringState {
    pub fn remove(&mut self, value: i32, callback: &mut dyn FnMut(i32)) {
        callback(value);
        self.field_0x18 = 0;
    }
}

/// The spring action construction: the memset range begins and
/// ends at the same field, so the guard never fires.
pub fn spring_action_construct(field: usize, memset: &mut dyn FnMut(usize, i32, usize)) {
    let begin = field;
    let end = field;
    if begin < end {
        memset(begin, 0, end - begin);
    }
}

/// Notifies the listeners in reverse order.
pub fn reverse_notify(listeners: &[usize], first: usize, second: usize, notify: &mut dyn FnMut(usize, usize, usize)) {
    let mut index = listeners.len() as i32 - 1;
    while index >= 0 {
        notify(listeners[index as usize], first, second);
        index -= 1;
    }
}

/// The chain-util search: forwards the three arguments plus a
/// trailing 1 to the target and returns its result.
pub fn chain_search_call(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    let result = target(arg0 as i32, arg1 as i32, arg2 as i32, 1);
    result as i32
}

/// The disable-entity filter registration: with an entity present,
/// run the helper on it, then register this filter on the entity.
pub fn disable_entity_register(entity: usize, filter: usize, helper: &mut dyn FnMut(usize), register: &mut dyn FnMut(usize, usize)) {
    if entity != 0 {
        helper(entity);
        register(entity, filter);
    }
}

/// Combines the input's filter info with the container's info for
/// the key through the shared predicate.
pub fn group_filter_raycast(
    input_info: u32,
    container: usize,
    key: i32,
    get_info: &mut dyn FnMut(usize, i32) -> u32,
    predicate: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_b = get_info(container, key);
    predicate(input_info, info_b)
}

/// Combines both containers' filter infos through the predicate.
pub fn group_filter_pair(
    container_a: usize,
    key_a: u32,
    container_b: usize,
    key_b: u32,
    get_info: &mut dyn FnMut(usize, u32) -> u32,
    predicate: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let info_a = get_info(container_a, key_a);
    let info_b = get_info(container_b, key_b);
    predicate(info_a, info_b)
}

/// The inertia output fill: the vector part is zeroed first, then
/// the product and the sum are stored.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct InertiaBasisOut {
    pub field_0x00: f32,
    pub field_0x04: f32,
    pub pad_0x08: [u8; 0x08],
    pub vector_0x10: [f32; 4],
}

pub fn inertia_basis_fill(out: &mut InertiaBasisOut, a: f32, b: f32) {
    out.vector_0x10 = [0.0; 4];
    out.field_0x00 = a * b;
    out.field_0x04 = a + b;
}

/// Scales the source value and forwards it with the source and
/// the destination.
pub fn inertia_scale_forward(source: &f32, scale: f32, destination: usize, forward: &mut dyn FnMut(usize, f32, usize)) {
    let result = *source * scale;
    forward(source as *const f32 as usize, result, destination);
}

/// Placement-constructs the entry in the supplied storage and
/// returns it.
pub fn placement_construct_entry(storage: usize, construct: &mut dyn FnMut(usize)) -> usize {
    construct(storage);
    storage
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_update() {
        let mut c = SectorJobCounters::default();
        c.update_constraint(5);
        assert_eq!((c.counter, c.value), (1, 5));
        c.release_constraint(7);
        assert_eq!((c.counter, c.value), (0, 7));
    }

    #[test]
    fn selector_offsets() {
        assert_eq!(selector_target_offset(0x100, 4), 0x130);
        assert_eq!(selector_target_offset(0x100, 2), 0x120);
    }
}
