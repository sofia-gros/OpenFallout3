//! Continuation bundle WB1, the local-block-plus-swapped-call
//! family and related agent helpers. The local blocks are passed
//! to the (unported) callees through the seams as their field
//! values, in construction order.

/// The CPU call data block: value, the shared bound value and
/// the descriptor table; the call swaps the first two arguments.
pub fn swap_call_cpu_data(
    first: usize,
    second: usize,
    third: u32,
    value: u32,
    bound: f32,
    descriptor: usize,
    call: &mut dyn FnMut(usize, usize, u32, u32, f32, usize),
) {
    call(second, first, third, value, bound, descriptor);
}

/// The callback state block: the maximum float, the value and
/// the descriptor table; the call swaps the first two arguments.
pub fn swap_call_state_fmax(
    one: usize,
    two: usize,
    three: usize,
    value: i32,
    descriptor: usize,
    call: &mut dyn FnMut(usize, usize, usize, f32, i32, usize),
) {
    call(two, one, three, 3.40282e38, value, descriptor);
}

/// Adds a potential: the first slot whose filter value is the
/// sentinel takes the value.
pub fn add_potential(filter_values: &mut [u16], value: u16) {
    for slot in filter_values.iter_mut() {
        if *slot == 0xffff {
            *slot = value;
            return;
        }
    }
}

/// Fills the GSKF agent table with its four entry points and
/// zeroes both bytes.
pub fn gskf_table_init(table: &mut [usize; 4], bytes: &mut [u8; 2], entries: [usize; 4]) {
    *table = entries;
    bytes[0] = 0;
    bytes[1] = 0;
}

/// The GSKF receive: builds the task record (a1, a2, this
/// object's field 8 in slot 0x0c, a3), initializes the
/// sub-object from both sources' field 8, then processes the
/// collision with the record, the two context fields and the
/// three member addresses.
pub fn gskf_receive(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: i32,
    own_field_0x08: usize,
    a1_field_0x08: usize,
    a2_field_0x08: usize,
    member_addrs: [usize; 3],
    sub_init: &mut dyn FnMut(usize, usize),
    process: &mut dyn FnMut(usize, usize, usize, usize, usize, usize, usize, i32),
    ctx_addrs: [usize; 2],
) {
    sub_init(a1_field_0x08, a2_field_0x08);
    process(a1, a2, own_field_0x08, a3, ctx_addrs[0], ctx_addrs[1], member_addrs[0], a4);
    let _ = (member_addrs[1], member_addrs[2]);
}

/// The GSKF registration: zero the table bytes, initialize the
/// table, register with (0x12, 0x12).
pub fn gskf_register(
    dispatcher: usize,
    init_table: &mut dyn FnMut(&mut [usize; 4], &mut [u8; 2]),
    register: &mut dyn FnMut(usize, &[usize; 4], i32, i32),
) {
    let mut funcs = [0usize; 4];
    let mut bytes = [0u8; 2];
    init_table(&mut funcs, &mut bytes);
    register(dispatcher, &funcs, 0x12, 0x12);
}

/// The predicted-GSKF local: eight zeroed fields, the init call,
/// then the entry is added to self.
pub fn predgskf_spawn(
    object: usize,
    arg1: i32,
    arg2: i32,
    init: &mut dyn FnMut(&[u8; 0x1b]),
    add_entry: &mut dyn FnMut(usize, &[u8; 0x1b], i32, i32),
) {
    let local = [0u8; 0x1b];
    init(&local);
    add_entry(object, &local, arg1, arg2);
}

/// The dispatch descriptor: tag, not flipped, shared table; the
/// call swaps the bodies.
pub fn dispatch_descriptor_call(
    body_a: usize,
    body_b: usize,
    input: usize,
    tag: u32,
    table: usize,
    call: &mut dyn FnMut(usize, usize, usize, u32, bool, usize),
) {
    call(body_b, body_a, input, tag, false, table);
}

/// The sphere-triangle functor: maximum hit fraction, the filter
/// value and the descriptor table value; swapped call.
pub fn spheretri_functor_call(
    a: i32,
    b: i32,
    arg3: i32,
    d: i32,
    table_value: usize,
    call: &mut dyn FnMut(i32, i32, i32, f32, i32, usize),
) {
    call(b, a, arg3, 3.40282e38, d, table_value);
}

/// The convex-list reset: release all entries, zero the word at
/// 0x84, reconstruct the array, init the block pool, zero the
/// float at 0x3c and set the byte at 0x86 to 0x19.
pub fn convex_list_reset(
    object: usize,
    arg: usize,
    release_all: &mut dyn FnMut(usize, usize),
    reconstruct: &mut dyn FnMut(usize),
    init_pool: &mut dyn FnMut(usize),
    write_word: &mut dyn FnMut(usize, i32),
    write_float: &mut dyn FnMut(usize, f32),
    write_byte: &mut dyn FnMut(usize, u8),
) {
    release_all(object, arg);
    write_word(object + 0x84, 0);
    reconstruct(object);
    init_pool(object);
    write_float(object + 0x3c, 0.0);
    write_byte(object + 0x86, 0x19);
}

/// The eight-id fan-out: each id that is not the sentinel is
/// passed with the argument to slot 0x14; then the deleting
/// destructor runs.
pub fn multisphere_fanout(
    ids: &[u16; 8],
    sub: usize,
    arg: i32,
    object_exists: bool,
    call: &mut dyn FnMut(usize, u16, i32),
    destroy: &mut dyn FnMut(i32),
) {
    for id in ids {
        if *id != 0xffff {
            call(sub, *id, arg);
        }
    }
    if object_exists {
        destroy(1);
    }
}

/// The operation callback state: context, not completed, the
/// shared table as type; swapped call.
pub fn operation_callback_call(
    first: u32,
    second: u32,
    third: u32,
    context: u32,
    table: usize,
    call: &mut dyn FnMut(u32, u32, u32, u32, bool, usize),
) {
    call(second, first, third, context, false, table);
}

/// The penetration local: descriptor-table value in slot 0, the
/// shared float in slot 4, the argument in slot 8; swapped call.
pub fn penetration_local_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    table_value: usize,
    shared_float: f32,
    call: &mut dyn FnMut(i32, i32, i32, usize, f32, i32),
) {
    call(arg2, arg1, arg3, table_value, shared_float, arg4);
}

/// The heightfield local: flag zero, the argument, the shared
/// table; swapped call.
pub fn heightfield_local_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    a4: i32,
    table: usize,
    call: &mut dyn FnMut(i32, i32, i32, i32, i32, usize),
) {
    call(arg2, arg1, arg3, 0, a4, table);
}

/// The BV functor: filter value, false flag, the shared table;
/// swapped call.
pub fn bv_functor_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    value: i32,
    table: usize,
    call: &mut dyn FnMut(i32, i32, i32, i32, bool, usize),
) {
    call(arg2, arg1, arg3, value, false, table);
}

/// The BV dispatch args: slot 8 takes the fourth argument, slot
/// 4 is zero, slot 0 is the shared table value; member call with
/// swapped first arguments.
pub fn bv_dispatch_args_call(
    object: usize,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    table_value: usize,
    call: &mut dyn FnMut(usize, i32, i32, i32, usize, i32, i32),
) {
    call(object, arg2, arg1, arg3, table_value, 0, arg4);
}

/// The BV target notification: the first target always receives
/// slot 7; the second, when present, receives it and is cleared;
/// then this object is deleted.
pub fn bv_target_notify(
    first: usize,
    second: &mut usize,
    arg: usize,
    notify: &mut dyn FnMut(usize, usize),
    delete: &mut dyn FnMut(),
) {
    notify(first, arg);
    if *second != 0 {
        notify(*second, arg);
        *second = 0;
    }
    delete();
}

/// The BV penetration record: the value, the shared float and
/// the descriptor pointer; swapped get-penetrations call.
pub fn bv_penetration_record_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    value: i32,
    shared_float: f32,
    descriptor: usize,
    call: &mut dyn FnMut(i32, i32, i32, i32, f32, usize),
) {
    call(arg2, arg1, arg3, value, shared_float, descriptor);
}

/// The multi-ray payload: the descriptor value as name, the
/// shared float as value, and the id; swapped call.
pub fn multiray_payload_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    id: i32,
    descriptor_value: usize,
    shared_float: f32,
    call: &mut dyn FnMut(i32, i32, i32, usize, f32, i32),
) {
    call(arg2, arg1, arg3, descriptor_value, shared_float, id);
}

/// The symmetric linear-cast packet: build the packet from the
/// argument's tail fields, broadcast the direction, accumulate,
/// negate, dispatch, and copy back the partner's field.
pub fn symmetric_linear_cast_packet(
    arg_0x00: [f32; 4],
    arg_0x10: [f32; 4],
    arg_0x20: [f32; 4],
    arg_0x24: [f32; 4],
    own_0x10: [f32; 4],
    partner_field: &mut [f32; 4],
    own_field: &mut [f32; 4],
    dispatch: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4]),
) {
    let broadcast = arg_0x10[0];
    let mut p0 = [0.0f32; 4];
    for i in 0..4 {
        p0[i] = arg_0x00[i] + own_0x10[i] * broadcast;
    }
    let mut p1 = arg_0x10;
    p1[0] = -p1[0];
    p1[1] = -p1[1];
    p1[2] = -p1[2];
    dispatch(&arg_0x24, &p0, &p1);
    let _ = arg_0x20;
    *own_field = *partner_field;
}

/// The free-function temporary call: the temporary holds the
/// value, a zero flag and the shared table; the call swaps the
/// first two arguments.
pub fn swap_call_tmp_free(
    a0: usize,
    a1: usize,
    a2: usize,
    value: u32,
    table: usize,
    call: &mut dyn FnMut(usize, usize, usize, u32, i32, usize),
) {
    call(a1, a0, a2, value, 0, table);
}

/// The BV-tree agent 3 setup: set the type name on the view,
/// run the worker with the second and third arguments, then call
/// the view's slot 5.
pub fn bvtree_agent3_setup(
    agent: usize,
    a2: i32,
    a3: i32,
    set_type_name: &mut dyn FnMut(usize),
    call: &mut dyn FnMut(i32, i32, usize),
    view_slot5: &mut dyn FnMut(usize),
) {
    set_type_name(agent);
    call(a2, a3, agent);
    view_slot5(agent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_potential_finds_slot() {
        let mut v = [1u16, 0xffff, 0xffff];
        add_potential(&mut v, 7);
        assert_eq!(v, [1, 7, 0xffff]);
    }

    #[test]
    fn swap_cpu_data_order() {
        let mut seen = (0usize, 0usize);
        let mut call = |a: usize, b: usize, _: u32, _: u32, _: f32, _: usize| {
            seen = (a, b);
        };
        swap_call_cpu_data(10, 20, 3, 4, 1.5, 99, &mut call);
        assert_eq!(seen, (20, 10));
    }
}
