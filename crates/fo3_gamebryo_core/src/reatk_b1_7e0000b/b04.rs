//! Module b04: movement-request state machine (v007e0d40) and avoidance
//! area collection (v007e7090).

// ---- v007e0d40: per-frame movement request step. A pending flag72 first
// latches flag78, runs its seam, and clears. A busy actor runs the handler
// seam and ends. Otherwise a chain of process gates can end the call early
// (no process, process state 4, state mismatch, three nonzero checks, the
// actor check, the process flag check). A latched flag75 runs its seam once.
// When not failed: a valid path while not waiting sets content count 3 and
// runs the step seam; while waiting, a queued message is consumed - type 0
// adopts the solution and steps, type 1 adopts it and either steps (valid
// solution and request flag) or falls into the count-7 reset path with the
// location copy seams. The tail section runs the handler seam and records
// content count 6 when it returns 5. Every path ends with the end seam.
#[derive(Default)]
pub struct Mover0d40 {
    pub flag72: bool,
    pub flag78: bool,
    pub flag75: bool,
    pub failed: bool,
    pub waiting: bool,
    pub content_count: u32,
    pub has_path: bool,
    pub path_valid: bool,
}

pub struct Proc0d40 {
    pub state_is_4: bool,
    pub state_matches: bool,
    pub check_b8_nonzero: bool,
    pub actor_check: bool,
    pub check_08_nonzero: bool,
    pub flag_f0: bool,
}

pub struct Sol0d40 {
    pub valid: bool,
    pub index: i32,
    pub count: i32,
    pub has_node: bool,
}

pub struct Seams0d40 {
    pub actor_busy: bool,
    pub has_handler: bool,
    pub process: Option<Proc0d40>,
    pub queue_msg: Option<(i32, Option<Sol0d40>)>,
    pub request_flag: bool,
    pub handler_result: i32,
}

pub fn v007e0d40(m: &mut Mover0d40, s: &Seams0d40, log: &mut Vec<String>) {
    run_0d40(m, s, log);
    log.push("end_seam".into());
}

fn run_0d40(m: &mut Mover0d40, s: &Seams0d40, log: &mut Vec<String>) {
    if m.flag72 {
        m.flag78 = true;
        log.push("seam780:1".into());
        m.flag72 = false;
    }
    if s.actor_busy {
        if s.has_handler {
            log.push("handler_v70".into());
        }
        return;
    }
    let proc = match &s.process {
        None => return,
        Some(p) => p,
    };
    if proc.state_is_4 {
        return;
    }
    if !proc.state_matches {
        return;
    }
    if proc.check_b8_nonzero {
        return;
    }
    if proc.actor_check {
        return;
    }
    if proc.check_08_nonzero {
        return;
    }
    if proc.flag_f0 {
        return;
    }
    if m.flag75 {
        m.flag75 = false;
        log.push("seam0600".into());
    }
    if !m.failed {
        if !m.waiting {
            if m.has_path && m.path_valid {
                m.content_count = 3;
                log.push("seam0d10".into());
                return;
            }
        } else if let Some((ty, sol)) = &s.queue_msg {
            match ty {
                0 => {
                    m.content_count = 3;
                    m.waiting = false;
                    m.has_path = sol.is_some();
                    m.path_valid = sol.as_ref().map(|x| x.valid).unwrap_or(false);
                    log.push("seam0ae0".into());
                }
                1 => {
                    m.waiting = false;
                    m.has_path = sol.is_some();
                    m.path_valid = sol.as_ref().map(|x| x.valid).unwrap_or(false);
                    if m.has_path && m.path_valid && s.request_flag {
                        m.content_count = 3;
                        log.push("seam0ae0".into());
                    } else {
                        m.content_count = 7;
                        log.push("reset1".into());
                        if let Some(sol) = sol {
                            if sol.index != -1 && sol.count > 0 && sol.has_node {
                                log.push("loc_copy".into());
                                log.push("loc_finalize".into());
                            }
                        }
                        log.push("seam_f400".into());
                    }
                }
                _ => {}
            }
            return;
        }
    }
    // tail section: handler step runs only when no valid unfinished path
    let sol_ok = m.has_path && m.path_valid && !m.failed;
    if !sol_ok && s.has_handler {
        log.push("handler_step".into());
        if s.handler_result == 5 {
            m.content_count = 6;
        }
    }
}

// ---- v007e7090: collect avoidance areas for the contacts around a
// request. A handler already in state 3 returns at once. The contact-gather
// seam runs with mode 0x101; an empty contact list ends the call. A missing
// avoid list is created through its seam. Per contact: the filter seam runs
// when a handler exists; kinds 4 and 9 halve the radius factor and use mode
// 0, others use the full factor and mode 2. The velocity is rotated by the
// heading seam and scaled by 1 / time-scale seam; when its squared length
// exceeds the radius, an area is added at position + velocity. An area at
// the (possibly controller-converted) position is always added, and the
// handler state becomes 3 after each contact.
pub struct Contact7090 {
    pub kind: u32,
    pub radius: f32,
    pub heading: f32,
    pub velocity: [f32; 3],
    pub pos: [f32; 3],
    pub controller: Option<(bool, [f32; 3])>,
}

pub fn v007e7090(
    handler_state: Option<i32>,
    contacts: &[Contact7090],
    has_avoid_list: bool,
    angle_factor: f32,
    time_scale: f32,
    transform: &dyn Fn(f32, [f32; 3]) -> [f32; 3],
    log: &mut Vec<String>,
    adds: &mut Vec<([f32; 3], f32, f32, u32)>,
    handler_state_out: &mut Option<i32>,
) {
    *handler_state_out = handler_state;
    if handler_state == Some(3) {
        return;
    }
    log.push("gather:0x101".into());
    if contacts.is_empty() {
        return;
    }
    if !has_avoid_list {
        log.push("new_list".into());
    }
    for c in contacts {
        if handler_state.is_some() {
            log.push("filter".into());
        }
        let (rotation, mode) = if c.kind == 4 || c.kind == 9 {
            (c.radius * 0.5 * angle_factor, 0u32)
        } else {
            (c.radius * angle_factor, 2u32)
        };
        let t = transform(c.heading, c.velocity);
        let scale = 1.0 / time_scale;
        let point = [t[0] * scale, t[1] * scale, t[2] * scale];
        let sqr = point[0] * point[0] + point[1] * point[1] + point[2] * point[2];
        if sqr > c.radius {
            let at = [c.pos[0] + point[0], c.pos[1] + point[1], c.pos[2] + point[2]];
            adds.push((at, rotation, 2.0, mode));
        }
        let mut actors = c.pos;
        if let Some((flag_set, converted)) = &c.controller {
            if !flag_set {
                actors[0] = converted[0];
                actors[1] = converted[1];
            }
        }
        adds.push((actors, rotation, 2.0, mode));
        if handler_state.is_some() {
            *handler_state_out = Some(3);
        }
    }
}
