//! Batch Y drafts (250-600-line bodies).
use super::Log;

// 0x007c2d10: critical-chance computation: if field04 present and its
// sub-object (at +0x8c) virtual (0x10) true, return. If blocked check
// true, return. bonus = 0; condition = 9. If weapon present: scaled =
// weapon condition value; scaled *= 0.1 (double); scaled = ceil;
// condition = (int)scaled; if condition > 1: condition -= 1. chance =
// chance helper (field00 ? field00 + 0x9c : null, weapon or the shared
// default weapon, condition). Modifier calls: (1, field00, weapon-or-
// default, field04, &chance) and (0x24, field04, weapon-or-default,
// field00, &chance). If field54: chance += global bonus. chance *=
// global multiplier. Detection block: if field00 and field00 virtual
// (0x35c) and field04 and field04 virtual (0x100) and !field04 virtual
// (0x22c)(false) and field00 check and !field04 contains check
// (field00): detected = field04 detect (0, field00, 1, 0, 0);
// detection = field04 detection level (0, field00, &detected, false,
// 0, false, 0); if detection <= 0: chance *= *global factor pointer;
// set flag 0x400 true. roll = (random next % 1000); if roll <
// (int)chance: set flag 4 true; weapon2 = weapon or default; if
// weapon2: bonus = weapon ? (double)weapon field at 0x17c : field14 *
// global; modifier call (2, field00, weapon2, field04, &bonus); if
// bonus > 0: field14 += bonus; set flag 8 with weapon2 byte at 0x184;
// field50 = weapon2 field at 0x188.
pub struct CritState {
    pub field14: f32,
    pub field50: i32,
    pub flags: u32,
}
#[allow(clippy::too_many_arguments)]
pub fn critical_chance(
    s: &mut CritState,
    has_field04: bool,
    sub_virtual: bool,
    blocked: bool,
    has_weapon: bool,
    condition_value: f32,
    chance_base: f32,
    has_field54: bool,
    global_bonus: f32,
    global_mult: f64,
    detection_gate: bool,
    detection_level: i32,
    global_factor: f32,
    roll_next: u32,
    weapon_field17c: i32,
    global_bonus_factor: f64,
    weapon_byte184: bool,
    weapon_field188: i32,
    log: &mut Log,
) {
    if has_field04 && sub_virtual {
        return;
    }
    if blocked {
        log.rec("blocked_check()");
        return;
    }
    let mut bonus = 0.0f32;
    let mut condition = 9;
    if has_weapon {
        let mut scaled = condition_value;
        scaled = (scaled as f64 * (0.1f32 as f64)) as f32;
        scaled = scaled.ceil();
        condition = scaled as i32;
        if condition > 1 {
            condition -= 1;
        }
    }
    let mut chance = chance_base;
    log.rec("chance_helper(sub,weapon_or_default,condition)");
    let _ = condition;
    log.rec("modifier(1,f00,weapon,f04,&chance)");
    log.rec("modifier(0x24,f04,weapon,f00,&chance)");
    if has_field54 {
        chance += global_bonus;
    }
    chance = (chance as f64 * global_mult) as f32;
    if detection_gate {
        log.rec("detect(f04,0,f00,1,0,0)");
        log.rec("detection_level(f04,0,f00,&detected,false,0,false,0)");
        if detection_level <= 0 {
            chance = chance * global_factor;
            s.flags |= 0x400;
            log.rec("set_flag(0x400,true)");
        }
    }
    let roll = (roll_next % 1000) as i32;
    if roll < chance as i32 {
        s.flags |= 4;
        log.rec("set_flag(4,true)");
        // weapon2 always present in this branch per canon's fallback
        bonus = if has_weapon { weapon_field17c as f64 as f32 } else { (s.field14 as f64 * global_bonus_factor) as f32 };
        log.rec("modifier(2,f00,weapon2,f04,&bonus)");
        if bonus > 0.0 {
            s.field14 += bonus;
        }
        if weapon_byte184 {
            s.flags |= 8;
        }
        log.rec("set_flag(8,weapon_byte184)");
        s.field50 = weapon_field188;
    }
}

// 0x007c2fa0: hit outcome flags: if no target or target not actor,
// return. If target dead, return. If mult > 0: if mult >= 1 and bit10
// of flags: setting = (weapon && weapon skill > 2) ? setting A :
// setting B; mult = *setting * mult. damage = mult * damage (via a
// copy in canon). npc = source && !source is player && type == 0x2d;
// if npc: field1c = mult * field1c. field18 *= mult. count = 1; if
// info && info count > 1: count = (float)info count. threshold = 0;
// kill = false; cripple = false. If limb == 14: model = target base
// model; limb obj = model ? model limb : null; if limb obj: v = model
// value (0); if v - field20 <= 0: if target is player or limb flags &
// 0x20: flags |= 0x200 else flags |= 0x100. Else if limb != -1: body =
// target process body; if body: part = body part (limb); if part &&
// part flags & 8: threshold = part threshold; cripple = bit6 of part
// flags; kill = cripple && threshold >= 100; av = part av byte; hp =
// target actor value (av); if hp > 0 && hp - field20 <= 0: flags |=
// 0x80. health = target actor value (16); if health - damage * count
// <= 0: flags |= 0x10; if limb != -1: out1 = false; out2 = kill; if
// !out2: w = weapon ? weapon : (type == 0x2d ? default weapon : null);
// cripple helper (target, w, threshold, 0, 0, cripple, &out1, &out2);
// if out1: flags |= 0x20. If out2: flags |= 0x40.
pub struct HitOutcome {
    pub mult: f32,
    pub damage: f32,
    pub field18: f32,
    pub field1c: f32,
    pub field20: f32,
    pub flags: u32,
    pub ty: i32,
    pub limb: i32,
}
#[allow(clippy::too_many_arguments)]
pub fn hit_outcome(
    s: &mut HitOutcome,
    has_target: bool,
    target_is_actor: bool,
    target_dead: bool,
    weapon_skill: Option<i32>,
    setting_a: f32,
    setting_b: f32,
    has_source: bool,
    source_is_player: bool,
    info_count: i32,
    model_value: Option<f32>,
    limb_flags: u32,
    target_is_player: bool,
    part: Option<(u32, i32, i8)>,
    part_hp: f32,
    health: f32,
    cripple_out: (bool, bool),
    log: &mut Log,
) {
    if !has_target || !target_is_actor {
        return;
    }
    if target_dead {
        return;
    }
    if s.mult > 0.0 {
        if s.mult >= 1.0 && ((s.flags >> 10) & 1) == 1 {
            let setting = if weapon_skill.map(|sk| sk > 2).unwrap_or(false) { setting_a } else { setting_b };
            s.mult = setting * s.mult;
        }
        s.damage = s.mult * s.damage;
        let npc = has_source && !source_is_player && s.ty == 0x2d;
        if npc {
            s.field1c = s.mult * s.field1c;
        }
        s.field18 *= s.mult;
    }
    let mut count = 1.0f32;
    if info_count > 1 {
        count = info_count as f32;
    }
    let mut threshold = 0;
    let mut kill = false;
    let mut cripple_flag = false;
    if s.limb == 14 {
        if let Some(v) = model_value {
            if v - s.field20 <= 0.0 {
                if target_is_player || (limb_flags & 0x20) != 0 {
                    s.flags |= 0x200;
                } else {
                    s.flags |= 0x100;
                }
            }
        }
    } else if s.limb != -1 {
        if let Some((pflags, pthreshold, _av)) = part {
            if (pflags & 8) != 0 {
                threshold = pthreshold;
                cripple_flag = ((pflags >> 6) & 1) == 1;
                kill = cripple_flag && threshold >= 100;
                if part_hp > 0.0 && part_hp - s.field20 <= 0.0 {
                    s.flags |= 0x80;
                }
            }
        }
    }
    if health - s.damage * count <= 0.0 {
        s.flags |= 0x10;
        if s.limb != -1 {
            let (mut out1, mut out2) = (false, kill);
            if !out2 {
                log.rec("cripple_helper(target,w,threshold,0,0,cripple,&out1,&out2)");
                out1 = cripple_out.0;
                out2 = cripple_out.1;
                if out1 {
                    s.flags |= 0x20;
                }
            }
            if out2 {
                s.flags |= 0x40;
            }
        }
    }
}

// 0x007c32d0: hit-data setup (free function): null state returns.
// state fields 00/04 = a/b. If actor and actor virtual (0x220): state
// weapon = actor weapon field; state field34 = 1; process = actor
// process; if process and process virtual (0x100): process again; if
// process current weapon == state weapon: inner = process inner;
// leaf = inner ? inner virtual (0x148) : null; m = leaf ? leaf value
// (1) : 1; state field34 = m. state actor field = actor; state field14
// = f; if state weapon: modifier call (0, a, weapon, b, &field14).
// state field18 = field14; call damage sibling (1); call crit sibling;
// call outcome sibling.
pub struct HitSetup {
    pub field00: i32,
    pub field04: i32,
    pub has_weapon: bool,
    pub field34: f32,
    pub field14: f32,
    pub field18: f32,
}
pub fn hit_setup(
    s: &mut HitSetup,
    a: i32,
    b: i32,
    has_actor: bool,
    actor_virtual: bool,
    process_matches: bool,
    leaf_value: Option<f32>,
    f: f32,
    log: &mut Log,
) {
    s.field00 = a;
    s.field04 = b;
    if has_actor && actor_virtual {
        s.has_weapon = true;
        s.field34 = 1.0;
        if process_matches {
            s.field34 = leaf_value.unwrap_or(1.0);
        }
    }
    s.field14 = f;
    if s.has_weapon {
        log.rec("modifier(0,a,weapon,b,&f14)");
    }
    s.field18 = s.field14;
    log.rec("damage_sibling(1)");
    log.rec("crit_sibling()");
    log.rec("outcome_sibling()");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crit_roll() {
        let mut log = Log::default();
        let mut s = CritState { field14: 10.0, field50: 0, flags: 0 };
        critical_chance(&mut s, false, false, false, true, 25.0, 500.0, false, 0.0, 1.0, false, 1, 1.0, 42, 5, 1.0, true, 77, &mut log);
        assert!((s.flags & 4) != 0);
        assert_eq!(s.field14, 15.0);
        assert_eq!(s.field50, 77);
    }

    #[test]
    fn outcome_kill_flag() {
        let mut log = Log::default();
        let mut s = HitOutcome { mult: 1.0, damage: 10.0, field18: 1.0, field1c: 1.0, field20: 0.0, flags: 0, ty: 0, limb: -1 };
        hit_outcome(&mut s, true, true, false, None, 1.0, 1.0, false, false, 1, None, 0, false, None, 0.0, 5.0, (false, false), &mut log);
        assert!((s.flags & 0x10) != 0);
    }

    #[test]
    fn setup_chain() {
        let mut log = Log::default();
        let mut s = HitSetup { field00: 0, field04: 0, has_weapon: false, field34: 0.0, field14: 0.0, field18: 0.0 };
        hit_setup(&mut s, 1, 2, true, true, true, Some(0.5), 3.0, &mut log);
        assert_eq!(s.field34, 0.5);
        assert_eq!(s.field18, 3.0);
        assert_eq!(log.0.len(), 4);
    }
}

// 0x007c3f00: build hit data (free function): null data returns. data
// actor/target stored. data weapon = (ref && ref base form type ==
// 40) ? ref base : null. data condition = ref ? ref value (true) : 1.
// scale = extra ? extra.active : true; if extra && !extra.active &&
// (!weapon || weapon special): scale = true. animation = actor anim;
// group = animation group; kind = group-kind helper (group). If scale:
// if weapon: mult = 1; data kind = weapon kind; if !actor creature &&
// !actor check: mult = apply ? skill helper (actor value (kind),
// kind) : 1; data damage = ref damage (&actor values, mult, false);
// if extra && extra count > 1 && data count-mult virtual: damage *=
// extra count; if extra && weapon special && weapon automatic:
// damage *= *global setting (double). Else if actor creature: damage
// = (float) actor creature damage. Else: unarmed helper (&actor
// values, target ? target flag : false, &damage, &secondary); data
// kind = 45; mult = apply ? skill helper (actor value (45), kind) :
// 1; if !actor check: data mult sibling (mult). damage *= actor scale.
// If actor special && weapon && !weapon melee: data special = special
// helper (weapon). Modifier call (0, actor, weapon or default weapon,
// target, &damage). Crit sibling; damage sibling (false). Call data
// sibling (0). If scale: outcome sibling.
pub struct HitBuild {
    pub has_weapon: bool,
    pub condition: f32,
    pub kind: i32,
    pub damage: f32,
    pub special: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn hit_build(
    has_data: bool,
    ref_form_type: Option<i32>,
    ref_value: f32,
    extra: Option<(bool, i32)>,
    weapon_special: bool,
    weapon_automatic: bool,
    weapon_melee: bool,
    weapon_kind_value: i32,
    actor_creature: bool,
    actor_check: bool,
    apply: bool,
    skill_mult: f32,
    ref_damage: f32,
    count_mult_virtual: bool,
    auto_setting: f64,
    creature_damage: i32,
    unarmed_damage: f32,
    actor_scale: f32,
    actor_special: bool,
    special_value: f32,
    log: &mut Log,
) -> Option<HitBuild> {
    if !has_data {
        return None;
    }
    let has_weapon = ref_form_type == Some(40);
    let condition = if ref_form_type.is_some() { ref_value } else { 1.0 };
    let mut scale = extra.map(|e| e.0).unwrap_or(true);
    if let Some((active, _)) = extra {
        if !active && (!has_weapon || weapon_special) {
            scale = true;
        }
    }
    log.rec("anim_group_kind()");
    let mut kind = 0;
    let mut damage = 0.0f32;
    let mut special = 0.0;
    if scale {
        if has_weapon {
            kind = weapon_kind_value;
            log.rec("weapon_kind()");
            let mult = if !actor_creature && !actor_check {
                if apply { skill_mult } else { 1.0 }
            } else {
                1.0
            };
            let _ = mult; // mult is an argument of the seam damage helper
            damage = ref_damage;
            if let Some((_, count)) = extra {
                if count > 1 && count_mult_virtual {
                    damage *= count as f32;
                }
            }
            if extra.is_some() && weapon_special && weapon_automatic {
                damage = (damage as f64 * auto_setting) as f32;
            }
        } else if actor_creature {
            damage = creature_damage as f32;
        } else {
            damage = unarmed_damage;
            kind = 45;
            log.rec("unarmed_helper(&values,target_flag,&damage,&secondary)");
            if !actor_check {
                log.rec("mult_sibling(mult)");
            }
        }
        damage *= actor_scale;
        if actor_special && has_weapon && !weapon_melee {
            special = special_value;
            log.rec("special_helper(weapon)");
        }
        log.rec("modifier(0,actor,weapon_or_default,target,&damage)");
        log.rec("crit_sibling()");
        log.rec("damage_sibling(false)");
    }
    log.rec("data_sibling(0)");
    if scale {
        log.rec("outcome_sibling()");
    }
    Some(HitBuild { has_weapon, condition, kind, damage, special })
}
