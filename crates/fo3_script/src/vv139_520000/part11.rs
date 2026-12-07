//! Part 11: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00521c00 (canon 16404-16832): set an actor value (integer form).
// Index and value are extracted (failure -> false). With a cast
// object: when the definition is not read-only, the setter runs with
// (index, value, 0) and the function returns true at once; when it is
// read-only and the thread print flag is on, the cannot-modify line
// prints with the value's name. Format read from the binary.
// ---------------------------------------------------------------------------

pub fn set_actor_value_int(
    extract: &mut dyn FnMut(&mut u32, &mut i32) -> bool,
    cast_object: &mut dyn FnMut() -> Option<usize>,
    is_readonly: &mut dyn FnMut(u32) -> bool,
    set_value: &mut dyn FnMut(usize, u32, i32, i32),
    print_enabled: bool,
    value_name: &mut dyn FnMut(u32) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut index = 0u32;
    let mut value = 0i32;
    if !extract(&mut index, &mut value) {
        return false;
    }
    if let Some(object) = cast_object() {
        if !is_readonly(index) {
            set_value(object, index, value, 0);
            return true;
        }
        if print_enabled {
            let name = value_name(index);
            print_line(format!(
                "Actor Value '{}' cannot be modified in scripts or the console.",
                name
            ));
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00521ce0 (canon 21494-21848): damage an actor value. The index
// and float value are extracted (failure -> false). With a cast
// actor: flag bit 14 set prints the cannot-modify line when the
// console flag is on. Otherwise index 0x10 with the actor check
// passing applies (0, -value) through the special setter and returns
// true; else the value passes through the sign rule (bit 9 clear:
// v = -|v|, computed in double and narrowed) and the main setter runs
// with (index, v, 0), returning true.
// ---------------------------------------------------------------------------

pub fn damage_actor_value(
    extract: &mut dyn FnMut(&mut i32, &mut f32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    definition_flags: &mut dyn FnMut(i32) -> u32,
    special_check: &mut dyn FnMut(usize, i32) -> bool,
    special_set: &mut dyn FnMut(usize, i32, f32),
    main_set: &mut dyn FnMut(usize, i32, f32, i32),
    console_on: bool,
    value_name: &mut dyn FnMut(i32) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut av = 0i32;
    let mut value = 0.0f32;
    if !extract(&mut av, &mut value) {
        return false;
    }
    if let Some(actor) = cast_actor() {
        let flags = definition_flags(av);
        if ((flags >> 14) as u8 & 1) == 0 {
            if av == 0x10 && special_check(actor, 0) {
                special_set(actor, 0, -value);
                return true;
            }
            let mut v = value;
            let flags = definition_flags(av);
            if ((flags >> 9) as u8 & 1) == 0 {
                v = (v as f64).abs() as f32;
                v = -v;
            }
            main_set(actor, av, v, 0);
            return true;
        } else if console_on {
            let name = value_name(av);
            print_line(format!(
                "Actor Value '{}' cannot be modified in scripts or the console.",
                name
            ));
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00522fc0 (canon 36367-37311): start combat. The target is
// extracted (failure -> false). With an object whose cast actor
// exists, both alive (dead checks in order), and both processes
// present: an actor in conversation with a non-player target prints
// the combat warning and returns true. A player target with the
// player state set clears the player fields (5b4 = 0, 5b8 = true) and
// notifies the manager. The force flag is set when the actor is not
// ready. When the actor flag is clear, or a package exists that does
// not cover the target, the process start runs with the canon
// argument tuple. When not forced, the player flag 708 is set and the
// process finish runs. Finally, with both a package and a process
// package, the package apply runs with the process package and the
// actor value address modelled as a token. Format read from the
// binary.
// ---------------------------------------------------------------------------

pub struct CombatPlayerState {
    pub field_5b4: i32,
    pub field_5b8: bool,
    pub field_708: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn start_combat(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    is_dead: &mut dyn FnMut(usize, i32) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    in_conversation: &mut dyn FnMut(usize) -> bool,
    player: usize,
    player_state_set: &mut dyn FnMut() -> bool,
    player_state: &mut CombatPlayerState,
    notify_manager: &mut dyn FnMut(usize),
    is_ready: &mut dyn FnMut(usize) -> bool,
    actor_flag: &mut dyn FnMut(usize) -> bool,
    package_of: &mut dyn FnMut(usize) -> Option<usize>,
    package_covers: &mut dyn FnMut(usize, usize) -> bool,
    process_start: &mut dyn FnMut(usize, usize, usize, i32, i32, i32, i32, i32, bool, i32, i32, i32, i32, i32),
    process_finish: &mut dyn FnMut(usize, usize, usize),
    process_package: &mut dyn FnMut(usize) -> Option<usize>,
    package_apply: &mut dyn FnMut(usize, usize),
    actor_name: &mut dyn FnMut(usize) -> String,
    error_print: &mut dyn FnMut(String),
) -> bool {
    let mut target: Option<usize> = None;
    if !extract(&mut target) {
        return false;
    }
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            let target_id = target;
            if !is_dead(actor, 0)
                && target_id.is_some()
                && !is_dead(target_id.expect("checked above"), 0)
                && process_of(actor).is_some()
                && process_of(target_id.expect("checked above")).is_some()
            {
                let target_id = target_id.expect("checked above");
                if in_conversation(actor) && target_id != player {
                    let name = actor_name(actor);
                    error_print(format!(
                        "COMBAT: {} is in conversation so will not go into combat. Do not put startcombat in the dialogue results",
                        name
                    ));
                    return true;
                }
                if target_id == player && player_state_set() {
                    player_state.field_5b4 = 0;
                    player_state.field_5b8 = true;
                    notify_manager(actor);
                }
                let mut force = false;
                if !is_ready(actor) {
                    force = true;
                }
                let start_needed = !actor_flag(actor)
                    || match package_of(actor) {
                        Some(package) => !package_covers(package, target_id),
                        None => false,
                    };
                if start_needed {
                    let process = process_of(actor).expect("checked above");
                    process_start(
                        process, actor, target_id, 1, 1, 0, 0, 0, force, 0, 1, 0, 1, 0,
                    );
                }
                if !force {
                    player_state.field_708 = true;
                    let process = process_of(actor).expect("checked above");
                    process_finish(process, actor, target_id);
                }
                if let Some(_package) = package_of(actor) {
                    let process = process_of(actor).expect("checked above");
                    if let Some(process_package_id) = process_package(process) {
                        package_apply(actor, process_package_id);
                    }
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00526360 (canon 28869-29244): start a conversation. Target, an
// int and two optional strings plus two booleans (defaults true /
// false) are extracted (failure -> false). With both references
// present and neither disabled: the strings are wrapped when
// present; the speaker is the object when it is an actor; the partner
// is the target when it is an actor, else its owner getter. When both
// exist, neither is disabled and the speaker's life state is not 9:
// a player speaker makes the partner run the player form; otherwise
// the conversation starts and, when the speaker's package type field
// is 0x1c, the player package field takes it. When the inner checks
// fail, the object runs the target form.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn start_conversation(
    extract: &mut dyn FnMut(
        &mut Option<usize>,
        &mut i32,
        &mut Option<String>,
        &mut Option<String>,
        &mut bool,
        &mut bool,
    ) -> bool,
    object: Option<usize>,
    is_disabled: &mut dyn FnMut(usize) -> bool,
    is_actor: &mut dyn FnMut(usize) -> bool,
    owner_of: &mut dyn FnMut(usize) -> Option<usize>,
    life_state: &mut dyn FnMut(usize) -> i32,
    player: usize,
    player_form: &mut dyn FnMut(usize, usize, i32, i32, i32),
    start_conv: &mut dyn FnMut(usize, usize, Option<String>, Option<String>, bool, bool, i32, i32, i32, i32),
    package_of: &mut dyn FnMut(usize) -> Option<usize>,
    package_kind: &mut dyn FnMut(usize) -> i32,
    set_player_package: &mut dyn FnMut(usize),
    target_form: &mut dyn FnMut(usize, usize, i32, i32, i32),
) -> bool {
    let mut target: Option<usize> = None;
    let mut value = 0i32;
    let mut str1: Option<String> = None;
    let mut str2: Option<String> = None;
    let mut flag_a = true;
    let mut flag_b = false;
    if !extract(&mut target, &mut value, &mut str1, &mut str2, &mut flag_a, &mut flag_b) {
        return false;
    }
    if let (Some(obj), Some(target_id)) = (object, target) {
        if !is_disabled(obj) && !is_disabled(target_id) {
            let wrapped1 = str1.clone();
            let wrapped2 = str2.clone();
            let speaker = if is_actor(obj) { Some(obj) } else { None };
            let partner = if is_actor(target_id) {
                Some(target_id)
            } else {
                owner_of(target_id)
            };
            if let (Some(a), Some(b)) = (speaker, partner) {
                if !is_disabled(a) && !is_disabled(b) && life_state(a) != 9 {
                    if a == player {
                        player_form(b, player, 0, 0, 1);
                    } else {
                        start_conv(a, b, wrapped1, wrapped2, flag_a, flag_b, 0, value, 0, 0);
                        let _ = (&str1, &str2);
                        if let Some(package) = package_of(a) {
                            if package_kind(package) == 0x1c {
                                set_player_package(package);
                            }
                        }
                    }
                    return true;
                }
            }
            target_form(obj, target_id, 0, 0, 1);
        }
    }
    true
}
