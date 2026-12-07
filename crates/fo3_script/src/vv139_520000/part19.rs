//! Part 19: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00534b20 (canon 40340-41107): play the picked idle. With a cast
// actor with a current process (getter repeated in canon), the idle
// is picked from the manager with the process value. With an idle and
// an anim holder (missing holder returns true at once): play starts
// false and sets when the holder check fails; an already-current idle
// returns true. A play state with a target clears when the target
// type is not 3, or its sub-object exists and its check fails (the
// sub-getter is evaluated twice in canon). When not playing: the
// process (re-checked) takes the idle and flag 0x80, and the debug
// print (thread flag) reports editor id, form id and model path.
// Format read from the binary.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn play_picked_idle(
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    current_process: &mut dyn FnMut(usize) -> Option<usize>,
    process_value: &mut dyn FnMut(usize) -> usize,
    pick_idle: &mut dyn FnMut(usize, usize) -> Option<usize>,
    anim_holder: &mut dyn FnMut(usize) -> Option<usize>,
    holder_check: &mut dyn FnMut(usize) -> bool,
    holder_idle: &mut dyn FnMut(usize) -> Option<usize>,
    idle_of_ref: &mut dyn FnMut(usize) -> usize,
    holder_target: &mut dyn FnMut(usize) -> Option<usize>,
    target_type: &mut dyn FnMut(usize) -> i32,
    target_sub: &mut dyn FnMut(usize) -> Option<usize>,
    sub_check: &mut dyn FnMut(usize) -> bool,
    set_idle: &mut dyn FnMut(usize, usize),
    set_flag: &mut dyn FnMut(usize, i32),
    print_enabled: bool,
    editor_id: &mut dyn FnMut(usize) -> String,
    form_id: &mut dyn FnMut(usize) -> u32,
    model_path: &mut dyn FnMut(usize) -> String,
    print_line: &mut dyn FnMut(String),
) -> bool {
    if let Some(actor) = cast_actor() {
        if current_process(actor).is_some() {
            let process = current_process(actor)
                .expect("canon re-reads the current process for the idle pick");
            let value = process_value(process);
            if let Some(idle) = pick_idle(actor, value) {
                let holder = match anim_holder(actor) {
                    Some(h) => h,
                    None => return true,
                };
                let mut play = false;
                if !holder_check(holder) {
                    play = true;
                }
                if let Some(current_ref) = holder_idle(holder) {
                    if idle_of_ref(current_ref) == idle {
                        return true;
                    }
                }
                if play {
                    if let Some(target) = holder_target(holder) {
                        let mut clear = target_type(target) != 3;
                        if !clear {
                            if target_sub(target).is_some() {
                                let sub = target_sub(target).expect("checked above");
                                if !sub_check(sub) {
                                    clear = true;
                                }
                            }
                        }
                        if clear {
                            play = false;
                        }
                    }
                }
                if !play {
                    if current_process(actor).is_some() {
                        let process = current_process(actor)
                            .expect("canon re-reads the current process for SetIdle");
                        set_idle(process, idle);
                        let process = current_process(actor)
                            .expect("canon re-reads the current process for SetFlag");
                        set_flag(process, 0x80);
                    }
                    if print_enabled {
                        let editor = editor_id(idle);
                        let id = form_id(idle);
                        let path = model_path(idle);
                        print_line(format!("Picked Idle '{}' ({:08X}) file: {}", editor, id, path));
                    }
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00534fe0 (canon 38785-39618): set the actor's movement flag state.
// The value is extracted (failure -> false). With an object and a cast
// actor: a non-zero value clears flag 428, runs the control pair
// (0x800 / 0) when the actor field FC is not 3 and a control exists
// (control re-read for the second call), then the two actor calls and
// a second control's Set334 with the float constant -1.0f (the binary
// loads the float at file offset 0x9b22b8, LE bytes 00 00 80 bf).
// A zero value runs the control pair only when FC == 3,
// then the actor call with 0.
// ---------------------------------------------------------------------------

pub fn set_movement_flag(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    set_flag_428: &mut dyn FnMut(usize, i32),
    field_fc: &mut dyn FnMut(usize) -> i32,
    control_of: &mut dyn FnMut(usize) -> Option<usize>,
    control_set_60c: &mut dyn FnMut(usize, i32),
    control_set_710: &mut dyn FnMut(usize, i32),
    actor_call_1080: &mut dyn FnMut(usize, i32),
    actor_call_4d30: &mut dyn FnMut(usize),
    control_set_334: &mut dyn FnMut(usize, f32),
) -> bool {
    let mut value = 0i32;
    if !extract(&mut value) {
        return false;
    }
    if let Some(obj) = object {
        if let Some(actor) = cast_actor(obj) {
            if value != 0 {
                set_flag_428(actor, 0);
                if field_fc(actor) != 3 {
                    if let Some(control) = control_of(actor) {
                        control_set_60c(control, 0x800);
                        let control = control_of(actor).expect("checked above");
                        control_set_710(control, 0);
                    }
                }
                actor_call_1080(actor, 1);
                actor_call_4d30(actor);
                if let Some(control) = control_of(actor) {
                    control_set_334(control, -1.0);
                }
            } else {
                if field_fc(actor) == 3 {
                    if let Some(control) = control_of(actor) {
                        control_set_60c(control, 0x800);
                        let control = control_of(actor).expect("checked above");
                        control_set_710(control, 0);
                    }
                }
                actor_call_1080(actor, 0);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005381d0 (canon 26642-27023): repair or damage the weapon by a
// percentage (default 1.0f, extracted; failure -> false). With an
// actor passing both checks with a process whose weapon entry
// exists: the sum is the entry health (true) plus the percentage; the
// percentage becomes (float)(sum / 100.0) — the divisor is the double
// 100.0 verified in the binary — clamped below at 0.0f. The maximum
// comes from the form getter as float; health = maximum * percentage;
// delta = (float)(health - entry health (false)). A positive delta
// repairs with (health, the extras token, the list head, true);
// otherwise the actor damage call takes (entry, -delta, true).
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn repair_or_damage_weapon(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    actor: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    weapon_of: &mut dyn FnMut(usize) -> Option<usize>,
    entry_health: &mut dyn FnMut(usize, bool) -> f32,
    form_of: &mut dyn FnMut(usize) -> usize,
    maximum_of: &mut dyn FnMut(usize) -> f64,
    repair: &mut dyn FnMut(usize, f32, usize, usize, bool),
    extras_token: &mut dyn FnMut(usize) -> usize,
    list_head: &mut dyn FnMut(usize) -> usize,
    damage: &mut dyn FnMut(usize, usize, f32, bool),
) -> bool {
    let mut percentage = 1.0f32;
    if !extract(&mut percentage) {
        return false;
    }
    if let Some(actor_id) = actor {
        if is_actor(actor_id) && process_of(actor_id).is_some() {
            let process = process_of(actor_id)
                .expect("canon re-reads the process getter for the weapon");
            {
                if let Some(entry) = weapon_of(process) {
                    let sum = entry_health(entry, true) + percentage;
                    percentage = (sum as f64 / 100.0) as f32;
                    if percentage < 0.0 {
                        percentage = 0.0;
                    }
                    let form = form_of(entry);
                    let maximum = maximum_of(form) as f32;
                    let health = maximum * percentage;
                    let delta = (health - entry_health(entry, false)) as f32;
                    if delta > 0.0 {
                        let extras = extras_token(actor_id);
                        let head = list_head(entry);
                        repair(entry, health, extras, head, true);
                    } else {
                        damage(actor_id, entry, -delta, true);
                    }
                }
            }
        }
    }
    true
}
