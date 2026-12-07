//! Batch AN drafts (600+ line bodies).
use super::Log;

// 0x007d3ca0: avoidance step probe (actor, step): if not initialized:
// left = actor process query flag (5); right = (6); forward = (3);
// back = (4); initialized = true. If field00 zero and actor pathing:
// return 4. If field00 zero and step == 0: diff = last pos - actor
// pos; if |diff| < global limit: return 4. last pos = actor pos. Build
// Z rotation from actor heading (0). speed = actor speed value; if 0:
// speed = 32. width = actor width value; if 0: width = speed. ratio =
// speed / width; if 0.5 < ratio < 2: if !(speed > width): speed =
// width; width = speed. If !(speed < 64): speed = 64. If !(width <
// 64): width = 64. flags = actor movement flags. Step switch: 0: pos
// = (0, -width, 0); if flags & 2: pos.y -= width; pos = rot * pos +
// last; if back open and probe sibling (actor, &pos): blocked &= !2;
// return 1; blocked |= 2; return 1. 1: pos = (0, width, 0); if flags
// & 1: pos.y += width; if forward open and probe: blocked &= !1;
// return 1; blocked |= 1; return 1. 2: pos = (-speed, 0, 0); if flags
// & 4: pos.x -= speed; left open / probe: blocked bit 4. 3: pos =
// (speed, 0, 0); if flags & 8: pos.x += speed; right open / probe: bit
// 8. Default: return 1.
pub struct AvoidState {
    pub initialized: bool,
    pub left_open: bool,
    pub right_open: bool,
    pub forward_open: bool,
    pub back_open: bool,
    pub blocked: u16,
    pub last_pos: [f32; 3],
    pub field00: i32,
}
pub fn avoidance_probe(
    s: &mut AvoidState,
    actor_pathing: bool,
    step: u32,
    actor_pos: [f32; 3],
    global_limit: f32,
    speed_in: f32,
    width_in: f32,
    move_flags: u32,
    probe_ok: bool,
    rot_apply: impl Fn([f32; 3]) -> [f32; 3],
    log: &mut Log,
) -> i32 {
    if !s.initialized {
        log.rec("query_flags(5,6,3,4)");
        s.initialized = true;
    }
    if s.field00 == 0 && actor_pathing {
        return 4;
    }
    if s.field00 == 0 && step == 0 {
        let diff = [s.last_pos[0] - actor_pos[0], s.last_pos[1] - actor_pos[1], s.last_pos[2] - actor_pos[2]];
        if (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt() < global_limit {
            return 4;
        }
    }
    s.last_pos = actor_pos;
    let mut speed = speed_in;
    if speed == 0.0 {
        speed = 32.0;
    }
    let mut width = width_in;
    if width == 0.0 {
        width = speed;
    }
    let ratio = speed / width;
    if ratio > 0.5 && ratio < 2.0 {
        if !(speed > width) {
            speed = width;
        }
        width = speed;
    }
    if !(speed < 64.0) {
        speed = 64.0;
    }
    if !(width < 64.0) {
        width = 64.0;
    }
    let (local, open, bit) = match step {
        0 => {
            let mut p = [0.0, -width, 0.0];
            if (move_flags & 2) != 0 {
                p[1] -= width;
            }
            (p, s.back_open, 2u16)
        }
        1 => {
            let mut p = [0.0, width, 0.0];
            if (move_flags & 1) != 0 {
                p[1] += width;
            }
            (p, s.forward_open, 1u16)
        }
        2 => {
            let mut p = [-speed, 0.0, 0.0];
            if (move_flags & 4) != 0 {
                p[0] -= speed;
            }
            (p, s.left_open, 4u16)
        }
        3 => {
            let mut p = [speed, 0.0, 0.0];
            if (move_flags & 8) != 0 {
                p[0] += speed;
            }
            (p, s.right_open, 8u16)
        }
        _ => return 1,
    };
    let world = rot_apply(local);
    let _world = [world[0] + s.last_pos[0], world[1] + s.last_pos[1], world[2] + s.last_pos[2]];
    if open && probe_ok {
        log.rec("probe_sibling(actor,&pos)");
        s.blocked &= !bit;
        return 1;
    }
    if open {
        log.rec("probe_sibling(actor,&pos)");
    }
    s.blocked |= bit;
    1
}

// 0x007d2380: ranged package update: actor = getter A; target =
// getter B; data = owner data; weapon obj = data weapon obj; anim =
// actor anim. If !weapon obj or !anim or !weapon: fail ("Missing
// either weapon, animation, or weapon projectile"); return. If actor
// check A: field10 = 1; else if actor stage == -1: field10 = 0. If
// !field14 and !field10: field30 = 0. If data ready check false or
// data busy: if field10: finish sibling; field10 = 0; return. Manager
// call (data, 2, 0, 0). field24 = point getter result (tmp out-param).
// Compute (x, y, z) via helper (data, weapon obj, &x, &y, &z) starting
// from zeros. delta = field24 delta to actor pos; len = squared XY
// length; if len > z * z: finish sibling; field10 = 0; return. If
// field24 not-equal-to-zero-point check: apply sibling (&field24, 4). If
// field10 == 1 and (actor stage != 4 or anim field > 2): return. If
// actor process not ready or data check: return. proj = weapon
// projectile; if proj: pos = field14 ? &field18 : target pos; copy =
// *pos; if validate sibling (proj, &copy, 0) fails: return. weapon =
// weapon obj weapon; if !field14: if direct helper (actor, target,
// weapon, 0, &field30, &field24, -1) fails: return. If proj: data
// reset (0); timer reset. actor process set flag (1); actor call
// (0x6d); field10 = 1. If proj and proj check: manager call (data, 2,
// 4, 1).
pub struct PackageState {
    pub field10: i32,
    pub field14: bool,
    pub field30: i32,
    pub field24: [f32; 3],
    pub failure: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub fn ranged_package_update(
    s: &mut PackageState,
    has_weapon_obj: bool,
    has_anim: bool,
    has_weapon: bool,
    actor_check_a: bool,
    actor_stage: i32,
    data_ready: bool,
    data_busy: bool,
    z_value: f32,
    actor_pos: [f32; 3],
    point_result: [f32; 3],
    point_differs_from_zero: bool,
    anim_field: i32,
    process_ready: bool,
    data_check: bool,
    has_proj: bool,
    validate_ok: bool,
    direct_ok: bool,
    proj_check: bool,
    log: &mut Log,
) {
    if !has_weapon_obj || !has_anim || !has_weapon {
        s.failure = Some("Missing either weapon, animation, or weapon projectile");
        log.rec("fail(Missing either weapon, animation, or weapon projectile)");
        return;
    }
    if actor_check_a {
        s.field10 = 1;
    } else if actor_stage == -1 {
        s.field10 = 0;
    }
    if !s.field14 && s.field10 == 0 {
        s.field30 = 0;
    }
    if !data_ready || data_busy {
        if s.field10 != 0 {
            log.rec("finish_sibling()");
            s.field10 = 0;
        }
        return;
    }
    log.rec("manager_call(data,2,0,0)");
    s.field24 = point_result;
    log.rec("point_sibling(&tmp)");
    log.rec("spread_helper(data,weapon,&x,&y,&z)");
    let delta = [s.field24[0] - actor_pos[0], s.field24[1] - actor_pos[1], 0.0];
    let len = delta[0] * delta[0] + delta[1] * delta[1];
    if len > z_value * z_value {
        log.rec("finish_sibling()");
        s.field10 = 0;
        return;
    }
    if point_differs_from_zero {
        log.rec("apply_sibling(&f24,4)");
    }
    if s.field10 == 1 && (actor_stage != 4 || anim_field > 2) {
        return;
    }
    if !process_ready || data_check {
        return;
    }
    if has_proj {
        log.rec("validate_sibling(proj,&copy,0)");
        if !validate_ok {
            return;
        }
    }
    if !s.field14 {
        log.rec("direct_helper(actor,target,weapon,0,&f30,&f24,-1)");
        if !direct_ok {
            return;
        }
    }
    if has_proj {
        log.rec("data_reset(0)");
        log.rec("timer_reset()");
    }
    log.rec("process_set_flag(1)");
    log.rec("actor_call(0x6d)");
    s.field10 = 1;
    if has_proj && proj_check {
        log.rec("manager_call(data,2,4,1)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avoid_clamps() {
        let mut log = Log::default();
        let mut s = AvoidState { initialized: false, left_open: true, right_open: true, forward_open: true, back_open: true, blocked: 0, last_pos: [0.0; 3], field00: 1 };
        let r = avoidance_probe(&mut s, false, 1, [0.0; 3], 1.0, 100.0, 100.0, 0, true, |v| v, &mut log);
        assert_eq!(r, 1);
        assert_eq!(s.blocked & 1, 0);
        let r2 = avoidance_probe(&mut s, false, 1, [0.0; 3], 1.0, 100.0, 100.0, 0, false, |v| v, &mut log);
        assert_eq!(r2, 1);
        assert_eq!(s.blocked & 1, 1);
    }

    #[test]
    fn package_missing() {
        let mut log = Log::default();
        let mut s = PackageState { field10: 0, field14: false, field30: 0, field24: [0.0; 3], failure: None };
        ranged_package_update(&mut s, false, true, true, false, 0, true, false, 0.0, [0.0; 3], [0.0; 3], false, 0, true, false, false, true, true, false, &mut log);
        assert!(s.failure.is_some());
    }
}
