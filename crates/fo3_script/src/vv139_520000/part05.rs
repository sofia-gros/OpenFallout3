//! Part 05: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00532410 (canon 23788-24050): move a reference along an axis. Axis
// (byte) and value (float, initialised 0.0f) are extracted (failure ->
// false). When the object exists and its movable check fails: the
// console line prints when the thread flag is set, the script error
// prints when the registry does not contain the script id, and the
// function returns true early. Otherwise the notify path runs when
// the global counter is above 1, else the direct move. String
// contents read from the binary.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn move_reference_axis(
    extract: &mut dyn FnMut(&mut u8, &mut f32) -> bool,
    object: Option<usize>,
    script: usize,
    movable: &mut dyn FnMut(usize) -> bool,
    print_enabled: bool,
    print_line: &mut dyn FnMut(String),
    registry_contains: &mut dyn FnMut(u32) -> bool,
    error_print: &mut dyn FnMut(String),
    editor_id: &mut dyn FnMut(usize) -> String,
    id_of: &mut dyn FnMut(usize) -> u32,
    global_counter: i32,
    notify: &mut dyn FnMut(Option<usize>, u32, u8, f32),
    direct_move: &mut dyn FnMut(Option<usize>, u8, f32),
) -> bool {
    let mut axis = 0u8;
    let mut value = 0.0f32;
    if !extract(&mut axis, &mut value) {
        return false;
    }
    if let Some(obj) = object {
        if !movable(obj) {
            if print_enabled {
                let editor = editor_id(obj);
                print_line(format!("{} cannot be moved.", editor));
            }
            let script_id = id_of(script);
            if !registry_contains(script_id) {
                let script_editor = editor_id(script);
                let editor = editor_id(obj);
                let obj_id = id_of(obj);
                error_print(format!(
                    "SCRIPTS: Script '{}' ({:08X}) is attempting to move reference '{}' ({:08X}), but it cannot be moved",
                    script_editor, script_id, editor, obj_id
                ));
            }
            return true;
        }
    }
    if global_counter > 1 {
        notify(object, 0x1007, axis, value);
    } else {
        direct_move(object, axis, value);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00528de0 (canon 49878-50141): update an actor's state. A value is
// extracted (failure -> false). With an object that casts to an
// actor: the state setter runs with the value; when the actor's
// active byte is set, a special actor takes the base apply (actor, 1,
// 1, 1) and returns true early, otherwise the base apply runs with
// the actor's state for argument 1.
// ---------------------------------------------------------------------------

pub fn update_actor_state(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    set_state: &mut dyn FnMut(usize, i32),
    actor_active: &mut dyn FnMut(usize) -> bool,
    actor_special: &mut dyn FnMut(usize) -> bool,
    base_of: &mut dyn FnMut(usize) -> usize,
    base_apply_special: &mut dyn FnMut(usize, usize, i32, i32, i32),
    get_state: &mut dyn FnMut(usize, i32) -> i32,
    base_apply: &mut dyn FnMut(usize, usize, i32),
) -> bool {
    let mut value = 0i32;
    if !extract(&mut value) {
        return false;
    }
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            set_state(actor, value);
            if actor_active(actor) {
                if actor_special(actor) {
                    let base = base_of(actor);
                    base_apply_special(base, actor, 1, 1, 1);
                    return true;
                }
                let base = base_of(actor);
                let state = get_state(actor, 1);
                base_apply(base, actor, state);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005377f0 (canon 34827-35093): set a combat group strategy. The
// name buffer starts as the empty string; extraction failure -> false.
// The object is dereferenced unconditionally (a missing object traps,
// as in canon). A non-actor prints the not-an-actor line (name via
// the editor check or the plain name getter) and returns. A missing
// combat controller prints the not-in-combat line the same way. A
// group with fewer than 2 members prints its line (ungated). An empty
// name clears the strategy and prints the cleared line when logging.
// A found strategy is set and printed when logging; a missing one
// prints the unknown line when logging.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn set_group_strategy(
    extract: &mut dyn FnMut(&mut String) -> bool,
    object: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    name_check: &mut dyn FnMut(usize) -> bool,
    editor_name: &mut dyn FnMut(usize) -> String,
    plain_name: &mut dyn FnMut(usize) -> String,
    combat_controller: &mut dyn FnMut(usize) -> Option<usize>,
    group_of: &mut dyn FnMut(usize) -> usize,
    member_count: &mut dyn FnMut(usize) -> u32,
    set_strategy: &mut dyn FnMut(usize, Option<usize>),
    find_strategy: &mut dyn FnMut(&str) -> Option<usize>,
    strategy_name: &mut dyn FnMut(usize) -> String,
    logging: bool,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut name = String::new();
    if !extract(&mut name) {
        return false;
    }
    let obj = object.expect("canon dereferences the object");
    let display = |name_check: &mut dyn FnMut(usize) -> bool,
                   editor_name: &mut dyn FnMut(usize) -> String,
                   plain_name: &mut dyn FnMut(usize) -> String|
     -> String {
        if name_check(obj) {
            editor_name(obj)
        } else {
            plain_name(obj)
        }
    };
    if !is_actor(obj) {
        let shown = display(name_check, editor_name, plain_name);
        print_line(format!("{} is not an actor", shown));
        return true;
    }
    let controller = match combat_controller(obj) {
        Some(c) => c,
        None => {
            let shown = display(name_check, editor_name, plain_name);
            print_line(format!("{} is not in combat", shown));
            return true;
        }
    };
    let group = group_of(controller);
    if member_count(group) < 2 {
        print_line("The combat group has only one member".to_string());
        return true;
    }
    if name.is_empty() {
        set_strategy(group, None);
        if logging {
            print_line("Group strategy cleared".to_string());
        }
        return true;
    }
    match find_strategy(&name) {
        Some(strategy) => {
            set_strategy(group, Some(strategy));
            if logging {
                let shown = strategy_name(strategy);
                print_line(format!("Group strategy set to: {}", shown));
            }
        }
        None => {
            if logging {
                print_line(format!("Unknown strategy '{}'", name));
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00521ab0 (canon 18370-18637): set an actor value. The value index
// and the value are extracted (failure -> false). With an actor cast:
// when the value's info entry is not script-locked (flag bit 14), the
// setter runs and the function returns true. Otherwise the locked
// line prints when the debug byte is set, naming the value through
// the name table.
// ---------------------------------------------------------------------------

pub fn set_actor_value_guarded(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    script_locked: &mut dyn FnMut(i32) -> bool,
    set_value: &mut dyn FnMut(usize, i32, i32),
    print_enabled: bool,
    value_name: &mut dyn FnMut(i32) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut actor_value = 0i32;
    let mut value = 0i32;
    if !extract(&mut actor_value, &mut value) {
        return false;
    }
    if let Some(actor) = cast_actor() {
        if !script_locked(actor_value) {
            set_value(actor, actor_value, value);
            return true;
        }
        if print_enabled {
            let name = value_name(actor_value);
            print_line(format!(
                "Actor Value '{}' cannot be modified in scripts or the console.",
                name
            ));
        }
    }
    true
}
