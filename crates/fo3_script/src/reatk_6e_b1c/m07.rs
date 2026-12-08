// Scene update, pose save, small forwards and predicates. Evidence:
// bodies 006e5bd0, 006f4bd0, 006f9c00, 006faf70, 006f5450, 006f7770,
// 006fcb00, 006fd7a0.

/// 0x006e5bd0: scene frame update. Sets the camera viewport from the
/// global viewport; unless the mode global equals 4, runs the manager
/// update with (time, 0, false, true); always runs the time seam. When the
/// reset flag is set, restores the full viewport {0,1,1,0}. When the high
/// culler flag is set, runs the culler on the camera (a function-local
/// static in the original). Copies the scene node translation into both
/// scene roots and updates each with a zeroed update record. The flag
/// pair transfer, the four output flags, and the mode selection
/// (object returned only for modes 3 and 2 with a non-null object) follow
/// in original order.
pub struct SceneEnv {
    pub mode_global: i32,
    pub time: f32,
    pub reset_viewport: bool,
    pub high_culler: bool,
    pub flag_in_a: bool,
    pub use_secondary_in: bool,
    pub use_primary_in: bool,
    pub mode_object: Option<u32>,
    pub mode_value: i32,
    pub node_translation: [f32; 3],
}

pub struct SceneOut {
    pub selected: Option<u32>,
    pub flag_b: bool,
    pub out_secondary: bool,
    pub out_primary: bool,
    pub out_flag_c: bool,
    pub out_flag_d: bool,
    pub root_a_translation: [f32; 3],
    pub root_b_translation: [f32; 3],
}

pub fn scene_update(env: &mut SceneEnv, log: &mut Vec<String>) -> SceneOut {
    log.push("camera_set_viewport:global".to_string());
    if env.mode_global != 4 {
        log.push(format!("manager_update:{}:0:false:true", env.time));
    }
    log.push(format!("time_update:{}", env.time));
    if env.reset_viewport {
        log.push("camera_set_viewport:full".to_string());
    }
    if env.high_culler {
        log.push("culler_run:camera".to_string());
    }
    let root_a = env.node_translation;
    log.push("root_a_update:zeroed".to_string());
    let root_b = env.node_translation;
    log.push("root_b_update:zeroed".to_string());
    let mut flag_b = false;
    if env.flag_in_a {
        env.flag_in_a = false;
        flag_b = true;
    }
    let selected = match (env.mode_object, env.mode_value) {
        (Some(obj), 3) => Some(obj),
        (Some(obj), 2) => Some(obj),
        _ => None,
    };
    SceneOut {
        selected,
        flag_b,
        out_secondary: env.use_secondary_in,
        out_primary: env.use_primary_in,
        out_flag_c: true,
        out_flag_d: false,
        root_a_translation: root_a,
        root_b_translation: root_b,
    }
}

/// 0x006f4bd0: save the pose: copy position, read the angle via the table
/// with arg 0, and save the current node unless it is null or its flag
/// bit 0 is clear, in which case fetch the fallback node.
pub fn save_pose(
    position: [f32; 3],
    angle: f32,
    current_node: Option<(u32, u32)>,
    fallback_node: u32,
) -> ([f32; 3], f32, u32) {
    let saved = position;
    let saved_angle = angle;
    let mut current = current_node;
    if current.is_none() || current.map(|(_, flags)| flags & 1 == 0).unwrap_or(false) {
        current = Some((fallback_node, 0));
    }
    (saved, saved_angle, current.unwrap().0)
}

/// 0x006f9c00: forward four arguments to the target when it exists.
pub fn forward_four(target_present: bool, args: (u32, u32, u32, u32), log: &mut Vec<String>) {
    if target_present {
        log.push(format!("target_call:{}:{}:{}:{}", args.0, args.1, args.2, args.3));
    }
}

/// 0x006faf70: false when a child exists and its first check equals 7;
/// false when self is the player, a child exists, and its second check is
/// non-zero; otherwise true.
pub fn can_proceed(child: Option<(i32, i32)>, is_player: bool) -> bool {
    if let Some((first, _)) = child {
        if first == 7 {
            return false;
        }
    }
    if is_player {
        if let Some((_, second)) = child {
            if second != 0 {
                return false;
            }
        }
    }
    true
}

/// 0x006f5450: when the info entry for `id` is not locked (bit 8):
/// previous = the current-value seam result when the presence seam passes,
/// else 0.0; set (base + delta) through the table; then notify with
/// (previous, delta, false). Locked entries do nothing.
pub fn modify_value(
    locked: bool,
    present: bool,
    current: f32,
    base: f32,
    delta: f32,
    log: &mut Vec<String>,
) {
    if !locked {
        let previous = if present { current } else { 0.0 };
        log.push(format!("set:{}", base + delta));
        log.push(format!("notify:prev={previous}:delta={delta}"));
    }
}

/// 0x006f7770: true only when an actor exists and its state equals 9.
pub fn state_is_nine(actor_state: Option<i32>) -> bool {
    match actor_state {
        Some(9) => true,
        _ => false,
    }
}

/// 0x006fcb00: true only when a child exists and its state slot equals 7.
pub fn child_state_is_seven(child_state: Option<i32>) -> bool {
    match child_state {
        Some(7) => true,
        _ => false,
    }
}

/// 0x006fd7a0: save the flag, clear it, then return early when either of
/// the two slot queries passes or the argument is zero; otherwise, when
/// the saved flag was set and the predicate seam passes, run the apply
/// seam. Returns the new flag value (always false).
pub fn clear_flag_update(
    flag: bool,
    slot_a: bool,
    slot_b: bool,
    arg: u8,
    predicate: bool,
    log: &mut Vec<String>,
) -> bool {
    let previous = flag;
    let new_flag = false;
    if slot_a || slot_b || arg == 0 {
        return new_flag;
    }
    if previous && predicate {
        log.push("apply".to_string());
    }
    new_flag
}