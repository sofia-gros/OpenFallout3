//! Module b03: target scoring (v007e3f20) and player movement (v007e8950).

// ---- v007e3f20: score a target against a facing direction. The result
// out-parameter is zeroed first. A group in state 3 or 4 that already lists
// the target rejects. Range uses the target radius plus the extra argument
// plus the actor radius, compared on squared XY distance; the Z gap must be
// under 180. A combat actor aiming at its own combat target is skipped. A
// current process target owned by this target must have package type 1.
// The flat delta is unitized (the normalize seam returns its length), the
// length minus the actor radius (floored at 0) over the range picks a power
// band via (ratio * 4) truncated; the dot product is squared once per
// fall-through band (bands 3 and 4 square three times, 2 twice, 1 once).
#[allow(clippy::too_many_arguments)]
pub fn v007e3f20(
    group: Option<(i32, bool)>,
    target_pos: [f32; 3],
    pos: [f32; 3],
    dir: [f32; 3],
    actor_radius: f32,
    target_radius: f32,
    extra: f32,
    in_combat: bool,
    target_is_combat_target: bool,
    process_pkg_type: Option<i32>,
    close_threshold: f32,
    min_dot: f32,
    check_only: bool,
    clamp: &dyn Fn(f32, f32, f32) -> f32,
    result: &mut f32,
) -> bool {
    *result = 0.0;
    if let Some((state, in_list)) = group {
        if (state == 4 || state == 3) && in_list {
            return false;
        }
    }
    let delta = [
        target_pos[0] - pos[0],
        target_pos[1] - pos[1],
        target_pos[2] - pos[2],
    ];
    let range = target_radius + extra + actor_radius;
    let range_sqr = range * range;
    let sqr_xy = delta[0] * delta[0] + delta[1] * delta[1];
    if sqr_xy < range_sqr && delta[2].abs() < 180.0 {
        if !in_combat || !target_is_combat_target {
            if let Some(pkg) = process_pkg_type {
                let mut ok = false;
                if pkg == 1 {
                    ok = true;
                }
                if !ok {
                    return false;
                }
            }
            let mut flat = delta;
            flat[2] = 0.0;
            let len = (flat[0] * flat[0] + flat[1] * flat[1] + flat[2] * flat[2]).sqrt();
            if len > 0.0 {
                flat = [flat[0] / len, flat[1] / len, flat[2] / len];
            }
            let close = len < close_threshold;
            let mut dist = len - actor_radius;
            if dist < 0.0 {
                dist = 0.0;
            }
            let dot = flat[0] * dir[0] + flat[1] * dir[1] + flat[2] * dir[2];
            if dot >= min_dot || close {
                if check_only {
                    return true;
                }
                let mut ratio = dist / range;
                ratio = clamp(ratio, 0.0, 1.0);
                let power = (ratio * 4.0) as i32;
                let mut value = dot;
                match power {
                    3 | 4 => {
                        value *= value;
                        value *= value;
                        value *= value;
                    }
                    2 => {
                        value *= value;
                        value *= value;
                    }
                    1 => {
                        value *= value;
                    }
                    _ => {}
                }
                *result = value;
                return true;
            }
        }
    }
    false
}

// ---- v007e8950: player movement step. Animation selection prefers the
// first-person animation when not in third person and either there is no
// normal animation or both share group 1. Unless the self-move seam reports
// true, the animation delta seam fills the delta (argument flags follow the
// collision-disabled flag), a stuck listener zeroes it, the low-mode block
// may redirect the delta along the side vector, and the diagonal block may
// bend it. Finally the delta is applied directly when collision is
// disabled, otherwise through the move seam, with an exterior-cell ground
// clamp of height + 32 when the ground is more than 32 above the position.
pub struct Seams8950 {
    pub third_person: bool,
    pub anim_normal_group: Option<u16>,
    pub anim_first_group: u16,
    pub self_move: bool,
    pub anim_delta: [f32; 3],
    pub collision_disabled: bool,
    pub has_controller: bool,
    pub listener_stuck: bool,
    pub dying: bool,
    pub side: [f32; 3],
    pub speed_factor: f32,
    pub anim_action: i32,
    pub pos: [f32; 3],
    pub cell_interior: Option<bool>,
    pub ground_height: Option<f32>,
}

pub fn v007e8950(
    move_mode: u32,
    dt: f32,
    s: &Seams8950,
    log: &mut Vec<String>,
) -> ([f32; 3], Option<[f32; 3]>) {
    let mut delta = [0.0f32; 3];
    // animation selection: 0 none, 1 normal, 2 first-person
    let mut anim: u8 = if s.anim_normal_group.is_some() { 1 } else { 0 };
    if !s.third_person {
        if anim == 0 || s.anim_first_group == s.anim_normal_group.unwrap() {
            anim = 2;
        }
    }
    if !s.self_move {
        if anim != 0 {
            delta = s.anim_delta;
            if s.collision_disabled {
                log.push("anim_delta:tf".into());
            } else {
                log.push("anim_delta:ft".into());
            }
        }
        if s.has_controller && s.listener_stuck {
            delta = [0.0; 3];
        }
        if (move_mode & 0xf) != 0 && !s.dying && !s.collision_disabled {
            let side_len =
                (s.side[0] * s.side[0] + s.side[1] * s.side[1] + s.side[2] * s.side[2]).sqrt();
            let delta_len =
                (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
            if side_len > 0.0 && delta_len > 0.0 && (move_mode & 0x40) == 0 {
                delta[0] = s.side[0] / side_len * delta_len;
                delta[1] = s.side[1] / side_len * delta_len;
            }
        }
        if (move_mode & 3) != 0 && (move_mode & 0xc) != 0 && !s.dying {
            match s.anim_action {
                13 | 14 => {}
                _ => {
                    if delta[1] != 0.0 {
                        let displacement = s.side[0] * dt * s.speed_factor;
                        let angle = ((displacement / delta[1]) as f64 * 0.7853981852531433) as f32;
                        let bend = (((1.5707963705062866f64 - angle as f64).cos() * delta[1] as f64).abs()) as f32;
                        if (move_mode & 4) != 0 {
                            delta[0] += -bend;
                        } else if (move_mode & 8) != 0 {
                            delta[0] += bend;
                        }
                        delta[1] = angle.cos() * delta[1];
                    }
                }
            }
        }
    }
    if s.collision_disabled {
        let new_pos = [s.pos[0] + delta[0], s.pos[1] + delta[1], s.pos[2] + delta[2]];
        log.push("set_pos".into());
        return (delta, Some(new_pos));
    }
    log.push("move".into());
    if let Some(false) = s.cell_interior {
        if let Some(height) = s.ground_height {
            if height - s.pos[2] > 32.0 {
                let mut p = s.pos;
                p[2] = height + 32.0;
                log.push("set_pos_ground".into());
                return (delta, Some(p));
            }
        }
    }
    (delta, None)
}
