//! Batch AS drafts (600+ line bodies).
use super::Log;

// 0x007ca9f0: add hit record (object, point, normal, buffer, index,
// material) -> always true: hit = new record. If the flag helper
// (0x1000) true and target field present and hit ref != target: hit
// ref = target; collision = 0; point = target position; normal =
// own-position direction helper, normalized; part = 0; material = 0;
// if target is actor: material = 6; body = actor body-part helper
// (hit point - own position, hit point); if body: part = actor part
// index (body); collision obj = body collision; collision = it ?
// its reference flags : 0. If collision: register call. Else: hit ref
// = object; point/normal = arguments; collision = buffer ? buffer +
// buffer collision offset : 0; if collision: register call; if object
// and object is actor and buffer kind == 1 and (buffer flags & 0x7f)
// in {8, 0x1d}: body = body-from-buffer helper; part = actor part
// index (body part). Hit material = material; if buffer and material
// == 0x20: special = (buffer flags & 0xffff0000) == 0x10000; if
// special: material = world material at point helper; else: shape =
// buffer root ? root shape : 0; if shape: material = shape material
// (index). If (buffer flags & 0x7f) == 11: material = 8. Hit material
// = computed. If material == 8: if !check helper: world impact call
// (point, 0.01) else global impact call (0.01, &point). VATS debug
// block (only when the VATS globals are set): expected body from
// buffer; expected node from result node ref; valid = object ==
// result ref and expected body == expected node; four debug prints
// (result SUCCESS/FAILURE, target ref id, target part, hit ref id,
// hit part) — the prints use the actual ref's name-or-id helper and
// form id, or "Land"/0 when object is null. Debug-effect block (when
// either debug global set): color = (0,0,1,global); if hit ref is
// actor: (0,1,0,global); if !valid: (1,0,0,global); node = sphere
// helper (5, color, true); node register; node position = hit point;
// world add (node, parent global); node = line helper (hit point,
// color, hit point + normal * 24, color, true); world add. If hit
// ref: ref flag call (true). Append hit to the hits list. Return
// true.
#[allow(clippy::too_many_arguments)]
pub fn add_hit_record(
    flag_helper: bool,
    has_target: bool,
    target_is_actor: bool,
    body_part: Option<i32>,
    collision_flags: i32,
    object_is_actor: bool,
    buffer_kind: i32,
    buffer_flags: u32,
    has_buffer: bool,
    material: i32,
    special_material: i32,
    shape_material: i32,
    check_helper: bool,
    vats_debug: bool,
    valid: bool,
    debug_effect: bool,
    hit_ref_is_actor: bool,
    has_hit_ref: bool,
    log: &mut Log,
) -> bool {
    log.rec("hit_alloc()");
    let mut mat = material;
    if flag_helper && has_target {
        log.rec("hit_from_target()");
        if target_is_actor {
            mat = 6;
            if body_part.is_some() {
                log.rec("body_part_helper()");
                log.rec("part_index(body)");
                let _ = collision_flags;
            }
            if collision_flags != 0 {
                log.rec("collision_register()");
            }
        }
    } else {
        log.rec("hit_from_args()");
        if collision_flags != 0 {
            log.rec("collision_register()");
            if object_is_actor && buffer_kind == 1 && ((buffer_flags & 0x7f) == 8 || (buffer_flags & 0x7f) == 0x1d) {
                log.rec("body_from_buffer()");
                log.rec("part_index(body_part)");
            }
        }
        if has_buffer && material == 0x20 {
            let special = (buffer_flags & 0xffff0000) == 0x10000;
            if special {
                mat = special_material;
                log.rec("material_at_point(point)");
            } else {
                mat = shape_material;
                log.rec("shape_material(index)");
            }
            if (buffer_flags & 0x7f) == 11 {
                mat = 8;
            }
        }
        if mat == 8 {
            if !check_helper {
                log.rec("world_impact(point,0.01)");
            } else {
                log.rec("global_impact(0.01,&point)");
            }
        }
    }
    if vats_debug {
        let _ = valid;
        log.rec("debug_print(result)");
        log.rec("debug_print(target_ref)");
        log.rec("debug_print(target_part)");
        log.rec("debug_print(hit_ref)");
        log.rec("debug_print(hit_part)");
    }
    if debug_effect {
        log.rec(if !valid && vats_debug { "color_red()" } else if hit_ref_is_actor { "color_green()" } else { "color_blue()" });
        log.rec("sphere_node(5,color,true)");
        log.rec("world_add(node,parent)");
        log.rec("line_node(point,point+normal*24)");
        log.rec("world_add(node2,parent)");
    }
    if has_hit_ref {
        log.rec("ref_flag(true)");
    }
    log.rec("hits_append(hit)");
    true
}

// 0x007cb030: projectile timer update (elapsed): if base flag 1 and
// base explosion and !flag 9: detonate = false. If base flag 2: if
// timer != FLT_MAX or base proximity == 0 or proximity-check sibling
// (007c8e70): timer -= elapsed; if timer <= 0: detonate = true; else:
// interval -= elapsed; if interval <= 0: scene = own scene; marker =
// scene find helper (scene, name global, true); if marker: scene call
// (scene, marker active); if timer > *setting A: interval = *setting
// B; else interval = *setting C + (timer / *setting A) * (*setting B -
// *setting C). Beep sibling (007c7f40). Else (the proximity gate
// failed): proximity sibling (007c7fa0). Else if impacts not empty:
// detonate = true. If detonate: if (global count > 0 or flag 13) and
// impacts not empty: impact = impacts head; angle = random angle
// helper; (a temp matrix is built from the angle and discarded —
// canon storage-reuse note); rotation = matrix-from-normal helper
// (impact normal); position = impact position. Else: position = own
// position; rotation = scene ? scene rotation : global identity;
// position adjust sibling (scene, &position). Result = explosion
// helper (base explosion, !flag 10 ? shooter : 0, 0, cell field,
// position, rotation). If result and impacts list check and base type
// == 0x10000: result call (head normal). If result and owner: result
// owner = owner. If flag 15: if global mode == 4: release call;
// cleanup sibling (007c8650). If base explosion value > 0 and flag 10
// and victim and victim is actor: killer = shooter and shooter is
// actor ? shooter : 0; if killer is player (canon dereferences killer
// without a null check — a null killer here is canon UB, recorded not
// reproduced): stats call (14, 1); if victim process: victim process
// hit (player, 10000). Victim call (killer, 0). Player process event
// (player, victim position, explosion radius helper, 2, victim).
#[allow(clippy::too_many_arguments)]
pub struct TimerState {
    pub timer: f32,
    pub interval: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn projectile_timer_update(
    s: &mut TimerState,
    elapsed: f32,
    base_flag1: bool,
    has_explosion: bool,
    flag9: bool,
    base_flag2: bool,
    base_proximity: f32,
    proximity_check: bool,
    impacts_empty: bool,
    setting_a: f32,
    setting_b: f32,
    setting_c: f32,
    has_marker: bool,
    global_count: i32,
    flag13: bool,
    has_scene: bool,
    flag10: bool,
    flag15: bool,
    global_mode: i32,
    explosion_value: f32,
    has_victim_actor: bool,
    shooter_is_actor: bool,
    killer_is_player: bool,
    victim_has_process: bool,
    result_ok: bool,
    impacts_check: bool,
    base_type: i32,
    has_owner: bool,
    log: &mut Log,
) {
    if !(base_flag1 && has_explosion && !flag9) {
        return;
    }
    let mut detonate = false;
    if base_flag2 {
        if s.timer != f32::MAX || base_proximity == 0.0 || proximity_check {
            s.timer -= elapsed;
            if s.timer <= 0.0 {
                detonate = true;
            } else {
                s.interval -= elapsed;
                if s.interval <= 0.0 {
                    log.rec("scene_find_marker(name,true)");
                    if has_marker {
                        log.rec("scene_marker_call(active)");
                    }
                    if s.timer > setting_a {
                        s.interval = setting_b;
                    } else {
                        s.interval = setting_c + (s.timer / setting_a) * (setting_b - setting_c);
                    }
                    log.rec("beep_sibling()");
                }
            }
        } else {
            log.rec("proximity_sibling()");
        }
    } else if !impacts_empty {
        detonate = true;
    }
    if detonate {
        if (global_count > 0 || flag13) && !impacts_empty {
            log.rec("impact_head()");
            log.rec("matrix_from_normal(impact_normal)");
        } else {
            log.rec(if has_scene { "rotation_scene()" } else { "rotation_identity()" });
            log.rec("position_adjust_sibling(scene,&pos)");
        }
        log.rec("explosion_helper(explosion,shooter,0,cell,pos,rot)");
        if result_ok && impacts_check && base_type == 0x10000 {
            log.rec("result_call(head_normal)");
        }
        if result_ok && has_owner {
            log.rec("result_owner_assign(owner)");
        }
        if flag15 {
            if global_mode == 4 {
                log.rec("release_call()");
            }
            log.rec("cleanup_sibling()");
        }
        if explosion_value > 0.0 && flag10 && has_victim_actor {
            let killer = shooter_is_actor;
            if killer && killer_is_player {
                log.rec("stats_call(14,1)");
                if victim_has_process {
                    log.rec("victim_process_hit(player,10000)");
                }
            }
            log.rec("victim_call(killer,0)");
            log.rec("player_event(player,victim_pos,radius,2,victim)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_always_true() {
        let mut log = Log::default();
        assert!(add_hit_record(false, false, false, None, 0, false, 0, 0, false, 1, 0, 0, false, false, true, false, false, false, &mut log));
    }

    #[test]
    fn timer_detonates() {
        let mut log = Log::default();
        let mut s = TimerState { timer: 0.5, interval: 1.0 };
        projectile_timer_update(&mut s, 1.0, true, true, false, true, 1.0, false, true, 1.0, 2.0, 0.5, false, 0, false, true, false, false, 0, 0.0, false, false, false, false, false, false, 0, false, &mut log);
        assert!(s.timer <= 0.0);
        assert!(log.0.iter().any(|t| t.starts_with("explosion_helper")));
    }
}

// 0x007c9d80: create projectile (ammo, owner, parent, weapon,
// position, yaw, pitch, source, word, flag1000, flag20000, range,
// speed, extra): projectile = null; initialize = true. If ammo:
// switch ammo type: 0x10000: new beam-type (constructor A); 0x20000:
// new missile-type (B); 0x40000: new flame-type (C); 0x80000: pooled
// = pool sibling (owner, ammo); if pooled: pooled reset sibling;
// initialize = false; else new grenade-type (D). If projectile: set
// range (range); set speed (speed). If projectile: set flag (0x20000,
// flag20000). If projectile and initialize: if owner and owner is
// actor: set cause (new cause (owner)). Init sibling (source). If
// owner == player: effect = effect helper (6); if effect: projectile
// effect call; if weapon is thrown (canon dereferences weapon
// unchecked in this branch): set delay (delay helper (1, const A +
// const B * player throw-delay scale)). If parent: parent register
// (projectile). If word: projectile word = word. If flag1000: set
// flag (0x1000, true). If extra: set extra. Initialize call. If
// projectile and ammo and ammo sound: if !ammo bit 7 and !(ammo bit 2
// and !(tracer chance <= 0)): sound = sound manager create (sound
// name, 0x40000012, sound); sound position (owner sound position —
// canon dereferences owner unchecked here); sound attach (projectile
// node); sound call (1). If projectile: manager projectiles add
// (projectile). Return projectile (as an opaque token here).
#[allow(clippy::too_many_arguments)]
pub fn create_projectile(
    ammo_type: Option<i32>,
    pooled: bool,
    range: f32,
    speed: f32,
    flag20000: bool,
    owner_is_actor: bool,
    owner_is_player: bool,
    has_effect: bool,
    weapon_thrown: bool,
    throw_scale: f32,
    const_a: f32,
    const_b: f32,
    has_parent: bool,
    word: i32,
    flag1000: bool,
    has_extra: bool,
    has_sound: bool,
    sound_bit7: bool,
    sound_bit2: bool,
    tracer_chance: f32,
    log: &mut Log,
) -> bool {
    let mut projectile = false;
    let mut initialize = true;
    if let Some(t) = ammo_type {
        match t {
            0x10000 => {
                log.rec("new_beam(ammo,owner,weapon,pos,yaw,pitch)");
                projectile = true;
            }
            0x20000 => {
                log.rec("new_missile(ammo,owner,weapon,pos,yaw,pitch)");
                projectile = true;
            }
            0x40000 => {
                log.rec("new_flame(ammo,owner,weapon,pos,yaw,pitch)");
                projectile = true;
            }
            0x80000 => {
                log.rec("pool_sibling(owner,ammo)");
                if pooled {
                    projectile = true;
                    log.rec("pooled_reset()");
                    initialize = false;
                } else {
                    log.rec("new_grenade(ammo,owner,weapon,pos,yaw,pitch)");
                    projectile = true;
                }
            }
            _ => {}
        }
    }
    if projectile {
        let _ = (range, speed);
        log.rec("set_range(range)");
        log.rec("set_speed(speed)");
        log.rec(if flag20000 { "set_flag(0x20000,true)" } else { "set_flag(0x20000,false)" });
    }
    if projectile && initialize {
        if owner_is_actor {
            log.rec("set_cause(new_cause(owner))");
        }
        log.rec("init_sibling(source)");
        if owner_is_player {
            log.rec("effect_helper(6)");
            if has_effect {
                log.rec("projectile_effect(effect)");
            }
            if weapon_thrown {
                let _delay = const_a + const_b * throw_scale;
                log.rec("set_delay(helper(1,const_a+const_b*scale))");
            }
        }
        if has_parent {
            log.rec("parent_register(projectile)");
        }
        if word != 0 {
            log.rec("word_assign(word)");
        }
        if flag1000 {
            log.rec("set_flag(0x1000,true)");
        }
        if has_extra {
            log.rec("set_extra(extra)");
        }
        log.rec("initialize_call()");
    }
    if projectile && ammo_type.is_some() && has_sound {
        if !sound_bit7 && !(sound_bit2 && !(tracer_chance <= 0.0)) {
            log.rec("sound_create(name,0x40000012,sound)");
            log.rec("sound_position(owner_sound_pos)");
            log.rec("sound_attach(node)");
            log.rec("sound_call(1)");
        }
    }
    if projectile {
        log.rec("projectiles_add(projectile)");
    }
    projectile
}
