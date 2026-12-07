//! Continuation bundle WB2, chain, vehicle, weapons and
//! miscellaneous bodies.

/// The chain transform scene build: transform the last record
/// of the first scene and the second scene's record, push both
/// outputs, and reference the second scene.
pub fn chain_transform_scene(
    last_record: usize,
    second_record: usize,
    matrix: [f32; 4],
    init_output: &mut dyn FnMut(i32, usize, [f32; 4]),
    push: &mut dyn FnMut(),
    add_reference: &mut dyn FnMut(usize),
) {
    init_output(0, last_record + 0xe0, matrix);
    init_output(1, second_record + 0xe0, matrix);
    push();
    add_reference(second_record);
}

/// The array insert-and-delete: grow when needed, move the
/// tail, copy the new elements in, and store the new size.
pub fn array_insert_delete(
    data: &mut Vec<i32>,
    capacity: i32,
    index: i32,
    num_delete: i32,
    elements: &[i32],
    grow: &mut dyn FnMut(i32),
) {
    let count = data.len() as i32;
    let new_size = count + elements.len() as i32 - num_delete;
    if new_size > capacity {
        grow(new_size);
    }
    let tail_start = (index + num_delete) as usize;
    let tail: Vec<i32> = data[tail_start..].to_vec();
    data.truncate((index + elements.len() as i32) as usize);
    for (i, value) in tail.iter().enumerate() {
        let at = (index + elements.len() as i32) as usize + i;
        if at < data.len() {
            data[at] = *value;
        } else {
            data.push(*value);
        }
    }
    for (i, value) in elements.iter().enumerate() {
        data[(index as usize) + i] = *value;
    }
    data.truncate(new_size as usize);
}

/// Sets the link vector on every runtime target of a chain.
pub fn set_link_vector(
    targets: &[(usize, i32)],
    vec: [f32; 4],
    set: &mut dyn FnMut(usize, i32, [f32; 4]),
) {
    for (instance, target_index) in targets {
        set(*instance, *target_index, vec);
    }
}

/// The powered chain mapper teardown: release each link's
/// instance, then each chain instance.
pub fn powered_chain_teardown(
    link_instances: &[usize],
    chain_instances: &[usize],
    release: &mut dyn FnMut(usize),
) {
    for instance in link_instances {
        if *instance != 0 {
            release(*instance);
        }
    }
    for instance in chain_instances {
        release(*instance);
    }
}

/// The chain motor set: swap the motor in every target's info,
/// releasing the old and retaining the new.
pub fn chain_motor_set(
    targets: &[(usize, i32)],
    motor_index: i32,
    motor: usize,
    get_old: &mut dyn FnMut(usize, i32, i32) -> usize,
    set_motor: &mut dyn FnMut(usize, i32, i32, usize),
    release: &mut dyn FnMut(usize),
    retain: &mut dyn FnMut(usize),
) {
    for (chain, info_index) in targets {
        let old = get_old(*chain, *info_index, motor_index);
        if old != 0 {
            release(old);
        }
        set_motor(*chain, *info_index, motor_index, motor);
        if motor != 0 {
            retain(motor);
        }
    }
}

/// The disabled entity removal: swap-remove with the flag byte
/// reporting whether anything was removed.
pub fn disabled_entity_remove(entities: &mut Vec<usize>, entity: usize) -> bool {
    if entity == 0 {
        return false;
    }
    for index in 0..entities.len() {
        if entities[index] == entity {
            let last = entities.len() - 1;
            entities[index] = entities[last];
            entities.truncate(last);
            return true;
        }
    }
    false
}

/// The callback identifier lookup: eight known functions map
/// to 1..=8, everything else to zero.
pub fn callback_id_of(p: usize, table: &[usize; 8]) -> i32 {
    for (i, entry) in table.iter().enumerate() {
        if p == *entry {
            return i as i32 + 1;
        }
    }
    0
}

/// The save contact points pass: for each item, try to build
/// the listener object; on failure notify the listener; the
/// object is always released.
pub fn save_contact_points_pass(
    items: &[usize],
    world_value: i32,
    context: usize,
    make_object: &mut dyn FnMut() -> usize,
    try_build: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
    notify: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(usize),
) {
    for item in items {
        let object = make_object();
        if !try_build(context, *item, world_value, object) {
            notify(object);
        }
        release(object);
    }
}

/// The item context resolution by key: walk up the node chain
/// accumulating counts until the offset is non-negative; the
/// entry before the first node is used when the walk runs out.
pub fn item_context_by_key(
    find_offset: i32,
    base_index: i32,
    node_counts: &[i32],
    add_entry: &mut dyn FnMut(i32) -> i32,
    set_context: &mut dyn FnMut(i32),
) -> i32 {
    let mut offset = find_offset - base_index;
    let mut entry = -1i32;
    for count in node_counts {
        offset += count;
        if offset >= 0 {
            entry = offset;
            break;
        }
    }
    let index = add_entry(entry);
    if index != -1 {
        set_context(index);
    }
    index
}

/// The item dispatch to an agent: only types 2 and 4 carry a
/// data offset; the agent id must match and be nonzero.
pub fn dispatch_item_to_agent(
    item_type: i32,
    item: usize,
    edge_index: i32,
    entry_key: usize,
    expected_agent: i32,
    agent_id_of: &mut dyn FnMut(usize) -> i32,
    invoke: &mut dyn FnMut(usize, usize),
) -> i32 {
    let data = match item_type {
        2 => item + 0x20,
        4 => item + 0x30,
        _ => return 1,
    };
    if agent_id_of(entry_key) != expected_agent || expected_agent == 0 {
        return 1;
    }
    invoke(item, data);
    let _ = edge_index;
    0
}

/// The projectile gun contact listener toggle: only on an
/// actual state change, and only with a live entity.
pub fn projectile_listener_toggle(
    flags: &mut u8,
    on: bool,
    entity: usize,
    entity_live: i32,
    set_listener: &mut dyn FnMut(bool),
) {
    let current = (*flags >> 2) & 1 == 1;
    if on != current {
        if entity != 0 && entity_live != 0 {
            set_listener(on);
        }
        if on {
            *flags |= 4;
        } else {
            *flags &= 0xfb;
        }
    }
}

/// The projectile gun init pass: bodies above the value get
/// their one-time init.
pub fn projectile_init_pass(
    values: &[f32],
    threshold: f32,
    init_once: &mut dyn FnMut(i32),
) {
    for (index, value) in values.iter().enumerate() {
        if *value > threshold {
            init_once(index as i32);
        }
    }
}

/// The projectile cleanup: destroyed bodies are released and
/// erased, with the loop index rewound.
pub fn projectile_cleanup(
    bodies: &mut Vec<usize>,
    destroyed: &mut dyn FnMut(usize) -> bool,
    release: &mut dyn FnMut(usize),
) {
    let mut i = 0;
    while i < bodies.len() {
        let item = bodies[i];
        if destroyed(item) {
            release(item);
            bodies.remove(i);
        } else {
            i += 1;
        }
    }
}

/// The analog driver input (first form): auto-reverse negates;
/// without it a reverse input yields 1.0; positive yields 0.0;
/// otherwise the negated value.
pub fn analog_driver_input_a(reverse_flag: i32, auto_reverse: bool, value: f32) -> f32 {
    let v = if reverse_flag != 0 && auto_reverse {
        -value
    } else {
        value
    };
    if !auto_reverse && reverse_flag != 0 {
        return 1.0;
    }
    if v > 0.0 {
        return 0.0;
    }
    v * -1.0
}

/// The analog driver input (second form): negatives clamp to
/// zero.
pub fn analog_driver_input_b(reversing: i32, auto_reverse: bool, value: f32) -> f32 {
    let v = if reversing != 0 && auto_reverse {
        -value
    } else {
        value
    };
    if v < 0.0 {
        return 0.0;
    }
    v
}

/// The wheel collide target clear: every entry's target gets
/// the slot call with zero.
pub fn wheel_targets_clear(targets: &[usize], call: &mut dyn FnMut(usize, i32)) {
    for target in targets {
        call(*target, 0);
    }
}

/// The update-all-wheels loop: cast, apply or miss, update.
pub fn update_all_wheels(
    num_wheels: u8,
    cast_query: &mut dyn FnMut(i32) -> bool,
    apply_hit: &mut dyn FnMut(i32),
    no_hit: &mut dyn FnMut(i32),
    wheel_update: &mut dyn FnMut(i32),
) {
    for i in 0..num_wheels {
        if cast_query(i as i32) {
            apply_hit(i as i32);
        } else {
            no_hit(i as i32);
        }
        wheel_update(i as i32);
    }
}

/// The nearest valid hit by distance.
pub fn nearest_hit(hits: &[(bool, f32, usize)]) -> usize {
    let mut nearest = 0usize;
    let mut nearest_dist = 0.0f32;
    for (valid, dist, obj) in hits {
        if *valid && (nearest == 0 || *dist < nearest_dist) {
            nearest = *obj;
            nearest_dist = *dist;
        }
    }
    nearest
}

/// The host record invocation: the record array is reloaded
/// each iteration; records are strided by 0x18 bytes.
pub fn host_records_invoke(
    count: i32,
    records_of: &mut dyn FnMut() -> Vec<usize>,
    invoke: &mut dyn FnMut(usize),
) {
    if count > 0 {
        for i in 0..count {
            let records = records_of();
            invoke(records[(i as usize) * 6]);
        }
    }
}

/// The per-state wheel AABB update.
pub fn wheel_aabb_update(
    count: i32,
    wheel: u8,
    step: &mut dyn FnMut(u8, i32),
    build: &mut dyn FnMut(u8, i32),
    apply: &mut dyn FnMut(i32),
) {
    let mut state = 0;
    if count > 0 {
        loop {
            step(wheel, state);
            build(wheel, state);
            apply(state);
            state += 1;
            if state >= count {
                break;
            }
        }
    }
}

/// The wheel collide teardown: shape release, conditional
/// listener removal, phantom release per wheel.
pub fn wheel_collide_teardown(
    wheels: &[(usize, usize, u16)],
    self_flags: u16,
    remove_listener: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(usize),
) {
    for (shape, phantom, phantom_flags) in wheels {
        release(*shape);
        if self_flags != 0 && *phantom_flags != 0 {
            remove_listener(*phantom);
        }
        release(*phantom);
    }
}

/// The cell MOPP world spawn: build shape, body and object
/// from the outer source, register, release in reverse, and
/// finish with the outer.
pub fn cell_world_spawn(
    outer: usize,
    make_shape: &mut dyn FnMut(usize) -> usize,
    make_body: &mut dyn FnMut(usize, f32) -> usize,
    make_object: &mut dyn FnMut(usize) -> usize,
    register: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(usize),
    finish: &mut dyn FnMut(usize),
) {
    if outer == 0 {
        return;
    }
    let shape = make_shape(outer);
    let body = make_body(shape, 0.1);
    let object = make_object(body);
    register(object);
    release(object);
    release(body);
    release(shape);
    finish(outer);
}

/// The position modifier factory values: four zero floats,
/// three global floats, and the two flag bytes.
pub fn position_modifier_values(globals: [f32; 3]) -> ([f32; 4], [f32; 3], u8, u8) {
    ([0.0; 4], globals, 1, 0)
}

/// The persistent list dispatch: the fast path requires a
/// matching live target; otherwise the table handler (or the
/// table's first entry) runs with the sub record's values.
pub fn persistent_dispatch(
    target_ok: bool,
    count: i32,
    value: i32,
    handler: usize,
    fallback: usize,
    run: &mut dyn FnMut(usize, i32, i32) -> bool,
) -> bool {
    if target_ok {
        return true;
    }
    if count == 0 || value == 0 {
        return true;
    }
    if handler != 0 {
        return run(handler, value, count);
    }
    run(fallback, value, count)
}

/// The member field getter: with a member, four fields come
/// out of it; without, all outputs are zero.
pub fn member_fields_get(member: Option<[i32; 4]>, out: &mut [i32; 3], flag: &mut i8) -> i32 {
    match member {
        Some(fields) => {
            out[0] = fields[0];
            out[1] = fields[2];
            *flag = fields[3] as i8;
            fields[1]
        }
        None => {
            out[0] = 0;
            out[1] = 0;
            *flag = 0;
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_inputs() {
        assert_eq!(analog_driver_input_a(1, false, 0.5), 1.0);
        assert_eq!(analog_driver_input_a(0, true, 0.5), 0.0);
        assert_eq!(analog_driver_input_a(0, true, -0.5), 0.5);
        assert_eq!(analog_driver_input_b(0, false, -1.0), 0.0);
        assert_eq!(analog_driver_input_b(1, true, 0.25), 0.0);
    }

    #[test]
    fn disabled_remove() {
        let mut v = vec![10, 20, 30];
        assert!(disabled_entity_remove(&mut v, 20));
        assert_eq!(v, vec![10, 30]);
        assert!(!disabled_entity_remove(&mut v, 0));
    }
}
