//! Batch AE drafts (250-600-line bodies).
use crate::Log;

// 0x007d00e0: melee command setup (cmd): if cmd is melee: if the
// camera actor equals the alt actor or the command is valid: if cmd
// target present: distance: if special attack: distance = global
// const; if the alt actor value != 1: alt set value (1); alt refresh;
// global update call. Else: distance = range helper (camera actor,
// camera weapon); if no weapon: distance *= global A; else if weapon
// type <= 2: distance *= global B. If camera == alt: camera set
// position (player position). If the destination helper (camera,
// target, distance, &destination): camera set destination
// (&destination); camera set target (target). Else: camera set
// destination (target position); set target (target). Camera node
// update call. idle = idle manager lookup (camera, target); if idle
// and idle group != 4: print the bad-attack message (canon text with
// the idle editor id); idle = null.
pub struct MeleeCmdState {
    pub idle_bad: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn melee_command_setup(
    s: &mut MeleeCmdState,
    is_melee: bool,
    camera_is_alt: bool,
    valid_command: bool,
    has_target: bool,
    special_attack: bool,
    special_const: f32,
    alt_value: f32,
    range_value: f32,
    has_weapon: bool,
    weapon_type: i32,
    global_a: f32,
    global_b: f32,
    destination_ok: bool,
    idle_group: Option<i32>,
    log: &mut Log,
) -> Option<f32> {
    if !is_melee {
        return None;
    }
    let mut distance = None;
    if camera_is_alt || valid_command {
        if has_target {
            let d = if special_attack {
                if alt_value != 1.0 {
                    log.rec("alt_set_value(1)");
                    log.rec("alt_refresh()");
                    log.rec("global_update()");
                }
                special_const
            } else {
                let mut d = range_value;
                if !has_weapon {
                    d *= global_a;
                } else if weapon_type <= 2 {
                    d *= global_b;
                }
                d
            };
            distance = Some(d);
            if camera_is_alt {
                log.rec("camera_set_position(player_pos)");
            }
            if destination_ok {
                log.rec("destination_helper(camera,target,dist,&dest)");
                log.rec("camera_set_destination(&dest)");
            } else {
                log.rec("camera_set_destination(target_pos)");
            }
            log.rec("camera_set_target(target)");
            log.rec("camera_node_update()");
        }
    }
    log.rec("idle_lookup(camera,target)");
    if let Some(group) = idle_group {
        if group != 4 {
            log.rec("print(bad_vats_melee)");
            s.idle_bad = true;
        }
    }
    distance
}

// 0x007d02e0: queue state advance (item): cur = item or own item. If
// cur and cur field0 <= 2: res = manager lookup; if the global state
// nonzero, return. f = res form; if f: if (id-check (f id) and !item
// field8) or (info-check (f info field) and res field >= 1) or (item
// target and target virtual (0)): global = 2. Else global = 2. If
// global == 2 and own field18 == 0: while global > queue field38 and
// the advance helper true: (spin). Return. If field1c != 0 and global
// == 0: global = 1. If field1c == 0: if field20 == field1c (0): if
// global == 1: global = 2; return. If field1c == 0 or (field20 != 0
// and (queue null or queue field38 == 2)): global = 2; return. d =
// item target position - field1c position; dist = sqrt(squared
// length); bound via target bound virtual; if dist < bound radius +
// global const: global = 2; return. If !field20: return. d = target
// position - field20 position; r = bound radius (double); n = *global
// int pointer helper; if 2d length (d) < r + n: global = 2.
#[allow(clippy::too_many_arguments)]
pub fn queue_state_advance(
    global: &mut i32,
    has_cur: bool,
    cur_field0: i32,
    has_form: bool,
    cond_a: bool,
    cond_b: bool,
    cond_c: bool,
    field18: f32,
    queue_field38: i32,
    advance_results: &[bool],
    field1c: bool,
    field20: bool,
    has_queue: bool,
    dist1: f32,
    bound1: f32,
    global_const: f32,
    len2d: f32,
    bound2: f64,
    global_int: i32,
    log: &mut Log,
) {
    if has_cur && cur_field0 <= 2 {
        log.rec("manager_lookup()");
        if *global != 0 {
            return;
        }
        if has_form {
            if cond_a || cond_b || cond_c {
                *global = 2;
            }
        } else {
            *global = 2;
        }
        if *global == 2 && field18 == 0.0 {
            let mut i = 0;
            while *global > queue_field38 && advance_results.get(i).copied().unwrap_or(false) {
                log.rec("advance_helper()");
                i += 1;
            }
        }
        return;
    }
    if field1c && *global == 0 {
        *global = 1;
    }
    if !field1c {
        if !field20 {
            if *global == 1 {
                *global = 2;
            }
            return;
        }
    }
    if !field1c || (field20 && (!has_queue || queue_field38 == 2)) {
        *global = 2;
        return;
    }
    log.rec("target_bound_virtual()");
    if dist1 < bound1 + global_const {
        *global = 2;
        return;
    }
    if !field20 {
        return;
    }
    if (len2d as f64) < bound2 + global_int as f64 {
        *global = 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melee_distance() {
        let mut log = Log::default();
        let mut s = MeleeCmdState { idle_bad: false };
        let d = melee_command_setup(&mut s, true, false, true, true, false, 9.0, 1.0, 10.0, false, 0, 2.0, 3.0, true, Some(4), &mut log);
        assert_eq!(d, Some(20.0));
        assert!(!s.idle_bad);
    }

    #[test]
    fn queue_paths() {
        let mut log = Log::default();
        let mut g = 0;
        queue_state_advance(&mut g, true, 1, false, false, false, false, 1.0, 0, &[], false, false, false, 0.0, 0.0, 0.0, 0.0, 0.0, 0, &mut log);
        assert_eq!(g, 2);
        let mut g2 = 0;
        queue_state_advance(&mut g2, false, 9, false, false, false, false, 0.0, 0, &[], true, false, false, 0.0, 0.0, 0.0, 0.0, 0.0, 0, &mut log);
        assert_eq!(g2, 1);
    }
}
