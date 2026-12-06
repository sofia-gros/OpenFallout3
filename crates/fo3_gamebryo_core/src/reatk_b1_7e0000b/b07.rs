//! Module b07: update handler body (v007e8080).

/// Persistent fields, in body order of first use.
#[derive(Default)]
pub struct Upd8080 {
    pub state: i32,
    pub computed: bool,
    pub fall_time: f32,
    pub rotate_mode: bool,
    pub waiting: bool,
    pub ignore_initial: bool,
    pub keep_heading: bool,
    pub ignore_tether: f32,
    pub spline_t: f32,
    pub avoid_state: i32,
    pub wait_time: f32,
    pub avoidance_timer: f32,
    pub movement_blocked: bool,
    pub detection: f32,
    pub last_min_delta: f32,
    pub node_index: i32,
    pub has_path: bool,
}

/// Seam inputs: sub-call results and global settings are seams; every seam
/// call is also written to the log so call order stays observable.
pub struct Seams8080 {
    pub can_move: bool,
    pub sub_result: i32,
    pub has_controller: bool,
    pub sleeping: bool,
    pub sleeping_result: i32,
    pub mode: i32,
    pub controller_fall: f32,
    pub can_repath: bool,
    pub heading_step: f32,
    pub step_result: i32,
    pub follow_ok: bool,
    pub avoid_enabled: bool,
    pub avoid_result: i32,
    pub avoid_timer_setting: f32,
    pub path_is_final: bool,
    pub path_count: i32,
    pub dest_valid: bool,
    pub mover_state6: bool,
    pub heading_extra: f32,
    pub delta_len: f32,
    pub delta_len_after: f32,
    pub tether_dot: f32,
    pub remaining: f32,
}

pub fn v007e8080(u: &mut Upd8080, dt: f32, s: &Seams8080, log: &mut Vec<String>) -> i32 {
    if u.state == 5 || u.state == 6 {
        return 5;
    }
    if !s.can_move {
        if u.has_path {
            let result = s.sub_result;
            log.push("sub_path".into());
            if result == 5 {
                log.push("seam16d0".into());
                u.state = 5;
                return result;
            }
        }
        return 0;
    }
    u.computed = true;
    if dt == 0.0 || !s.has_controller {
        log.push("seam16d0".into());
        return 0;
    }
    if s.sleeping {
        log.push("sleeping".into());
        return s.sleeping_result;
    }
    if s.mode == 2 {
        u.fall_time = s.controller_fall;
        if u.fall_time > 0.40000000596046448 {
            log.push("seam16d0".into());
            return 0;
        }
    } else {
        if u.fall_time > 0.64999997615814209 {
            log.push("seam16d0".into());
            return 4;
        }
        u.fall_time = 0.0;
    }
    if !u.rotate_mode && !u.waiting {
        let result = s.sub_result;
        log.push("sub_path".into());
        if result != 0 && (result != 5 || !s.can_repath) {
            log.push("seam16d0".into());
            u.state = 5;
            return result;
        }
    }
    if !u.waiting {
        log.push("seam3220".into());
    }
    if u.ignore_initial && u.spline_t >= u.ignore_tether {
        u.ignore_initial = false;
        u.keep_heading = false;
        u.ignore_tether = 0.0;
    }
    if u.rotate_mode {
        log.push(format!("heading:{}", s.heading_step));
        log.push("seam3780".into());
        log.push("seam1290".into());
        log.push("delta_zero".into());
        u.last_min_delta = 0.0;
        log.push("mover_reset".into());
        return 0;
    }
    if u.state == 4 {
        log.push("seam16d0".into());
        return 0;
    }
    if u.avoid_state == 2 {
        u.wait_time -= dt;
        if u.wait_time > 0.0 {
            let result = s.avoid_result;
            log.push("avoid".into());
            if result == 0 {
                u.avoidance_timer -= dt;
                if u.avoidance_timer <= 0.0 {
                    u.wait_time = 0.0;
                    u.avoid_state = 1;
                }
            } else if result == 3 {
                log.push("seam16d0".into());
                return 1;
            } else {
                u.avoidance_timer = s.avoid_timer_setting;
            }
        } else {
            u.wait_time = 0.0;
            u.avoid_state = 1;
        }
        log.push("seam16d0".into());
        return 0;
    }
    match s.step_result {
        1 => {
            log.push("seam16d0".into());
            return 0;
        }
        2 => {
            log.push("seam16d0".into());
            return 3;
        }
        _ => {}
    }
    log.push("seam25c0".into());
    if !s.follow_ok {
        if u.state == 4 {
            log.push("seam16d0".into());
            return 0;
        }
        u.avoid_state = 5;
        return 1;
    }
    log.push("seam1230".into());
    if s.avoid_enabled {
        if !u.movement_blocked {
            let result = s.avoid_result;
            log.push("avoid".into());
            if result != 0 {
                u.detection = 0.0;
                match result {
                    3 => {
                        log.push("seam16d0".into());
                        return 1;
                    }
                    1 => {
                        u.avoid_state = 2;
                        log.push("seam16d0".into());
                        return 0;
                    }
                    2 => {
                        log.push("new_request".into());
                        log.push("request_copy".into());
                        if !u.has_path {
                            u.avoid_state = 2;
                            log.push("seam16d0".into());
                            return 0;
                        } else if !s.path_is_final {
                            log.push("set_dest_last".into());
                        } else if !s.dest_valid {
                            log.push("set_dest_req".into());
                        } else {
                            log.push("set_dest_last".into());
                        }
                        log.push("prepare".into());
                        u.avoid_state = 3;
                        log.push("mover_dfb70".into());
                        if s.mover_state6 {
                            log.push("seam16d0".into());
                            u.waiting = false;
                            u.state = 5;
                        }
                        if u.waiting {
                            u.has_path = false;
                            if u.state == 4 {
                                log.push("seam16d0".into());
                                return 0;
                            }
                        } else {
                            u.avoid_state = 1;
                        }
                    }
                    _ => {}
                }
            }
        }
        if u.avoid_state == 4 {
            u.avoidance_timer -= dt;
            if u.avoidance_timer < 0.0 {
                u.avoidance_timer = 0.0;
                u.avoid_state = 1;
            }
        }
    }
    let j = s.heading_extra;
    log.push("heading_step".into());
    log.push("mover_reset".into());
    if j > 0.0 {
        log.push("delta_apply".into());
    }
    log.push("seam2bb0".into());
    u.last_min_delta = s.delta_len;
    log.push("matrix".into());
    if u.state == 3 {
        if s.tether_dot <= 0.0 {
            u.state = 4;
        }
        return 0;
    }
    if u.has_path && u.node_index + 1 >= s.path_count {
        if u.last_min_delta > s.remaining {
            log.push("delta_clamp".into());
            u.last_min_delta = s.delta_len_after;
        }
    }
    0
}
