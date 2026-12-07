//! Part 13: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00528730 (canon 635-1339): move an actor to a reference with
// an offset. A player actor whose player check passes returns at
// once (checked before the null checks, as in canon). Null actor or
// reference returns. The high-process state is remembered: when set,
// the manager is notified and the control's check may fire the actor
// release. The form, link, rotation and position come from the
// reference (position dereferenced), and the offset is added
// componentwise. A player actor builds a node (position, rotation z,
// rotation x, flag true; the link when present, else the form when
// its flag bit 0 is set; the reference), submits it, runs the global
// call and the player finish, and returns. Otherwise the flag is
// read, the position is set, and the form/manager path runs the
// rotation setters and the hit updates, or the non-player flagged
// path sets the float-maximum value. The free call runs with (actor,
// form, link); the actor form check may fire its slot; the flag path
// updates the fetched object with the position. A remembered high
// state re-reads the control: present, it resumes and re-attaches;
// missing, the AI error prints (string read from the binary) and
// control jumps to the end, where the player finish still runs. The
// player finish closes every non-player path.
// ---------------------------------------------------------------------------

pub struct MoveNode {
    pub position: [f32; 3],
    pub rotation_z: f32,
    pub rotation_x: f32,
    pub flag: bool,
    pub link: Option<usize>,
    pub form: Option<usize>,
    pub reference: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn move_actor_to(
    actor: Option<usize>,
    reference: Option<usize>,
    offset: [f32; 3],
    player: usize,
    player_check: &mut dyn FnMut(i32) -> bool,
    is_high: &mut dyn FnMut(usize) -> bool,
    manager_notify: &mut dyn FnMut(usize, i32),
    control_of: &mut dyn FnMut(usize) -> Option<usize>,
    control_check: &mut dyn FnMut(usize) -> bool,
    release: &mut dyn FnMut(usize),
    form_of: &mut dyn FnMut(usize) -> Option<usize>,
    form_flags: &mut dyn FnMut(usize) -> u32,
    link_of: &mut dyn FnMut(usize) -> Option<usize>,
    rotation_of: &mut dyn FnMut(usize) -> [f32; 3],
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    submit_node: &mut dyn FnMut(MoveNode),
    global_call: &mut dyn FnMut(),
    player_finish: &mut dyn FnMut(usize),
    read_flag: &mut dyn FnMut(usize) -> bool,
    set_position: &mut dyn FnMut(usize, &[f32; 3]),
    manager_check: &mut dyn FnMut(usize, i32) -> bool,
    set_rotation_z: &mut dyn FnMut(usize, f32),
    set_value_float: &mut dyn FnMut(usize, f32),
    hit_of: &mut dyn FnMut(usize) -> Option<usize>,
    set_hit_position: &mut dyn FnMut(usize, [f32; 3]),
    hit_matrix: &mut dyn FnMut(usize) -> [f32; 9],
    set_hit_matrix: &mut dyn FnMut(usize, [f32; 9]),
    hit_activate: &mut dyn FnMut(usize, i32),
    hit_reset: &mut dyn FnMut(usize),
    free_call: &mut dyn FnMut(usize, Option<usize>, Option<usize>),
    actor_form: &mut dyn FnMut(usize) -> Option<usize>,
    actor_slot: &mut dyn FnMut(usize),
    fetch_object: &mut dyn FnMut(usize) -> Option<usize>,
    object_set_position: &mut dyn FnMut(usize, &[f32; 3]),
    control_resume: &mut dyn FnMut(usize),
    reattach: &mut dyn FnMut(usize),
    control_attach: &mut dyn FnMut(usize, usize, i32),
    error_print: &mut dyn FnMut(&str),
) {
    if actor == Some(player) && player_check(0) {
        return;
    }
    let actor_id = match actor {
        Some(a) => a,
        None => return,
    };
    let reference_id = match reference {
        Some(r) => r,
        None => return,
    };
    let was_high = is_high(actor_id);
    if was_high {
        manager_notify(actor_id, 0);
        if let Some(control) = control_of(actor_id) {
            if control_check(control) {
                release(actor_id);
            }
        }
    }
    let form = form_of(reference_id);
    let link = link_of(reference_id);
    let rotation = rotation_of(reference_id);
    let mut position = position_of(reference_id);
    position[0] += offset[0];
    position[1] += offset[1];
    position[2] += offset[2];
    if actor_id == player {
        let mut node = MoveNode {
            position,
            rotation_z: rotation[2],
            rotation_x: rotation[0],
            flag: true,
            link: None,
            form: None,
            reference: reference_id,
        };
        if link.is_some() {
            node.link = link;
        } else if let Some(form_id) = form {
            if form_flags(form_id) & 1 != 0 {
                node.form = form;
            }
        }
        submit_node(node);
        global_call();
        player_finish(actor_id);
        return;
    }
    let flag = read_flag(actor_id);
    set_position(actor_id, &position);
    if let Some(form_id) = form {
        if manager_check(form_id, 0) {
            set_rotation_z(actor_id, rotation[2]);
            set_value_float(actor_id, 0.0);
            if let Some(hit) = hit_of(actor_id) {
                let hit_position = position_of(actor_id);
                set_hit_position(hit, hit_position);
                let matrix = hit_matrix(actor_id);
                set_hit_matrix(hit, matrix);
                hit_activate(hit, 1);
                hit_reset(hit);
            }
        } else if actor_id != player && flag {
            set_value_float(actor_id, f32::MAX);
        }
    } else if actor_id != player && flag {
        set_value_float(actor_id, f32::MAX);
    }
    free_call(actor_id, form, link);
    if let Some(actor_form_id) = actor_form(actor_id) {
        if manager_check(actor_form_id, 0) {
            actor_slot(actor_id);
        }
    }
    if flag {
        if let Some(object) = fetch_object(actor_id) {
            object_set_position(object, &position);
        }
    }
    if was_high {
        match control_of(actor_id) {
            Some(control) => {
                control_resume(control);
                reattach(actor_id);
                let control = control_of(actor_id).expect("checked above");
                control_attach(control, actor_id, 1);
            }
            None => {
                error_print("AI: Actor being moved is Disabled he has no process");
            }
        }
    }
    player_finish(actor_id);
}

// ---------------------------------------------------------------------------
// 0x00528d40 (canon 10042-10420): set the follower count. The value
// is extracted (failure -> false). When the player active field is
// set: a negative value clamps to 0, the count takes the value, the
// active field is set to 1, and a zero value fires the clear call.
// ---------------------------------------------------------------------------

pub struct FollowerState {
    pub active: i32,
    pub count: i32,
}

pub fn set_follower_count(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    state: &mut FollowerState,
    clear: &mut dyn FnMut(),
) -> bool {
    let mut value = 0i32;
    if !extract(&mut value) {
        return false;
    }
    if state.active != 0 {
        if value < 0 {
            value = 0;
        }
        state.count = value;
        state.active = 1;
        if value == 0 {
            clear();
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00529360 (canon 4590-4970): read the player field 5B4 into the
// result (the field is integer-shaped; the assignment converts).
// ---------------------------------------------------------------------------

pub fn get_player_field_5b4(field_value: i32, result: &mut f64) -> bool {
    *result = field_value as f64;
    true
}

// ---------------------------------------------------------------------------
// 0x0052a4b0 (canon 51071-51643): apply the process values to the
// target. The target is extracted (failure -> false). When the object
// (dereferenced unconditionally) and the target are both actors, the
// target apply runs with the object and the process getters in canon
// written order (A, C, B); a missing process traps, as in canon.
// ---------------------------------------------------------------------------

pub fn apply_process_values(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    object: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    get_a: &mut dyn FnMut(usize) -> i32,
    get_c: &mut dyn FnMut(usize) -> i32,
    get_b: &mut dyn FnMut(usize) -> i32,
    apply: &mut dyn FnMut(usize, usize, i32, i32, i32),
) -> bool {
    let mut target: Option<usize> = None;
    if !extract(&mut target) {
        return false;
    }
    let obj = object.expect("canon dereferences the object");
    if is_actor(obj) {
        if let Some(target_id) = target {
            if is_actor(target_id) {
                let process = process_of(obj).expect("canon dereferences the process");
                let a = get_a(process);
                let c = get_c(process);
                let b = get_b(process);
                apply(target_id, obj, a, c, b);
            }
        }
    }
    true
}
