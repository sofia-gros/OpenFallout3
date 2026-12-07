//! Batch AT drafts (600+ line bodies).
use super::Log;

// 0x007cce80: impact effects (target, pos, normal, a4, material):
// splatter = true; delta = pos - camera position; if global flag or
// |delta| > global distance or !frustum helper (pos, camera, const):
// splatter = false. If !target or !target is actor: if target: extra
// call A (this, target extra, 0x80); if impacts: extra call A
// (impacts, target extra, 0x100). material local = material; impact
// data = impacts ? impacts data for material : null. If impact data:
// decal data = its decal; if decal data: normal copy normalized; pos
// copy; if lifetime == 0: lifetime = random (impact min size, max
// size). New decal (lifetime, 1); decal call (0); two global calls
// (0x27, 8, 0) and (0x27, 0x1d, 0). Cell node = cell ? cell node :
// null; if cell node: decal attach (node); decal project (pos,
// &results); count = results count; heading = random angle; clip id
// = (uchar)(int)floor (random (0, 4)); last surface = null; for each
// result i in order: surface = result surface; if surface: surface
// material = material argument; index = result material index; if
// index != -1: material obj = surface object ? its material : null;
// !material obj continues; set = material set; if set: surface
// material = set material (index). Else: single = surface object
// material; !single continues; surface material = single material &
// 31. If surface material == material argument and surface != last:
// last = surface; type = surface flags & 0xffff0000; has anim = type
// == 0x10000; attach = null; if has anim: skin root helper; if root:
// attach = attach helper (root, name global); if attach and attach
// parent: attach = parent. Else attach = attach helper B (surface).
// Geometry = geometry helper (attach); if !has anim and (!geometry
// or !geometry check (1)): continue. Manager = world decal manager
// (pos); params: pos out, normal, glyph width = lifetime, glyph
// extent = lifetime, depth = impact depth, attach, decal data,
// heading, clip id, flag C = (impact flags >> 1) & 1, flag B =
// (flags >> 2) & 1, flag A = flags & 1, parallax, flag D, shininess,
// specular, color = ((color & 0xff)/255, ((color >> 8) & 0xff)/255,
// ((color >> 16) & 0xff)/255); if surface material == 3: skinned = 1.
// Manager add (&params, 1, 0). After the loop: if count > 0: lifetime
// = 0; decal temp cleared. If splatter: texture = impact texture
// name; if texture and texture[0]: world position by impact mode: 0:
// normal normalized; 1: negative rotation normalized; 2: rotation
// negated normalized, reflected: surface = normal normalized; world =
// reflect helper (2 * surface dot world, surface) - world; default:
// normal normalized. Splatter call (cell, impact size, texture, world
// position, pos, 1, 7, 0). Owner = owner getter; if owner and owner
// ptr: process = owner process; if process: process notify (owner,
// pos, impact value helper, 0, 0). Sound 1: if impact sound1: sound =
// audio create (path, 0x4102, desc); sound position (pos); sound call
// (0). Sound 2 likewise.
pub struct ImpactFxState {
    pub lifetime: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn impact_effects(
    s: &mut ImpactFxState,
    global_flag: bool,
    delta_len: f32,
    global_distance: f32,
    frustum_ok: bool,
    has_target: bool,
    target_is_actor: bool,
    has_impacts: bool,
    has_impact_data: bool,
    has_decal_data: bool,
    min_size: f32,
    max_size: f32,
    lifetime_roll: f32,
    has_cell_node: bool,
    surfaces: Vec<(bool, i32, bool, bool, bool, bool)>, // (has surface, surface material, same as last, has geometry ok, is skinned-anim, material matches)
    has_texture: bool,
    impact_mode: i32,
    has_owner_process: bool,
    has_sound1: bool,
    has_sound2: bool,
    material: i32,
    log: &mut Log,
) {
    let mut splatter = true;
    if global_flag || delta_len > global_distance || !frustum_ok {
        splatter = false;
    }
    if has_target && target_is_actor {
        return;
    }
    if has_target {
        log.rec("extra_call(this,target_extra,0x80)");
        if has_impacts {
            log.rec("extra_call(impacts,target_extra,0x100)");
        }
    }
    if !has_impact_data {
        return;
    }
    log.rec("impact_data(material)");
    if has_decal_data {
        log.rec("normal_normalize()");
        if s.lifetime == 0.0 {
            s.lifetime = lifetime_roll;
            let _ = (min_size, max_size);
            log.rec("lifetime_random(min,max)");
        }
        log.rec("decal_new(lifetime,1)");
        log.rec("decal_call(0)");
        log.rec("global_call(0x27,8,0)");
        log.rec("global_call(0x27,0x1d,0)");
        if has_cell_node {
            log.rec("decal_attach(cell_node)");
            log.rec("decal_project(pos,&results)");
            log.rec("heading_random()");
            log.rec("clip_id_floor_random(0,4)");
            let count = surfaces.len();
            for (has_surface, surf_mat, same_as_last, geom_ok, _anim, _matches) in &surfaces {
                if !has_surface {
                    continue;
                }
                if *surf_mat != material {
                    continue;
                }
                if *same_as_last {
                    continue;
                }
                if !geom_ok {
                    continue;
                }
                log.rec("manager_add(&params,1,0)");
            }
            if count > 0 {
                s.lifetime = 0.0;
            }
        }
    }
    if splatter && has_texture {
        match impact_mode {
            0 => log.rec("splatter_dir(normal)"),
            1 => log.rec("splatter_dir(neg_rotation)"),
            2 => log.rec("splatter_dir(reflect)"),
            _ => log.rec("splatter_dir(normal)"),
        }
        log.rec("splatter_call(cell,size,texture,dir,pos,1,7,0)");
    }
    if has_owner_process {
        log.rec("process_notify(owner,pos,impact_value,0,0)");
    }
    if has_sound1 {
        log.rec("sound_create(path1,0x4102,desc)");
        log.rec("sound_position(pos)");
        log.rec("sound_call(0)");
    }
    if has_sound2 {
        log.rec("sound_create(path2,0x4102,desc)");
        log.rec("sound_position(pos)");
        log.rec("sound_call(0)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actor_target_skips() {
        let mut log = Log::default();
        let mut s = ImpactFxState { lifetime: 0.0 };
        impact_effects(&mut s, false, 0.0, 100.0, true, true, true, false, false, false, 0.0, 0.0, 0.0, false, vec![], false, 0, false, false, false, 5, &mut log);
        assert_eq!(log.0.len(), 0);
    }
}

// 0x007cd9b0: actor init: skip = global flag (1) or form flag (21) or
// flag C0 (16). If field F0 == 0: F0 = base form A0. If base-form
// check helper: call (1). Call (1). Field C0 |= 0x10000. If field F4
// and !skip: virtual 228 (F4 value 3C). Field 110 = false. no process
// = process == null; if so: process = new process. If !flag C0 (1)
// and process and process field 28 <= 1: if !3D: init sibling
// (007c8790); virtual 1C4; if 3D: if 3D geometry: geometry flags |=
// 0x4000; geometry B4 = B8 = 1; else: global call (3D child, 1). If
// field 3C: its call (this, 0). Init sibling (007c91a0). If !skip:
// init sibling (007c8dc0). If no process: global register call (this,
// 0, 0, 0, 0). If flag C0 (7): global list append (&this). Field CC =
// base form 6C. If !skip and F4 and F4 is VO100: owner = F4; if owner
// VO35C and owner check and F0 and (F0 flags & 4): CC *= *setting.
// handled = false; if !skip and flag C0 (8): handled = sibling
// (007cd730). If !base form flag 60 (2) or base form 7C <= 0: field DC
// = base form 80. If !handled and !skip: sibling (007cc260); if F4 ==
// player: sibling (007ca1c0); sibling (007c8890); if flag C0 (0):
// virtual 328. If (base form flags 60 & 0xf0000) == 0x40000: global
// call (3D). Virtual 30C. If 3D: update data (time = global time;
// flag04 = true; flags 05-08 = false); 3D update (data, 0). Ref =
// field 114; if ref: if decrement == 0: ref delete; field 114 = 0.
pub struct InitState {
    pub field_f0: i32,
    pub field_cc: f32,
    pub field_dc: f32,
    pub has_process: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn actor_init(
    s: &mut InitState,
    global_flag1: bool,
    form_flag21: bool,
    flag_c0_16: bool,
    base_a0: i32,
    base_check: bool,
    has_f4: bool,
    flag_c0_1: bool,
    process_field28: i32,
    has_3d: bool,
    geom_present: bool,
    has_field3c: bool,
    flag_c0_7: bool,
    base_6c: f32,
    f4_vo100_chain: bool,
    setting: f32,
    flag_c0_8: bool,
    handled_sibling: bool,
    base_flag60_2: bool,
    base_7c: f32,
    base_80: f32,
    f4_is_player: bool,
    flag_c0_0: bool,
    base_flags60: u32,
    has_ref114: bool,
    ref_decrement_zero: bool,
    log: &mut Log,
) {
    let skip = global_flag1 || form_flag21 || flag_c0_16;
    if s.field_f0 == 0 {
        s.field_f0 = base_a0;
    }
    if base_check {
        log.rec("base_check_call(1)");
    }
    log.rec("call_4240(1)");
    log.rec("field_c0_or(0x10000)");
    if has_f4 && !skip {
        log.rec("virtual_228(f4_value)");
    }
    log.rec("field_110_clear()");
    let no_process = !s.has_process;
    if no_process {
        log.rec("process_new()");
        s.has_process = true;
    }
    if !flag_c0_1 && process_field28 <= 1 {
        if !has_3d {
            log.rec("init_sibling_8790()");
        }
        log.rec("virtual_1c4()");
        if has_3d || !has_3d {
            // canon re-reads Get3D() after the virtual call
        }
        if geom_present {
            log.rec("geom_flags_or(0x4000)");
            log.rec("geom_b4_b8_set(1)");
        } else if has_3d {
            log.rec("global_call(child,1)");
        }
    }
    if has_field3c {
        log.rec("field3c_call(this,0)");
    }
    log.rec("init_sibling_91a0()");
    if !skip {
        log.rec("init_sibling_8dc0()");
    }
    if no_process {
        log.rec("global_register(this,0,0,0,0)");
    }
    if flag_c0_7 {
        log.rec("global_list_append(&this)");
    }
    s.field_cc = base_6c;
    if !skip && has_f4 && f4_vo100_chain {
        s.field_cc *= setting;
    }
    let mut handled = false;
    if !skip && flag_c0_8 {
        handled = handled_sibling;
        log.rec("sibling_cd730()");
    }
    if !base_flag60_2 || base_7c <= 0.0 {
        s.field_dc = base_80;
    }
    if !handled && !skip {
        log.rec("sibling_cc260()");
        if f4_is_player {
            log.rec("sibling_ca1c0()");
        }
        log.rec("sibling_8890()");
        if flag_c0_0 {
            log.rec("virtual_328()");
        }
    }
    if (base_flags60 & 0xf0000) == 0x40000 {
        log.rec("global_call_5740(3d)");
    }
    log.rec("virtual_30c()");
    if has_3d {
        log.rec("3d_update(data,0)");
    }
    if has_ref114 {
        if ref_decrement_zero {
            log.rec("ref_delete()");
        }
        log.rec("field_114_clear()");
    }
}

// 0x007ce6e0: process impact list -> processed flag: processed =
// false; inverse = false. If !impacted flag and list not empty: node
// = list head; while node and !node empty: hit = *node data; node =
// node next; changed = false; target = hit reference; if target and
// field D4 > 0: old state = target state key; if shooter and shooter
// is actor and target is actor and !shooter stopped-ref: inverse =
// !target flag (0); impact sibling (target, 0) [007c7870]. Else: form
// = hit item ? item data : null; if form and form motion type < 6:
// target apply value (own value); attacker = (shooter and shooter is
// actor) ? shooter : null; jump = 0; if attacker and attacker valid
// target and global mode and field F0: jump = (float) F0 short value;
// delay = field D4 + jump; if target is actor: helper projectile
// alloc; contact sibling (helper, 0, actor, 0, this) [007c41c0];
// inverse = !actor flag (0); actor call (helper). Else: target apply
// time (delay, 0). If target flag 23 and shooter == player: player
// call (10, name global, 0). If old state != target state key:
// changed = true. If !target or !(target flags & 0x20): if !base flag
// 1 or base flag 2: if !changed: if player-global shooter condition
// (global shooter == own shooter and target and target is actor and
// target flag (0) and inverse): global call; sub = hit item ? item
// sub : null; impact effects sibling (target, &hit position, &hit
// normal, sub, hit material) [007cce80]; impact sibling B (hit
// position, own position FC, sub) [007c8be0]. processed = true; if
// stopped: break. After the loop: impacted = true. Return processed.
pub struct ImpactListState {
    pub impacted: bool,
}
pub struct ImpactHit {
    pub has_target: bool,
    pub old_state: i32,
    pub new_state: i32,
    pub target_flags: u32,
    pub target_is_actor: bool,
    pub target_flag0: bool,
    pub target_flag23: bool,
    pub form_motion: Option<i32>,
    pub jump_value: i32,
}
#[allow(clippy::too_many_arguments)]
pub fn process_impact_list(
    s: &mut ImpactListState,
    field_d4: f32,
    shooter_is_actor: bool,
    shooter_stopped_ref: bool,
    shooter_is_player: bool,
    global_shooter_match: bool,
    global_mode: bool,
    has_f0: bool,
    base_flag1: bool,
    base_flag2: bool,
    stopped_after: Vec<bool>,
    hits: Vec<ImpactHit>,
    log: &mut Log,
) -> bool {
    let mut processed = false;
    let mut inverse = false;
    if !s.impacted && !hits.is_empty() {
        for (i, hit) in hits.iter().enumerate() {
            let mut changed = false;
            if hit.has_target && field_d4 > 0.0 {
                if shooter_is_actor && hit.target_is_actor && !shooter_stopped_ref {
                    inverse = !hit.target_flag0;
                    log.rec("impact_sibling_7870(target,0)");
                } else {
                    if let Some(m) = hit.form_motion {
                        if m < 6 {
                            log.rec("target_apply_value(value)");
                        }
                    }
                    let jump = if shooter_is_actor && global_mode && has_f0 { hit.jump_value as f32 } else { 0.0 };
                    let _delay = field_d4 + jump;
                    if hit.target_is_actor {
                        log.rec("contact_sibling_41c0(helper,0,actor,0,this)");
                        inverse = !hit.target_flag0;
                        log.rec("actor_call_1c930(helper)");
                    } else {
                        log.rec("target_apply_time(delay,0)");
                    }
                    if hit.target_flag23 && shooter_is_player {
                        log.rec("player_call(10,name,0)");
                    }
                }
                if hit.old_state != hit.new_state {
                    changed = true;
                }
            }
            if !hit.has_target || (hit.target_flags & 0x20) == 0 {
                if !base_flag1 || base_flag2 {
                    if !changed {
                        if global_shooter_match && hit.has_target && hit.target_is_actor && hit.target_flag0 && inverse {
                            log.rec("global_call_bd920()");
                        }
                        log.rec("impact_effects_ce80(target,&pos,&normal,sub,material)");
                        log.rec("impact_sibling_8be0(pos,pos_fc,sub)");
                    }
                }
            }
            processed = true;
            if stopped_after.get(i).copied().unwrap_or(false) {
                log.rec("stopped_break()");
                break;
            }
        }
        s.impacted = true;
    }
    processed
}
