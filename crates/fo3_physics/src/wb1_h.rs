//! Continuation bundle WB1, MOPP VM, utilities and weapons
//! bodies.

/// The MOPP VM entry write: the cursor entry takes the flag
/// byte, the value (only when the flag is set), the member flag
/// and the current data; the cursor advances by one.
pub fn mopp_vm_write_entry(
    entry: &mut [usize; 4],
    flag_value: u8,
    value: i32,
    member_flag: usize,
    current_data: usize,
    advance: &mut dyn FnMut(),
) {
    entry[0] = flag_value as usize;
    if flag_value != 0 {
        entry[1] = value as usize;
    }
    entry[2] = member_flag;
    entry[3] = current_data;
    advance();
}

/// The TOI resource allocation: the router's manager is called
/// with the info's memory type and this object's allocation
/// size.
pub fn toi_allocate(
    allocation_size: i32,
    memory_type: i32,
    manager_call: &mut dyn FnMut(i32, i32) -> usize,
) -> usize {
    manager_call(memory_type, allocation_size)
}

/// The reorient action construction: the base runs with the
/// entity and zero, the table is installed, then the axes and
/// strengths are stored.
pub fn reorient_action_values(
    entity: usize,
    rotation: [f32; 4],
    up: [f32; 4],
    strength: f32,
    damping: f32,
    base: &mut dyn FnMut(usize, i32),
) -> ([f32; 4], [f32; 4], f32, f32) {
    base(entity, 0);
    (rotation, up, strength, damping)
}

/// The spring action construction: mass 1.0, the two global
/// constants, the table installed, and both volatile booleans
/// set.
pub fn spring_action_values(global_constant: f32, global_damping: f32) -> (f32, f32, f32, bool, bool) {
    (1.0, global_constant, global_damping, true, true)
}

/// The character-proxy fan-out: proxies are called in reverse
/// index order with the argument.
pub fn character_proxy_fanout(proxies: &[usize], arg: usize, call: &mut dyn FnMut(usize, usize)) {
    let mut count = proxies.len() as i32 - 1;
    while count >= 0 {
        call(proxies[count as usize], arg);
        count -= 1;
    }
}

/// The transform-collapse reset: three fields reset (the third
/// to the sentinel), every ref's value at +0x10 forwarded, then
/// the final call; returns this.
pub fn transform_collapse_reset(
    object: usize,
    fields: &mut [i32; 3],
    ref_values: &[i32],
    forward: &mut dyn FnMut(i32),
    finish: &mut dyn FnMut(usize),
) -> usize {
    fields[0] = 0;
    fields[1] = 0;
    fields[2] = i32::MIN;
    for value in ref_values {
        forward(*value);
    }
    finish(object);
    object
}

/// Finds a mapped value in the triples array: a match in either
/// of the first two slots returns the third.
pub fn find_mapped_value(refs: &[i32], value: i32) -> i32 {
    let count = refs.len() / 3;
    for i in 0..count {
        if refs[i * 3] == value || refs[i * 3 + 1] == value {
            return refs[i * 3 + 2];
        }
    }
    0
}

/// The search-object call: the third argument is the literal 0
/// inserted between the second and fourth parameters.
pub fn search_object_call(
    object: usize,
    p0: u32,
    p1: u32,
    p2: u32,
    p3: u32,
    call: &mut dyn FnMut(usize, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    call(object, p0 as i32, p1 as i32, 0, p2 as i32, p3 as i32)
}

/// The chain-util out call: the holder's allocator value is
/// passed with flag 0 and the out object's address; the out
/// object then gains a reference.
pub fn chain_util_out_call(
    allocator_value: usize,
    out_object: usize,
    call_with_flag: &mut dyn FnMut(usize, i32, usize),
    add_ref: &mut dyn FnMut(usize),
) {
    call_with_flag(allocator_value, 0, out_object);
    add_ref(out_object);
}

/// The chain mapper destruction: the count is captured first,
/// then every entry's constraint loses its reference.
pub fn chain_mapper_release(entries: &[usize], remove_reference: &mut dyn FnMut(usize)) {
    let count = entries.len();
    for i in 0..count {
        remove_reference(entries[i]);
    }
}

/// The disable-entity filter: false when any body's collidable
/// is one of the two queried collidables.
pub fn disable_entity_filter(collidables: &[usize], a: usize, b: usize) -> bool {
    for c in collidables {
        if *c == a || *c == b {
            return false;
        }
    }
    true
}

/// The group filter forward (base at −8): the base receives the
/// parameter and both objects' field 0x1c; returns the
/// parameter.
pub fn group_filter_forward_a(
    base: usize,
    param: usize,
    a_field: i32,
    b_field: i32,
    call: &mut dyn FnMut(usize, usize, i32, i32),
) -> usize {
    call(base, param, a_field, b_field);
    param
}

/// The group filter node walk: compute the result from the
/// table, walk to the last node, call the base (at −0x0c) with
/// the last node's field and the result; returns p1.
pub fn group_filter_node_walk(
    base: usize,
    p1: usize,
    node_chain: &[i32],
    arg: i32,
    table_call: &mut dyn FnMut(i32) -> i32,
    call: &mut dyn FnMut(usize, usize, i32, i32),
) -> usize {
    let result = table_call(arg);
    let last_field = *node_chain.last().unwrap_or(&0);
    call(base, p1, last_field, result);
    p1
}

/// The inertia max/min pass: a is the max of the three fields
/// divided by the divisor; the first field takes max(field, a),
/// the other two take min(a, field).
pub fn inertia_max_min(fields: &mut [f32; 3], divisor: f32) {
    let mut a = fields[0];
    if fields[1] > a {
        a = fields[1];
    }
    if fields[2] > a {
        a = fields[2];
    }
    a /= divisor;
    if a > fields[0] {
        fields[0] = a;
    }
    if a < fields[1] {
        fields[1] = a;
    }
    if a < fields[2] {
        fields[2] = a;
    }
}

/// The save-contact-points call: the value is read through the
/// pointer, the local is initialized, the worker runs, and the
/// local's second half is cleaned up.
pub fn save_contact_points_call(
    a1: i32,
    a2: i32,
    keys: usize,
    d: i32,
    value: i32,
    init_local: &mut dyn FnMut(usize, i32),
    call: &mut dyn FnMut(i32, i32, i32),
    cleanup_local: &mut dyn FnMut(),
) {
    init_local(keys, d);
    call(a1, a2, value);
    cleanup_local();
}

/// The contact map construction: clear, reserve, then insert
/// each key with value 1 (the heap is fetched per operation).
pub fn contact_map_build(
    keys: &[usize],
    clear: &mut dyn FnMut(),
    reserve: &mut dyn FnMut(i32),
    insert: &mut dyn FnMut(usize, i32),
) {
    clear();
    reserve(keys.len() as i32);
    for key in keys {
        insert(*key, 1);
    }
}

/// The gravity gun reference release: every external link loses
/// its reference (do-while over the count), then the count is
/// zeroed.
pub fn gravity_gun_remove_all(links: &[usize], count: &mut i32, remove_reference: &mut dyn FnMut(usize)) {
    let mut i = 0;
    if *count > 0 {
        loop {
            remove_reference(links[i]);
            i += 1;
            if i >= *count as usize {
                break;
            }
        }
    }
    *count = 0;
}

/// The gravity gun entity add: add the reference, append the
/// entity, then set its mass factor from its vector W times 100
/// (double precision).
pub fn gravity_gun_add_entity(
    entity: usize,
    w: f32,
    add_ref: &mut dyn FnMut(usize),
    add_back: &mut dyn FnMut(usize),
    set_factor: &mut dyn FnMut(usize, f32),
) {
    add_ref(entity);
    add_back(entity);
    let f = (w as f64 * 100.0) as f32;
    set_factor(entity, f);
}

/// The gravity gun construction values: type 3, the five
/// initializer values (10, 200, 50, 100, 50), grab position
/// (2.5, 0.6, 0) and target position (0, 1, 0).
pub fn gravity_gun_values() -> (i32, [f32; 5], [f32; 3], [f32; 3]) {
    (3, [10.0, 200.0, 50.0, 100.0, 50.0], [2.5, 0.6, 0.0], [0.0, 1.0, 0.0])
}

/// The projectile world release: when the world exists and its
/// word at 8 is nonzero the cleanup runs; the world then loses
/// its reference and the slot is zeroed.
pub fn projectile_release_world(
    world_slot: &mut usize,
    world_word8: i32,
    cleanup: &mut dyn FnMut(),
    remove_reference: &mut dyn FnMut(usize),
) {
    if *world_slot != 0 {
        if world_word8 != 0 {
            cleanup();
        }
        remove_reference(*world_slot);
        *world_slot = 0;
    }
}

/// Applies the value to every tracked object.
pub fn apply_to_all(objects: &[usize], value: f32, apply: &mut dyn FnMut(usize, f32)) {
    for object in objects {
        apply(*object, value);
    }
}

/// Clears flag bit 2 on every rigid body.
pub fn clear_body_flags(bodies: &[usize], clear: &mut dyn FnMut(usize, i32)) {
    for body in bodies {
        clear(*body, 2);
    }
}

/// Finds the first tracked object whose flags bit 0 is clear.
pub fn find_first_unflagged(objects: &[(usize, i32)]) -> usize {
    let mut i = 0;
    while i < objects.len() {
        let (object, flags) = objects[i];
        if flags & 1 == 0 {
            return object;
        }
        i += 1;
    }
    0
}

/// The projectile cleanup: each projectile is initialized once
/// and loses its reference; the count is zeroed.
pub fn projectile_cleanup(
    projectiles: &[usize],
    count: &mut i32,
    init_once: &mut dyn FnMut(usize),
    remove_reference: &mut dyn FnMut(usize),
) {
    for p in projectiles {
        init_once(*p);
        remove_reference(*p);
    }
    *count = 0;
}

/// The driver-input construction values: all zeros and false.
pub fn driver_input_values() -> ([f32; 3], bool) {
    ([0.0; 3], false)
}

/// Creates the wheel capsule shape: the top is (0, 0, height/2,
/// 0), the bottom its negation, with the radius and zero.
pub fn wheel_capsule_create(
    height: f32,
    radius: f32,
    create: &mut dyn FnMut([f32; 4], [f32; 4], f32, f32) -> usize,
) -> usize {
    let top = [0.0, 0.0, height * 0.5, 0.0];
    let bottom = [-top[0], -top[1], -top[2], -top[3]];
    create(top, bottom, radius, 0.0)
}

/// The total wheel hits: sum over the wheels (byte index).
pub fn total_wheel_hits(num_wheels: i32, hits_of: &mut dyn FnMut(u8) -> i32) -> i32 {
    let mut total = 0;
    let mut i: u8 = 0;
    while (i as i32) < num_wheels {
        total += hits_of(i);
        i += 1;
    }
    total
}

/// Sets the target argument on this object and on every
/// non-null entry target.
pub fn set_target_arg(own_slot: &mut usize, targets: &mut [usize], arg: usize, write_target: &mut dyn FnMut(usize, usize)) {
    *own_slot = arg;
    for target in targets.iter() {
        if *target != 0 {
            write_target(*target, arg);
        }
    }
}

/// The wheel-state transform: build the first temporary from
/// the state block, zero its z, build the second from it, and
/// take the second's vector as the result.
pub fn wheel_state_transform(
    state_block: usize,
    make_first: &mut dyn FnMut(usize) -> [f32; 4],
    make_second: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
) -> [f32; 4] {
    let mut first = make_first(state_block);
    first[2] = 0.0;
    make_second(state_block, &first)
}

/// Sets the wheel phantoms: grow the states, then store each
/// phantom and add its reference.
pub fn set_wheel_phantoms(
    num_wheels: i32,
    phantoms: &[usize],
    grow: &mut dyn FnMut(i32),
    store: &mut dyn FnMut(u8, usize),
    add_ref: &mut dyn FnMut(usize),
) {
    grow(num_wheels);
    let mut i: u8 = 0;
    while (i as i32) < num_wheels {
        store(i, phantoms[i as usize]);
        add_ref(phantoms[i as usize]);
        i += 1;
    }
}

/// The placement construction: the finishing flag is built
/// from the argument and the object is constructed in place;
/// returns this.
pub fn placement_construct(object: usize, finishing: i32, construct: &mut dyn FnMut(usize, i32)) -> usize {
    construct(object, finishing);
    object
}

/// The owner sub-update: the sub-object updates with the value,
/// then the follow-up runs with the member at 0x10 and a fresh
/// vector.
pub fn owner_sub_update(
    object: usize,
    value: u32,
    member_0x10: usize,
    sub_update: &mut dyn FnMut(usize, u32),
    follow_up: &mut dyn FnMut(usize, usize, [f32; 4]),
) {
    sub_update(object, value);
    follow_up(object, member_0x10, [0.0; 4]);
}

/// The projectile gun construction: word 0x20 is 5, the items
/// initialize, and the two arguments land at 0x38 and 0x3c.
pub fn projectile_gun_construct(a: i32, b: i32, init_items: &mut dyn FnMut()) -> (i32, i32, i32) {
    init_items();
    (5, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_value() {
        let refs = [1, 2, 30, 4, 5, 60];
        assert_eq!(find_mapped_value(&refs, 5), 60);
        assert_eq!(find_mapped_value(&refs, 1), 30);
        assert_eq!(find_mapped_value(&refs, 9), 0);
    }

    #[test]
    fn inertia_pass() {
        let mut f = [1.0, 4.0, 2.0];
        inertia_max_min(&mut f, 2.0);
        assert_eq!(f, [2.0, 2.0, 2.0]);
    }
}
