//! Part 12: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x005267b0 (canon 25663-26338): drop or pick up an item. Item and
// flag are extracted (failure -> false). With a reference whose cast
// actor has a process: flag clear removes the item from the process
// (getter re-read) and clears it from the extra data; flag set moves
// the actor to the item position, adds the item to the process and
// sets the item flag. The changed mark (0x80000000) runs last in both
// paths.
// ---------------------------------------------------------------------------

pub fn drop_or_pick_up(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32) -> bool,
    reference: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    process_remove: &mut dyn FnMut(usize, usize),
    extra_clear: &mut dyn FnMut(usize, usize),
    move_to_item: &mut dyn FnMut(usize, [f32; 3]),
    item_position: &mut dyn FnMut(usize) -> [f32; 3],
    process_add: &mut dyn FnMut(usize, usize),
    set_item_flag: &mut dyn FnMut(usize, bool),
    mark_changed: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut item: Option<usize> = None;
    let mut flag = 0i32;
    if !extract(&mut item, &mut flag) {
        return false;
    }
    if let (Some(reference_id), Some(item_id)) = (reference, item) {
        if let Some(actor) = cast_actor(reference_id) {
            if process_of(actor).is_some() {
                if flag == 0 {
                    let process = process_of(actor).expect("checked above");
                    process_remove(process, item_id);
                    extra_clear(actor, item_id);
                } else {
                    let position = item_position(item_id);
                    move_to_item(actor, position);
                    let process = process_of(actor).expect("checked above");
                    process_add(process, item_id);
                    set_item_flag(item_id, true);
                }
                mark_changed(actor, 0x8000_0000);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005268c0 (canon 52007-52538): reset the actor state list. With an
// object whose cast actor exists: the state list clears with 0; with
// a process, the first flag sets (1), the actor refresh runs, and the
// second flag clears (0) through a re-read of the process field.
// ---------------------------------------------------------------------------

pub fn reset_actor_state(
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    clear_state: &mut dyn FnMut(usize, i32),
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    set_first: &mut dyn FnMut(usize, i32),
    refresh: &mut dyn FnMut(usize),
    set_second: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            clear_state(actor, 0);
            if let Some(process) = process_of(actor) {
                set_first(process, 1);
                refresh(actor);
                let process = process_of(actor).expect("checked above");
                set_second(process, 0);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005282c0 (canon 34139-34826): equip an item. The form is
// extracted (failure -> false). The cast actor is dereferenced by the
// conversation check before the null check in canon (a missing actor
// traps there, modelled with expect): in conversation, the stop slot
// runs. With a form and a process: the old item (process getter) is
// removed from the extra data with 0x800 and unequipped through the
// process slots; the clear slot runs with 0; the new form is added
// with 0x200 and equipped; a form field of -1 triggers the form apply
// with the actor value; the actor state is recomputed from field 3C
// and the slot result over field 28; the form flag sets (1); the
// actor slot runs with (form, 0, 0). Then the process is re-read:
// with a process whose field 28 is non-zero, its field 20 takes the
// manager time minus 1.0 (the subtraction is double — the binary
// loads the double 1.0 at file offset 0x9b22a8, LE bytes
// 00 00 00 00 00 00 f0 3f — and the store narrows to float), and
// field 28 equal to 1 (re-read through
// the actor) fires the two manager calls; without it, a player actor
// sets the byte at offset 0x6e7.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn equip_item(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    in_conversation: &mut dyn FnMut(usize) -> bool,
    stop_slot: &mut dyn FnMut(usize),
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    old_item: &mut dyn FnMut(usize) -> Option<usize>,
    extra_apply: &mut dyn FnMut(usize, usize, i32),
    unequip_slot: &mut dyn FnMut(usize, usize, usize),
    clear_slot: &mut dyn FnMut(usize, i32),
    equip_slot: &mut dyn FnMut(usize, usize, usize),
    form_field18: &mut dyn FnMut(usize) -> i32,
    form_apply: &mut dyn FnMut(usize, f32),
    actor_value: &mut dyn FnMut(usize) -> f32,
    actor_field3c: &mut dyn FnMut(usize) -> i32,
    actor_field28: &mut dyn FnMut(usize) -> usize,
    slot_1f4: &mut dyn FnMut(usize, usize) -> usize,
    combine: &mut dyn FnMut(usize, i32, usize) -> f32,
    set_state_value: &mut dyn FnMut(usize, f32),
    form_set_flag: &mut dyn FnMut(usize, i32),
    slot_2f4: &mut dyn FnMut(usize, usize, i32, i32),
    process_field28: &mut dyn FnMut(usize) -> i32,
    set_process_field20: &mut dyn FnMut(usize, f32),
    manager_time: &mut dyn FnMut() -> f64,
    manager_call_a: &mut dyn FnMut(usize, i32),
    manager_call_b: &mut dyn FnMut(usize, i32, i32, i32, i32),
    player: usize,
    set_player_byte_6e7: &mut dyn FnMut(),
) -> bool {
    let mut form: Option<usize> = None;
    if !extract(&mut form) {
        return false;
    }
    let actor = cast_actor().expect("canon dereferences the actor first");
    if in_conversation(actor) {
        stop_slot(actor);
    }
    let form_id = match form {
        Some(f) => f,
        None => return true,
    };
    if let Some(process) = process_of(actor) {
        if let Some(old) = old_item(process) {
            extra_apply(old, actor, 0x800);
            let process = process_of(actor).expect("checked above");
            unequip_slot(process, actor, old);
        }
        let process = process_of(actor).expect("checked above");
        clear_slot(process, 0);
        extra_apply(form_id, actor, 0x200);
        let process = process_of(actor).expect("checked above");
        equip_slot(process, actor, form_id);
        if form_field18(form_id) == -1 {
            let value = actor_value(actor);
            form_apply(form_id, value);
        }
        let field3c = actor_field3c(actor);
        let field28 = actor_field28(actor);
        let r = slot_1f4(actor, field28);
        let combined = combine(actor, field3c, r);
        set_state_value(actor, combined);
        form_set_flag(form_id, 1);
        slot_2f4(actor, form_id, 0, 0);
        let process = process_of(actor);
        match process {
            Some(process_id) if process_field28(process_id) != 0 => {
                let time = manager_time() - 1.0;
                set_process_field20(process_id, time as f32);
                let process = process_of(actor).expect("checked above");
                if process_field28(process) == 1 {
                    manager_call_a(actor, 1);
                    let process = process_of(actor).expect("checked above");
                    let value = process_field28(process);
                    manager_call_b(actor, value, 0, 0, 0);
                }
            }
            _ => {
                if actor == player {
                    set_player_byte_6e7();
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00528490 (canon 53436-54318): reset an actor and its script
// state. With a cast actor: the state flag clears first. With a
// script from the getter: when its check passes, the saved script
// from the extra holder is applied into the extra data (1024) and the
// extra clear runs; otherwise the script itself is applied (1024),
// the process resets and updates with (actor, true). For the player,
// the player flag clears and the two getter results (true then false
// as first argument) each run their apply — a missing result traps,
// as in canon.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn reset_actor(
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    set_state: &mut dyn FnMut(usize, bool),
    script_of: &mut dyn FnMut(usize) -> Option<usize>,
    script_check: &mut dyn FnMut(usize) -> bool,
    saved_script: &mut dyn FnMut(usize) -> Option<usize>,
    extra_apply: &mut dyn FnMut(Option<usize>, usize, i32),
    extra_clear: &mut dyn FnMut(usize),
    process_reset: &mut dyn FnMut(usize),
    process_update: &mut dyn FnMut(usize, usize, bool),
    process_of: &mut dyn FnMut(usize) -> usize,
    player: usize,
    clear_player_flag: &mut dyn FnMut(),
    player_object: &mut dyn FnMut(bool, bool, bool) -> Option<usize>,
    object_apply: &mut dyn FnMut(usize),
) -> bool {
    if let Some(actor) = cast_actor() {
        set_state(actor, false);
        if let Some(script) = script_of(actor) {
            if script_check(script) {
                let saved = saved_script(actor);
                extra_apply(saved, actor, 1024);
                extra_clear(actor);
            } else {
                extra_apply(Some(script), actor, 1024);
                let process = process_of(actor);
                process_reset(process);
                let process = process_of(actor);
                process_update(process, actor, true);
            }
        }
        if actor == player {
            clear_player_flag();
            let first = player_object(true, true, false).expect("canon dereferences the result");
            object_apply(first);
            let second = player_object(false, true, false).expect("canon dereferences the result");
            object_apply(second);
        }
    }
    true
}
