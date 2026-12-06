//! Broadphase bit operations, filter-list lifetime loops, group
//! filter containing-object forwards and misc shape helpers.

/// Tests one bit of the word array: mask from the low five bits of
/// the index, word from the index shifted by five.
pub fn bit_test(index: i32, bits: &[u32]) -> i32 {
    let mask = 1u32 << (index & 31);
    (mask & bits[(index >> 5) as usize]) as i32
}

/// Clears one bit of the word array.
pub fn bit_clear(index: i32, bits: &mut [u32]) {
    let mask = 1u32 << (index & 0x1f);
    let w = (index >> 5) as usize;
    bits[w] &= !mask;
}

/// The axis-sweep insertion thunk: the entry key is the owner's
/// word at 0xa0 plus the handle's first word, passed to the worker
/// with the owner and the handle.
pub fn axis_sweep_insert(owner: usize, owner_word_a0: i32, handle: usize, handle_word_0: i32, worker: &mut dyn FnMut(usize, usize, i32)) {
    worker(owner, handle, owner_word_a0 + handle_word_0);
}

/// Drops the unused first argument and forwards the rest to the
/// stream worker.
pub fn drop_unused_forward(
    _unused: i32,
    arg1: i32,
    f2: f32,
    f3: f32,
    arg4: i32,
    worker: &mut dyn FnMut(i32, f32, f32, i32),
) {
    worker(arg1, f2, f3, arg4);
}

/// The list-agent registration: installs the type name through
/// slot 0x18, registers with the worker, and returns slot 0x1c's
/// result.
pub fn list_agent_register(
    a2: i32,
    a3: i32,
    object: usize,
    type_name: usize,
    set_type: &mut dyn FnMut(usize, usize),
    register: &mut dyn FnMut(i32, i32, usize),
    finish: &mut dyn FnMut(usize) -> u32,
) -> u32 {
    set_type(object, type_name);
    register(a2, a3, object);
    finish(object)
}

/// Calls the pair processor with the entry-pair routine's address
/// as the third argument.
pub fn agent_machine_pair_call(b: i32, a: i32, process_pair: usize, worker: &mut dyn FnMut(i32, i32, usize)) {
    worker(b, a, process_pair);
}

/// When the third argument is null, fill it from the slot-0xfa
/// call on the first member; then return the second member's call.
pub fn machine_util_call(
    object: usize,
    member60: usize,
    member184: usize,
    a1: i32,
    a2: f32,
    a3: usize,
    fill: &mut dyn FnMut(usize, usize) -> usize,
    call: &mut dyn FnMut(usize, i32, f32, usize) -> i32,
) -> i32 {
    let mut a3 = a3;
    if a3 == 0 {
        a3 = fill(member60, object);
    }
    call(member184, a1, a2, a3)
}

/// Forwards the source to the dispatcher's quality-info init.
pub fn dispatcher_init_quality(object: usize, src: usize, init: &mut dyn FnMut(usize, usize)) {
    init(object, src);
}

/// Group-filter should-collide via the containing object at
/// this − 0x14: the two system values come from offsets 0x24 and
/// 0x1c of the arguments; the value pointer is returned unchanged.
pub fn group_filter_should_collide_wide(
    object: usize,
    value: usize,
    first_value_24: i32,
    second_value_1c: i32,
    should_collide: &mut dyn FnMut(usize, usize, i32, i32),
) -> usize {
    should_collide(object - 0x14, value, first_value_24, second_value_1c);
    value
}

/// The narrow variant: containing object at this − 8, both system
/// values from offset 0x1c.
pub fn group_filter_should_collide_narrow(
    object: usize,
    value: usize,
    first_value_1c: i32,
    second_value_1c: i32,
    should_collide: &mut dyn FnMut(usize, usize, i32, i32),
) -> usize {
    should_collide(object - 8, value, first_value_1c, second_value_1c);
    value
}

/// A filter reference entry: a size/flags word and a reference
/// count.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterRefEntry {
    pub size_flags: i32,
    pub references: i32,
}

/// The filter-list destructor body: remove a reference from every
/// entry in order.
pub fn filter_list_release_all(entries: &[usize], remove_reference: &mut dyn FnMut(usize)) {
    for entry in entries {
        remove_reference(*entry);
    }
}

/// The filter-list copy construction: type is set to 3, the array
/// is assigned, and every entry with a nonzero size/flags word
/// gains a reference.
pub fn filter_list_copy(
    entries: &mut [FilterRefEntry],
    assign: &mut dyn FnMut(),
    set_type: &mut dyn FnMut(i32),
) {
    set_type(3);
    assign();
    for entry in entries.iter_mut() {
        if entry.size_flags != 0 {
            entry.references += 1;
        }
    }
}

/// The filter-list default construction values: the array starts
/// empty with the capacity-and-flags word 0x80000000.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FilterArrayState {
    pub data: usize,
    pub size: i32,
    pub capacity_and_flags: u32,
}

impl Default for FilterArrayState {
    fn default() -> Self {
        Self { data: 0, size: 0, capacity_and_flags: 0x8000_0000 }
    }
}

/// Sorts the array when it holds more than one element, with a
/// fresh local tag.
pub fn sortable_array_sort(
    data: usize,
    length: i32,
    sort: &mut dyn FnMut(usize, i32, i32, u8),
) {
    let tag: u8 = 0;
    if length > 1 {
        sort(data, 0, length - 1, tag);
    }
}

/// Reads the shape pointer: the shapes array pointer is at offset
/// 8 and entries are sixteen bytes apart.
pub fn list_shape_at(shapes: usize, index: i32, read: &mut dyn FnMut(usize) -> usize) -> usize {
    read(shapes + ((index << 4) as usize))
}

/// A byte field store.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ByteField {
    pub value: u8,
}

impl ByteField {
    pub fn set_value(&mut self, arg: u8) {
        self.value = arg;
    }
}

/// Writes an unsigned short into the int array reached through
/// offset 0x24, at int index (index * 4 + 3).
pub fn simple_mesh_write_short(words: &mut [u16], index: i32, value: u16) {
    words[(index * 8 + 6) as usize] = value;
}

/// Constructs a temporary object and runs its three-argument
/// method on it.
pub fn construct_temporary(a1: i32, a2: i32, a3: i32, construct: &mut dyn FnMut(i32, i32, i32)) {
    construct(a1, a2, a3);
}

/// The MOPP modifier construction: the context is stored at offset
/// 0x0c, the temporary is constructed with the object itself as
/// third argument, and the field is cleared again.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MoppModifierState {
    pub pad_0x00: [u8; 0x0c],
    pub context_value: usize,
}

impl MoppModifierState {
    pub fn construct(
        &mut self,
        first: usize,
        second: usize,
        context: usize,
        construct_temp: &mut dyn FnMut(usize, usize, usize),
    ) {
        self.context_value = context;
        let this = self as *mut Self as usize;
        construct_temp(first, second, this);
        self.context_value = 0;
    }
}

/// Computes the box AABB from the transform, the half extents and
/// the sphere radius plus tolerance.
pub fn box_get_aabb(
    transform: usize,
    half_extents: usize,
    sphere_radius: f32,
    tolerance: f32,
    out: usize,
    compute: &mut dyn FnMut(usize, usize, f32, usize),
) {
    compute(transform, half_extents, sphere_radius + tolerance, out);
}

/// Calls the subobject's slot-0x2c method with no arguments.
pub fn subobject_slot2c(sub: usize, call: &mut dyn FnMut(usize)) {
    call(sub);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_ops() {
        let mut bits = [0u32; 2];
        bits[1] = 0b1000;
        assert_ne!(bit_test(35, &bits), 0);
        bit_clear(35, &mut bits);
        assert_eq!(bits[1], 0);
    }

    #[test]
    fn copy_increments_flagged() {
        let mut entries = [FilterRefEntry { size_flags: 1, references: 0 }, FilterRefEntry { size_flags: 0, references: 5 }];
        let mut assign = || {};
        let mut set_type = |_: i32| {};
        filter_list_copy(&mut entries, &mut assign, &mut set_type);
        assert_eq!(entries[0].references, 1);
        assert_eq!(entries[1].references, 5);
    }
}
