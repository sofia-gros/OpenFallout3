//! Batch U drafts.
use super::Log;

// 0x007d2e90: planar offset length: if the target getter returns
// non-null and (target flags query & 15) != 0: vector = zero point;
// target offset virtual (&vector); return sqrt(vector.y^2 + vector.x^2)
// (canon sums y^2 + x^2 in that order). Else return 0.
pub fn planar_offset_length(has_target: bool, target_flags: u32, vector: [f32; 3], log: &mut Log) -> f32 {
    if has_target && (target_flags & 15) != 0 {
        log.rec("target_offset_virtual(&vector)");
        return (vector[1] * vector[1] + vector[0] * vector[0]).sqrt();
    }
    0.0
}

// 0x007d3970: melee debug text: attacker = getter; move flags =
// attacker movement flags. Timer string starts empty. Maneuver state:
// 2: direction word by flags (bit0 " FORWARD ", bit1 " BACKWARD ",
// bit2 " LEFT ", bit3 " RIGHT ", else "") then format "%s %.2f/%.2f"
// (dir, maneuver elapsed, maneuver target); 1: format "%.2f/%.2f";
// default: empty. Print "Maneuver: %s %s" (maneuver name, timer string).
// Combat state: 2: format melee timer "%.2f/%.2f"; 0: attack word by
// current attack (0x1a LEFT, 0x20 RIGHT, 0x5c NORMAL POWER, 0x5d
// FORWARD POWER, 0x5e BACK POWER, 0x5f LEFT POWER, 0x60 RIGHT POWER,
// else "") copied into the string; default empty. If the unreachable
// timer target != 0: print "Target Unreachable Timer: %.2f/%.2f". Print
// "Melee: %s %s" (combat state name, timer string). If restricted moves
// != 0 and attacker not pathing: print "Movement Restrictions: L:%s
// R:%s F:%s B:%s" with each letter Y when the corresponding CanMove bit
// is set — canon computes them as (~(moves >> n)) & 1 with n = 2 (L), 3
// (R), 0 (F), 1 (B) through unsigned-char truncation. If restrictions
// reset flag: print "Reset Movement restrictions". Elapsed times are
// combat time minus each timer's start.
pub struct MeleeDebug {
    pub maneuver_state: i32,
    pub combat_state: i32,
    pub current_attack: i32,
    pub move_flags: u16,
    pub maneuver: (f32, f32),
    pub melee: (f32, f32),
    pub unreachable: (f32, f32),
    pub restricted: u16,
    pub reset_flag: bool,
    pub is_pathing: bool,
}
pub fn melee_debug_text(d: &MeleeDebug, combat_time: f32, names: (&str, &str), log: &mut Log) -> Vec<String> {
    let mut lines = Vec::new();
    let elapsed = |t: (f32, f32)| (combat_time - t.0, t.1);
    let mut timer_string = String::new();
    match d.maneuver_state {
        2 => {
            let dir = if d.move_flags & 1 != 0 {
                " FORWARD "
            } else if d.move_flags & 2 != 0 {
                " BACKWARD "
            } else if d.move_flags & 4 != 0 {
                " LEFT "
            } else if d.move_flags & 8 != 0 {
                " RIGHT "
            } else {
                ""
            };
            let (e, t) = elapsed(d.maneuver);
            timer_string = format!("{} {:.2}/{:.2}", dir, e, t);
        }
        1 => {
            let (e, t) = elapsed(d.maneuver);
            timer_string = format!("{:.2}/{:.2}", e, t);
        }
        _ => {}
    }
    lines.push(format!("Maneuver: {} {}", names.0, timer_string));
    match d.combat_state {
        2 => {
            let (e, t) = elapsed(d.melee);
            timer_string = format!("{:.2}/{:.2}", e, t);
        }
        0 => {
            timer_string = match d.current_attack {
                0x1a => "LEFT",
                0x20 => "RIGHT",
                0x5c => "NORMAL POWER",
                0x5d => "FORWARD POWER",
                0x5e => "BACK POWER",
                0x5f => "LEFT POWER",
                0x60 => "RIGHT POWER",
                _ => "",
            }
            .to_string();
        }
        _ => timer_string = String::new(),
    }
    if d.unreachable.1 != 0.0 {
        let (e, t) = elapsed(d.unreachable);
        lines.push(format!("Target Unreachable Timer: {:.2}/{:.2}", e, t));
    }
    lines.push(format!("Melee: {} {}", names.1, timer_string));
    if d.restricted != 0 && !d.is_pathing {
        let can = |n: u32| ((!(d.restricted >> n)) & 1) == 1;
        lines.push(format!(
            "Movement Restrictions: L:{} R:{} F:{} B:{}",
            if can(2) { "Y" } else { "N" },
            if can(3) { "Y" } else { "N" },
            if can(0) { "Y" } else { "N" },
            if can(1) { "Y" } else { "N" }
        ));
    }
    if d.reset_flag {
        lines.push("Reset Movement restrictions".to_string());
    }
    for line in &lines {
        log.rec("debug_line");
    }
    lines
}

// 0x007d5510: dodge state update: state != 2 returns. If combat time -
// reaction start > reaction end: call sibling reset; if attacker
// pathing check true, return; options flag byte = 1; return. attacker =
// getter A; target = getter B; move = attacker flags (call 1); if
// (attacker flags (call 2) & 0xf) == 0: reset sibling; return. Call the
// fail-check sibling. target_stage = target ? target stage query : -1.
// If target_stage == 2 and stage == 2: field18 = 2; stage = 3; call the
// stage sibling. If options allow (move as u16): call the finish
// sibling; if the global byte set: print "%.20s has run out of room to
// dodge." with the attacker name; call reset; return. a = sibling value
// A; b = sibling value B. If (move & 4) or (move & 8): if a > b: if the
// check sibling (a, b, 0): if duration timer expired: finish sibling;
// call sibling 4ba0; return. Else attacker set flags (move | 1). Else
// if a < limit global and (move & 1): attacker set flags (move & !1).
// Else if (move & 1): if a <= limit and duration expired: finish; reset;
// return. If target_stage == 2: roll = (random % 100) as float; if
// (move & 0x100) and context check false and roll > chance global:
// attacker set flags ((move | 0x200) & !0x100). Else if (move & 0x200):
// attacker set flags ((move | 0x100) & !0x200). Manager call (context,
// 2, 0, 0).
#[allow(clippy::too_many_arguments)]
pub fn dodge_update(
    state: i32,
    stage: &mut i32,
    field18: &mut i32,
    combat_time: f32,
    reaction: (f32, f32),
    attacker_pathing: bool,
    move_flags: i32,
    target_stage: i32,
    options_allow: bool,
    global_byte: bool,
    value_a: f32,
    value_b: f32,
    limit: f32,
    check_ok: bool,
    duration_expired: bool,
    random_roll: u32,
    chance: f32,
    ctx_check: bool,
    opts_flag: &mut u8,
    log: &mut Log,
) {
    if state != 2 {
        return;
    }
    if combat_time - reaction.0 > reaction.1 {
        log.rec("reset_sibling()");
        if attacker_pathing {
            return;
        }
        *opts_flag = 1;
        return;
    }
    let move_mode = move_flags;
    if (move_flags & 0xf) == 0 {
        log.rec("reset_sibling()");
        return;
    }
    log.rec("fail_check_sibling()");
    if target_stage == 2 && *stage == 2 {
        *field18 = 2;
        *stage = 3;
        log.rec("stage_sibling()");
    }
    if options_allow {
        log.rec("finish_sibling()");
        if global_byte {
            log.rec("print(run_out_of_room)");
        }
        log.rec("reset_sibling()");
        return;
    }
    if (move_mode & 4) != 0 || (move_mode & 8) != 0 {
        if value_a > value_b {
            if check_ok {
                log.rec("check_sibling(a,b,0)");
                if duration_expired {
                    log.rec("finish_sibling()");
                    log.rec("sibling_4ba0()");
                    return;
                }
            } else {
                log.rec("check_sibling(a,b,0)");
                log.rec("attacker_set_flags(move|1)");
            }
        } else if value_a < limit && (move_mode & 1) != 0 {
            log.rec("attacker_set_flags(move&!1)");
        }
    } else if (move_mode & 1) != 0 {
        if value_a <= limit && duration_expired {
            log.rec("finish_sibling()");
            log.rec("reset_sibling()");
            return;
        }
    }
    if target_stage == 2 {
        let roll = (random_roll % 100) as f32;
        if (move_mode & 0x100) != 0 && !ctx_check && roll > chance {
            log.rec("attacker_set_flags((move|0x200)&!0x100)");
        }
    } else if (move_mode & 0x200) != 0 {
        log.rec("attacker_set_flags((move|0x100)&!0x200)");
    }
    log.rec("manager_call(ctx,2,0,0)");
}

// 0x007d5d50: approach setup: set state 3 (the setter: if state != 3:
// if mode == 4 or state == 4: data noise call; if context not pathing:
// flagged = 1; then state = 3). context = getter A; actor = getter B;
// call flag sibling (1); current = getter A again; if stored distance <
// 0: value = data field at 0xf0; stored = distance helper (current,
// value). distance = stored; compute point into pos via the point
// helper (context, actor, actor virtual position id, distance); call
// the position sibling (&pos); call the next sibling.
pub struct ApproachState {
    pub state: i32,
    pub flagged: u8,
    pub distance: f32,
}
pub fn approach_setup(
    s: &mut ApproachState,
    ctx_pathing: bool,
    data_value: i32,
    distance_result: f32,
    log: &mut Log,
) {
    // SetState(3)
    if s.state != 3 {
        if s.state == 4 {
            log.rec("data_noise()");
        }
        if !ctx_pathing {
            s.flagged = 1;
        }
    }
    s.state = 3;
    log.rec("set_state(3)");
    log.rec("flag_sibling(1)");
    if s.distance < 0.0 {
        let _ = data_value;
        s.distance = distance_result;
        log.rec("distance_helper(current,data_f0)");
    }
    log.rec("point_helper(ctx,actor,actor_v1f4,dist)");
    log.rec("position_sibling(&pos)");
    log.rec("next_sibling()");
}

// 0x007d61b0: melee state dispatch: active state != 0 returns. source =
// getter A; destination = getter B; if destination range < 0:
// destination range = distance helper (getter A, getter B, 0) — both
// getters called again. remaining = destination range. current =
// getter A; if current range < 0: owner = this.actor; context =
// owner.path context; current range = range helper (current, context).
// range = current range. getter A called (discarded). reached = range
// + shared double constant. If remaining <= reached and actor check A
// false and the reach helper (source, destination, 0) true: call
// sibling 4ba0; return. If actor check B true or pending state == 1:
// call sibling 3200; return. getter A called (discarded). If remaining
// >= reached: if remaining - range > global limit or the range sibling
// check true: call 4ba0; return; call sibling 5d50; return. Call
// sibling 4730.
pub struct MeleeRanges {
    pub destination_range: f32,
    pub current_range: f32,
}
pub fn melee_dispatch(
    active_state: u32,
    ranges: &mut MeleeRanges,
    dest_result: f32,
    current_result: f32,
    shared_const: f64,
    actor_check_a: bool,
    reach_ok: bool,
    actor_check_b: bool,
    pending_state: u32,
    global_limit: f32,
    range_check: bool,
    log: &mut Log,
) {
    if active_state != 0 {
        return;
    }
    if ranges.destination_range < 0.0 {
        ranges.destination_range = dest_result;
        log.rec("distance_helper(a,b,0)");
    }
    let remaining = ranges.destination_range;
    if ranges.current_range < 0.0 {
        ranges.current_range = current_result;
        log.rec("range_helper(current,ctx)");
    }
    let range = ranges.current_range;
    let reached = range as f64 + shared_const;
    if (remaining as f64) <= reached && !actor_check_a && reach_ok {
        log.rec("sibling_4ba0()");
        return;
    }
    if actor_check_b || pending_state == 1 {
        log.rec("sibling_3200()");
        return;
    }
    if (remaining as f64) >= reached {
        if remaining - range > global_limit || range_check {
            log.rec("sibling_4ba0()");
            return;
        }
        log.rec("sibling_5d50()");
        return;
    }
    log.rec("sibling_4730()");
}

// 0x007d6300: combat tick dispatch: ctx = getter A; actor = getter B;
// field 5c = global sentinel value; sub-object init (owner); call the
// stage sibling. If state 3 or 4: if ctx check A true and ctx check B
// false: if wait == 0: start = combat time; wait = shared constant;
// else if combat time - start > wait: owner process flags |= 2; call
// the process point setter (actor position out-param); text pointer =
// the canon string; field8 = 1. Else if ctx check B true: wait = 0.
// Else (state not 3/4): wait = 0. Switch state: 0 -> sibling 61b0; 2 ->
// sibling 5510; 1 -> sibling 5780; 3 -> sibling 5b00; 4 -> sibling
// 5e20. done = false; if field14 == 3 and state != 3: done = !(range -
// dist < ctx float * global a * global double) where range/dist are
// the caching getters. If !done: result = helper (actor, 2); call the
// apply sibling (result, 4); else call the finish sibling.
pub struct TickState {
    pub state: i32,
    pub field14: i32,
    pub wait: f32,
    pub start: f32,
    pub field_5c: f32,
    pub field8: i32,
    pub range_cache: f32,
    pub dist_cache: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn combat_tick(
    s: &mut TickState,
    sentinel: f32,
    ctx_check_a: bool,
    ctx_check_b: bool,
    combat_time: f32,
    wait_const: f32,
    range_result: f32,
    dist_result: f32,
    ctx_float: f32,
    global_a: f32,
    global_double: f64,
    proc_flags: &mut u32,
    log: &mut Log,
) {
    s.field_5c = sentinel;
    log.rec("sub_init(owner)");
    log.rec("stage_sibling()");
    if s.state == 3 || s.state == 4 {
        if ctx_check_a && !ctx_check_b {
            if s.wait == 0.0 {
                s.start = combat_time;
                s.wait = wait_const;
            } else if combat_time - s.start > s.wait {
                *proc_flags |= 2;
                log.rec("process_set_point(actor_pos)");
                log.rec("text_ptr_set()");
                s.field8 = 1;
            }
        } else if ctx_check_b {
            s.wait = 0.0;
        }
    } else {
        s.wait = 0.0;
    }
    match s.state {
        0 => log.rec("sibling_61b0()"),
        2 => log.rec("sibling_5510()"),
        1 => log.rec("sibling_5780()"),
        3 => log.rec("sibling_5b00()"),
        4 => log.rec("sibling_5e20()"),
        _ => {}
    }
    let mut done = false;
    if s.field14 == 3 && s.state != 3 {
        if s.range_cache < 0.0 {
            s.range_cache = range_result;
        }
        if s.dist_cache < 0.0 {
            s.dist_cache = dist_result;
        }
        done = !(((s.range_cache - s.dist_cache) as f64) < (ctx_float as f64 * global_a as f64 * global_double));
    }
    if !done {
        log.rec("helper(actor,2)");
        log.rec("apply_sibling(result,4)");
    } else {
        log.rec("finish_sibling()");
    }
}

// 0x007d74e0: ranged debug text: attacker = getter A. State switch:
// 0: "IDLE". 1: "FIRING"; if firing running: "Firing Timer: %.02f/
// %.02f"; if target getter non-null: "Target location: %.02f, %.02f,
// %.02f" (targeted point); if fire delay not expired: "Firing Delay
// Timer: ...". 2: "COOLDOWN" + "Cooldown Timer: ...". 3:
// "SUPPRESSIVE_FIRE" + "Suppression location: ..." + "Suppressive Fire
// Timer: ..." + the fire-delay line if not expired. After: if blocked
// running: "Explosive Projectile Blocked Timer: ...". weapon =
// controller weapon; if targeted point != zero point and weapon and
// firing arc > 0: compute rotation to the point; heading = attacker
// heading sibling; rot.z = the wrap helper (rot.z); delta = |angle
// difference helper (heading, rot.z, &direction)| as double-to-float;
// firing arc = weapon arc; if attacker not pathing: arc *= global
// factor; print "Weapon firing arc: ( %.2f/%.2f ) degrees
// (Stationary)" with (delta * 2 * 57.2957763671875, arc); else the
// "(Moving)" line.
pub struct RangedDebug {
    pub state: u32,
    pub targeted: [f32; 3],
    pub firing: (f32, f32, f32),
    pub cooldown: (f32, f32),
    pub suppression: (f32, f32),
    pub fire_delay: (f32, f32, f32),
    pub blocked: (f32, f32),
    pub has_target: bool,
    pub has_weapon: bool,
    pub firing_arc: f32,
    pub attacker_pathing: bool,
}
pub fn ranged_debug_text(d: &RangedDebug, combat_time: f32, delta: f32, stationary_factor: f32, log: &mut Log) -> Vec<String> {
    let mut lines = Vec::new();
    let el = |t: (f32, f32)| (combat_time - t.0, t.1);
    match d.state {
        0 => lines.push("IDLE".to_string()),
        1 => {
            lines.push("FIRING".to_string());
            if d.firing.1 != 0.0 {
                lines.push(format!("Firing Timer: {:.2}/{:.2}", combat_time - d.firing.0, d.firing.1));
            }
            if d.has_target {
                lines.push(format!("Target location: {:.2}, {:.2}, {:.2}", d.targeted[0], d.targeted[1], d.targeted[2]));
            }
            if !(combat_time - d.fire_delay.0 > d.fire_delay.1) {
                lines.push(format!("Firing Delay Timer: {:.2}/{:.2}", combat_time - d.fire_delay.0, d.fire_delay.1));
            }
        }
        2 => {
            lines.push("COOLDOWN".to_string());
            let (e, t) = el(d.cooldown);
            lines.push(format!("Cooldown Timer: {:.2}/{:.2}", e, t));
        }
        3 => {
            lines.push("SUPPRESSIVE_FIRE".to_string());
            lines.push(format!("Suppression location: {:.2}, {:.2}, {:.2}", d.targeted[0], d.targeted[1], d.targeted[2]));
            let (e, t) = el(d.suppression);
            lines.push(format!("Suppressive Fire Timer: {:.2}/{:.2}", e, t));
            if !(combat_time - d.fire_delay.0 > d.fire_delay.1) {
                lines.push(format!("Firing Delay Timer: {:.2}/{:.2}", combat_time - d.fire_delay.0, d.fire_delay.1));
            }
        }
        _ => {}
    }
    if d.blocked.1 != 0.0 {
        let (e, t) = el(d.blocked);
        lines.push(format!("Explosive Projectile Blocked Timer: {:.2}/{:.2}", e, t));
    }
    if d.targeted != [0.0; 3] && d.has_weapon && d.firing_arc > 0.0 {
        log.rec("rotation_to_point()");
        log.rec("attacker_heading()");
        let mut arc = d.firing_arc;
        let degrees = delta as f64 * 2.0 * 57.2957763671875;
        if !d.attacker_pathing {
            arc *= stationary_factor;
            lines.push(format!("Weapon firing arc: ( {:.2}/{:.2} ) degrees (Stationary)", degrees, arc));
        } else {
            lines.push(format!("Weapon firing arc: ( {:.2}/{:.2} ) degrees (Moving)", degrees, arc));
        }
    }
    for line in &lines {
        log.rec("debug_line");
    }
    lines
}

// 0x007d88a0: far check: combat = this.combat; if !combat.active
// return false. a = combat.actor position; b = combat.target position
// (this.combat read again in canon); lenSq = (a - b) squared length;
// if lenSq < 65536 return false; return true.
pub fn far_check(active: bool, a: [f32; 3], b: [f32; 3]) -> bool {
    if !active {
        return false;
    }
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let len_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if len_sq < 65536.0 {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planar_len() {
        let mut log = Log::default();
        assert_eq!(planar_offset_length(true, 1, [3.0, 4.0, 9.0], &mut log), 5.0);
        assert_eq!(planar_offset_length(true, 0, [3.0, 4.0, 9.0], &mut log), 0.0);
    }

    #[test]
    fn melee_lines() {
        let mut log = Log::default();
        let d = MeleeDebug {
            maneuver_state: 2, combat_state: 0, current_attack: 0x1a, move_flags: 1,
            maneuver: (0.0, 2.0), melee: (0.0, 1.0), unreachable: (0.0, 0.0),
            restricted: 0, reset_flag: true, is_pathing: false,
        };
        let lines = melee_debug_text(&d, 1.0, ("M1", "C1"), &mut log);
        assert_eq!(lines[0], "Maneuver: M1  FORWARD  1.00/2.00");
        assert_eq!(lines[1], "Melee: C1 LEFT");
        assert_eq!(lines[2], "Reset Movement restrictions");
    }

    #[test]
    fn far_boundary() {
        assert!(!far_check(true, [0.0; 3], [255.0, 0.0, 0.0]));
        assert!(far_check(true, [0.0; 3], [256.0, 0.0, 0.0]));
        assert!(!far_check(false, [0.0; 3], [9999.0, 0.0, 0.0]));
    }

    #[test]
    fn tick_done_branch() {
        let mut log = Log::default();
        let mut s = TickState { state: 0, field14: 3, wait: 0.0, start: 0.0, field_5c: 0.0, field8: 0, range_cache: 100.0, dist_cache: 0.0 };
        let mut flags = 0u32;
        combat_tick(&mut s, -1.0, false, false, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, &mut flags, &mut log);
        assert!(log.0.iter().any(|t| *t == "finish_sibling()"));
    }
}
