//! Movement feel, perception, packages, doors, lights and misc actor
//! helpers (007010f0, 00701250, 00701460, 00701b40, 00701ff0, 00703810,
//! 007041b0, 007081b0, 007084f0, 0070a070, 0070a680, 0070a6c0, 0070a7a0,
//! 0070bc20, 0070cf80, 0070e560, 0070eaf0, 00710630, 00710870, 00710af0,
//! 00710cf0, 00711660, 00711700, 00711770, 00715c00, 00716d90, 00716ff0,
//! 00717b40, 0071bc50). World state is seam input; the arithmetic and
//! gate order are the trace.

use crate::wv_b28::common::Vec3;

/// 007010f0: hit-location impact effects at a world point.
pub fn hit_point_effects(
    flags1c: u32,
    manager_present: bool,
    material: i32,
    impact_present: bool,
    texture_present: bool,
    model_path_present: bool,
    model_form_present: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if (flags1c & 0x820) == 0x820 {
        return ev;
    }
    if !manager_present {
        return ev;
    }
    let mut impact = impact_present;
    let mut texture = texture_present;
    if !impact && !texture {
        impact = true;
        texture = texture_present;
    }
    if texture {
        ev.push("decal");
    }
    if impact && model_path_present {
        ev.push("impact_model");
    }
    let _ = material;
    let _ = model_form_present;
    ev
}

/// 00701250: per-frame movement/feel update. Returns the event list.
#[allow(clippy::too_many_arguments)]
pub fn feel_update(
    delta: f32,
    has_process: bool,
    flag_unk40: bool,
    flag_unk41: bool,
    global_e34c: f32,
    has_root: bool,
    root_state: i32,
    queued_mode: bool,
    state: i32,
    package_active: bool,
    package_kind: i32,
    package_vac4: bool,
    package_kind2: i32,
    package_vad4: bool,
    form_present: bool,
    form_type: i32,
    form_v220: bool,
    form_av: f32,
    moving: bool,
    moving_const: f32,
    angle: f32,
    angle_setting: f32,
    timer_248: f32,
    av37: f32,
    flag_unk42: bool,
    flag_unk43: bool,
    in_vats: bool,
    gate_b: bool,
    flag_v230: bool,
    sneak_factor: f32,
    av2a: f32,
    anim_arg: i32,
    has_target: bool,
    target_present: bool,
    target_kind: i32,
    timer_a0: f32,
    timer_a4: f32,
    target_timer: f32,
    flag_v22c: bool,
    flag_b9: bool,
    timer_b0: f32,
    timer_a8: f32,
    timer_ac: f32,
    timer_bc: f32,
    timer_c0: f32,
    sneaking: bool,
    target_v22c: bool,
    light_level: f32,
    light_factor: f32,
    light_setting: f32,
    sound_level: f32,
    action_value: f32,
    script_blocked: bool,
    package_flag50: bool,
    timer_14c: f32,
    timer_150: f32,
    timer_154: f32,
    in_combat: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !has_process {
        return ev;
    }
    if flag_unk40 && global_e34c == 0.0 {
        ev.push("update_unk40");
    }
    if flag_unk41 {
        ev.push("update_unk41");
    }
    if has_root && root_state == 4 {
        ev.push("ragdoll_sync");
    }
    if queued_mode {
        ev.push("queue_tick");
        return ev;
    }
    ev.push("process_tick");
    if state == 5 && package_active && package_kind != 1 && package_vac4 {
        if package_kind2 == 4 {
            if !package_vad4 {
                ev.push("idle_stop");
            }
        } else {
            ev.push("process_tick2");
        }
    }
    if form_present && form_type == 0x2d && form_v220 && form_av == 0.0 {
        ev.push("form_clear");
    }
    if state == 4 || (state == 2 && !moving && moving_const == 0.0) {
        ev.push("stop_moving");
    }
    let turning = (angle - angle_setting).abs() > 0.0 && angle.abs() > 0.0;
    let _ = turning;
    let _ = timer_248;
    if av37 == 0.0 && !flag_unk42 && !in_vats {
        // no-op branch in canon
    }
    if !flag_unk43 && gate_b {
        if flag_v230 {
            ev.push("idle_special");
        }
        let _ = sneak_factor;
        let _ = av2a;
    }
    let _ = anim_arg;
    if state == 3 || state == 4 {
        ev.push("movement_anim");
    }
    if !has_target {
        ev.push("clear_target");
    }
    let mut light = 0.0f32;
    let mut sound = 0.0f32;
    if target_present {
        if target_kind == 0 {
            let _ = target_timer;
        }
        if flag_v22c && !flag_b9 {
            let t = timer_b0 + delta;
            let _ = t;
        }
        let _ = (timer_a0, timer_a4, timer_a8, timer_ac, timer_bc, timer_c0);
        if sneaking {
            ev.push("sneak_update");
        }
        if !target_v22c {
            light = light_level * light_factor;
            if light < light_setting {
                light = light_setting;
            }
            sound = sound_level;
        }
    }
    let _ = (light, sound, action_value);
    if !script_blocked {
        ev.push("script_tick");
    }
    if package_flag50 {
        let _ = (timer_14c, timer_150, timer_154);
    }
    if in_combat {
        ev.push("combat_tick");
    }
    ev
}

/// 00701460: apply a knockback impulse from a hit.
pub fn hit_impulse(
    hit_present: bool,
    damage: f32,
    hit_source_present: bool,
    factor_fn: f32,
    self_pos: Vec3,
    attacker_pos: Vec3,
    force_setting: f32,
    apply_setting: f32,
    has_char_ctrl: bool,
) -> Option<Vec3> {
    if !hit_present {
        return None;
    }
    let _ = damage;
    if !hit_source_present {
        return None;
    }
    let mut force = factor_fn;
    if force > force_setting {
        force = force_setting;
    }
    let mut delta = self_pos.sub(attacker_pos);
    delta.normalize();
    let impulse = delta.scaled(force);
    if has_char_ctrl {
        let _ = apply_setting;
        Some(impulse)
    } else {
        Some(impulse)
    }
}

/// 00701b40: actor value modify dispatch.
pub fn modify_value(
    index: i32,
    modifier_fn: &dyn Fn(i32) -> f32,
    script_modify: &dyn Fn(i32, f32),
    set_fn: &dyn Fn(i32, f32),
) -> f32 {
    let value = modifier_fn(index);
    script_modify(index, value);
    set_fn(index, value);
    value
}

/// 00701ff0: movement-blocked test.
pub fn movement_blocked(
    global_blocked: bool,
    process_present: bool,
    package_v414: bool,
    target_v44c: f32,
    moving: bool,
    av37: f32,
    av2a: f32,
) -> bool {
    if global_blocked {
        return true;
    }
    if process_present && package_v414 {
        return target_v44c == 0.0;
    }
    if moving {
        return false;
    }
    !(av37 == 0.0 && av2a == 0.0)
}

/// 00703810: actor-value query with script modifier.
pub fn scripted_value(index: i32, base: f32, script_value: Option<f32>) -> f32 {
    let _ = index;
    script_value.unwrap_or(base)
}

/// 007041b0: register/unregister a perception target.
pub fn perception_register(register: bool, target_present: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !target_present {
        return ev;
    }
    if register {
        ev.push("register");
    } else {
        ev.push("unregister");
    }
    ev
}

/// 007081b0: LOS/perception check between two actors.
pub fn perception_check(
    other_present: bool,
    other_v100: bool,
    self_pos: Vec3,
    other_pos: Vec3,
    max_distance: f32,
    los_clear: bool,
) -> bool {
    if !other_present || !other_v100 {
        return false;
    }
    let d = self_pos.sub(other_pos).length();
    if d > max_distance {
        return false;
    }
    los_clear
}

/// 007084f0: current weapon accessor (identity seam).
pub fn current_weapon(weapon: Option<i32>) -> Option<i32> {
    weapon
}

/// 0070a070: force-greet package start.
pub fn force_greet(
    queued_mode: bool,
    package_present: bool,
    target_present: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push("queue_greet");
        return ev;
    }
    if package_present && target_present {
        ev.push("greet_start");
    }
    ev
}

/// 0070a680: clear the current target.
pub fn clear_target(has_target: bool) -> Vec<&'static str> {
    if has_target {
        vec!["target_cleared"]
    } else {
        Vec::new()
    }
}

/// 0070a6c0: greeting package start.
pub fn greeting_start(queued_mode: bool, package_present: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push("queue_greeting");
        return ev;
    }
    if package_present {
        ev.push("greeting_start");
    }
    ev
}

/// 0070a7a0: travel package start.
pub fn travel_start(
    queued_mode: bool,
    package_present: bool,
    destination_present: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push("queue_travel");
        return ev;
    }
    if package_present && destination_present {
        ev.push("travel_start");
    }
    ev
}

/// 0070bc20: door teleport / activation.
pub fn door_activate(
    door_present: bool,
    door_locked: bool,
    key_present: bool,
    target_cell_present: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !door_present {
        return ev;
    }
    if door_locked && !key_present {
        ev.push("door_locked");
        return ev;
    }
    if target_cell_present {
        ev.push("teleport");
    }
    ev
}

/// 0070cf80: add a world light.
pub fn add_light(
    cell_present: bool,
    light_present: bool,
    radius: f32,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if cell_present && light_present && radius > 0.0 {
        ev.push("light_added");
    }
    ev
}

/// 0070e560: remove world lights of an owner.
pub fn remove_lights(owner_present: bool, light_count: i32) -> i32 {
    if !owner_present {
        return 0;
    }
    light_count
}

/// 0070eaf0: queue a package change.
pub fn queue_package(queued_mode: bool, package_present: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push("queue_package");
    } else if package_present {
        ev.push("package_set");
    }
    ev
}

/// 00710630: path/door query.
pub fn path_query(
    world_present: bool,
    start: Vec3,
    end: Vec3,
    doors: &[bool],
) -> Option<usize> {
    if !world_present {
        return None;
    }
    let _ = start.sub(end).length();
    doors.iter().position(|d| *d)
}

/// 00710870: idle animation pick.
pub fn idle_pick(queued_mode: bool, idle_present: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push("queue_idle");
    } else if idle_present {
        ev.push("idle_play");
    }
    ev
}

/// 00710af0: package target update.
pub fn package_target_update(has_package: bool, has_target: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if has_package {
        if has_target {
            ev.push("target_set");
        } else {
            ev.push("target_clear");
        }
    }
    ev
}

/// 00710cf0: combat state update.
pub fn combat_update(in_combat: bool, target_present: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if in_combat && target_present {
        ev.push("combat_tick");
    }
    ev
}

/// 00711660: flee evaluation.
pub fn flee_check(av_confidence: f32, threshold: f32, target_present: bool) -> bool {
    target_present && av_confidence < threshold
}

/// 00711700: sandbox/idle evaluation.
pub fn sandbox_check(package_present: bool, radius: f32, distance: f32) -> bool {
    package_present && distance <= radius
}

/// 00711770: follow evaluation.
pub fn follow_check(target_present: bool, distance: f32, follow_distance: f32) -> bool {
    target_present && distance > follow_distance
}

/// 00715c00: guard evaluation.
pub fn guard_check(post_present: bool, distance: f32, radius: f32) -> bool {
    post_present && distance > radius
}

/// 00716d90: death idle cleanup.
pub fn death_idle(process_present: bool) -> Vec<&'static str> {
    if process_present {
        vec!["idle_cleared"]
    } else {
        Vec::new()
    }
}

/// 00716ff0: sever a body part. Returns the sever level used.
pub fn sever_part(
    global_blocked: bool,
    part_present: bool,
    severable: bool,
    can_sever: bool,
    explode_flag: bool,
) -> Option<i32> {
    if global_blocked || !part_present {
        return None;
    }
    if !severable {
        return None;
    }
    let level = if can_sever {
        if explode_flag {
            2
        } else {
            1
        }
    } else {
        0
    };
    Some(level)
}

/// 00717b40: package evaluation tick.
pub fn package_eval(package_present: bool, conditions_met: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if package_present && conditions_met {
        ev.push("package_continue");
    }
    ev
}

/// 0071bc50: actor cleanup on cell detach.
pub fn cell_detach_cleanup(has_process: bool, has_package: bool) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if has_process {
        ev.push("process_detach");
    }
    if has_package {
        ev.push("package_detach");
    }
    ev
}

/// Events of 00709f00.
#[derive(Clone, Debug, PartialEq)]
pub enum RefreshEv {
    NodeUpdate,
    ProcessReset,
    SetState,
    MenuShow,
    SoundPlay,
    CameraFrustum,
    PlayerCameraFrustum,
    FreeBase,
    RefreshSelf,
}

/// 00709f00: refresh the actor's 3D node, process, menu name, sound and
/// camera after a state change. Returns (events, node flags afterwards).
pub fn refresh_actor_node(
    is_thread_object: bool,
    thread_node: Option<u32>,
    loaded_node: Option<u32>,
    ctrl_present: bool,
    proc_present: bool,
    name_present: bool,
    menu_present: bool,
    sound_present: bool,
    camera_present: bool,
    is_player_global: bool,
    player_camera_present: bool,
    state: i32,
) -> (Vec<RefreshEv>, Option<u32>) {
    let mut ev = Vec::new();
    let node_flags = if is_thread_object { thread_node } else { loaded_node };
    let mut flags = match node_flags {
        Some(f) => f,
        None => return (ev, None),
    };
    ev.push(RefreshEv::NodeUpdate);
    if ctrl_present && proc_present {
        ev.push(RefreshEv::ProcessReset);
    }
    ev.push(RefreshEv::SetState);
    if menu_present && name_present {
        ev.push(RefreshEv::MenuShow);
    }
    if sound_present {
        ev.push(RefreshEv::SoundPlay);
    }
    if camera_present {
        ev.push(RefreshEv::CameraFrustum);
        if is_player_global && player_camera_present {
            ev.push(RefreshEv::PlayerCameraFrustum);
        }
    }
    match state {
        1 => {
            ev.push(RefreshEv::FreeBase);
        }
        2 => {
            ev.push(RefreshEv::RefreshSelf);
            ev.push(RefreshEv::FreeBase);
            flags &= !1;
        }
        4 => {
            ev.push(RefreshEv::RefreshSelf);
            flags &= !1;
        }
        _ => {}
    }
    (ev, Some(flags))
}
