//! Part 04: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0052b810 (canon 25138-25363): set the run state. Extraction
// failure -> false. With an actor cast: the value is whether a run
// result was extracted; when it equals flag bit 13 of the actor's
// flags block, the extra list default apply runs, else the extra list
// apply with the value. The actor change notify 0x80000000 runs last.
// ---------------------------------------------------------------------------

pub fn set_run_state(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    actor_flags: &mut dyn FnMut(usize) -> u32,
    extra_default: &mut dyn FnMut(usize),
    extra_apply: &mut dyn FnMut(usize, bool),
    notify: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut run_result: Option<usize> = None;
    if !extract(&mut run_result) {
        return false;
    }
    if let Some(actor) = cast_actor() {
        let value = run_result.is_some();
        let flag_bit = (actor_flags(actor) >> 13) & 1 != 0;
        if value == flag_bit {
            extra_default(actor);
        } else {
            extra_apply(actor, value);
        }
        notify(actor, 0x8000_0000);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00529ce0 (canon 19156-19391): get the force-sneak state. The
// result starts at 0.0; with a cast target whose enabled byte is set,
// the result becomes 1.0. The debug print reads the result. Format
// read from the binary.
// ---------------------------------------------------------------------------

pub fn get_force_sneak(
    cast_target: &mut dyn FnMut() -> Option<usize>,
    target_enabled: &mut dyn FnMut(usize) -> bool,
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(target) = cast_target() {
        if target_enabled(target) {
            *result = 1.0;
        }
    }
    if print_enabled {
        print_line("GetForceSneak >> %0.2f", *result);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052a560 (canon 6254-6490): pair two actors. Extraction failure ->
// false. The actor is dereferenced unconditionally after extraction
// (a missing actor traps, as in canon). When the actor check passes,
// an extracted target exists, and the target check passes, the
// target's apply runs with the actor, in that short-circuit order.
// ---------------------------------------------------------------------------

pub fn pair_actors(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    actor: Option<usize>,
    valid: &mut dyn FnMut(usize) -> bool,
    apply: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut target: Option<usize> = None;
    if !extract(&mut target) {
        return false;
    }
    let actor_id = actor.expect("canon dereferences the actor");
    if valid(actor_id) {
        if let Some(target_id) = target {
            if valid(target_id) {
                apply(target_id, actor_id);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00532a00 (canon 32137-32375): play the explosion animation. With
// a reference whose node, model and controller list all exist, the
// manager is found by walking the list (first entry whose type chain
// contains the manager type). With a manager: the named sequence is
// looked up; when missing, the not-found error prints. Otherwise every
// sequence whose name compares non-zero against the first table name
// is deactivated (0.0f, 0) — the comparison is used exactly as written
// in canon — then the sequence is started (0, 0, 1.0f, 0.0f, 0, 0),
// its field 0x48 is set to the negative float maximum, and the
// manager flags gain bit 8. The three error lines and the finish call
// (1) follow the canon structure; finish runs whenever a reference
// exists.
// ---------------------------------------------------------------------------

pub struct ControllerNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn play_explosion(
    reference: Option<usize>,
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    model_of: &mut dyn FnMut(usize) -> Option<usize>,
    list_of: &mut dyn FnMut(usize) -> Option<usize>,
    controllers: &[ControllerNode],
    is_manager: &mut dyn FnMut(usize) -> bool,
    find_sequence: &mut dyn FnMut(usize) -> Option<usize>,
    sequence_count: &mut dyn FnMut(usize) -> u32,
    sequence_at: &mut dyn FnMut(usize, u32) -> usize,
    sequence_name: &mut dyn FnMut(usize) -> String,
    first_table_name: &str,
    compare: &mut dyn FnMut(&str, &str) -> i32,
    deactivate: &mut dyn FnMut(usize, f32, i32),
    start_sequence: &mut dyn FnMut(usize, i32, i32, f32, f32, i32, i32),
    sequence_fields: &mut [f32],
    manager_flags: &mut [u16],
    error_print: &mut dyn FnMut(String),
    name_of: &mut dyn FnMut(usize) -> String,
    id_of: &mut dyn FnMut(usize) -> u32,
    finish: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(reference_id) = reference {
        let chain = node_of(reference_id)
            .and_then(|node| model_of(node))
            .and_then(|model| list_of(model));
        match chain {
            Some(list_head) => {
                let mut manager: Option<usize> = None;
                let mut current = Some(list_head);
                while let Some(node_id) = current {
                    let entry = controllers[node_id].item;
                    if let Some(candidate) = entry {
                        if is_manager(candidate) {
                            manager = Some(candidate);
                            break;
                        }
                    }
                    current = controllers[node_id].next;
                }
                match manager {
                    Some(manager_id) => {
                        match find_sequence(manager_id) {
                            Some(sequence) => {
                                let count = sequence_count(manager_id);
                                for i in 0..count {
                                    let other = sequence_at(manager_id, i);
                                    let name = sequence_name(other);
                                    if compare(&name, first_table_name) != 0 {
                                        deactivate(other, 0.0, 0);
                                    }
                                }
                                start_sequence(sequence, 0, 0, 1.0, 0.0, 0, 0);
                                sequence_fields[sequence] = -3.402823466e+38f32;
                                manager_flags[manager_id] |= 8;
                            }
                            None => {
                                let name = name_of(reference_id);
                                let id = id_of(reference_id);
                                error_print(format!(
                                    "ANIMATION: (PlayExplosion Error) Sequence '{}' not found for '{}' ({:08X}).",
                                    "SpecialIdle_AreaEffect", name, id
                                ));
                            }
                        }
                    }
                    None => {
                        let name = name_of(reference_id);
                        let id = id_of(reference_id);
                        error_print(format!(
                            "ANIMATION: (PlayExplosion Error) No NiControllerManager found for '{}' ({:08X}).",
                            name, id
                        ));
                    }
                }
            }
            None => {
                let name = name_of(reference_id);
                let id = id_of(reference_id);
                error_print(format!(
                    "ANIMATION: (PlayExplosion Error) No 3d or controllers found for '{}' ({:08X}).",
                    name, id
                ));
            }
        }
        finish(reference_id, 1);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00537ef0 (canon 23377-23617): add an item (second form). Form,
// count, condition (float) and silent are extracted (failure -> false).
// With a reference: its level is read (false argument), a container is
// constructed, and the form type selects the leveled form (0x34), the
// list form (0x55), or a plain object when the editor-actor check
// passes. The leveled path receives the level and count narrowed to
// unsigned short and a false flag. The list path (only with a non-zero
// count) walks while the node exists and is not empty, advancing
// before the eligibility check, adding eligible entries with the
// count. The plain path adds the object when the count is non-zero.
// Otherwise the failure line prints with the script name. The
// condition apply (float) and the delivery (reference, silent == 1)
// run in order, then the container is destroyed.
// ---------------------------------------------------------------------------

pub struct FormListNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn add_item_leveled(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut f32, &mut i32) -> bool,
    reference: Option<usize>,
    level_of: &mut dyn FnMut(usize, bool) -> u32,
    container_new: &mut dyn FnMut(),
    form_type: &mut dyn FnMut(usize) -> u8,
    editor_actor: &mut dyn FnMut(usize) -> bool,
    leveled_add: &mut dyn FnMut(u16, u16, bool),
    list_nodes: &[FormListNode],
    list_head: &mut dyn FnMut(usize) -> usize,
    container_add: &mut dyn FnMut(usize, i32),
    error_print: &mut dyn FnMut(&str),
    script_name: &mut dyn FnMut() -> String,
    condition_apply: &mut dyn FnMut(f32),
    deliver: &mut dyn FnMut(usize, bool),
    container_drop: &mut dyn FnMut(),
) -> bool {
    let mut form: Option<usize> = None;
    let mut count = 0i32;
    let mut condition = 0.0f32;
    let mut silent = 0i32;
    if !extract(&mut form, &mut count, &mut condition, &mut silent) {
        return false;
    }
    if let Some(reference_id) = reference {
        let level = level_of(reference_id, false);
        container_new();
        let form_id = form.expect("canon reads the form type unconditionally");
        let mut leveled = false;
        let mut list = false;
        let mut object = false;
        match form_type(form_id) {
            0x34 => leveled = true,
            0x55 => list = true,
            _ => {
                if editor_actor(form_id) {
                    object = true;
                }
            }
        }
        if leveled {
            leveled_add(level as u16, count as u16, false);
        } else if list && count != 0 {
            let mut node = Some(list_head(form_id));
            while let Some(current) = node {
                let entry = list_nodes[current].item;
                if list_nodes[current].next.is_none() && entry.is_none() {
                    break;
                }
                node = list_nodes[current].next;
                let entry_id = entry.expect("canon dereferences the list entry");
                if editor_actor(entry_id) {
                    container_add(entry_id, count);
                }
            }
        } else if object && count != 0 {
            container_add(form_id, count);
        } else {
            let name = script_name();
            error_print(&name);
        }
        condition_apply(condition);
        deliver(reference_id, silent == 1);
        container_drop();
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00522c30 (canon 47624-47867): reset an object's transform. No
// object or no scene object returns true early. The rotation is
// rebuilt from the identity: the position is zeroed first, then the
// X, Y and Z rotation matrices (each built from a fresh read of the
// rotation vector) are multiplied in that order. The scene object
// takes the position vector and the composed rotation; when the
// object's check fails, the scene update runs with a default update
// record (time 0.0f, all flags false).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mat3 {
    pub m: [f32; 9],
}

impl Mat3 {
    pub fn identity() -> Self {
        Mat3 { m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] }
    }
    pub fn x_rotation(sin: f32, cos: f32) -> Self {
        // Canon layout: rows (1,0,0), (0,c,s), (0,-s,c) in field order.
        Mat3 { m: [1.0, 0.0, 0.0, 0.0, cos, sin, 0.0, -sin, cos] }
    }
    pub fn y_rotation(sin: f32, cos: f32) -> Self {
        Mat3 { m: [cos, 0.0, -sin, 0.0, 1.0, 0.0, sin, 0.0, cos] }
    }
    pub fn z_rotation(sin: f32, cos: f32) -> Self {
        Mat3 { m: [cos, sin, 0.0, -sin, cos, 0.0, 0.0, 0.0, 1.0] }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn reset_transform(
    object: Option<usize>,
    scene_object: &mut dyn FnMut(usize) -> Option<usize>,
    set_position_zero: &mut dyn FnMut(usize),
    rotation_vector: &mut dyn FnMut(usize) -> [f32; 3],
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
    multiply: &mut dyn FnMut(&Mat3, &Mat3) -> Mat3,
    position_vector: &mut dyn FnMut(usize) -> [f32; 3],
    set_translate: &mut dyn FnMut(usize, [f32; 3]),
    set_rotation: &mut dyn FnMut(usize, &Mat3),
    check: &mut dyn FnMut(usize) -> bool,
    update: &mut dyn FnMut(usize),
) -> bool {
    let obj = match object {
        Some(o) => o,
        None => return true,
    };
    let scene = match scene_object(obj) {
        Some(s) => s,
        None => return true,
    };
    let mut composed = Mat3::identity();
    set_position_zero(obj);
    let (s, c) = sin_cos(rotation_vector(obj)[0]);
    composed = multiply(&Mat3::x_rotation(s, c), &composed);
    let (s, c) = sin_cos(rotation_vector(obj)[1]);
    composed = multiply(&Mat3::y_rotation(s, c), &composed);
    let (s, c) = sin_cos(rotation_vector(obj)[2]);
    composed = multiply(&Mat3::z_rotation(s, c), &composed);
    let position = position_vector(obj);
    set_translate(scene, position);
    set_rotation(scene, &composed);
    if !check(obj) {
        update(scene);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052f850 (canon 54392-54635): cast at a target. Without a self
// reference nothing runs. Target, value and mode (initialised to 3)
// are extracted (failure -> false). When the target exists and its
// actor check passes, its process (when present) receives the apply
// with (actor, self position by value, value, mode, self).
// ---------------------------------------------------------------------------

pub fn cast_at_target(
    self_ref: Option<usize>,
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut i32) -> bool,
    is_actor: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    apply: &mut dyn FnMut(usize, usize, [f32; 3], i32, i32, usize),
) -> bool {
    if let Some(self_id) = self_ref {
        let mut target: Option<usize> = None;
        let mut value = 0i32;
        let mut mode = 3i32;
        if !extract(&mut target, &mut value, &mut mode) {
            return false;
        }
        if let Some(target_id) = target {
            if is_actor(target_id) {
                if let Some(process) = process_of(target_id) {
                    let position = position_of(self_id);
                    apply(process, target_id, position, value, mode, self_id);
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00529c30 (canon 15047-15291): set the force-run state. With a cast
// target: the result is set to 1.0 before extraction; extraction
// failure returns false (leaving the result set). The target's
// enabled byte becomes whether an extracted run result exists. The
// console print receives the extracted pointer value (modelled as the
// boolean). Format read from the binary.
// ---------------------------------------------------------------------------

pub fn set_force_run(
    cast_target: &mut dyn FnMut() -> Option<usize>,
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    target_enabled: &mut [bool],
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, bool),
    result: &mut f64,
) -> bool {
    if let Some(target) = cast_target() {
        *result = 1.0;
        let mut value: Option<usize> = None;
        if !extract(&mut value) {
            return false;
        }
        target_enabled[target] = value.is_some();
        if print_enabled {
            print_line("SetForceRun >> %0.2f", value.is_some());
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005379f0 (canon 48005-48251): show an inventory listing. With an
// object: the actor is the object itself when its actor check passes.
// A positive entry count prints the header (name via the name check
// or the reference name getter, id, count), then each entry: missing
// entries are skipped without deletion; present entries print by item
// type (0x18 armour, 0x28 weapon, default), with the worn suffix and,
// for weapons, the cannot-equip suffix when an actor exists and its
// check fails; container contents print their header and each node
// (full names through the guarded helper). Every present entry is
// deleted after processing. The guarded full-name helper sets the
// guard byte, reads the name, clears the byte, and returns the name
// when non-empty; otherwise it resolves the component name, falling
// back to the empty string.
// ---------------------------------------------------------------------------

pub struct InventoryEntry {
    pub item: Option<usize>,
    pub count: i32,
    pub worn: bool,
    pub value_a: f32,
    pub value_b: f32,
}

pub struct ContainerNode {
    pub form: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn show_inventory(
    object: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    entry_count: &mut dyn FnMut(usize) -> i32,
    name_check: &mut dyn FnMut(usize) -> bool,
    form_name: &mut dyn FnMut(usize) -> String,
    reference_name: &mut dyn FnMut(usize) -> String,
    id_of: &mut dyn FnMut(usize) -> u32,
    entry_at: &mut dyn FnMut(usize, u32) -> Option<usize>,
    entries: &[InventoryEntry],
    delete_entry: &mut dyn FnMut(usize),
    item_type: &mut dyn FnMut(usize) -> u8,
    item_name_fallback: &mut dyn FnMut(usize) -> String,
    can_equip: &mut dyn FnMut(usize, usize) -> bool,
    extra_container: &mut dyn FnMut(usize) -> Option<usize>,
    container_nodes: &[ContainerNode],
    container_head: &mut dyn FnMut(usize) -> usize,
    component_name: &mut dyn FnMut(usize) -> Option<String>,
    guard: &mut u8,
    print_line: &mut dyn FnMut(String),
) -> bool {
    fn display_name(
        form: usize,
        name_check: &mut dyn FnMut(usize) -> bool,
        form_name: &mut dyn FnMut(usize) -> String,
        fallback: &mut dyn FnMut(usize) -> String,
    ) -> String {
        if name_check(form) {
            form_name(form)
        } else {
            fallback(form)
        }
    }
    if let Some(obj) = object {
        let actor = if is_actor(obj) { Some(obj) } else { None };
        let count = entry_count(obj);
        if count > 0 {
            let ref_name = if name_check(obj) { form_name(obj) } else { reference_name(obj) };
            let id = id_of(obj);
            print_line(format!("{} ({:08X}) has {} items:", ref_name, id, count));
            let mut i = 0u32;
            loop {
                if let Some(entry_id) = entry_at(obj, i) {
                    let entry = &entries[entry_id];
                    if let Some(item) = entry.item {
                        let worn = if entry.worn { " - Worn" } else { "" };
                        match item_type(item) {
                            0x18 => {
                                let name = display_name(item, name_check, form_name, item_name_fallback);
                                let item_id = id_of(item);
                                print_line(format!(
                                    "{} - {} ({:08X}) ({:.0},{:.2}%){}",
                                    entry.count, name, item_id, entry.value_a, entry.value_b, worn
                                ));
                            }
                            0x28 => {
                                let cannot = match actor {
                                    Some(actor_id) if !can_equip(actor_id, item) => " [CANNOT EQUIP]",
                                    _ => "",
                                };
                                let name = display_name(item, name_check, form_name, item_name_fallback);
                                let item_id = id_of(item);
                                print_line(format!(
                                    "{} - {} ({:08X}) ({:.0},{:.2}%){}{}",
                                    entry.count, name, item_id, entry.value_a, entry.value_b, worn, cannot
                                ));
                            }
                            _ => {
                                let name = display_name(item, name_check, form_name, item_name_fallback);
                                let item_id = id_of(item);
                                print_line(format!("{} - {} ({:08X}){}", entry.count, name, item_id, worn));
                            }
                        }
                        if let Some(container) = extra_container(item) {
                            let name = display_name(container, name_check, form_name, item_name_fallback);
                            let container_id = id_of(container);
                            print_line(format!("  === {} ({:08X}) ===", name, container_id));
                            let mut node = Some(container_head(container));
                            while let Some(current) = node {
                                let form = container_nodes[current].form;
                                node = container_nodes[current].next;
                                let form_id = form.expect("canon dereferences the node form");
                                let full = full_name(form_id, form_name, component_name, guard);
                                let form_ref_id = id_of(form_id);
                                print_line(format!("  ---> {} ({:08X})", full, form_ref_id));
                            }
                        }
                    }
                    delete_entry(entry_id);
                }
                i += 1;
                if i >= count as u32 {
                    break;
                }
            }
        }
    }
    true
}

fn full_name(
    form: usize,
    form_name: &mut dyn FnMut(usize) -> String,
    component_name: &mut dyn FnMut(usize) -> Option<String>,
    guard: &mut u8,
) -> String {
    if *guard == 0 {
        *guard = 1;
        let text = form_name(form);
        *guard = 0;
        if !text.is_empty() {
            return form_name(form);
        }
    }
    component_name(form).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// 0x00532690 (canon 33403-33657): play an animation group. Group and
// flag are extracted (failure -> false). With a reference: the flag
// 0x10000000 is set first. When a child exists and the reference is
// ready, the cast actor's group id starts the child animation (flag,
// -1, -1); a non-zero group then sets the actor state (0xe, child
// field), while a zero group with actor state 0xe clears it (-1, 0).
// Otherwise, for groups other than 0xff, the controller path runs:
// node, model and its check must pass; the controller is looked up by
// the inner name, then by the model name; the named sequence (group
// index into the name table) starts after deactivating every sequence
// whose name compares non-zero against the first table name (the
// comparison is used exactly as written), with the flag selecting the
// start variant (0, 1, 1.0f, flag * 0.1f, 0) or (0, 0, 1.0f, 0.0f, 0);
// the sequence field 0x48 becomes the negative float maximum and the
// controller flags gain bit 8. The three error lines follow the canon
// structure, and finish (1) runs whenever a reference exists.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn play_animation_group(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    reference: Option<usize>,
    set_flag: &mut dyn FnMut(usize, u32),
    child_of: &mut dyn FnMut(usize) -> Option<usize>,
    is_ready: &mut dyn FnMut(usize) -> bool,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    group_id: &mut dyn FnMut(usize, i32, i32, i32, i32) -> u16,
    child_field: &mut dyn FnMut(usize) -> i32,
    start_child: &mut dyn FnMut(usize, u16, i32, i32, i32),
    actor_state: &mut dyn FnMut(usize) -> i32,
    set_actor_state: &mut dyn FnMut(usize, i32, i32),
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    model_of: &mut dyn FnMut(usize) -> Option<usize>,
    model_check: &mut dyn FnMut(usize) -> bool,
    inner_name: &mut dyn FnMut(usize) -> String,
    model_name: &mut dyn FnMut(usize) -> String,
    find_controller: &mut dyn FnMut(&str) -> Option<usize>,
    table_name: &mut dyn FnMut(i32) -> String,
    find_sequence: &mut dyn FnMut(usize, &str) -> Option<usize>,
    sequence_count: &mut dyn FnMut(usize) -> u32,
    sequence_at: &mut dyn FnMut(usize, u32) -> usize,
    sequence_name: &mut dyn FnMut(usize) -> String,
    compare: &mut dyn FnMut(&str, &str) -> i32,
    deactivate: &mut dyn FnMut(usize, usize, f32),
    start_sequence: &mut dyn FnMut(usize, usize, i32, i32, f32, f32, i32),
    sequence_fields: &mut [f32],
    controller_flags: &mut [u16],
    error_print: &mut dyn FnMut(String),
    editor_id: &mut dyn FnMut(usize) -> String,
    script_editor_id: &mut dyn FnMut() -> String,
    id_of: &mut dyn FnMut(usize) -> u32,
    finish: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut group = 0i32;
    let mut flag = 0i32;
    if !extract(&mut group, &mut flag) {
        return false;
    }
    if let Some(reference_id) = reference {
        set_flag(reference_id, 0x1000_0000);
        let mut handled = false;
        if child_of(reference_id).is_some() && is_ready(reference_id) {
            handled = true;
            let actor = cast_actor(reference_id).expect("canon dereferences the cast actor");
            let child = child_of(reference_id).expect("canon re-reads the child getter");
            let id = group_id(actor, group, 0, 0, 0);
            start_child(child, id, flag, -1, -1);
            if group != 0 {
                let child = child_of(reference_id).expect("canon re-reads the child getter");
                let field = child_field(child);
                set_actor_state(actor, 0xe, field);
            } else if actor_state(actor) == 0xe {
                set_actor_state(actor, -1, 0);
            }
        }
        if !handled && group != 0xff {
            let chain = node_of(reference_id).and_then(|node| model_of(node));
            match chain {
                Some(model) if model_check(model) => {
                    let inner = inner_name(model);
                    let mut controller = find_controller(&inner);
                    if controller.is_none() {
                        let name = model_name(model);
                        controller = find_controller(&name);
                    }
                    match controller {
                        Some(controller_id) => {
                            let group_name = table_name(group);
                            match find_sequence(controller_id, &group_name) {
                                Some(sequence) => {
                                    let first_name = table_name(0);
                                    let count = sequence_count(controller_id);
                                    for i in 0..count {
                                        let other = sequence_at(controller_id, i);
                                        let name = sequence_name(other);
                                        if compare(&name, &first_name) != 0 {
                                            deactivate(controller_id, other, 0.0);
                                        }
                                    }
                                    if flag != 0 {
                                        let t = flag as f32 * 0.1f32;
                                        start_sequence(controller_id, sequence, 0, 1, 1.0, t, 0);
                                    } else {
                                        start_sequence(controller_id, sequence, 0, 0, 1.0, 0.0, 0);
                                    }
                                    sequence_fields[sequence] = -3.402823466e+38f32;
                                    controller_flags[controller_id] |= 8;
                                }
                                None => {
                                    let script = script_editor_id();
                                    let name = table_name(group);
                                    let editor = editor_id(reference_id);
                                    let id = id_of(reference_id);
                                    error_print(format!(
                                        "SCRIPT: '{}' (PlayGroup Error) Sequence '{}' not found for '{}' ({:08X}).",
                                        script, name, editor, id
                                    ));
                                }
                            }
                        }
                        None => {
                            let script = script_editor_id();
                            let editor = editor_id(reference_id);
                            let id = id_of(reference_id);
                            error_print(format!(
                                "SCRIPT: '{}' (PlayGroup Error) No NiControllerManager found for '{}' ({:08X}).",
                                script, editor, id
                            ));
                        }
                    }
                }
                _ => {
                    let script = script_editor_id();
                    let editor = editor_id(reference_id);
                    let id = id_of(reference_id);
                    error_print(format!(
                        "SCRIPT: '{}' (PlayGroup Error) No 3d or controllers found for '{}' ({:08X}).",
                        script, editor, id
                    ));
                }
            }
        }
        finish(reference_id, 1);
    }
    true
}
