//! Combat detection, line-of-sight and crime/alarm reporting (00705930,
//! 007060d0, 007086f0, 00708bf0, 0070c030, 0070c3b0, 00710e20, 007111a0,
//! 0071a690). World ray casts and process queries are seams; the cone,
//! height, fraction and scoring-input computations are the trace.

use crate::wv_b28::common::Vec3;

/// 00705930: visibility test against another actor.
/// Returns (visible, result code written through the out parameter).
pub fn can_see_actor(
    force: bool,
    mode: bool,
    skip_angle_in: bool,
    other_present: bool,
    other_has_3d: bool,
    other_dead: bool,
    can_see_dead: bool,
    other_is_actor: bool,
    distance: f64,
    process_present: bool,
    process_can_see: bool,
    in_cone: bool,
    global_ac90: bool,
    cell_present: bool,
    other_is_player: bool,
    is_combat_target: bool,
    is_player: bool,
    race_present: bool,
    has_head_node: bool,
    is_first_person_kind: bool,
    eye_level_fn: f32,
    height_fn: f32,
    bound_height: f32,
    extent_factor: f32,
    world_has_collision: bool,
    ray_clear: [bool; 3],
    fractions: [f32; 3],
) -> (bool, Option<i32>, bool) {
    let mut skip_angle = skip_angle_in;
    if !other_present || !other_has_3d {
        return (false, None, skip_angle);
    }
    if other_dead && !can_see_dead && !force {
        return (false, None, skip_angle);
    }
    let actor = other_is_actor;
    if distance <= 2.0 {
        skip_angle = true;
        return (true, None, skip_angle);
    }
    if !force {
        let visible = if process_present { process_can_see } else { false };
        return (visible, None, skip_angle);
    }
    // force path
    let mut result = Some(3);
    if !(skip_angle || in_cone) {
        return (false, result, skip_angle);
    }
    if global_ac90 {
        result = Some(2);
        return (true, result, skip_angle);
    }
    if !cell_present {
        return (false, result, skip_angle);
    }
    let source = race_present && !is_player && has_head_node;
    let height = if is_first_person_kind {
        eye_level_fn
    } else if mode {
        height_fn
    } else {
        bound_height * 0.75
    };
    let _ = height;
    let _ = source;
    if !world_has_collision {
        return (false, result, skip_angle);
    }
    let extent = extent_factor * bound_height;
    let _ = extent;
    let codes = [2, 1, 0];
    let count = if (actor && other_is_player) || is_combat_target || is_player {
        3
    } else {
        1
    };
    let _ = fractions;
    for j in 0..count {
        if ray_clear[j] {
            result = Some(codes[j]);
            return (true, result, skip_angle);
        }
    }
    (false, result, skip_angle)
}

/// 007060d0: line-of-sight test to a point. Returns visibility.
pub fn can_see_point(
    ignore_cone: bool,
    in_cone: bool,
    cell_present: bool,
    has_body_part_data: bool,
    is_player: bool,
    head_present: bool,
    is_first_person_kind: bool,
    eye_level_fn: f32,
    height_fn: f32,
    bound_height: f32,
    world_has_collision: bool,
    pick_hit: bool,
    hit_point: Vec3,
    point: Vec3,
    hit_epsilon: f32,
) -> bool {
    if !ignore_cone && !in_cone {
        return false;
    }
    if !cell_present {
        return false;
    }
    let head = has_body_part_data && !is_player && head_present;
    let eye = if is_first_person_kind {
        eye_level_fn
    } else if head {
        height_fn
    } else {
        bound_height * 0.75
    };
    let _ = eye;
    if world_has_collision {
        if !pick_hit {
            return true;
        }
        if hit_point.sub(point).squared() < hit_epsilon {
            return true;
        }
    }
    false
}

/// Inputs gathered for the detection score call in 007086f0.
pub struct DetectionScore {
    pub perception: i32,
    pub sneak: i32,
    pub seen: i32,
    pub distance: f32,
    pub light: i32,
    pub invisible: bool,
    pub weight: i32,
    pub moving: bool,
    pub sneaking: bool,
    pub noisy: bool,
    pub in_water: bool,
    pub observer_state: u8,
    pub target_state: i32,
    pub sound: i32,
    pub outdoors: bool,
    pub other_target: bool,
    pub package_type: i32,
}

/// 007086f0: detection level against a target.
/// Returns (level, detected, visible out).
pub fn detection_level(
    process_present: bool,
    dist_self: f32,
    dist_target: f32,
    cached_level: Option<i32>,
    cached_detected: bool,
    cached_visible: bool,
    calculate: bool,
    node_present: bool,
    package_type9: bool,
    package_visible: bool,
    light_raw: i32,
    av50_positive: bool,
    light_setting: i32,
    can_see_result: bool,
    package_target_matches: bool,
    in_cone: bool,
    score: DetectionScore,
    score_fn_result: i32,
    combat: bool,
    is_player: bool,
    target_is_actor: bool,
    visible_in: Option<bool>,
) -> (i32, bool, Option<bool>) {
    if !process_present {
        return (0, false, visible_in);
    }
    let mut cached: i32 = 0x7fffffff;
    let mut detected = false;
    if dist_self >= 8192.0 || dist_target >= 8192.0 {
        return (-100, false, visible_in);
    }
    if let Some(level) = cached_level {
        cached = level;
        detected = cached_detected;
    }
    let mut visible_out = visible_in;
    if node_present {
        if calculate {
            let mut package_type = 0.0f32;
            if package_type9 {
                package_type = if package_visible { 1.0 } else { 2.0 };
            }
            let mut light = light_raw;
            if av50_positive {
                light *= light_setting;
                if light > 100 {
                    light = 100;
                }
            }
            let _ = light;
            let _ = package_target_matches;
            visible_out = Some(can_see_result);
            if can_see_result {
                detected = in_cone;
            } else {
                detected = false;
            }
            let _ = &score;
            cached = score_fn_result;
            if combat || is_player {
                let _result_mode = if cached > 0 { 3 } else { 0 };
                let _ = target_is_actor;
            }
        } else {
            if cached == 0x7fffffff {
                cached = -100;
            } else if cached_level.is_some() && visible_out.is_some() {
                visible_out = Some(cached_visible);
            }
        }
    } else {
        cached = -100;
    }
    (cached, detected, visible_out)
}

/// 00708bf0: whether the actor may engage the given actor.
pub fn can_engage(
    is_player: bool,
    base_present: bool,
    form_flag30: bool,
    actor_present: bool,
    guard_ok: bool,
    node_present: bool,
    child_item_present: bool,
    child_item_matches: bool,
    child_item_value: f32,
    player_sneaking: bool,
    actor_is_player: bool,
    detection_level: i32,
    item_present: bool,
    item_kind: i32,
    process_query5: bool,
    linked_form_present: bool,
    linked_is_special: bool,
    actor_form_type: i32,
    scene_obj_present: bool,
    scene_obj_flag: bool,
    linked_acce0_3: bool,
    actor_flag7210: bool,
    state_flag: bool,
    move_flags: u32,
    object_present: bool,
    object_flag: bool,
    obj_ef220: bool,
    other_present: bool,
    other_flag7210: bool,
    other_form_special: bool,
    other_form_type: i32,
    own_object_flag: bool,
    obj_type: i32,
) -> bool {
    if is_player {
        return false;
    }
    if !base_present {
        return false;
    }
    if form_flag30 {
        return false;
    }
    let _ = actor_present;
    if !guard_ok {
        return false;
    }
    if node_present && child_item_present && child_item_matches && child_item_value >= 90.0 {
        return false;
    }
    if player_sneaking && actor_is_player && detection_level <= 0 {
        return false;
    }
    if !item_present {
        return true;
    }
    match item_kind {
        6 | 13 | 14 => {
            if process_query5 {
                return true;
            }
            if !linked_form_present {
                return true;
            }
            if linked_is_special {
                return false;
            }
            if actor_form_type == 0x30 && scene_obj_present && !scene_obj_flag {
                return false;
            }
            if linked_acce0_3 {
                return false;
            }
            if actor_flag7210 {
                return false;
            }
            if !state_flag {
                return true;
            }
            false
        }
        0 | 2 => {
            if (move_flags & 15) != 0 {
                return false;
            }
            true
        }
        5 => {
            if (move_flags & 15) != 0 {
                return false;
            }
            if !object_present || object_flag {
                return true;
            }
            false
        }
        8 | 15 | 16 | 20 | 28 => false,
        12 => {
            if (move_flags & 15) != 0 {
                return false;
            }
            if !object_present || !obj_ef220 {
                return false;
            }
            if other_present {
                if other_flag7210 {
                    return false;
                }
                if other_form_special || other_form_type == 0x30 {
                    return false;
                }
            }
            if !object_present || own_object_flag {
                return true;
            }
            if obj_type == 3 {
                return false;
            }
            true
        }
        _ => true,
    }
}

/// Events of 0070c030.
#[derive(Clone, Debug, PartialEq)]
pub enum CrimeEv {
    AddKarma(i32),
    ProcessAmount(f32),
    AddXp(i32),
    CreateCrime(bool),
    RegisterCrime,
    AlarmReuse,
    SetAlarmStamp(i32),
    LowRankReaction,
    CrimeReaction(i32),
}

pub struct CrimeInput {
    pub is_player: bool,
    pub rank: i32,
    pub rank_setting: i32,
    pub item_is_actor: bool,
    pub actor_present: bool,
    pub actor_v134: bool,
    pub form_present: bool,
    pub form_type: i32,
    pub form_flag34: u32,
    pub form_class: i32,
    pub detection_level: i32,
    pub alarm_set: i32,
    pub alarm_stamp: i32,
    pub clock_day: i32,
    pub clock_major: i32,
    pub clock_minor: i32,
    pub player_flag3130: bool,
    pub low: bool,
    pub random_kind: i32,
}

/// 0070c030: report a crime (theft) witnessed by an actor.
pub fn report_crime(count: i32, value: i32, inp: &CrimeInput) -> (Vec<CrimeEv>, i32, i32) {
    let mut ev = Vec::new();
    let mut alarm_set = inp.alarm_set;
    let mut alarm_stamp = inp.alarm_stamp;
    if !inp.is_player {
        return (ev, alarm_set, alarm_stamp);
    }
    ev.push(CrimeEv::AddKarma(value));
    let mut actor = inp.actor_present;
    let mut penalty = false;
    let amount = count as f32;
    if amount > 0.0 {
        ev.push(CrimeEv::ProcessAmount(amount));
    }
    if !actor || !inp.actor_v134 {
        if inp.form_type == 8 {
            if ((inp.form_flag34 >> 1) & 1) == 0 {
                penalty = true;
            }
            actor = true;
        } else {
            if inp.form_class != 2 && inp.form_class != 4 {
                penalty = true;
            }
            actor = true;
        }
        if penalty {
            ev.push(CrimeEv::AddXp(0));
        }
    }
    if !actor {
        return (ev, alarm_set, alarm_stamp);
    }
    if inp.detection_level <= 0 {
        return (ev, alarm_set, alarm_stamp);
    }
    ev.push(CrimeEv::CreateCrime(count != 0));
    ev.push(CrimeEv::RegisterCrime);
    if alarm_set != 0 {
        if alarm_stamp > 0 && (alarm_stamp & 0x1ff) != inp.clock_day {
            alarm_set = 0;
        } else {
            ev.push(CrimeEv::AlarmReuse);
            return (ev, alarm_set, alarm_stamp);
        }
    } else if !inp.player_flag3130 {
        alarm_set = 1;
        let hi = inp.clock_major << 4;
        let mid = (inp.clock_minor | hi) << 9;
        alarm_stamp = inp.clock_day | mid;
        ev.push(CrimeEv::SetAlarmStamp(alarm_stamp));
    }
    if inp.low {
        ev.push(CrimeEv::LowRankReaction);
        return (ev, alarm_set, alarm_stamp);
    }
    ev.push(CrimeEv::CrimeReaction(inp.random_kind));
    (ev, alarm_set, alarm_stamp)
}

/// Events of 0070c3b0.
#[derive(Clone, Debug, PartialEq)]
pub enum AlarmEv {
    NotifyOnly,
    FixPackageTarget,
    AddAlarm,
    SetAlarmMode,
    RegisterAlarm,
    UseAlarmReaction,
    SetAlarmStamp(i32),
    ActorReaction,
}

/// 0070c3b0: report an alarm to the target's process.
pub fn report_alarm(
    is_player: bool,
    blocks_or_skips: bool,
    package_target_matches: bool,
    alarm_state_present: bool,
    alarm_set: bool,
    alarm_stamp: i32,
    clock_day: i32,
    clock_major: i32,
    clock_minor: i32,
) -> (Vec<AlarmEv>, bool, i32) {
    let mut ev = Vec::new();
    let mut alarm_set = alarm_set;
    let mut alarm_stamp = alarm_stamp;
    if !is_player {
        return (ev, alarm_set, alarm_stamp);
    }
    if blocks_or_skips {
        ev.push(AlarmEv::NotifyOnly);
        return (ev, alarm_set, alarm_stamp);
    }
    if !package_target_matches {
        ev.push(AlarmEv::FixPackageTarget);
    }
    if !alarm_state_present {
        ev.push(AlarmEv::AddAlarm);
    } else {
        ev.push(AlarmEv::SetAlarmMode);
    }
    ev.push(AlarmEv::RegisterAlarm);
    if alarm_set {
        let mut alert = true;
        if alarm_stamp > 0 {
            let day = alarm_stamp & 0x1ff;
            if day != clock_day {
                alert = false;
                alarm_set = false;
            }
        }
        if alert {
            ev.push(AlarmEv::UseAlarmReaction);
            return (ev, alarm_set, alarm_stamp);
        }
    } else {
        alarm_set = true;
        let major = clock_major << 4;
        let minor = clock_minor | major;
        alarm_stamp = (minor << 9) | clock_day;
        ev.push(AlarmEv::SetAlarmStamp(alarm_stamp));
    }
    ev.push(AlarmEv::ActorReaction);
    (ev, alarm_set, alarm_stamp)
}

/// One witness in the 00710e20 loop.
pub struct Witness {
    pub present: bool,
    pub flag139: bool,
    pub flag200: bool,
    pub is_self: bool,
    pub cares: bool,
    pub crime_ref_present: bool,
    pub relation_ok: bool,
}

/// Events of 00710e20.
#[derive(Clone, Debug, PartialEq)]
pub enum AttackReportEv {
    CreateCrime,
    WitnessReact(usize),
    WitnessVictim(usize),
    NoOneCared,
    CountAttack,
    CountAlarm,
}

/// 00710e20: report an attack to witnesses.
pub fn report_attack(
    attacker_is_player: bool,
    flag200: bool,
    self_flag_f10: bool,
    attacker_flag_f10: bool,
    attacker_v193: bool,
    witnesses: &[Witness],
    flag: bool,
    crime_cared: bool,
) -> Vec<AttackReportEv> {
    let mut ev = Vec::new();
    if !attacker_is_player {
        return ev;
    }
    if flag200 {
        return ev;
    }
    if self_flag_f10 && attacker_flag_f10 {
        return ev;
    }
    if attacker_v193 {
        return ev;
    }
    ev.push(AttackReportEv::CreateCrime);
    for (i, w) in witnesses.iter().enumerate() {
        if !w.present {
            break;
        }
        if !w.flag139 && !w.flag200 {
            let victim = if flag {
                w.is_self
            } else {
                w.cares
            };
            if victim {
                ev.push(AttackReportEv::WitnessVictim(i));
            } else {
                ev.push(AttackReportEv::WitnessReact(i));
            }
        }
    }
    if !crime_cared {
        ev.push(AttackReportEv::NoOneCared);
    } else if !flag {
        ev.push(AttackReportEv::CountAttack);
    } else {
        ev.push(AttackReportEv::CountAlarm);
    }
    ev
}

/// One witness in the 007111a0 loop.
pub struct MurderWitness {
    pub present: bool,
    pub disabled: bool,
    pub unconscious: bool,
    pub cares: bool,
    pub relation_ok: bool,
    pub flag107b0: bool,
    pub flag_f8: bool,
}

/// Events of 007111a0.
#[derive(Clone, Debug, PartialEq)]
pub enum MurderEv {
    CreateCrime,
    WitnessConverse(usize),
    WitnessReact(usize),
    WitnessGreet(usize),
    CountAlarms,
}

/// 007111a0: report a murder to witnesses.
pub fn report_murder(
    target_is_player: bool,
    self_flag_f10: bool,
    hit_flag_f10: bool,
    hit_ignoring: bool,
    hit_av42_full: bool,
    hit_sneaking: bool,
    witnesses: &[MurderWitness],
    crime_number: i32,
    crime_cared: i32,
) -> Vec<MurderEv> {
    let mut ev = Vec::new();
    if !target_is_player {
        return ev;
    }
    if (self_flag_f10 && hit_flag_f10) || hit_ignoring {
        return ev;
    }
    if hit_av42_full && hit_sneaking {
        return ev;
    }
    ev.push(MurderEv::CreateCrime);
    for (i, w) in witnesses.iter().enumerate() {
        if !w.present {
            break;
        }
        if !w.disabled && !w.unconscious {
            if w.cares {
                ev.push(MurderEv::WitnessConverse(i));
                if w.flag107b0 && !w.flag_f8 {
                    ev.push(MurderEv::WitnessReact(i));
                }
            } else {
                if crime_number != 0 && w.relation_ok {
                    ev.push(MurderEv::WitnessReact(i));
                } else if w.flag107b0 && !w.flag_f8 {
                    ev.push(MurderEv::WitnessReact(i));
                } else {
                    ev.push(MurderEv::WitnessGreet(i));
                }
            }
        }
    }
    if crime_cared > 0 {
        ev.push(MurderEv::CountAlarms);
    }
    ev
}

/// Events of 0071a690.
#[derive(Clone, Debug, PartialEq)]
pub enum DetectionReportEv {
    PreCheck,
    WriteEntry(i32, i32),
    ThresholdReaction,
    OwnerReport,
    SelfReport,
    SetAlarm,
    Flag281,
    CombatNotify(i32),
    ReportCrimeSelf,
    ReportAttackSelf,
}

/// 0071a690: propagate a detection event. `amount` is forwarded to the
/// combat controller at the end.
pub fn report_detection(amount: i32, inp: &DetectionReportInput) -> Vec<DetectionReportEv> {
    let mut ev = Vec::new();
    if inp.flag139 || inp.cache_flag || inp.target_is_self {
        return ev;
    }
    ev.push(DetectionReportEv::PreCheck);
    if inp.life_state == 4 && inp.package_target_is_target {
        return ev;
    }
    let mut j4 = false;
    let mut flag_b7 = false;
    if !(inp.combat_present && inp.combat_knows_target) {
        let n = inp.detection_cached;
        let x = if (n as f64) > inp.threshold { 3 } else { 0 };
        if inp.query_k == 0 {
            ev.push(DetectionReportEv::WriteEntry(n, x));
        }
        if inp.target_is_player && !(inp.combat_present && inp.combat_knows_player) {
            let v400 = inp.relation;
            if v400 == 3 || v400 == 2 {
                if inp.form_flag_big {
                    return ev;
                }
                let wf = if v400 == 3 {
                    if inp.combat_present { inp.set_a } else { inp.set_b }
                } else if inp.combat_present {
                    inp.set_c
                } else {
                    inp.set_d
                };
                if wf > 0 {
                    if inp.extra_count <= wf
                        && !inp.gate_b
                        && !inp.restrained_check
                        && !inp.package_flagged5
                    {
                        ev.push(DetectionReportEv::ThresholdReaction);
                    }
                    if inp.extra_count <= wf {
                        return ev;
                    }
                }
            }
            if inp.owner_form_present {
                ev.push(DetectionReportEv::OwnerReport);
            }
            ev.push(DetectionReportEv::SelfReport);
            j4 = true;
        }
        if !inp.target_is_player
            && inp.v193
            && !inp.combat_present
            && inp.target_is_character
            && inp.target_v222
        {
            if !j4 {
                ev.push(DetectionReportEv::SelfReport);
            }
            return ev;
        }
        if inp.query_j {
            if inp.target_is_player
                || inp.target_combat_target_is_self
                || (inp.target_friend_is_player && inp.target_combat_target_is_player)
            {
                if !inp.is_player {
                    let f2c13 = !inp.query_i && !inp.relation_flag && inp.relation_ok;
                    if !inp.combat_present && !inp.target_v193 && inp.target_is_player {
                        if !inp.combat_ctrl_present && !inp.detect_gate && !j4 {
                            if inp.unk87 && inp.extra_owner_present {
                                ev.push(DetectionReportEv::ReportCrimeSelf);
                            } else {
                                ev.push(DetectionReportEv::SelfReport);
                            }
                        } else {
                            flag_b7 = true;
                        }
                    }
                    let _ = f2c13;
                    ev.push(DetectionReportEv::SetAlarm);
                }
            }
        }
        ev.push(DetectionReportEv::Flag281);
        if inp.target_is_player {
            // base data30 flag set
        }
        if !j4 && flag_b7 && !inp.target_is_teammate {
            if inp.unk87 && inp.extra_owner_present {
                ev.push(DetectionReportEv::ReportCrimeSelf);
            } else {
                ev.push(DetectionReportEv::ReportAttackSelf);
            }
        }
    }
    if inp.combat_present {
        ev.push(DetectionReportEv::CombatNotify(amount));
    }
    ev
}

pub struct DetectionReportInput {
    pub flag139: bool,
    pub cache_flag: bool,
    pub target_is_self: bool,
    pub life_state: i32,
    pub package_target_is_target: bool,
    pub combat_present: bool,
    pub combat_knows_target: bool,
    pub combat_knows_player: bool,
    pub detection_cached: i32,
    pub threshold: f64,
    pub query_k: i32,
    pub target_is_player: bool,
    pub relation: i32,
    pub form_flag_big: bool,
    pub set_a: i32,
    pub set_b: i32,
    pub set_c: i32,
    pub set_d: i32,
    pub extra_count: i32,
    pub gate_b: bool,
    pub restrained_check: bool,
    pub package_flagged5: bool,
    pub owner_form_present: bool,
    pub v193: bool,
    pub target_is_character: bool,
    pub target_v222: bool,
    pub query_j: bool,
    pub target_combat_target_is_self: bool,
    pub target_friend_is_player: bool,
    pub target_combat_target_is_player: bool,
    pub is_player: bool,
    pub query_i: bool,
    pub relation_flag: bool,
    pub relation_ok: bool,
    pub target_v193: bool,
    pub combat_ctrl_present: bool,
    pub detect_gate: bool,
    pub unk87: bool,
    pub extra_owner_present: bool,
    pub target_is_teammate: bool,
}
