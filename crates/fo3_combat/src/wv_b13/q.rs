//! Batch Q drafts.
use super::Log;

// 0x007c4280: menu set-info (free function): if menu, info and info.ref
// all present: menu.info = info; flag = id_registered(info.id) &&
// info.flag; r = info.ref.is_actor() ? info.ref : null; call the menu
// forward (menu, player, r, player.process.value(), flag).
pub fn menu_set_info(
    has_menu: bool,
    has_info: bool,
    has_ref: bool,
    id_registered: bool,
    info_flag: bool,
    ref_is_actor: bool,
    log: &mut Log,
) -> bool {
    if !(has_menu && has_info && has_ref) {
        return false;
    }
    log.rec("id_registered(info.id)");
    let flag = id_registered && info_flag;
    log.rec("menu_forward(menu,player,actor_or_null,process_value,flag)");
    let _ = (ref_is_actor, flag);
    true
}

// 0x007c4aa0: bounce response: if node present and impacts list
// non-empty: if the global selection form is this, selection.set(0);
// node again; collision = impacts head; set impact flag 4 true; call the
// virtual at 0x2a4; collision object = find first (node); if present,
// set notify true. If the manager query fails and impact response not
// suppressed: node translate = collision position; node update with
// default data. Set motion (node,1,1,0,1); set group (node, new system
// group, 1, 0); enable collision (node,1,1,0). If the manager query
// fails (called a second time in canon): reflected velocity: vton =
// contact direction * -1; unitize vton; unitize collision normal (in
// place); dot = normal . vton; accum = 2 * (dot * normal - vton);
// reflected = vton + accum; reflected *= bounce setting * data value at
// 0x68; add velocity (node, reflected, 1). Angular: invrot = transpose
// of node world rotation; angle = invrot * normal; abs_y = |angle.y|;
// abs_z = |angle.z|; if abs_y > abs_z: angle.z = abs_y * sign(angle.z);
// angle.y = 0; unitize angle; spin = (-angle.z, 0, -angle.x); angular =
// world rotation * spin; angular *= bounce setting; add angular velocity
// (node, angular, 1). Return true always.
pub fn bounce_response(
    has_node: bool,
    impacts_nonempty: bool,
    selection_is_self: bool,
    suppressed: bool,
    manager_results: [bool; 2],
    velocity: [f32; 3],
    normal_in: [f32; 3],
    position: [f32; 3],
    bounce_setting: f32,
    data_value: f32,
    world_rot: [[f32; 3]; 3],
    unitize: impl Fn([f32; 3]) -> [f32; 3],
    counter: &mut u32,
    log: &mut Log,
) -> ([f32; 3], Option<[f32; 3]>, Option<[f32; 3]>) {
    let mut translate = position;
    let mut reflected_out = None;
    let mut angular_out = None;
    if has_node && impacts_nonempty {
        if selection_is_self {
            log.rec("selection_set(0)");
        }
        log.rec("set_impact_flag(4,true)");
        log.rec("virtual_2a4()");
        log.rec("find_first_collision(node)");
        log.rec("collision_set_notify(true)");
        if !manager_results[0] && !suppressed {
            translate = position;
            log.rec("node_set_translate(collision_pos)");
            log.rec("node_update(default)");
        }
        log.rec("set_motion(node,1,1,0,1)");
        *counter = (*counter + 1) & 0xffff;
        if *counter == 0 {
            *counter = 10;
        }
        log.rec("set_group(node,new_group,1,0)");
        log.rec("enable_collision(node,1,1,0)");
        if !manager_results[1] {
            let vton = unitize([-velocity[0], -velocity[1], -velocity[2]]);
            let normal = unitize(normal_in);
            let dot = normal[0] * vton[0] + normal[1] * vton[1] + normal[2] * vton[2];
            let accum = [
                2.0 * (dot * normal[0] - vton[0]),
                2.0 * (dot * normal[1] - vton[1]),
                2.0 * (dot * normal[2] - vton[2]),
            ];
            let mut reflected = [vton[0] + accum[0], vton[1] + accum[1], vton[2] + accum[2]];
            let k = bounce_setting * data_value;
            reflected = [reflected[0] * k, reflected[1] * k, reflected[2] * k];
            reflected_out = Some(reflected);
            log.rec("add_velocity(node,reflected,1)");
            // inverse rotation = transpose; angle = invrot * normal
            let angle_raw = [
                world_rot[0][0] * normal[0] + world_rot[1][0] * normal[1] + world_rot[2][0] * normal[2],
                world_rot[0][1] * normal[0] + world_rot[1][1] * normal[1] + world_rot[2][1] * normal[2],
                world_rot[0][2] * normal[0] + world_rot[1][2] * normal[1] + world_rot[2][2] * normal[2],
            ];
            let mut angle = angle_raw;
            let abs_y = angle[1].abs();
            let abs_z = angle[2].abs();
            if abs_y > abs_z {
                angle[2] = abs_y * (if angle[2] < 0.0 { -1.0 } else if angle[2] > 0.0 { 1.0 } else { 0.0 });
            }
            angle[1] = 0.0;
            let angle = unitize(angle);
            let spin = [-angle[2], 0.0, -angle[0]];
            let mut angular = [
                world_rot[0][0] * spin[0] + world_rot[0][1] * spin[1] + world_rot[0][2] * spin[2],
                world_rot[1][0] * spin[0] + world_rot[1][1] * spin[1] + world_rot[1][2] * spin[2],
                world_rot[2][0] * spin[0] + world_rot[2][1] * spin[1] + world_rot[2][2] * spin[2],
            ];
            angular = [angular[0] * bounce_setting, angular[1] * bounce_setting, angular[2] * bounce_setting];
            angular_out = Some(angular);
            log.rec("add_angular_velocity(node,angular,1)");
        }
    }
    (translate, reflected_out, angular_out)
}

// 0x007c4fb0: attach response: static offset from a shared constant;
// no_move = manager query. If node present and impacts non-empty: if the
// selection record's field is this, selection.set(0); impact = impacts
// item; if no impact or no impact.collision, return. root = node; other
// = lookup node from the collision's address cell; body = collision body;
// layer = body ? body.filter.layer() : 0. If body present and layer !=
// 0x13 and (no impact owner or owner's virtual check fails): set flag 4
// true; call virtual 0x2a4; wrapper = find collision (root); if wrapper
// and wrapper.body: filter = body.filter; next = (filter & !0x70) | 0xf;
// body.set_filter(next). If !no_move: set position to (impact point
// offset by the direction helper result scaled by the static offset).
// Call sibling (0, 0); attach helper (root, 1, 1); update data init
// (0.0, 0, 0); root update. If body type == 7: set motion (root, 7, 1,
// 0, 1). Else: set motion (root, 6, 1, 0, 1); if bit7 of flags_c0 clear:
// set flag 0x80 true; register this in the global init list. body
// set flag 0x100. If !no_move and other present: inverse = inverse
// transform of other; stored transform = inverse applied to root
// transform. child = root find child by the shared name (root null
// check repeated in canon); if child: set motion (child, 1, 1, 1, 1).
// Else (outer condition failed): call the bounce sibling.
#[allow(clippy::too_many_arguments)]
pub fn attach_response(
    has_node: bool,
    impacts_nonempty: bool,
    selection_is_self: bool,
    has_impact: bool,
    has_collision: bool,
    has_body: bool,
    layer: i32,
    impact_owner_check: bool,
    has_impact_owner: bool,
    no_move: bool,
    body_type: i32,
    flags_c0: u32,
    has_other: bool,
    has_wrapper_body: bool,
    has_child: bool,
    filter_in: u32,
    log: &mut Log,
) -> Option<u32> {
    let mut new_filter = None;
    if has_node && impacts_nonempty {
        if selection_is_self {
            log.rec("selection_set(0)");
        }
        if !has_impact || !has_collision {
            return None;
        }
        log.rec("lookup_other_node(collision)");
        if has_body && layer != 0x13 && (!has_impact_owner || !impact_owner_check) {
            log.rec("set_flag(4,true)");
            log.rec("virtual_2a4()");
            if has_wrapper_body {
                new_filter = Some((filter_in & !0x70) | 0xf);
                log.rec("body_set_filter((filter&!0x70)|0xf)");
            }
            if !no_move {
                log.rec("set_position(offset_point)");
            }
            log.rec("sibling_7730(0,0)");
            log.rec("attach_helper(root,1,1)");
            log.rec("root_update()");
            if body_type == 7 {
                log.rec("set_motion(root,7,1,0,1)");
            } else {
                log.rec("set_motion(root,6,1,0,1)");
                if (flags_c0 >> 7) & 1 == 0 {
                    log.rec("set_flag(0x80,true)");
                    log.rec("register_init_list(this)");
                }
                log.rec("body_set_flag(0x100)");
                if !no_move && has_other {
                    log.rec("store_inverse_transform()");
                }
            }
            if has_child {
                log.rec("set_motion(child,1,1,1,1)");
            }
        } else {
            log.rec("bounce_sibling()");
        }
    }
    new_filter
}

// 0x007c6920: load with buffer: call the base load (buffer); if ready()
// nonzero: call the finish sibling; else byte at +0x144 = 1.
pub fn load_then_finish(ready: i32, flag144: &mut u8, log: &mut Log) {
    log.rec("base_load(buffer)");
    if ready != 0 {
        log.rec("finish_sibling()");
    } else {
        *flag144 = 1;
    }
}

// 0x007c6dd0: destructor: name = (form present and form bit3) ? form
// name string : null; canon then dereferences the pointer
// unconditionally — when it is null that is undefined behavior in the
// original and is not reproduced; the seam supplies the string only in
// the guarded case. If the string length > 0: manager remove (string
// text, 1, 1). If ref pointer present and its owner present: if the
// global check fails: owner virtual (ref); else manager release (ref).
// Clear the ref pointer (decrement). If the second pointer present:
// manager free (pointer); clear it.
pub fn owner_destructor(
    name: Option<usize>,
    has_ref: bool,
    has_owner: bool,
    global_check: bool,
    has_second: bool,
    log: &mut Log,
) {
    if let Some(len) = name {
        if len > 0 {
            log.rec("manager_remove(name,1,1)");
        }
    }
    if has_ref && has_owner {
        if !global_check {
            log.rec("owner_virtual(ref)");
        } else {
            log.rec("manager_release(ref)");
        }
    }
    if has_ref {
        log.rec("ref_clear_decref()");
    }
    if has_second {
        log.rec("manager_free(second)");
        log.rec("second_clear_decref()");
    }
}

// 0x007c7060: visibility update (dt, arg): no node returns. Call the
// sibling update (arg). If !hidden: node flags |= 1 else node flags &=
// !1. If hidden and !registered: register (node id); registered = true.
// If !hidden and registered: unregister (node id); registered = false.
// If dirty: call the refresh sibling. If global mode == 4 and the global
// scale > 0: dt = dt / scale. timer -= dt. If hidden: fade -= dt (via a
// local in canon); if fade <= 0: fade = form fade time; hidden = false;
// dirty = true; timer = 0.1.
pub struct VisState {
    pub hidden: bool,
    pub registered: bool,
    pub dirty: bool,
    pub timer: f32,
    pub fade: f32,
    pub node_flags: u32,
}
pub fn visibility_update(
    s: &mut VisState,
    has_node: bool,
    dt_in: f32,
    mode: i32,
    scale: f32,
    form_fade_time: f32,
    log: &mut Log,
) {
    if !has_node {
        return;
    }
    log.rec("sibling_update(arg)");
    if !s.hidden {
        s.node_flags |= 1;
    } else {
        s.node_flags &= !1;
    }
    if s.hidden && !s.registered {
        log.rec("register(node_id)");
        s.registered = true;
    }
    if !s.hidden && s.registered {
        log.rec("unregister(node_id)");
        s.registered = false;
    }
    if s.dirty {
        log.rec("refresh_sibling()");
    }
    let mut dt = dt_in;
    if mode == 4 && scale > 0.0 {
        dt = dt / scale;
    }
    s.timer -= dt;
    if s.hidden {
        let new_fade = s.fade - dt;
        s.fade = new_fade;
        if new_fade <= 0.0 {
            s.fade = form_fade_time;
            s.hidden = false;
            s.dirty = true;
            s.timer = 0.1;
        }
    }
}

// 0x007c73e0: lookup-and-activate: if type != 0 and id != -1 and object
// present: actual = type query (object handle); if type != actual: log
// the mismatch message (format text, object describe, object name,
// type, actual) and return. If id != -1 (always true here): found =
// find (object handle, id); if found: found.activate().
pub fn lookup_activate(
    ty: i16,
    id: i16,
    has_object: bool,
    actual: i16,
    found_present: bool,
    log: &mut Log,
) {
    if ty != 0 && id != -1 && has_object {
        log.rec("type_query(handle)");
        if ty != actual {
            log.rec("log_mismatch(describe,name,type,actual)");
            return;
        }
        if id != -1 {
            log.rec("find(handle,id)");
            if found_present {
                log.rec("found_activate()");
            }
        }
    }
}

// 0x007c7600: if bit7 of flags clear: call the virtual (f).
// 0x007c7630: if bit7 of flags set: call the virtual (f); return 0.
pub fn gated_virtual(flags: u32, invert: bool, log: &mut Log) {
    let bit = (flags >> 7) & 1 == 1;
    if bit != invert {
        log.rec("virtual(f)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounce_group_counter() {
        let mut log = Log::default();
        let mut counter = 0;
        let unit = |v: [f32; 3]| v;
        let (_t, r, _a) = bounce_response(true, true, false, false, [false, false], [0.0, 0.0, -2.0], [0.0, 0.0, 1.0], [1.0; 3], 0.5, 2.0, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], unit, &mut counter, &mut log);
        assert_eq!(counter, 1);
        // vton = (0,0,2); dot = 2; accum = 2*(2*(0,0,1) - (0,0,2)) = 0; reflected = vton * (0.5*2) = (0,0,2)
        assert_eq!(r, Some([0.0, 0.0, 2.0]));
    }

    #[test]
    fn attach_filter_math() {
        let mut log = Log::default();
        let f = attach_response(true, true, false, true, true, true, 5, false, false, true, 7, 0, false, true, false, 0xff, &mut log);
        assert_eq!(f, Some(0x8f));
    }

    #[test]
    fn visibility_cycle() {
        let mut log = Log::default();
        let mut s = VisState { hidden: true, registered: false, dirty: false, timer: 1.0, fade: 0.05, node_flags: 0 };
        visibility_update(&mut s, true, 0.1, 0, 0.0, 2.0, &mut log);
        assert!(!s.hidden && s.registered && s.dirty);
        assert_eq!(s.fade, 2.0);
        assert_eq!(s.timer, 0.1);
    }

    #[test]
    fn misc_small() {
        let mut log = Log::default();
        let mut flag = 0u8;
        load_then_finish(0, &mut flag, &mut log);
        assert_eq!(flag, 1);
        lookup_activate(3, 5, true, 3, true, &mut log);
        assert!(log.0.iter().any(|t| *t == "found_activate()"));
        gated_virtual(0, false, &mut log);
        gated_virtual(0x80, false, &mut log);
        assert_eq!(log.0.iter().filter(|t| **t == "virtual(f)").count(), 1);
    }
}
