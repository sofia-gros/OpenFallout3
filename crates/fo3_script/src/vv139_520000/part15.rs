//! Part 15: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0052b560 (canon 10507-10986): set the process value with
// clamping. The float is extracted (failure -> false); a missing
// actor falls back to the player. When the actor validity check
// passes and a process exists, the value is clamped by the two
// helpers defined in the same canon excerpt — below the double 0.0
// becomes 0.0, above the double 1.0 becomes 1.0 (both constants
// verified as f64 in the binary), each result narrowing back to
// float — then the process setter and the actor apply run.
// ---------------------------------------------------------------------------

pub fn set_process_value_clamped(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    actor: Option<usize>,
    player: usize,
    is_valid: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    process_set: &mut dyn FnMut(usize, f32),
    actor_apply: &mut dyn FnMut(usize),
) -> bool {
    let mut value = 0.0f32;
    if !extract(&mut value) {
        return false;
    }
    let actor_id = actor.unwrap_or(player);
    if is_valid(actor_id) {
        if let Some(process) = process_of(actor_id) {
            if (value as f64) < 0.0 {
                value = 0.0;
            }
            if (value as f64) > 1.0 {
                value = 1.0;
            }
            process_set(process, value);
            actor_apply(actor_id);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052bd20 (canon 30320-31186): set refraction. The float is
// extracted (failure -> false); a missing object falls back to the
// player. The value clamps to [0, 10] (max of min). With a cast actor
// whose process field exists: the process apply takes the value; when
// both global gates pass (flag set and counter >= 2), the sampled t
// drives the branches — t > 0: the actor call with 1.0, then x is
// computed in double (1.0 - t / 100.0; the binary divides by the
// double 100.0 at file offset 0x9b9130, LE bytes
// 00 00 00 00 00 00 59 40) and narrowed to float, then the
// remapped y (inputs fetched in written order) applied with mode 1;
// t <= 0 with v > 0: mode 1 with v; otherwise mode 0 with 0.0 and the
// actor refresh. The debug print (thread flag) closes with the name
// and the value promoted to double.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn set_refraction(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    object: Option<usize>,
    player: usize,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    process_apply: &mut dyn FnMut(usize, f32),
    gate_flag: bool,
    gate_counter: i32,
    sample_inner: &mut dyn FnMut(f32, f32) -> f32,
    sample: &mut dyn FnMut(f32, f32) -> f32,
    actor_call_410: &mut dyn FnMut(usize, f32),
    remap_input_a: &mut dyn FnMut() -> f32,
    remap_input_b: &mut dyn FnMut() -> f32,
    remap: &mut dyn FnMut(f32, f32, f32, f32, f32) -> f32,
    actor_call_380: &mut dyn FnMut(usize, i32, f32),
    actor_refresh: &mut dyn FnMut(usize),
    print_enabled: bool,
    object_name: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut v = 0.0f32;
    if !extract(&mut v) {
        return false;
    }
    let object_id = object.unwrap_or(player);
    v = v.min(10.0).max(0.0);
    if let Some(actor) = cast_actor(object_id) {
        if let Some(process) = process_of(actor) {
            process_apply(process, v);
            if gate_flag && gate_counter >= 2 {
                let inner = sample_inner(0.0, 0.0);
                let t = sample(1.0, inner);
                if t > 0.0 {
                    actor_call_410(actor, 1.0);
                    let x = (1.0 - t as f64 / 100.0) as f32;
                    let a = remap_input_a();
                    let b = remap_input_b();
                    let y = remap(a, b, 0.0, 1.0, x);
                    actor_call_380(actor, 1, y);
                } else if v > 0.0 {
                    actor_call_380(actor, 1, v);
                } else {
                    actor_call_380(actor, 0, 0.0);
                    actor_refresh(actor);
                }
            }
            if print_enabled {
                let name = object_name(object_id);
                print_line(format!("{} refraction has been set to {:.6}", name, v as f64));
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052ebc0 (canon 50336-50716): get the grabbed reference. The result
// starts at 0.0 and the id at 0. With a player target, the id takes
// the target's id field and converts into the result. The debug print
// (console flag) takes the id. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn get_grabbed_reference(
    player_target: &mut dyn FnMut() -> Option<usize>,
    id_of: &mut dyn FnMut(usize) -> u32,
    convert: &mut dyn FnMut(&u32, &mut f64),
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, u32),
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut id = 0u32;
    if let Some(target) = player_target() {
        id = id_of(target);
        convert(&id, result);
    }
    if print_enabled {
        print_line("GetPlayerGrabbedRef >> (%08x)", id);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052ec90 (canon 29671-30243): create a reference from a form. The
// result starts at 0.0; form, count (default 4) and owner are
// extracted (failure -> false). With a form passing its check and an
// object: the form type selects the allocation (0x2a character, 0x2b
// creature, otherwise none). With an allocation: the owner applies
// when present; the count list initialises; the flag call takes
// 0x40000000; the cell setter takes the object's cell field; the base
// setter runs; the base data check may apply the base to the new
// object; the placement cell is the object's cell field, cleared when
// its flag bit 0 is off; the world comes from the object getter; the
// place call takes (object field 1C, object position, object
// rotation, cell, world, new object, 0, 0); the new object's flags
// clear bit 0x200000; its id converts into the result.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn create_reference(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut Option<usize>) -> bool,
    form_check: &mut dyn FnMut(usize) -> bool,
    form_type: &mut dyn FnMut(usize) -> i32,
    allocate: &mut dyn FnMut(i32) -> Option<usize>,
    set_owner: &mut dyn FnMut(usize, usize),
    init_count: &mut dyn FnMut(usize, i32),
    flag_call: &mut dyn FnMut(usize, i32),
    object_cell: &mut dyn FnMut(usize) -> usize,
    set_cell: &mut dyn FnMut(usize, usize),
    set_base: &mut dyn FnMut(usize, usize),
    base_data_check: &mut dyn FnMut(usize) -> bool,
    base_data_apply: &mut dyn FnMut(usize, usize),
    cell_flags: &mut dyn FnMut(usize) -> u32,
    world_of: &mut dyn FnMut(usize) -> Option<usize>,
    field_1c: &mut dyn FnMut(usize) -> i32,
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    rotation_of: &mut dyn FnMut(usize) -> [f32; 3],
    place: &mut dyn FnMut(i32, [f32; 3], [f32; 3], Option<usize>, Option<usize>, usize, i32, i32),
    clear_flag_bit: &mut dyn FnMut(usize, u32),
    id_of: &mut dyn FnMut(usize) -> u32,
    convert: &mut dyn FnMut(&u32, &mut f64),
    object: Option<usize>,
    result: &mut f64,
) -> bool {
    let mut form: Option<usize> = None;
    let mut count = 4i32;
    let mut owner: Option<usize> = None;
    *result = 0.0;
    if !extract(&mut form, &mut count, &mut owner) {
        return false;
    }
    if let Some(form_id) = form {
        if form_check(form_id) {
            let obj = match object {
                Some(o) => o,
                None => return true,
            };
            let kind = form_type(form_id);
            let created = match kind {
                0x2a | 0x2b => allocate(kind),
                _ => None,
            };
            if let Some(new_object) = created {
                if let Some(owner_id) = owner {
                    set_owner(new_object, owner_id);
                }
                init_count(new_object, count);
                flag_call(new_object, 0x4000_0000);
                let cell_field = object_cell(obj);
                set_cell(new_object, cell_field);
                set_base(new_object, form_id);
                if base_data_check(form_id) {
                    base_data_apply(form_id, new_object);
                }
                let mut cell = Some(object_cell(obj));
                if let Some(cell_id) = cell {
                    if cell_flags(cell_id) & 1 == 0 {
                        cell = None;
                    }
                }
                let world = world_of(obj);
                let n = field_1c(new_object);
                let position = position_of(obj);
                let rotation = rotation_of(obj);
                place(n, position, rotation, cell, world, new_object, 0, 0);
                clear_flag_bit(new_object, 0x200000);
                let id = id_of(new_object);
                convert(&id, result);
            }
        }
    }
    true
}
