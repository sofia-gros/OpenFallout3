//! Module b08: avoidance handler (v007e74f0).

/// Persistent fields, in body order of first use.
#[derive(Default)]
pub struct Avoid74f0 {
    pub avoid_state: i32,
    pub move_delta: [f32; 3],
    pub move_mode: u32,
    pub detection: f32,
    pub wait_time: f32,
    pub avoid_timer: f32,
    pub has_path: bool,
}

pub struct Target74 {
    pub visible: bool,
    pub flag20: bool,
}

pub struct Contact74 {
    pub is_player: bool,
    pub weight: f32,
    pub moving_type: bool,
    pub stationary_check: bool,
    pub loc_known: bool,
    pub loc_near: bool,
    pub is_destination: bool,
    pub mode_flag_200: bool,
    pub can_pass: bool,
    pub end_near: bool,
    pub kind: u32,
    pub radius: f32,
    pub pos: [f32; 3],
    pub velocity_point: [f32; 3],
    pub controller_pos: Option<[f32; 3]>,
}

/// Seam inputs: global settings and per-contact query results are seams;
/// `timer_pick` is the two-argument timer combine seam.
pub struct Seams74f0<'a> {
    pub target: Option<Target74>,
    pub fall_value: f32,
    pub fall_threshold: f32,
    pub dest_present: bool,
    pub player_is_destination: bool,
    pub path_end_near_player: bool,
    pub request_hard: bool,
    pub threshold: f32,
    pub wait_setting: f32,
    pub avoid_timer_setting: f32,
    pub timer_setting_bc: f32,
    pub timer_setting_834: f32,
    pub radius68: f32,
    pub node_height: f32,
    pub actor_pos: [f32; 3],
    pub time_scale: f32,
    pub timer_pick: &'a dyn Fn(f32, f32) -> f32,
}

pub fn v007e74f0(
    a: &mut Avoid74f0,
    dt: f32,
    contacts: &[Contact74],
    s: &Seams74f0,
    log: &mut Vec<String>,
    nodes: &mut Vec<([f32; 3], f32, f32, u32)>,
) -> i32 {
    match &s.target {
        None => return 0,
        Some(t) => {
            if !t.visible {
                return 0;
            }
            if t.flag20 && s.fall_value > s.fall_threshold {
                return 0;
            }
        }
    }
    let sqr_xy = a.move_delta[0] * a.move_delta[0] + a.move_delta[1] * a.move_delta[1];
    if a.avoid_state != 2 && sqr_xy < 0.25 {
        return 0;
    }
    if a.avoid_state != 4 && a.avoid_state != 3 {
        log.push("filter_reset".into());
    }
    log.push("find_dest".into());
    if a.avoid_state == 2 {
        log.push("gather:up".into());
    } else {
        log.push("gather:move".into());
    }
    let mut nearby: Vec<usize> = Vec::new();
    let mut blocked = false;
    let mut includes_player = false;
    for (i, c) in contacts.iter().enumerate() {
        if c.is_player {
            if !s.player_is_destination {
                if a.has_path && s.path_end_near_player {
                    if s.request_hard {
                        return 3;
                    }
                    log.push("set_soft_false".into());
                }
                a.detection += c.weight * dt;
                nearby.push(i);
                includes_player = true;
            }
        } else {
            let mut moving = c.moving_type && !c.stationary_check;
            if c.loc_known && c.loc_near {
                moving = false;
            }
            if moving {
                if a.avoid_state == 2 {
                    return 1;
                }
                a.detection += c.weight * dt;
                if (a.move_mode & 0x200) != 0 {
                    if c.mode_flag_200 {
                        blocked = true;
                    } else {
                        nearby.push(i);
                    }
                } else if !c.can_pass {
                    blocked = true;
                    if a.detection >= s.threshold {
                        break;
                    }
                }
            } else {
                if a.avoid_state == 2 {
                    continue;
                }
                a.detection += 2.0 * c.weight * dt;
                if s.dest_present && c.is_destination {
                    blocked = true;
                }
                if a.has_path && c.end_near {
                    if s.request_hard {
                        return 3;
                    }
                    log.push("set_soft_false".into());
                }
                nearby.push(i);
            }
        }
    }
    if a.avoid_state == 2 {
        return 0;
    }
    if a.detection == 0.0 {
        return 0;
    }
    if a.detection >= s.threshold {
        if blocked {
            a.wait_time = s.wait_setting;
            a.avoid_timer = s.avoid_timer_setting;
            log.push("mover_reset".into());
            return 1;
        }
        if !nearby.is_empty() {
            if a.avoid_state != 4 && !includes_player && (a.move_mode & 0x200) == 0 {
                a.avoid_timer = s.timer_setting_bc;
            } else {
                a.avoid_timer = (s.timer_pick)(a.avoid_timer, s.timer_setting_834);
            }
            log.push("new_nodes".into());
            for &i in &nearby {
                let _ = i;
                log.push("filter_add".into());
            }
            let factor: f32 = if (a.move_mode & 0x200) != 0 { 1.75 } else { 1.5 };
            let radius = s.radius68;
            for &i in &nearby {
                let c = &contacts[i];
                let dx = c.pos[0] - s.actor_pos[0];
                let dy = c.pos[1] - s.actor_pos[1];
                let dz = c.pos[2] - s.actor_pos[2];
                let distance = (dx * dx + dy * dy + dz * dz).sqrt();
                let mut distance_factor = 1.0f32;
                if distance < c.radius + radius {
                    distance_factor = 1.5;
                }
                let (avoid_radius, mode) = if c.kind == 4 || c.kind == 9 {
                    (c.radius * 0.5 * factor, 0u32)
                } else {
                    (c.radius * factor * distance_factor, 2u32)
                };
                let delta = [
                    c.velocity_point[0] / s.time_scale,
                    c.velocity_point[1] / s.time_scale,
                    c.velocity_point[2] / s.time_scale,
                ];
                let sqr = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
                if sqr > c.radius {
                    let at = [
                        c.pos[0] + delta[0],
                        c.pos[1] + delta[1],
                        c.pos[2] + delta[2],
                    ];
                    nodes.push((at, avoid_radius, 2.0, mode));
                }
                let mut position = c.pos;
                if let Some(conv) = &c.controller_pos {
                    position[0] = conv[0];
                    position[1] = conv[1];
                }
                nodes.push((position, avoid_radius, s.node_height, mode));
            }
            log.push("assign_loc".into());
            log.push("attach_nodes".into());
            log.push("mover_reset".into());
            return 2;
        }
    }
    if !blocked && nearby.is_empty() {
        a.detection -= dt;
        if a.detection < 0.0 {
            a.detection = 0.0;
        }
    }
    0
}
