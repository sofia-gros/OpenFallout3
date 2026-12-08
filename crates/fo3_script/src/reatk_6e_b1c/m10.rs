// Movement / animation / frame tick helpers. Evidence: bodies 006f7110,
// 006f5660, 006f7860, 006e4510, 006f7190, 006e4080, 006e4960.

/// 0x006f7110: when the flag word has bit 0x800: if self is the player and
/// the menu mode is 4, call the menu seam with (0, 0); return false.
/// Otherwise return the mover seam's result.
pub fn mounted_check(
    flags: u32,
    is_player: bool,
    menu_mode: i32,
    mover_result: bool,
    log: &mut Vec<String>,
) -> bool {
    if flags & 0x800 != 0 {
        if is_player && menu_mode == 4 {
            log.push("menu_call:0:0".to_string());
        }
        return false;
    }
    mover_result
}

/// 0x006f5660: follow/closeness check. Only with a process, a package of
/// kind 2, and the package target equal to the player: compute both
/// position deltas against the package anchor for self (this) -- note the
/// original computes the target delta with the same anchor argument --
/// and compare lengths: when the player cell and the package cell are
/// both interior and different, the result stays false; otherwise the
/// result is self_length > target_length. All other paths return false.
pub fn follow_check(
    has_process: bool,
    package_kind: Option<u8>,
    target_is_player: bool,
    self_pos: [f32; 3],
    target_pos: [f32; 3],
    anchor: [f32; 3],
    player_cell_interior: bool,
    package_cell_present: bool,
    package_cell_interior: bool,
    package_cell_is_player_cell: bool,
) -> bool {
    let mut result = false;
    if has_process {
        if package_kind == Some(2) && target_is_player {
            let self_delta = [
                self_pos[0] - anchor[0],
                self_pos[1] - anchor[1],
                self_pos[2] - anchor[2],
            ];
            let target_delta = [
                target_pos[0] - anchor[0],
                target_pos[1] - anchor[1],
                target_pos[2] - anchor[2],
            ];
            let self_len = (self_delta[0] * self_delta[0]
                + self_delta[1] * self_delta[1]
                + self_delta[2] * self_delta[2])
                .sqrt();
            let target_len = (target_delta[0] * target_delta[0]
                + target_delta[1] * target_delta[1]
                + target_delta[2] * target_delta[2])
                .sqrt();
            if player_cell_interior
                && package_cell_present
                && package_cell_interior
                && !package_cell_is_player_cell
            {
                result = false;
            } else if self_len > target_len {
                result = true;
            }
        }
    }
    result
}

/// 0x006f7860: without a process, return. For process states 2 and 4
/// only: for the player, fetch both anim objects (true then false) and
/// set channels 4 then 2 to 0.0 on first-person, then third-person in
/// interleaved order (fp4, tp4, fp2, tp2 as written in the body); for
/// others, use the process anim and set 4 then 2. Finally set the
/// process state to (-1, 0).
pub fn anim_reset(has_process: bool, state: i32, is_player: bool, log: &mut Vec<String>) {
    if !has_process {
        return;
    }
    match state {
        2 | 4 => {}
        _ => return,
    }
    if is_player {
        log.push("anim_fetch:true".to_string());
        log.push("anim_fetch:false".to_string());
        log.push("anim_set:first:4:0".to_string());
        log.push("anim_set:third:4:0".to_string());
        log.push("anim_set:first:2:0".to_string());
        log.push("anim_set:third:2:0".to_string());
    } else {
        log.push("anim_fetch:process".to_string());
        log.push("anim_set:process:4:0".to_string());
        log.push("anim_set:process:2:0".to_string());
    }
    log.push("process_set_state:-1:0".to_string());
}

/// 0x006e4510: frame tick returning the final predicate seam's result.
/// The guarded clear block runs only when gate A passes, gate B fails,
/// and (no object or its byte clear), and then only clears when the
/// fetched object exists and its own predicate passes. Then, in order:
/// manager time seam 0.0; mode-dependent manager call (counter > 1);
/// manager sync; manager step with the global step value; the fetched
/// object's conditional call; the counter>1 block (two free calls, two
/// manager calls in order, the global copy, one manager call); the two
/// final free calls; and the return predicate on
/// (flag_a || flag_b || own byte).
pub struct TickEnv {
    pub gate_a: bool,
    pub gate_b: bool,
    pub object_present: bool,
    pub object_byte_clear: bool,
    pub fetched_present: bool,
    pub fetched_predicate: bool,
    pub counter: i32,
    pub second_object_byte: bool,
    pub flag_a: bool,
    pub flag_b: bool,
    pub own_byte: bool,
}

pub fn frame_tick(env: &TickEnv, final_call: &mut dyn FnMut(bool) -> bool, log: &mut Vec<String>) -> bool {
    if env.gate_a {
        if !env.gate_b {
            if !env.object_present || env.object_byte_clear {
                if env.fetched_present && env.fetched_predicate {
                    log.push("fetched_clear:0".to_string());
                }
            }
        }
    }
    log.push("manager_time:0".to_string());
    if env.counter > 1 {
        log.push("manager_mode_high".to_string());
    } else {
        log.push("manager_mode_low".to_string());
    }
    log.push("manager_sync".to_string());
    log.push("manager_step:global".to_string());
    if env.second_object_byte {
        log.push("second_object_call".to_string());
    }
    if env.counter > 1 {
        log.push("free_call_a".to_string());
        log.push("manager_call_a".to_string());
        log.push("manager_call_b".to_string());
        log.push("free_call_b".to_string());
        log.push("global_copy".to_string());
        log.push("manager_call_c".to_string());
    }
    log.push("final_call_a".to_string());
    log.push("final_call_b".to_string());
    let condition = env.flag_a || env.flag_b || env.own_byte;
    log.push(format!("final_service:{condition}"));
    final_call(condition)
}

/// 0x006f7190: forward the value only when the field equals 0 or 4.
pub fn gated_forward(field: i32, value: f32, seen: &mut Vec<f32>) {
    if field == 0 || field == 4 {
        seen.push(value);
    }
}

/// 0x006e4080: when the context object exists and its table eligibility
/// check passes, return its scale; otherwise return 1.0.
pub fn scale_or_one(object: Option<(bool, f32)>) -> f32 {
    if let Some((eligible, scale)) = object {
        if eligible {
            return scale;
        }
    }
    1.0
}

/// 0x006e4960: UI reset sequence: first free call; when the counter is
/// above 1, the three player calls in order; second free call; when the
/// interface flag is set, call the reset seam with 0 and clear the flag;
/// finally create the movie object with `true` and call its seam.
pub fn ui_reset(counter: i32, interface_flag: &mut bool, log: &mut Vec<String>) {
    log.push("call_a".to_string());
    if counter > 1 {
        log.push("player_a".to_string());
        log.push("player_b".to_string());
        log.push("player_c".to_string());
    }
    log.push("call_b".to_string());
    if *interface_flag {
        log.push("reset:0".to_string());
        *interface_flag = false;
    }
    log.push("movie_create:true".to_string());
    log.push("movie_call".to_string());
}