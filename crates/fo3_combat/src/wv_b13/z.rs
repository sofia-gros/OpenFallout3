//! Batch Z drafts (250-600-line bodies).
use crate::Log;

// 0x007c4820: un-cull update: object = get 3d; if object and it is the
// node kind: node set app-culled false. If base radius > 0: child 0 =
// node child at 0; if present: child set app-culled (flag 4); child 1
// likewise with !flag4. If flag 4 set: bound = node world bound copy;
// diff = node world translate - bound center; length = |diff| + bound
// radius; scale = length / sibling float; call move sibling (scale,
// point (0, length, 0)); call orient sibling (false, true); node
// update world data (time 0 data); if value A > value B: node set
// app-culled true.
pub fn uncull_update(
    has_object: bool,
    is_node_kind: bool,
    base_radius: f32,
    flag4: bool,
    has_child0: bool,
    has_child1: bool,
    world_translate: [f32; 3],
    bound_center: [f32; 3],
    bound_radius: f32,
    sibling_float: f32,
    value_a: f32,
    value_b: f32,
    log: &mut Log,
) -> (Option<bool>, Option<bool>, Option<f32>) {
    let mut child0_culled = None;
    let mut child1_culled = None;
    let mut self_culled = None;
    if has_object && is_node_kind {
        log.rec("node_set_app_culled(false)");
        if base_radius > 0.0 {
            if has_child0 {
                child0_culled = Some(flag4);
                log.rec("child0_set_app_culled(flag4)");
            }
            if has_child1 {
                child1_culled = Some(!flag4);
                log.rec("child1_set_app_culled(!flag4)");
            }
        }
        if flag4 {
            let diff = [world_translate[0] - bound_center[0], world_translate[1] - bound_center[1], world_translate[2] - bound_center[2]];
            let length = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt() + bound_radius;
            let scale = length / sibling_float;
            log.rec("move_sibling(scale,(0,length,0))");
            log.rec("orient_sibling(false,true)");
            log.rec("node_update_world(0)");
            if value_a > value_b {
                self_culled = Some(true);
                log.rec("node_set_app_culled(true)");
            }
        }
    }
    (child0_culled, child1_culled, self_culled.map(|_| 0.0).or(None))
}

// 0x007c6430: projectile tick (dt): if field144 nonzero and node
// present: call finish sibling. If field108 > field_cc and ((both
// impact fields zero) or byte88): debug sibling. If bit5 of flags08
// return. If bit11 of flags08 return. If bit7 of flags_c0 and state ==
// 4: impact = field80; body = impact collision ? lookup body : null;
// node = get 3d; if body and node: x = body transform applied to
// stored transform; node rotation = x rot; apply sibling (x rot);
// node position = x pos; set position (x pos copy). Call orient
// sibling (true, false). Else if !byte88 or bit0 of flags_c0 or state
// == 3: stopped = !(field_d0 > 0); far = false; if target owner
// present: call aim sibling (owner point query). If !stopped: owner =
// target owner; if owner: pos = own position; d = owner point - *pos;
// if |d| > global distance const: far = true. If the global debug flag
// set: old pos; call move sibling (dt); new pos; build color (1,1,0,
// 1); r = debug line helper (&old, &color, &new, &color, 1); global
// world call (r, global). Else move sibling (dt). If (field84 or
// field80) and impact's field28 zero: if !(flags_c0 & 1) or field108 >
// field_cc: set position (impact position). Orient sibling (far,
// !stopped). If node: node update sibling. Base update (dt). If
// field_d0 > global limit and state != 4: debug sibling. If field108
// > field_cc and ((both zero) or byte88): if node: node set flag (1);
// debug sibling.
pub struct TickState2 {
    pub field144: i32,
    pub field108: f32,
    pub field_cc: f32,
    pub field84: bool,
    pub field80: bool,
    pub byte88: u8,
    pub flags08: u32,
    pub flags_c0: u32,
    pub state: i32,
    pub field_d0: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn projectile_tick(
    s: &TickState2,
    has_node: bool,
    has_body: bool,
    has_target_owner: bool,
    owner_point: [f32; 3],
    own_pos: [f32; 3],
    global_distance: f32,
    debug_flag: bool,
    impact_field28: i32,
    global_limit: f32,
    dt: f32,
    log: &mut Log,
) {
    let _ = dt;
    if s.field144 != 0 && has_node {
        log.rec("finish_sibling()");
    }
    if s.field108 > s.field_cc && ((!s.field84 && !s.field80) || s.byte88 != 0) {
        log.rec("debug_sibling()");
    }
    if ((s.flags08 >> 5) as u8) & 1 == 1 {
        return;
    }
    if ((s.flags08 >> 11) as u8) & 1 == 1 {
        return;
    }
    if ((s.flags_c0 >> 7) & 1) == 1 && s.state == 4 {
        if has_body && has_node {
            log.rec("body_transform_apply()");
            log.rec("apply_sibling(x_rot)");
            log.rec("set_position(x_pos)");
        }
        log.rec("orient_sibling(true,false)");
    } else if s.byte88 == 0 || (s.flags_c0 & 1) == 1 || s.state == 3 {
        let stopped = !(s.field_d0 > 0.0);
        let mut far = false;
        if has_target_owner {
            log.rec("aim_sibling(owner_point)");
        }
        if !stopped {
            if has_target_owner {
                let d = [owner_point[0] - own_pos[0], owner_point[1] - own_pos[1], owner_point[2] - own_pos[2]];
                if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > global_distance {
                    far = true;
                }
            }
            if debug_flag {
                log.rec("move_sibling(dt)");
                log.rec("debug_line(old,color,new,color,1)");
                log.rec("world_call(r,global)");
            } else {
                log.rec("move_sibling(dt)");
            }
        }
        if (s.field84 || s.field80) && impact_field28 == 0 {
            if (s.flags_c0 & 1) == 0 || s.field108 > s.field_cc {
                log.rec("set_position(impact_pos)");
            }
        }
        log.rec(if far { "orient_sibling(true,!stopped)" } else { "orient_sibling(false,!stopped)" });
        if has_node {
            log.rec("node_update_sibling()");
        }
    }
    log.rec("base_update(dt)");
    if s.field_d0 > global_limit && s.state != 4 {
        log.rec("debug_sibling()");
    }
    if s.field108 > s.field_cc && ((!s.field84 && !s.field80) || s.byte88 != 0) {
        if has_node {
            log.rec("node_set_flag(1)");
        }
        log.rec("debug_sibling()");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uncull_children() {
        let mut log = Log::default();
        let (c0, c1, _) = uncull_update(true, true, 1.0, true, true, true, [3.0, 0.0, 0.0], [0.0; 3], 1.0, 2.0, 0.0, 1.0, &mut log);
        assert_eq!(c0, Some(true));
        assert_eq!(c1, Some(false));
    }

    #[test]
    fn tick_early_return() {
        let mut log = Log::default();
        let s = TickState2 { field144: 0, field108: 0.0, field_cc: 1.0, field84: false, field80: false, byte88: 0, flags08: 1 << 5, flags_c0: 0, state: 0, field_d0: 0.0 };
        projectile_tick(&s, false, false, false, [0.0; 3], [0.0; 3], 1.0, false, 0, 1.0, 0.1, &mut log);
        assert!(log.0.is_empty());
    }
}
