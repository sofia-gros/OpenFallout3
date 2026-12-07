//! Hit, damage, dismemberment and death processing (00706450, 00713b00,
//! 00714830, 00715d80, 0071bfe0, 0071c280, 0071c320, 0071c3f0, 0071c930,
//! 0071ac50, 0071df10, 0071e150, 0071e7d0). Forms and world objects are
//! seams; damage arithmetic, chance rolls and part collection are the
//! trace.

use crate::wv_b28::common::Vec3;

/// Data block built by 00706450 for one blood/impact emission.
#[derive(Clone, Debug, PartialEq)]
pub struct EmitData {
    pub position: Vec3,
    pub direction: Vec3,
    pub source_is_other: bool,
    pub unk34: i32,
    pub probability: f32,
    pub unk70: u8,
    pub size_a: f32,
    pub size_b: f32,
    pub radius: f32,
    pub speed: f32,
    pub weight: f32,
    pub lifetime: f32,
    pub unk74: u32,
    pub unk75: u32,
    pub color: (f32, f32, f32),
}

pub struct BloodInput {
    pub global_blocked: bool,
    pub hit_present: bool,
    pub hit_actor_av37: f32,
    pub hit_type: i32,
    pub target_present: bool,
    pub target_mode_a: bool,
    pub target_mode_b: bool,
    pub target_mode: i32,
    pub effect_present: bool,
    pub process_blocked: bool,
    pub node_present: bool,
    pub weapon_present: bool,
    pub weapon_ranged: bool,
    pub damage_threshold: f64,
    pub is_player: bool,
    pub first_person: bool,
    pub parts_present: bool,
    pub parts_count: i32,
    pub group_index: i32,
    pub choice: i32,
    pub sample_point: Vec3,
    pub sample_normal: Vec3,
    pub npc_point: Vec3,
    pub random_index_value: f32,
    pub probability: f32,
    pub proj_min: f32,
    pub proj_max: f32,
    pub size_roll: f32,
    pub proj_speed: f32,
    pub proj_weight: f32,
    pub proj_lifetime: f32,
    pub proj_flags: u8,
    pub proj_color: u32,
    pub radius_const: f32,
    pub color_divisor: f32,
    pub boost_const: f32,
    pub hit_direction: Vec3,
}

/// 00706450: build and emit the impact effect data (twice: node, other).
pub fn emit_blood(damage: f32, inp: &BloodInput) -> Option<(EmitData, EmitData)> {
    if inp.global_blocked {
        return None;
    }
    let boosted = inp.hit_present && inp.hit_actor_av37 > 0.0;
    let alternate = inp.hit_present && (inp.hit_type == 1 || inp.hit_type == 2);
    let invalid = if alternate { inp.target_mode_b } else { inp.target_mode_a };
    let _type = if invalid { 4 } else { inp.target_mode };
    if !(inp.hit_present && inp.target_present && inp.effect_present && !invalid && !inp.process_blocked) {
        return None;
    }
    if !(inp.node_present && inp.weapon_present && !inp.weapon_ranged && (damage as f64) > inp.damage_threshold) {
        return None;
    }
    let (point, player_normal) = if inp.is_player {
        if !inp.parts_present || inp.group_index >= inp.parts_count {
            return None;
        }
        let _ = inp.choice;
        (inp.sample_point, inp.sample_normal)
    } else {
        (inp.npc_point, Vec3::default())
    };
    let random_index = inp.random_index_value as u8;
    let size = inp.size_roll;
    let normal = if inp.is_player {
        player_normal
    } else {
        inp.hit_direction.neg()
    };
    let color = inp.proj_color;
    let mut data = EmitData {
        position: point,
        direction: normal,
        source_is_other: false,
        unk34: -1,
        probability: inp.probability,
        unk70: random_index,
        size_a: size,
        size_b: size,
        radius: inp.radius_const,
        speed: inp.proj_speed,
        weight: inp.proj_weight,
        lifetime: inp.proj_lifetime,
        unk74: ((inp.proj_flags >> 2) & 1) as u32,
        unk75: ((inp.proj_flags >> 1) & 1) as u32,
        color: (
            (color & 0xff) as f32 / inp.color_divisor,
            ((color >> 8) & 0xff) as f32 / inp.color_divisor,
            ((color >> 16) & 0xff) as f32 / inp.color_divisor,
        ),
    };
    if boosted {
        data.size_a *= inp.boost_const;
        data.size_b *= inp.boost_const;
    }
    let mut second = data.clone();
    second.source_is_other = true;
    Some((data, second))
}

/// Events of 00713b00.
#[derive(Clone, Debug, PartialEq)]
pub enum BloodDecalEv {
    Splatter(i32),
    DecalSet(u32),
    DecalModel,
    GroundDecal(u32),
}

/// 00713b00: blood decals from a hit. Returns events plus the accumulated
/// part mask of the character decal.
pub fn blood_decals(
    damage: f32,
    hit_present: bool,
    hit_kind: i32,
    helmet_worn: bool,
    body_armor_worn: bool,
    blood_gate: bool,
    is_player: bool,
    splatter_count: i32,
    attacker_present: bool,
    attacker_av37: f32,
    decal_gate: bool,
    impact_present: bool,
    texture_present: bool,
    target_present: bool,
    contact_locations: &[i32],
    model_path_present: bool,
    second_impact_present: bool,
    power_armor: bool,
    random_unit: f32,
    random_setting: f32,
    bloody_mess_scale: bool,
) -> (Vec<BloodDecalEv>, u32) {
    let mut ev = Vec::new();
    let mut parts: u32 = 0;
    if !hit_present {
        return (ev, parts);
    }
    let hit_head = hit_kind == 1 || hit_kind == 2;
    let pa = if hit_head { helmet_worn } else { body_armor_worn };
    let _ = pa;
    if blood_gate && damage > 0.0 {
        if is_player && splatter_count > 0 {
            ev.push(BloodDecalEv::Splatter(splatter_count));
        }
        let bloody_mess = attacker_present && attacker_av37 > 0.0;
        if decal_gate {
            let mut impact = impact_present;
            let mut texture = texture_present;
            if !impact && !texture {
                impact = second_impact_present;
                texture = second_impact_present;
            }
            let mut made_decals = false;
            if target_present && texture {
                made_decals = true;
                for loc in contact_locations {
                    parts |= 1u32 << (*loc + 1);
                }
                parts &= !1;
                ev.push(BloodDecalEv::DecalSet(parts));
            }
            let mut made_model = false;
            if impact && model_path_present {
                made_model = true;
                ev.push(BloodDecalEv::DecalModel);
            }
            if (made_model || made_decals) && !power_armor && second_impact_present {
                if random_unit < random_setting {
                    ev.push(BloodDecalEv::GroundDecal(if bloody_mess_scale {
                        0x180
                    } else {
                        0x100
                    }));
                }
            }
            let _ = bloody_mess;
        }
    }
    (ev, parts)
}

/// Result of 00714830.
pub struct TrapResult {
    pub damage: f32,
    pub push: f32,
    pub death_push: f32,
    pub speed_mult: f32,
    pub events: Vec<&'static str>,
}

pub struct TrapVars {
    pub damage: Option<f32>,
    pub level_mult: Option<f32>,
    pub push: Option<f32>,
    pub min_speed: Option<f32>,
    pub continuous: Option<f32>,
    pub death_push: Option<f32>,
    pub hit_var: bool,
}

/// 00714830: contact/trap damage computation.
pub fn trap_contact(
    is_player: bool,
    other_is_player_target: bool,
    level: i32,
    vars: TrapVars,
    trap_stopped: bool,
    body_present: bool,
    vel_len: f32,
    ctrl_present: bool,
    rel_len: f32,
    layer: i32,
    resist_av: f32,
    resist_const: f32,
    global_delta: f32,
    alive: bool,
    dead_after: bool,
    trap_form: i32,
    death_push_limit: f32,
) -> TrapResult {
    let mut events = Vec::new();
    let mut damage = 0.0f32;
    let mut push = 0.0f32;
    let mut death_push;
    let mut min_speed = 0.0f32;
    let mut continuous = false;
    let mut speed_mult = 1.0f32;
    if is_player && other_is_player_target {
        return TrapResult { damage, push, death_push: 0.0, speed_mult, events };
    }
    if let Some(d) = vars.damage {
        damage = d;
    }
    if let Some(m) = vars.level_mult {
        damage += level as f32 * m;
    }
    if let Some(p) = vars.push {
        push = p;
    }
    if let Some(ms) = vars.min_speed {
        min_speed = if ms < 0.0 { 0.0 } else { ms.abs() };
    }
    if let Some(c) = vars.continuous {
        continuous = c != 0.0;
    }
    if let Some(dp) = vars.death_push {
        death_push = dp;
    } else {
        death_push = push / 10.0;
    }
    if continuous || !trap_stopped {
        if body_present {
            if min_speed == 0.0 || vel_len >= min_speed {
                if ctrl_present {
                    let div = if min_speed != 0.0 { min_speed } else { 10.0 };
                    speed_mult = rel_len / div;
                    if speed_mult > 2.0 {
                        speed_mult = 2.0;
                    }
                }
            } else {
                damage = 0.0;
            }
        }
        if layer == 0x10 {
            let resist = 1.0 - (resist_av / 100.0).min(1.0);
            damage *= resist;
        } else {
            damage *= 1.0 - resist_const;
        }
        if damage > 0.0 {
            if continuous {
                damage *= global_delta * speed_mult;
            }
            events.push("damage_actor");
            if layer != 0x10 {
                events.push("blood_double");
                if !continuous && body_present && trap_form != 0x20 {
                    events.push("hit_sound");
                }
            }
            events.push("notify_ff9e0");
            let killed = alive && dead_after;
            if push > 0.0 {
                if death_push > death_push_limit {
                    death_push = 200.0;
                }
                if killed && !is_player {
                    events.push("ragdoll_death");
                } else if ctrl_present {
                    if push > 1000.0 {
                        push = 1000.0;
                    }
                    if continuous {
                        push *= global_delta * speed_mult;
                    }
                    events.push("ctrl_push");
                }
            }
            if vars.hit_var {
                events.push("set_hit_var");
            }
        }
        events.push("trap_stop");
    }
    TrapResult { damage, push, death_push, speed_mult, events }
}

/// Events of 00715d80.
#[derive(Clone, Debug, PartialEq)]
pub enum MeleeEv {
    Impulse(f32),
    HitPointFx(i32),
    Decal(i32),
    Sound1,
    Sound2,
    DamageRef,
    BlockHit(i32),
    DoorFx,
}

/// 00715d80: melee swing hit resolution. Returns (events, hit).
pub fn melee_attack(
    cell_world_present: bool,
    query_present: bool,
    weapon_type: i32,
    reach_table: [f32; 4],
    default_reach: f32,
    cast_hit: bool,
    rigid_present: bool,
    damage: f32,
    root_present: bool,
    dir: Vec3,
    weapon_force: Option<f32>,
    left_weight: Option<f32>,
    right_weight: Option<f32>,
    layer_is_terrain: bool,
    material: i32,
    force_scale: f32,
    impulse_const: f32,
    mass: f32,
    mass_const: f32,
    mass_divisor: f32,
    biped_factor: f32,
    is_biped: bool,
    hit_ref_present: bool,
    hit_is_actor: bool,
    texture_present: bool,
    contact_materials: &[i32],
    show_effects_setting: bool,
    model_path_present: bool,
    sound1: bool,
    sound2: bool,
    ref_v224: bool,
    ref_type: i32,
    motion_type: i32,
    ref_flag23: bool,
    is_player: bool,
    phantom_layer: Option<i32>,
    hit_v21c: bool,
    blocker_present: bool,
    door_hit: bool,
) -> (Vec<MeleeEv>, bool) {
    let mut ev = Vec::new();
    let reach = if weapon_type >= 0 {
        match weapon_type {
            0 => reach_table[0],
            1 => reach_table[1],
            2 => reach_table[2],
            _ => reach_table[3],
        }
    } else {
        default_reach
    };
    let _ = reach;
    if !(cell_world_present && query_present && cast_hit) {
        return (ev, false);
    }
    let mut result = false;
    if rigid_present {
        let mut show_effects = true;
        let mut force = match weapon_force {
            Some(f) => f,
            None => {
                let mut f = 0.0;
                let mut any = false;
                if let Some(w) = left_weight {
                    f += w;
                    any = true;
                }
                if let Some(w) = right_weight {
                    f += w;
                    any = true;
                }
                if !any {
                    show_effects = false;
                }
                f
            }
        };
        force += 3.0;
        let _ = layer_is_terrain;
        force = force_scale * force.signum() * force.abs();
        let mut impulse = dir.scaled(impulse_const).scaled(force);
        if mass < mass_const {
            let s = mass / mass_divisor;
            impulse = impulse.scaled(s);
        }
        if is_biped {
            impulse = impulse.scaled(biped_factor);
        }
        ev.push(MeleeEv::Impulse(impulse.length()));
        ev.push(MeleeEv::HitPointFx(material));
        if hit_ref_present {
            if texture_present {
                for (i, m) in contact_materials.iter().enumerate() {
                    if *m == material {
                        ev.push(MeleeEv::Decal(i as i32));
                    }
                }
            }
            if show_effects && hit_is_actor {
                show_effects = !show_effects_setting;
            }
            if show_effects && model_path_present {
                // impact model spawn
            }
            if sound1 {
                ev.push(MeleeEv::Sound1);
            }
            if sound2 {
                ev.push(MeleeEv::Sound2);
            }
            if ref_v224 || ref_type == 0x28 {
                if motion_type < 6 {
                    ev.push(MeleeEv::DamageRef);
                }
                if ref_flag23 && is_player {
                    ev.push(MeleeEv::DoorFx);
                }
            }
            result = true;
        }
    } else if !is_player {
        if hit_is_actor && phantom_layer == Some(0x1e) {
            if hit_v21c {
                ev.push(MeleeEv::BlockHit(0));
            } else if blocker_present {
                ev.push(MeleeEv::BlockHit(1));
            } else {
                ev.push(MeleeEv::BlockHit(2));
            }
            result = true;
        }
    }
    if is_player && door_hit {
        ev.push(MeleeEv::DoorFx);
        result = true;
    }
    (ev, result)
}

/// 0071bfe0: dismemberment dispatch. Returns the sever calls made:
/// (part_index, can_sever at call time).
pub fn dismember(
    global_blocked: bool,
    ty: i32,
    hit_present: bool,
    hit_part: i32,
    hit_flag6: bool,
    hit_flag5: bool,
    reference: i32,
    blocked_check: bool,
    part_present: bool,
    part_flag40: bool,
    part_severable: bool,
    part_chance: i32,
    chance_result: (bool, bool),
    global_ae20: bool,
    global_ae1c: bool,
    queued_mode: bool,
    parts: &[DismemberPart],
) -> Vec<(i32, bool)> {
    let mut calls = Vec::new();
    if global_blocked {
        return calls;
    }
    let is_body_part = (25..=31).contains(&ty);
    if !is_body_part {
        return calls;
    }
    if blocked_check {
        return calls;
    }
    let mut strong = false;
    let mut base_chance = 0;
    let mut flag40 = false;
    if part_present {
        flag40 = part_flag40;
        if part_severable {
            base_chance = part_chance;
        }
        if flag40 && base_chance >= 100 {
            strong = true;
        }
    }
    let _ = base_chance;
    let mut can_explode = false;
    let mut can_sever = strong;
    if hit_present && hit_flag6 {
        can_sever = true;
    } else if hit_present && hit_flag5 {
        can_explode = true;
    } else if !strong {
        let _ = hit_part;
        can_explode = chance_result.0;
        can_sever = chance_result.1;
    }
    if can_explode || can_sever {
        let mut idx: i32 = 0;
        while idx < 15 {
            if global_ae20 && idx != -1 {
                idx = reference;
            }
            if let Some(part) = parts.iter().find(|p| p.index == idx) {
                if part.part_type == ty {
                    if let Some(obj_flags) = part.object_flags {
                        if obj_flags & 1 == 0 {
                            if can_sever && !part.severable {
                                can_sever = false;
                            }
                            if part.flags & 9 != 0 {
                                calls.push((idx, can_sever));
                                let _ = queued_mode;
                            }
                        }
                    }
                }
            }
            if global_ae1c && idx != -1 {
                break;
            }
            idx += 1;
        }
    }
    calls
}

pub struct DismemberPart {
    pub index: i32,
    pub part_type: i32,
    pub severable: bool,
    pub flags: u32,
    pub object_flags: Option<u32>,
}

/// 0071c280: apply a body-part damage value and dispatch dismemberment.
/// Returns (applied value, dismember type index).
pub fn apply_body_part_damage(
    query_ok: bool,
    entry_index: Option<i32>,
    member_value: f32,
    key: i32,
) -> Option<(f32, i32)> {
    if !query_ok {
        return None;
    }
    let index = entry_index?;
    let value = member_value * 2.0;
    Some((value, index))
}

/// 0071c320: kill dispatch with faction relation check.
pub fn kill_dispatch(
    blocked: bool,
    health_base: f32,
    actor_is_player: bool,
    faction_present: bool,
    faction_knows: bool,
    relation_result: i32,
    queued_mode: bool,
    amount: f32,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if blocked {
        return ev;
    }
    let mut chosen = true;
    if actor_is_player && faction_present && !faction_knows && relation_result == 2 {
        chosen = false;
    }
    if health_base < 1.0 {
        if queued_mode {
            ev.push("queue_death");
        } else if chosen {
            ev.push("kill");
        } else {
            ev.push("kill_none");
        }
        let _ = amount;
    }
    ev
}

// ---- 0071c3f0: collect limb damage ------------------------------------

pub struct LimbPart {
    pub ref_id: i32,
    pub part_type: i32,
    pub severable: bool,
    pub flag40: bool,
    pub chance: i32,
    pub av_index: i32,
}

/// Result arrays of 0071c3f0 (slots 0..7).
pub struct LimbCollect {
    pub refs: [i32; 7],
    pub part_types: [i32; 7],
    pub chances: [i32; 7],
    pub damages: [i32; 7],
    pub count: usize,
    pub explode: bool,
    pub dismember_calls: Vec<(i32, i32, i32, i32, bool)>,
    pub fallback_notify: bool,
}

/// 0071c3f0: gather crippled/explodable parts and dispatch dismemberment.
#[allow(clippy::too_many_arguments)]
pub fn collect_limb_damage(
    global_blocked: bool,
    data_present: bool,
    hit_present: bool,
    counter: i32,
    counter_limit: i32,
    attacker_present: bool,
    attacker_av37: f32,
    hit_part: i32,
    hit_part_data: Option<&LimbPart>,
    hit_flag40: bool,
    av_by_index: &dyn Fn(i32) -> f32,
    limb_av_indices: &[i32; 7],
    parts_by_type: &dyn Fn(i32) -> Option<LimbPart>,
    rolls: &[u32],
    setting_b9c: u32,
    setting_b90: i32,
    setting_b84: i32,
    setting_b6c: u32,
    setting_b78: i32,
    weapon_entries: &[(i32, i32)],
) -> Option<LimbCollect> {
    if global_blocked || !data_present || !hit_present {
        return None;
    }
    if counter >= counter_limit {
        return None;
    }
    let mut out = LimbCollect {
        refs: [-1; 7],
        part_types: [-1; 7],
        chances: [0; 7],
        damages: [0; 7],
        count: 0,
        explode: false,
        dismember_calls: Vec::new(),
        fallback_notify: false,
    };
    let mut roll_i = 0usize;
    let mut next_roll = || {
        let r = rolls.get(roll_i).copied().unwrap_or(0);
        roll_i += 1;
        r
    };
    if attacker_present && attacker_av37 > 0.0 {
        let mut head_ref = -1i32;
        let mut hit_part_type = -1i32;
        if let Some(part) = hit_part_data {
            let severed = (hit_flag40 && part.severable)
                || (part.severable && part.flag40 && part.chance >= 100);
            if part.part_type == 0x1a {
                if severed || (part.severable && next_roll() % 100 < setting_b9c) {
                    head_ref = part.ref_id;
                    out.explode = true;
                }
            } else if out.count == 0 {
                hit_part_type = part.part_type;
                out.refs[0] = hit_part;
                out.part_types[0] = hit_part_type;
                out.chances[0] = 100;
                out.damages[0] = if severed { 100 } else { setting_b90 };
                out.count += 1;
            }
        }
        let mut j = 0;
        while j < 7 && out.count < 7 {
            let limb_index = limb_av_indices[j];
            j += 1;
            if limb_index == hit_part_type || limb_index == -1 || limb_index == 0x1a {
                continue;
            }
            if let Some(part) = parts_by_type(limb_index) {
                let severed = hit_flag40
                    || (part.severable && part.flag40 && part.chance >= 100);
                if av_by_index(limb_index) <= 0.0 {
                    let c = out.count;
                    out.refs[c] = part.ref_id;
                    out.part_types[c] = limb_index;
                    out.chances[c] = 100;
                    out.damages[c] = if severed { 100 } else { setting_b84 };
                    out.count += 1;
                } else if severed || out.explode || next_roll() % 100 <= setting_b6c {
                    let c = out.count;
                    out.refs[c] = part.ref_id;
                    out.part_types[c] = limb_index;
                    out.chances[c] = 100;
                    out.damages[c] = if severed { 100 } else { setting_b78 };
                    out.count += 1;
                }
            }
        }
        if out.explode && head_ref != -1 {
            let c = out.count;
            out.refs[c] = head_ref;
            out.part_types[c] = 0x1a;
            out.chances[c] = 100;
            out.damages[c] = 100;
            out.count += 1;
        }
    } else if !weapon_entries.is_empty() {
        for (entry_part, entry_type) in weapon_entries {
            if out.count >= 7 {
                break;
            }
            if *entry_part != 0 {
                let c = out.count;
                out.refs[c] = *entry_part;
                out.part_types[c] = *entry_type;
                out.count += 1;
            }
        }
    } else {
        let crippled = hit_part_data
            .map(|p| p.severable && p.flag40 && p.chance >= 100)
            .unwrap_or(false);
        if let Some(part) = hit_part_data {
            if (crippled || hit_part != 0) && part.part_type != -1
                && av_by_index(part.part_type) <= 0.0
            {
                let c = out.count;
                out.refs[c] = hit_part;
                out.part_types[c] = part.part_type;
                out.count += 1;
            }
        }
    }
    if out.count == 0 && !global_blocked {
        out.fallback_notify = true;
    }
    for k in 0..out.count {
        if out.refs[k] != -1 && out.part_types[k] != -1 {
            out.dismember_calls.push((
                out.part_types[k],
                out.refs[k],
                out.chances[k],
                out.damages[k],
                out.explode,
            ));
        }
    }
    Some(out)
}

// ---- 0071c930: apply a hit ---------------------------------------------

pub struct HitFields {
    pub damage: f32,
    pub limb_damage: f32,
    pub fatigue: f32,
    pub feedback: f32,
    pub part: i32,
    pub part_damage: f32,
    pub equipment_damage: f32,
    pub flag2: bool,
    pub flag3: bool,
    pub flag10: bool,
    pub spell: bool,
    pub source_present: bool,
    pub source_kind: i32,
    pub source_type: i32,
}

/// Events of 0071c930 in order.
#[derive(Clone, Debug, PartialEq)]
pub enum ApplyHitEv {
    Queued,
    ScriptAttacker,
    ScriptWeapon,
    PlayerHitMessage,
    DamageResult(bool),
    MagicApply,
    LimbSet(i32),
    LimbReaction,
    CollectLimbs(i32),
    AttackerImpulse,
    Stagger,
    SpecialReaction,
    RumbleSelf,
    RumblePlayerAttack,
    Blood,
    EquipmentDamage,
    ReactionNotify,
    ManagerStagger,
}

/// 0071c930: main hit application. Returns the ordered events.
#[allow(clippy::too_many_arguments)]
pub fn apply_hit(
    process_present: bool,
    hit: Option<&HitFields>,
    queued_mode: bool,
    fastpath_condition: bool,
    attacker_present: bool,
    attacker_is_player: bool,
    self_is_player: bool,
    alive: bool,
    gate_a: bool,
    global_adc0: bool,
    damage_result: bool,
    limb_index_from_source: Option<i32>,
    limb_av_old: f32,
    limb_av_new: f32,
    limb_roll: f32,
    setting_d04: f32,
    setting_ba8: f32,
    av48: f32,
    drop_part_ok: bool,
    cell_attached: bool,
    has_node: bool,
    explosion_source: bool,
    source_category: i32,
    feedback_vats: bool,
    force_value: f32,
    force_setting: f32,
    fatigue_av_current: f32,
    health_base: f32,
    damage_ratio_setting: f32,
    random_gate: bool,
    restrained: bool,
    reaction_present: bool,
    v35c: bool,
) -> Vec<ApplyHitEv> {
    let mut ev = Vec::new();
    if !process_present {
        return ev;
    }
    let hit = match hit {
        Some(h) => h,
        None => return ev,
    };
    if queued_mode {
        ev.push(ApplyHitEv::Queued);
        return ev;
    }
    if fastpath_condition {
        ev.push(ApplyHitEv::DamageResult(false));
    }
    ev.push(ApplyHitEv::ScriptAttacker);
    ev.push(ApplyHitEv::ScriptWeapon);
    if attacker_present && attacker_is_player && hit.flag2 && alive && !self_is_player {
        ev.push(ApplyHitEv::PlayerHitMessage);
    }
    let mut special_reaction = false;
    let mut stagger = false;
    let mut limb_reaction = false;
    if hit.damage > 0.0 || hit.limb_damage > 0.0 || hit.part_damage != 0.0 {
        ev.push(ApplyHitEv::DamageResult(damage_result));
        if alive && hit.flag2 && hit.spell
            && ((!gate_a && damage_result) || !hit.flag3)
            && !global_adc0
        {
            ev.push(ApplyHitEv::MagicApply);
        }
        let mut head_hit = false;
        let mut limb_index: i32 = -1;
        match hit.part {
            -1 => {}
            14 => {
                ev.push(ApplyHitEv::LimbSet(14));
                if !self_is_player && !gate_a && hit.flag2 && limb_roll < setting_d04 {
                    ev.push(ApplyHitEv::LimbReaction);
                }
            }
            0 => {
                head_hit = true;
                if let Some(idx) = limb_index_from_source {
                    limb_index = idx;
                    if (0..0x49).contains(&idx) {
                        ev.push(ApplyHitEv::LimbSet(idx));
                        let crippled = limb_av_old > 0.0 && limb_av_new <= 0.0;
                        if head_hit && !crippled {
                            if limb_av_new <= 0.0 && limb_roll <= setting_ba8 {
                                limb_reaction = true;
                            }
                        } else if crippled {
                            limb_reaction = true;
                        }
                        if av48 != 0.0 {
                            limb_reaction = false;
                        }
                    }
                }
            }
            _ => {
                if let Some(idx) = limb_index_from_source {
                    limb_index = idx;
                    if (0..0x49).contains(&idx) {
                        ev.push(ApplyHitEv::LimbSet(idx));
                        let crippled = limb_av_old > 0.0 && limb_av_new <= 0.0;
                        if crippled {
                            limb_reaction = true;
                        }
                        if av48 != 0.0 {
                            limb_reaction = false;
                        }
                    }
                }
            }
        }
        if limb_reaction && drop_part_ok && !self_is_player && !gate_a {
            ev.push(ApplyHitEv::LimbReaction);
        }
        if has_node && cell_attached {
            if damage_result {
                let category = if explosion_source { 0 } else { source_category };
                ev.push(ApplyHitEv::CollectLimbs(category));
                if alive {
                    ev.push(ApplyHitEv::AttackerImpulse);
                }
            } else if hit.part != -1 && limb_reaction && av48 <= 0.0 {
                ev.push(ApplyHitEv::LimbReaction);
            }
        }
        if !damage_result {
            let fatigue_depleted = hit.limb_damage > 0.0 && fatigue_av_current <= 0.0;
            let ratio = if health_base != 0.0 { hit.damage / health_base } else { 0.0 };
            if fatigue_depleted || ratio > damage_ratio_setting || random_gate {
                stagger = true;
            }
            if fatigue_depleted && attacker_present {
                special_reaction = true;
                ev.push(ApplyHitEv::SpecialReaction);
            }
        }
        let _ = limb_index;
    }
    if has_node && cell_attached {
        if hit.feedback > 0.0 {
            if self_is_player {
                ev.push(ApplyHitEv::RumbleSelf);
            } else if attacker_is_player && !hit.source_present {
                ev.push(ApplyHitEv::RumblePlayerAttack);
            }
        } else if !special_reaction && attacker_present && force_value > force_setting {
            ev.push(ApplyHitEv::AttackerImpulse);
        }
        ev.push(ApplyHitEv::Blood);
    }
    if alive && hit.equipment_damage > 0.0 && v35c {
        ev.push(ApplyHitEv::EquipmentDamage);
    }
    if restrained {
        stagger = false;
    }
    if reaction_present {
        ev.push(ApplyHitEv::ReactionNotify);
    }
    if stagger {
        ev.push(ApplyHitEv::ManagerStagger);
    }
    let _ = feedback_vats;
    ev
}

// ---- 0071ac50: death ----------------------------------------------------

/// Events of 0071ac50 in order.
#[derive(Clone, Debug, PartialEq)]
pub enum DeathEv {
    SoundFade,
    Queued,
    KillerScript,
    VatsBump,
    Cleanup,
    GlobalPath,
    Registry,
    XpAward(i32),
    SkillPoints(i32),
    DeathSound,
    MusicDeath,
    FaceHold,
    VatsReset,
    RagdollLaunch,
    IdleDrop,
    LogKilled,
}

/// 0071ac50: death handling. Returns the ordered events.
#[allow(clippy::too_many_arguments)]
pub fn on_death(
    gone: bool,
    v1a0: bool,
    is_player: bool,
    queued_mode: bool,
    killer_present: bool,
    killer_is_player_kind: bool,
    self_is_player_kind: bool,
    vats_mode: i32,
    global_bb1c: bool,
    gate_a: bool,
    state: i32,
    return_early_bb1c: bool,
    killer_source_present: bool,
    killer_v218: bool,
    combat_blocks: bool,
    proc_flag: bool,
    killer_is_player: bool,
    v2e8: bool,
    v218: bool,
    f4f2760: bool,
    field0bc: bool,
    klass: i32,
    v21c: bool,
    xp_setting_a: f32,
    xp_setting_b: f32,
    xp_setting_c: f32,
    dmg_gate: f32,
    base_health: f32,
    points: i32,
    points_scaled: f32,
    group_is_a5: bool,
    process_level_zero: bool,
    skip_distance: bool,
    has_char_ctrl: bool,
    v4a4: bool,
    v234: bool,
    roll: u32,
    roll_setting: u32,
    log_killed_by: bool,
) -> Vec<DeathEv> {
    let mut ev = Vec::new();
    if gone {
        return ev;
    }
    if v1a0 && !is_player {
        return ev;
    }
    ev.push(DeathEv::SoundFade);
    if queued_mode {
        ev.push(DeathEv::Queued);
        return ev;
    }
    if killer_present && killer_is_player_kind && !self_is_player_kind {
        ev.push(DeathEv::KillerScript);
        if vats_mode == 4 {
            ev.push(DeathEv::VatsBump);
        }
    }
    ev.push(DeathEv::Cleanup);
    if global_bb1c {
        if gate_a && (state == 3 || state == 5) {
            if return_early_bb1c {
                return ev;
            }
        }
        ev.push(DeathEv::GlobalPath);
        return finish_death_log(ev, log_killed_by, is_player);
    }
    ev.push(DeathEv::Registry);
    let mut field0bc = field0bc;
    if killer_present && killer_source_present {
        // killer replaced by its process source (seam: same flags)
    }
    if killer_present && killer_v218 && combat_blocks {
        field0bc = !proc_flag;
    }
    if killer_is_player && !v2e8 {
        if v218 {
            ev.push(DeathEv::XpAward(2));
        }
        if !f4f2760 {
            if field0bc {
                ev.push(DeathEv::XpAward(3));
            }
            if !proc_flag {
                if klass != 2 && klass != 4 {
                    let award = if v21c { xp_setting_b } else { xp_setting_a };
                    ev.push(DeathEv::XpAward(award as i32));
                }
            } else if klass == 4 {
                ev.push(DeathEv::XpAward(xp_setting_c as i32));
            }
        }
    }
    if !self_is_player_kind && !v2e8 {
        let gate = !killer_present || killer_is_player_kind;
        if gate && dmg_gate > 0.0 && dmg_gate < base_health {
            ev.push(DeathEv::SkillPoints(points_scaled as i32));
            let _ = points;
        }
    }
    if group_is_a5 {
        ev.push(DeathEv::Cleanup);
    }
    if process_level_zero && !skip_distance {
        ev.push(DeathEv::DeathSound);
    }
    if is_player {
        ev.push(DeathEv::MusicDeath);
        ev.push(DeathEv::FaceHold);
        if vats_mode != 4 {
            ev.push(DeathEv::VatsReset);
        }
    }
    if process_level_zero {
        if !v4a4 {
            ev.push(DeathEv::RagdollLaunch);
        } else if v234 {
            ev.push(DeathEv::RagdollLaunch);
        }
        if roll < roll_setting {
            ev.push(DeathEv::IdleDrop);
        }
    } else {
        ev.push(DeathEv::IdleDrop);
    }
    let _ = has_char_ctrl;
    finish_death_log(ev, log_killed_by, is_player)
}

fn finish_death_log(mut ev: Vec<DeathEv>, log_killed_by: bool, _is_player: bool) -> Vec<DeathEv> {
    if log_killed_by {
        ev.push(DeathEv::LogKilled);
    }
    ev
}

// ---- 0071df10: physics contact records ---------------------------------

/// 0071df10: convert contact records into hits. Returns the weights of the
/// hits generated, in order.
pub fn collision_hit_weights(
    has_char_ctrl: bool,
    records: &[(f32, f32, f32, Option<f32>)],
    excluded: &[bool],
    direct_state3: &[bool],
    weight_fn: &dyn Fn(f32, f32) -> f32,
) -> Vec<f32> {
    let mut out = Vec::new();
    if !has_char_ctrl {
        return out;
    }
    for (i, (x, y, z, body_weight)) in records.iter().enumerate() {
        if excluded.get(i).copied().unwrap_or(false) {
            continue;
        }
        if direct_state3.get(i).copied().unwrap_or(false) {
            continue;
        }
        let squared = x * x + y * y + z * z;
        let length = squared.sqrt();
        let bw = body_weight.unwrap_or(0.0);
        let weight = weight_fn(bw, length);
        if weight > 0.0 {
            out.push(weight);
        }
    }
    out
}

// ---- 0071e150: strike ---------------------------------------------------

pub struct StrikeFields {
    pub unk14: f32,
    pub unk18: f32,
    pub unk20: f32,
    pub unk24: f32,
    pub unk2c: f32,
    pub unk0c: f32,
    pub unk44: f32,
    pub unk38: f32,
    pub bit71_1: bool,
    pub bit71_2: bool,
}

/// 0071e150: build a hit from an attack and dispatch it. Returns
/// (scaled fields, events).
pub fn strike_target(
    arg1_present: bool,
    arg1_check71: bool,
    arg1_flags: u32,
    skip_dispatch: bool,
    result: bool,
    flag_out: bool,
    is_player: bool,
    vats_mode: bool,
    table_present: bool,
    table_unk04: bool,
    mut fields: StrikeFields,
    arg3_present: bool,
    arg3_bit71: bool,
    arg3_count: i32,
    arg3_scalar: Option<f32>,
    chain_present: bool,
    chain_value: f32,
    current_chain: f32,
    weapon_flag100: bool,
    target_zeroes_damage: bool,
) -> (StrikeFields, Vec<&'static str>) {
    let mut ev = Vec::new();
    if !arg1_present || arg1_check71 || (arg1_flags & 0x820) != 0 {
        return (fields, ev);
    }
    if flag_out && is_player {
        ev.push("player_db10");
    }
    let use_table = is_player && vats_mode && table_present;
    let _ = use_table; // table path zeroes unk50 when arg3 is flagged
    if arg3_present && fields.unk14 != 0.0 {
        if arg3_count > 1 {
            let c = arg3_count as f32;
            fields.unk14 /= c;
            fields.unk18 /= c;
            fields.unk20 /= c;
        }
        if let Some(a) = arg3_scalar {
            let b = fields.unk14 - a;
            let c = 1.0 - b / fields.unk14;
            fields.unk14 *= c;
            fields.unk18 *= c;
            fields.unk20 *= c;
        }
    }
    if fields.bit71_1 {
        ev.push("v4b0");
        if arg1_present && fields.bit71_2 {
            ev.push("sound_block");
        } else {
            ev.push("sound_open");
        }
    } else {
        ev.push("hit_dispatch");
    }
    if chain_present && result && !arg3_present && current_chain < chain_value {
        ev.push("chain_advance");
    }
    if !arg3_present && is_player && !weapon_flag100 {
        ev.push("weapon_wear");
    }
    if target_zeroes_damage {
        fields.unk14 = 0.0;
    }
    if !skip_dispatch {
        ev.push("apply_hit");
    }
    let _ = result;
    (fields, ev)
}

// ---- 0071e7d0: attack dispatch ------------------------------------------

/// Events of 0071e7d0.
#[derive(Clone, Debug, PartialEq)]
pub enum AttackEv {
    Queued,
    VatsCounter,
    VatsForm,
    DebugLine,
    MeleeFallback,
    Strike,
    MissSound,
    Dispatcher,
}

/// 0071e7d0: attack/action dispatch.
#[allow(clippy::too_many_arguments)]
pub fn attack_dispatch(
    queued_mode: bool,
    vats_active: bool,
    is_special_actor: bool,
    weapon_flags: Option<u32>,
    vats_counter: i32,
    vats_target_ok: bool,
    form_present: bool,
    debug_level: i32,
    enabled: bool,
    form_candidate: bool,
    other_candidate: bool,
    fallback_candidate: bool,
    candidate_rejected: bool,
    melee_result: bool,
    is_player: bool,
) -> (Vec<AttackEv>, i32) {
    let mut ev = Vec::new();
    if queued_mode {
        ev.push(AttackEv::Queued);
        return (ev, vats_counter);
    }
    let mut counter = vats_counter;
    if vats_active && is_special_actor {
        if let Some(flags) = weapon_flags {
            if flags & 2 != 0 {
                counter -= 1;
                ev.push(AttackEv::VatsCounter);
            }
        }
        if counter == vats_counter && vats_target_ok && form_present {
            ev.push(AttackEv::VatsForm);
        }
    }
    if debug_level > 1 {
        ev.push(AttackEv::DebugLine);
    }
    if !enabled {
        return (ev, counter);
    }
    let mut found = false;
    let mut candidate = false;
    if form_candidate && other_candidate {
        candidate = true;
        found = true;
    }
    if !found && fallback_candidate {
        candidate = true;
        found = true;
    }
    if !candidate && is_player {
        if melee_result {
            ev.push(AttackEv::MeleeFallback);
            return (ev, counter);
        }
    }
    if candidate && candidate_rejected {
        candidate = false;
    }
    if candidate {
        ev.push(AttackEv::Strike);
    } else {
        ev.push(AttackEv::MissSound);
        ev.push(AttackEv::Dispatcher);
    }
    (ev, counter)
}
