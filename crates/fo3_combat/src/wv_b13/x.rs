//! Batch X drafts (250-600-line bodies).
use super::Log;

// 0x007c1210: attached projectile update (dt): if bit5 of flags08 (via
// unsigned-char truncation in canon), return. parent = source ? source
// node (virtual) : null; node = own node (virtual). If both: node world
// rotation = local matrix * parent world rotation (the product is
// computed twice in canon — once for the field, once for the apply
// call); call the apply sibling with the product; node world position
// = parent world position; call set position (&parent world position).
// If timer == 0 (first check): call virtual at 0x328; call base update
// (dt). If timer == 0 (second check, still the pre-increment value):
// unregister (node id — node getter called again); node set bit false.
// Else if timer > 0.3: node set bit true; register (node id). dt +=
// timer; timer = dt; if dt > 1: if (both impact fields zero) or the
// byte at 0x88: call the debug sibling.
pub struct AttachUpdate {
    pub flags08: u32,
    pub timer: f32,
    pub field80: i32,
    pub field84: i32,
    pub byte88: u8,
    pub node_bit: bool,
}
pub fn attached_update(
    s: &mut AttachUpdate,
    has_parent: bool,
    has_node: bool,
    dt: f32,
    log: &mut Log,
) {
    if ((s.flags08 >> 5) as u8) & 1 == 1 {
        return;
    }
    if has_parent && has_node {
        log.rec("node_world_rot(local*parent_rot)");
        log.rec("apply_sibling(product)");
        log.rec("node_world_pos(parent_pos)");
        log.rec("set_position(&parent_pos)");
    }
    if s.timer == 0.0 {
        log.rec("virtual_328()");
        log.rec("base_update(dt)");
    }
    if s.timer == 0.0 {
        log.rec("register(node_id)");
        s.node_bit = false;
        log.rec("node_set_bit(false)");
    } else if s.timer > 0.3 {
        s.node_bit = true;
        log.rec("node_set_bit(true)");
        log.rec("unregister(node_id)");
    }
    let new_dt = dt + s.timer;
    s.timer = new_dt;
    if new_dt > 1.0 && ((s.field84 == 0 && s.field80 == 0) || s.byte88 != 0) {
        log.rec("debug_sibling()");
    }
}

// 0x007c1550: relative matrix update: node = get node; if node: other
// = source get node; if other: build default update data (time 0, all
// flags false); node update (data); inverse: if other's matrix
// transpose-into fails, zero the inverse; current = get node (again);
// this matrix = current matrix multiplied by inverse (the multiply
// helper). value = (float)(scene query (node) * shared double
// constant).
pub fn relative_matrix_update(
    has_node: bool,
    has_other: bool,
    transpose_ok: bool,
    scene_value: f32,
    shared_const: f64,
    value_out: &mut f32,
    log: &mut Log,
) {
    log.rec("get_node()");
    if !has_node {
        return;
    }
    log.rec("source_get_node()");
    if has_other {
        log.rec("node_update(default_data)");
        if !transpose_ok {
            log.rec("inverse_zero()");
        } else {
            log.rec("transpose_into(inverse)");
        }
        log.rec("get_node()");
        log.rec("matrix_multiply(inverse)");
    }
    *value_out = (scene_value as f64 * shared_const) as f32;
}

// 0x007c22a0: contact handler: if actor present and actor virtual
// (0x100) true and settings value at 0x7c == 0: sub = actor + 0x9c;
// value = sub float helper; if bound > value: bound = value. ownerA =
// owner of bodyA; objectA = world object (ownerA); refA = objectA ?
// resolve (objectA) : null. Same for B. position = zero; normal = zero;
// other = null; root = null; shape key = -1. If refA and refA virtual
// (0x224) true: point = contact point; position = point position *
// scale const (per component); normal = point normal * scale const,
// then normal *= second const; other = refB; root = root of bodyB;
// shape key = bodyB shape key. Else if refB and its virtual true:
// position = point NORMAL * scale const (canon takes position from
// the normal here too); normal = point normal * scale; other = refA;
// root = root of bodyA; shape key = bodyA key. Call own virtual
// (0x32c) (this, other, &position, &normal, root, shape key, 0x20). If
// no other, return. If other virtual (0x100) true and both owners
// present: contact hit-both = 1. holder = target holder; if none or no
// target, return. target = holder target. If target == other: new
// bound = shared setting value. Else: target pos (virtual 0x1f4);
// delta = position - target pos; range = shared range setting;
// distanceSq; if !(distanceSq <= range^2) return; new bound = *shared
// setting pointer helper. If new bound >= 0: bound = new bound.
pub struct ContactState {
    pub bound: f32,
    pub hit_both: u8,
}
#[allow(clippy::too_many_arguments)]
pub fn contact_handler(
    s: &mut ContactState,
    has_actor: bool,
    actor_virtual: bool,
    settings_7c: f32,
    sub_value: f32,
    has_ref_a: bool,
    ref_a_virtual: bool,
    has_ref_b: bool,
    ref_b_virtual: bool,
    point_position: [f32; 3],
    point_normal: [f32; 3],
    scale_const: f64,
    normal_const: f32,
    other_virtual: bool,
    owners_present: bool,
    has_holder_target: bool,
    target_is_other: bool,
    target_pos: [f32; 3],
    range_setting: f32,
    setting_value: f32,
    setting_ptr_value: f32,
    log: &mut Log,
) -> ([f32; 3], [f32; 3]) {
    if has_actor && actor_virtual && settings_7c == 0.0 {
        let v = sub_value;
        if s.bound > v {
            s.bound = v;
        }
    }
    let mut position = [0.0f32; 3];
    let mut normal = [0.0f32; 3];
    let mut has_other = false;
    if has_ref_a && ref_a_virtual {
        position = [
            (point_position[0] as f64 * scale_const) as f32,
            (point_position[1] as f64 * scale_const) as f32,
            (point_position[2] as f64 * scale_const) as f32,
        ];
        normal = [
            ((point_normal[0] as f64 * scale_const) as f32) * normal_const,
            ((point_normal[1] as f64 * scale_const) as f32) * normal_const,
            ((point_normal[2] as f64 * scale_const) as f32) * normal_const,
        ];
        has_other = has_ref_b;
        log.rec("hit_virtual(this,other_b,&pos,&normal,root_b,key_b,0x20)");
    } else if has_ref_b && ref_b_virtual {
        position = [
            (point_normal[0] as f64 * scale_const) as f32,
            (point_normal[1] as f64 * scale_const) as f32,
            (point_normal[2] as f64 * scale_const) as f32,
        ];
        normal = [
            (point_normal[0] as f64 * scale_const) as f32,
            (point_normal[1] as f64 * scale_const) as f32,
            (point_normal[2] as f64 * scale_const) as f32,
        ];
        has_other = has_ref_a;
        log.rec("hit_virtual(this,other_a,&pos,&normal,root_a,key_a,0x20)");
    } else {
        log.rec("hit_virtual(this,null,&pos,&normal,null,-1,0x20)");
    }
    if !has_other {
        return (position, normal);
    }
    if other_virtual && owners_present {
        s.hit_both = 1;
    }
    if !has_holder_target {
        return (position, normal);
    }
    let new_bound;
    if target_is_other {
        new_bound = setting_value;
    } else {
        let delta = [position[0] - target_pos[0], position[1] - target_pos[1], position[2] - target_pos[2]];
        let dist_sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
        if !(dist_sq <= range_setting * range_setting) {
            return (position, normal);
        }
        new_bound = setting_ptr_value;
    }
    if new_bound >= 0.0 {
        s.bound = new_bound;
    }
    (position, normal)
}

// 0x007c2990: damage-reduction computation (flag arg): if no target or
// target virtual (0x100) false, return. If target magic check (virtual
// 0x10) true: fields 18/14/1c = 0; return. field18 = field14. dr =
// target owner actor value (0x12); v = min(dr, 100) / 100; cap = global
// / 100; if v > cap: v = cap. x = field1c > 0 ? 0 : curve helper
// (field14, v). field28 = x; field14 = (1 - v) * field14. If ammo and
// ammo index != -1: y = curve2 (owner actor value (ammo index), 100) /
// 100; if 0 < y <= 1: field14 = (1 - y) * field14. If !flag: ok =
// target virtual (0x234) ? false : target check; flag = process
// virtual (0x148) == 0 && ok; if ok and the reach helper (target, proj
// ? proj : item, 0): flags |= 1; c = process virtual nonzero && target
// check2; if flag && ((ammo && ammo field f4 > 2) || proj): field24 =
// 0; else field24 = reduction helper (0x32, owner value (0xb), target
// value, c, flag); if field24 > 0: field14 = (1 - field24) * field14;
// global call (2, c); if !flag: t = (1 - field24) * field28; t =
// field28 - t; field28 = t; if t < 0: field28 = 0; if field24 >= 1:
// field28 = 0. If field1c > 0: r = field14 / field18; field1c = r *
// field1c. If target is the player global and the global mode value
// nonzero: field14 *= *setting; field18 = *setting * field18; field1c,
// field20, field28, field2c likewise (the setting pointer helper is
// called for each in canon).
pub struct DamageState {
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub flags: u32,
}
#[allow(clippy::too_many_arguments)]
pub fn damage_reduction(
    s: &mut DamageState,
    has_target: bool,
    target_virtual: bool,
    magic_check: bool,
    dr_value: f32,
    global_cap: f32,
    curve: impl Fn(f32, f32) -> f32,
    ammo: Option<(i32, f32, i32)>,
    flag_in: bool,
    target_v234: bool,
    target_check: bool,
    process_v148: i32,
    reach_ok: bool,
    process_v148_nonzero: bool,
    target_check2: bool,
    has_proj: bool,
    reduction_value: f32,
    is_player: bool,
    global_mode: i32,
    setting: f32,
    log: &mut Log,
) -> bool {
    let mut flag = flag_in;
    if !has_target || !target_virtual {
        return flag;
    }
    if magic_check {
        s.f18 = 0.0;
        s.f14 = 0.0;
        s.f1c = 0.0;
        return flag;
    }
    s.f18 = s.f14;
    let dr = dr_value;
    let mut v = if dr < 100.0 { dr } else { 100.0 };
    v /= 100.0;
    let cap = global_cap / 100.0;
    if v > cap {
        v = cap;
    }
    let x = if s.f1c > 0.0 { 0.0 } else { curve(s.f14, v) };
    s.f28 = x;
    s.f14 = (1.0 - v) * s.f14;
    if let Some((index, y_raw, _f4)) = ammo {
        if index != -1 {
            let y = y_raw / 100.0;
            if y > 0.0 && y <= 1.0 {
                s.f14 = (1.0 - y) * s.f14;
            }
        }
    }
    if !flag {
        let ok = if target_v234 { false } else { target_check };
        flag = process_v148 == 0 && ok;
        if ok && reach_ok {
            log.rec("reach_helper(target,proj_or_item,0)");
            s.flags |= 1;
            let c = process_v148_nonzero && target_check2;
            if flag && ((ammo.map(|a| a.2 > 2).unwrap_or(false)) || has_proj) {
                s.f24 = 0.0;
            } else {
                s.f24 = reduction_value;
                log.rec("reduction_helper(0x32,...)");
            }
            if s.f24 > 0.0 {
                s.f14 = (1.0 - s.f24) * s.f14;
            }
            log.rec("global_call(2,c)");
            if !flag {
                let mut t = (1.0 - s.f24) * s.f28;
                t = s.f28 - t;
                s.f28 = t;
                if t < 0.0 {
                    s.f28 = 0.0;
                }
                if s.f24 >= 1.0 {
                    s.f28 = 0.0;
                }
            }
        }
    }
    if s.f1c > 0.0 {
        let r = s.f14 / s.f18;
        s.f1c = r * s.f1c;
    }
    if is_player && global_mode != 0 {
        s.f14 *= setting;
        s.f18 = setting * s.f18;
        s.f1c = setting * s.f1c;
        s.f20 = setting * s.f20;
        s.f28 *= setting;
        s.f2c = setting * s.f2c;
    }
    flag
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_timer() {
        let mut log = Log::default();
        let mut s = AttachUpdate { flags08: 0, timer: 0.0, field80: 0, field84: 0, byte88: 0, node_bit: true };
        attached_update(&mut s, false, false, 0.5, &mut log);
        assert!(!s.node_bit);
        assert_eq!(s.timer, 0.5);
        attached_update(&mut s, false, false, 0.6, &mut log);
        assert!(log.0.iter().any(|t| *t == "debug_sibling()"));
    }

    #[test]
    fn contact_bound() {
        let mut log = Log::default();
        let mut s = ContactState { bound: 10.0, hit_both: 0 };
        contact_handler(&mut s, true, true, 0.0, 4.0, true, true, true, false, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, true, true, true, true, [0.0; 3], 5.0, 7.0, 8.0, &mut log);
        assert_eq!(s.bound, 7.0);
        assert_eq!(s.hit_both, 1);
    }

    #[test]
    fn damage_basic() {
        let mut log = Log::default();
        let mut s = DamageState { f14: 100.0, f18: 0.0, f1c: 0.0, f20: 0.0, f24: 0.0, f28: 0.0, f2c: 0.0, flags: 0 };
        damage_reduction(&mut s, true, true, false, 50.0, 100.0, |a, _v| a, None, true, false, false, 0, false, false, false, false, 0.0, false, 0, 1.0, &mut log);
        assert_eq!(s.f14, 50.0);
        assert_eq!(s.f18, 100.0);
        assert_eq!(s.f28, 100.0);
    }
}
