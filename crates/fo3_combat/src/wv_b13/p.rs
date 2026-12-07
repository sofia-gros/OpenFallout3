//! Batch P drafts (up-to-250-line bodies).
use super::Log;

// 0x007c13d0: add entry check: if the eligibility gate (ref, effect, this,
// target) fails, return false. If the entries list does not contain ref:
// if the inner add fails, return false. Else (contained): if ref present
// and ref.is_actor(), return false. Return true. The contains walk is the
// sentinel-list scan of c.rs's family.
pub fn add_entry_check(
    gate_ok: bool,
    entries_contain: bool,
    inner_add_ok: bool,
    ref_is_actor: bool,
    has_ref: bool,
    log: &mut Log,
) -> bool {
    log.rec("eligibility_gate(ref,effect,this,target)");
    if !gate_ok {
        return false;
    }
    if !entries_contain {
        log.rec("inner_add(ref,b,c,effect,e,f)");
        if !inner_add_ok {
            return false;
        }
    } else if has_ref && ref_is_actor {
        return false;
    }
    true
}

// 0x007c1d10: flags = flags_c0 >> 9; bit = (unsigned char)flags & 1; call
// the slot setter with (slot object, !bit).
pub fn toggle_slot_from_flag(flags_c0: u32, log: &mut Log) -> bool {
    let bit = ((flags_c0 >> 9) as u8) & 1;
    log.rec("slot_set(slot_object,!bit)");
    bit == 0
}

// 0x007c1d40: result = inner(value, flag); call finish(); return result.
pub fn set_and_finish(inner_result: bool, log: &mut Log) -> bool {
    log.rec("inner_set(value,flag)");
    log.rec("finish()");
    inner_result
}

// 0x007c1e80: projectile update: if bit5 of flags08, return. If !field140
// and field_d0 > 1.0: global counter = (counter + 1) & 0xffff; if it
// became 0, counter = 10; call the sound-id helper (node, counter, 1, 0);
// field140 = true; if ref and ref.data: info = data header; if the form
// check on info.field4 fails: name = data.name or ""; build a sound via
// the manager (name, 0x102, data); sound.set_position(node position);
// sound.play(0). Then (ref dereferenced unconditionally in canon — seam
// requires it present): lim = (bit2 of ref.flags60 && ref.field7c > 0) ?
// limit_a : limit_b; if lim != 0 and field_d0 > lim and the registry
// contains field_fc: call the impact sibling. If bit10 of flags_c0 and
// sibling object present: call sibling a; call the copy-position helper
// with the sibling's position. Finally call the base update (dt).
pub struct UpdateState {
    pub flags08: u32,
    pub field140: bool,
    pub field_d0: f32,
    pub flags_c0: u32,
    pub field_fc: i32,
}
pub fn projectile_update(
    s: &mut UpdateState,
    counter: &mut u32,
    has_ref_data: bool,
    form_check_ok: bool,
    ref_flags60: u32,
    ref_field7c: f32,
    limit_a: f32,
    limit_b: f32,
    registry_contains: bool,
    has_sibling: bool,
    dt: f32,
    log: &mut Log,
) {
    if (s.flags08 >> 5) & 1 == 1 {
        return;
    }
    if !s.field140 && s.field_d0 > 1.0 {
        *counter = (*counter + 1) & 0xffff;
        if *counter == 0 {
            *counter = 10;
        }
        log.rec("sound_id_helper(node,counter,1,0)");
        s.field140 = true;
        if has_ref_data && !form_check_ok {
            log.rec("manager_build_sound(name,0x102,data)");
            log.rec("sound_set_position(node_pos)");
            log.rec("sound_play(0)");
        }
    }
    let lim = if (ref_flags60 >> 2) & 1 == 1 && ref_field7c > 0.0 { limit_a } else { limit_b };
    if lim != 0.0 && s.field_d0 > lim && registry_contains {
        log.rec("impact_sibling()");
    }
    if (s.flags_c0 >> 10) & 1 == 1 && has_sibling {
        log.rec("sibling_a()");
        log.rec("copy_position(sibling_pos)");
    }
    log.rec("base_update(dt)");
    let _ = dt;
}

// 0x007c2030: orient projectile: if not ready (pending != 0 or object
// present in canon's inverted naming — IsReady() is pending == 0 &&
// object == 0): node = get 3d; obj = object; if the manager query fails:
// attach helper (node, 1, 0); scale = node world bound radius; node
// translate = obj.pos + obj.dir * scale; node update with default data;
// up = (world_rot[1], world_rot[4], world_rot[7]); dir = shared default
// point; up *= -1; normalize up; normalize obj.dir (in place in canon);
// dot = obj.dir . up; dir = up + (obj.dir * dot - up) * 2; dir *=
// process value at 0x68; call set direction (node, dir, 1). Return true
// always.
pub fn orient_projectile(
    is_ready: bool,
    manager_ok: bool,
    obj_pos: [f32; 3],
    obj_dir: &mut [f32; 3],
    bound_radius: f32,
    world_rot: [f32; 9],
    process_value: f32,
    normalize: impl Fn([f32; 3]) -> [f32; 3],
    log: &mut Log,
) -> ([f32; 3], [f32; 3]) {
    let mut translate = obj_pos;
    let mut dir_out = *obj_dir;
    if !is_ready && !manager_ok {
        log.rec("attach_helper(node,1,0)");
        let scale = bound_radius;
        translate = [
            obj_pos[0] + obj_dir[0] * scale,
            obj_pos[1] + obj_dir[1] * scale,
            obj_pos[2] + obj_dir[2] * scale,
        ];
        log.rec("node_update(default_data)");
        let mut up = [world_rot[1], world_rot[4], world_rot[7]];
        up = [-up[0], -up[1], -up[2]];
        up = normalize(up);
        // the object's direction is normalized in place (persistent state)
        *obj_dir = normalize(*obj_dir);
        let obj_dir = *obj_dir;
        let dot = obj_dir[0] * up[0] + obj_dir[1] * up[1] + obj_dir[2] * up[2];
        let mut dir = [
            up[0] + (obj_dir[0] * dot - up[0]) * 2.0,
            up[1] + (obj_dir[1] * dot - up[1]) * 2.0,
            up[2] + (obj_dir[2] * dot - up[2]) * 2.0,
        ];
        dir = [dir[0] * process_value, dir[1] * process_value, dir[2] * process_value];
        dir_out = dir;
        log.rec("set_direction(node,dir,1)");
    }
    (translate, dir_out)
}

// 0x007c2710: if bit2 of data.flags60 and data.value7c > 0: call the
// sound helper (node, 7, 1, 0, 1).
pub fn conditional_sound(data_flags60: u32, data_value7c: f32, log: &mut Log) {
    if (data_flags60 >> 2) & 1 == 1 && data_value7c > 0.0 {
        log.rec("sound_helper(node,7,1,0,1)");
    }
}

// 0x007c2780: fire: if ready and gate (target, a4, this, process) and
// inner fire (target, a2..a6): if target present and is actor: call the
// node direction setter (3d node, shared default point, 1); else if
// reload time == 0: call orient sibling; firing = true. Return true.
// Else return false.
pub fn fire_projectile(
    ready: bool,
    gate_ok: bool,
    inner_ok: bool,
    target_is_actor: bool,
    has_target: bool,
    reload_time: f32,
    firing: &mut bool,
    log: &mut Log,
) -> bool {
    if ready {
        log.rec("eligibility_gate(target,a4,this,process)");
        if gate_ok {
            log.rec("inner_fire(target,a2,a3,a4,a5,a6)");
            if inner_ok {
                if has_target && target_is_actor {
                    log.rec("set_direction(node,default_point,1)");
                } else if reload_time == 0.0 {
                    log.rec("orient_sibling()");
                    *firing = true;
                }
                return true;
            }
        }
    }
    false
}

// 0x007c33c0: build record (free function): null record returns. record
// field00 = 0; record.obj = o; record.f14 = f; record.f18 = f; val =
// o.position(); v = scale2(sub2(src.a, o.position() again), 0.25) — the
// position getter is called twice in canon; val.x += v.x; val.y += v.y
// (through a reference alias in canon, same cell); val.z = src.a.z;
// record.p = val; record.q = src.b; record.res = o.chain(o.diff(sub3(
// src.a, src.b), src.a)); record.step_a(1); record.step_b().
pub struct BuiltRecord {
    pub obj_present: bool,
    pub f14: f32,
    pub f18: f32,
    pub p: [f32; 3],
    pub q: [f32; 3],
}
pub fn build_record(
    has_record: bool,
    f: f32,
    obj_position: [f32; 3],
    src_a: [f32; 3],
    src_b: [f32; 3],
    log: &mut Log,
) -> Option<BuiltRecord> {
    if !has_record {
        return None;
    }
    log.rec("obj_position()");
    let mut val = obj_position;
    log.rec("obj_position()");
    let sub = [src_a[0] - obj_position[0], src_a[1] - obj_position[1], 0.0];
    let v = [(sub[0] as f64 * 0.25) as f32, (0.25 * sub[1] as f64) as f32, 0.0];
    val[0] += v[0];
    val[1] += v[1];
    val[2] = src_a[2];
    log.rec("obj_chain(diff)");
    log.rec("record_step_a(1)");
    log.rec("record_step_b()");
    Some(BuiltRecord { obj_present: true, f14: f, f18: f, p: val, q: src_b })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fire_paths() {
        let mut log = Log::default();
        let mut firing = false;
        assert!(fire_projectile(true, true, true, false, false, 0.0, &mut firing, &mut log));
        assert!(firing);
        let mut firing2 = false;
        assert!(!fire_projectile(true, false, true, false, false, 0.0, &mut firing2, &mut log));
        assert!(add_entry_check(true, true, false, true, true, &mut log) == false);
        assert!(add_entry_check(true, false, true, false, false, &mut log));
    }

    #[test]
    fn update_counter_wrap() {
        let mut log = Log::default();
        let mut s = UpdateState { flags08: 0, field140: false, field_d0: 2.0, flags_c0: 0, field_fc: 0 };
        let mut counter = 0xffff;
        projectile_update(&mut s, &mut counter, false, true, 0, 0.0, 1.0, 2.0, false, false, 0.1, &mut log);
        assert_eq!(counter, 10);
        assert!(s.field140);
    }

    #[test]
    fn orient_math() {
        let mut log = Log::default();
        let normalize = |v: [f32; 3]| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if l == 0.0 { v } else { [v[0] / l, v[1] / l, v[2] / l] }
        };
        let mut obj_dir = [0.0, 0.0, 2.0];
        let (t, d) = orient_projectile(false, false, [0.0; 3], &mut obj_dir, 2.0, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 1.0, normalize, &mut log);
        assert_eq!(obj_dir, [0.0, 0.0, 1.0]);
        assert_eq!(t, [0.0, 0.0, 4.0]);
        // up = (0,-1,0) normalized; dot with dir (0,0,1) = 0; dir = up + (0 - up)*2 = (0,1,0)
        assert_eq!(d, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn record_build() {
        let mut log = Log::default();
        let r = build_record(true, 3.0, [0.0, 0.0, 9.0], [4.0, 8.0, 5.0], [1.0, 1.0, 1.0], &mut log).unwrap();
        assert_eq!(r.p, [1.0, 2.0, 5.0]);
        assert!(build_record(false, 3.0, [0.0; 3], [0.0; 3], [0.0; 3], &mut log).is_none());
    }
}
