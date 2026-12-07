//! Batch AM drafts (250-600-line bodies).
use super::Log;

// 0x007ddee0: movement input resolve: velocity = zero point; moved =
// false; flags = 0. If field71: flags = field38; info = actor anim; if
// info: if actor flag 4: info velocity helper (&vel, actor, 1, 0);
// else info helper (&vel, actor, 0, 1); moved = true. Else: if !actor
// query (7): scale = global tick const; vel = (0, actor speed * scale,
// 0); moved = true (set in both sub-branches in canon). Else if input
// present: flags = input virtual (0x48); if input velocity virtual
// (0x4c) (&vel): moved = true. If field78: flags &= !0xf; vel = zero;
// moved = true; switch actor stage: 12/13/14: moved = false; default:
// info = actor anim; if info and info check: goto done (skip the flag
// fixups but still store). field78 = false. done: if (flags & 0x200)
// and !actor check A: flags = (flags & !0x200) | 0x100. If (flags &
// 0x400) and !actor virtual (0x218): flags &= !0x400. If ((stored
// flags ^ flags) & 0x400): info = actor anim; if !info or (info sub e0
// present and its value != 1) or (sub e4 likewise) or (sub f0
// likewise) or actor stage != -1: flags ^= (stored ^ flags) & 0x400
// (restore the 0x400 bit from the stored flags). Store velocity,
// flags, moved.
pub struct InputState {
    pub velocity: [f32; 3],
    pub flags: u32,
    pub moved: bool,
    pub field78: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn movement_input_resolve(
    s: &mut InputState,
    field71: bool,
    field38: u32,
    has_anim: bool,
    actor_flag4: bool,
    anim_vel: [f32; 3],
    actor_query7: bool,
    actor_speed: f32,
    tick_const: f32,
    has_input: bool,
    input_flags: u32,
    input_vel: Option<[f32; 3]>,
    actor_stage: i32,
    anim_check: bool,
    actor_check_a: bool,
    actor_v218: bool,
    subs_ok: bool,
    log: &mut Log,
) {
    let mut vel = [0.0f32; 3];
    let mut moved = false;
    let mut flags = 0u32;
    if field71 {
        flags = field38;
        if has_anim {
            log.rec(if actor_flag4 { "anim_velocity(&vel,actor,1,0)" } else { "anim_velocity(&vel,actor,0,1)" });
            vel = anim_vel;
            moved = true;
        } else {
            if !actor_query7 {
                vel = [0.0, actor_speed * tick_const, 0.0];
            }
            moved = true;
        }
    } else if has_input {
        flags = input_flags;
        log.rec("input_virtual_48()");
        if let Some(v) = input_vel {
            log.rec("input_velocity(&vel)");
            vel = v;
            moved = true;
        }
        if s.field78 {
            flags &= !0xf;
            vel = [0.0; 3];
            moved = true;
            let mut goto_done = false;
            match actor_stage {
                12 | 13 | 14 => moved = false,
                _ => {
                    if has_anim && anim_check {
                        goto_done = true;
                    }
                }
            }
            s.field78 = false;
            if goto_done {
                s.velocity = vel;
                s.flags = flags;
                s.moved = moved;
                return;
            }
        }
    }
    if (flags & 0x200) != 0 && !actor_check_a {
        flags = (flags & !0x200) | 0x100;
    }
    if (flags & 0x400) != 0 && !actor_v218 {
        flags &= !0x400;
    }
    if ((s.flags ^ flags) & 0x400) != 0 {
        if !subs_ok || actor_stage != -1 {
            flags ^= (s.flags ^ flags) & 0x400;
        }
    }
    s.velocity = vel;
    s.flags = flags;
    s.moved = moved;
}

// 0x007de400: path validity recheck: if handler present and its
// pointer present and handler virtual (0x74) true: return. If no
// request: return. If actor near-player check (player global): if
// handler and current solution present: if !handler virtual (0x34):
// if solution not done: actor call; return. If actor position -
// player position 2d length > request radius * 2: flag = true. If
// actor stage == 0: start cell = request start cell; end cell =
// request end cell; if both: start above = world height at (start
// pos, start cell) > start pos z; end above likewise; if they differ:
// flag = true. Build actor location; init (0); if !valid: flag =
// true. If flag: build solution: assign end location; set end
// (actor); set radius 10; set speed (actor speed * 0.6 double); set
// actor; set byte 0x9b (1); set flag a3 (true); set cant-open-doors
// (false); set can-swim (projectile check A); set 9e (projectile
// check B). Solve into result: if solve ok: if result flags >= 2:
// limit = 128; if actor speed * 0.5 > 100: limit = POINT_AT_DISTANCE_LIMIT;
// total = result total length; cell = total - limit; if cell < 0:
// cell = total * 0.5 (double); point = result point at (0, cell).
// Else return. If solve failed: if result flags == 0: return; else
// point = result last position. Call set-position sibling (&point).
// The shared point-at-distance limit read by path_validity_recheck
// when the actor is fast. In the original this is a compile-time
// constant (proven value 256.0), not a runtime-initialized global, so
// it lives here as a named constant rather than a seam input.
pub const POINT_AT_DISTANCE_LIMIT: f32 = 256.0;

#[allow(clippy::too_many_arguments)]
pub fn path_validity_recheck(
    has_handler: bool,
    handler_ptr: bool,
    handler_v74: bool,
    has_request: bool,
    near_player: bool,
    has_solution: bool,
    handler_v34: bool,
    solution_done: bool,
    distance_2d: f32,
    request_radius: f32,
    actor_stage: i32,
    start_above: bool,
    end_above: bool,
    location_valid: bool,
    actor_speed: f64,
    solve: Option<(u32, f32)>,
    log: &mut Log,
) {
    if has_handler && handler_ptr && handler_v74 {
        return;
    }
    if !has_request {
        return;
    }
    let mut flag = false;
    if near_player {
        if has_handler && has_solution && !handler_v34 && !solution_done {
            log.rec("actor_call_67a0()");
            return;
        }
        if distance_2d > request_radius * 2.0 {
            flag = true;
        }
    }
    if actor_stage == 0 {
        log.rec("cell_height_checks()");
        if start_above != end_above {
            flag = true;
        }
        log.rec("actor_location_init(0)");
        if !location_valid {
            flag = true;
        }
    }
    if flag {
        log.rec("solution_build()");
        match solve {
            Some((obj_flags, total)) => {
                if obj_flags >= 2 {
                    let mut limit = 128.0f32;
                    if actor_speed * 0.5 > 100.0 {
                        // the shared point-at-distance limit: a
                        // compile-time constant in the original, value
                        // proven (POINT_AT_DISTANCE_LIMIT = 256.0).
                        limit = POINT_AT_DISTANCE_LIMIT;
                        log.rec("limit_global()");
                    } else {
                        let _ = limit;
                        limit = 128.0;
                    }
                    let mut cell = total - limit;
                    if cell < 0.0 {
                        cell = (total as f64 * 0.5) as f32;
                    }
                    let _ = cell;
                    log.rec("point_at_distance(0,cell)");
                } else {
                    return;
                }
            }
            None => {
                log.rec("point_last()");
            }
        }
        log.rec("set_position_sibling(&point)");
    }
}

// 0x007dea70: mover load: read the same field sequence as the save
// (movement40/42, pathing failed, movement34, force, movement38, stop,
// face, look-at, delta, movement3c, waiting, level changed, valid
// delta, in dialog, field78, state). If version >= 14: saved time = 0;
// read (4); if saved < global tick: timestamp = tick - saved; read
// field84. If version >= 7: location load. Read reference. stale flags
// = 0; read (1). If flags & 1: kind = 0; read (1); request = create by
// kind; request load. If flags & 2: path = new solution; path load;
// loop over path entries: if entry valid and !entry data check: print
// the stale-path message (actor name, form id); pathing failed = true;
// state = 7; break. If flags & 4: handler = new handler type A (actor,
// this, path, request); else if flags & 8: handler = type B. If
// handler: handler load.
pub fn mover_load(
    version: u32,
    saved_time: u32,
    tick: u32,
    stale_flags: u8,
    stale_entry: Option<bool>,
    timestamp_out: &mut u32,
    state: &mut i32,
    pathing_failed: &mut bool,
    log: &mut Log,
) {
    for tag in ["r_movement40", "r_movement42", "r_pathing_failed", "r_movement34", "r_force", "r_movement38", "r_stop", "r_face", "r_look_at", "r_delta", "r_movement3c", "r_waiting", "r_level_changed", "r_valid_delta", "r_in_dialog", "r_field78", "r_state"] {
        log.rec(tag);
    }
    if version >= 14 {
        log.rec("r_saved_time");
        if saved_time < tick {
            *timestamp_out = tick - saved_time;
        }
        log.rec("r_field84");
    }
    if version >= 7 {
        log.rec("location_load(buf)");
    }
    log.rec("r_reference");
    log.rec("r_stale_flags");
    if (stale_flags & 1) != 0 {
        log.rec("r_request_kind");
        log.rec("request_create_load()");
    }
    if (stale_flags & 2) != 0 {
        log.rec("path_alloc_load()");
        if stale_entry == Some(true) {
            log.rec("print(stale_path)");
            *pathing_failed = true;
            *state = 7;
        }
    }
    if (stale_flags & 4) != 0 {
        log.rec("handler_create_a()");
    } else if (stale_flags & 8) != 0 {
        log.rec("handler_create_b()");
    }
    if (stale_flags & 12) != 0 {
        log.rec("handler_load(buf)");
    }
}

// 0x007dee10: mover load-game: if path handler: handler load-game
// (buffer). If first request pointer: set its location (actor); if
// its type == 5: cast; combat controller = actor controller; if it
// and its group: build graph object from group graph; request graph
// call. request load-game (buffer).
pub fn mover_load_game(has_handler: bool, has_first: bool, req_type: i32, has_controller_group: bool, log: &mut Log) {
    if has_handler {
        log.rec("handler_load_game(buf)");
    }
    if has_first {
        log.rec("request_set_location(actor)");
        if req_type == 5 {
            if has_controller_group {
                log.rec("graph_construct(group_graph)");
                log.rec("request_graph_call(graph)");
            }
        }
        log.rec("request_load_game(buf)");
    }
}

// 0x007def00: state gate: if actor process value == 4 or == 9: return.
// If value != 0: return actor sibling call (its result). p = field24;
// if !p or the can-proceed sibling true: if !(global flags >> 1 & 1):
// actor call (0); return. If field75 and p check: if field20 and
// (field40 != field42 or field40 >= field20 count - 1): field75 = 0;
// return. If !p check: field75 = 1.
pub struct GateState {
    pub field75: u8,
    pub field40: u32,
    pub field42: u32,
}
pub fn state_gate(
    s: &mut GateState,
    process_value: i32,
    has_p: bool,
    can_proceed: bool,
    global_flags: u32,
    p_check: bool,
    has_field20: bool,
    field20_count: i32,
    log: &mut Log,
) {
    if process_value == 4 || process_value == 9 {
        return;
    }
    if process_value != 0 {
        log.rec("actor_sibling_6310()");
        return;
    }
    if !has_p || can_proceed {
        if ((global_flags >> 1) & 1) == 0 {
            log.rec("actor_call_41b0(0)");
        }
        return;
    }
    if s.field75 != 0 && p_check {
        if has_field20 && (s.field40 != s.field42 || s.field40 >= (field20_count - 1) as u32) {
            s.field75 = 0;
        }
        return;
    }
    if !p_check {
        s.field75 = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_flag_restore() {
        let mut log = Log::default();
        let mut s = InputState { velocity: [0.0; 3], flags: 0x400, moved: false, field78: false };
        movement_input_resolve(&mut s, true, 0, false, false, [0.0; 3], true, 0.0, 0.0, false, 0, None, 0, false, true, true, false, &mut log);
        // stored had 0x400, new flags 0 -> xor has 0x400, subs not ok -> restore
        assert_eq!(s.flags & 0x400, 0x400);
    }

    #[test]
    fn point_at_distance_limit_value() {
        // proven compile-time constant in the original: 256.0f
        assert_eq!(POINT_AT_DISTANCE_LIMIT, 256.0);
        assert_eq!(POINT_AT_DISTANCE_LIMIT.to_bits(), 0x4380_0000);
    }

    #[test]
    fn recheck_fast_actor_uses_global_limit() {
        let mut log = Log::default();
        // flag via near-player distance; stage 1 skips the cell checks;
        // speed 300 * 0.5 = 150 > 100 -> the global-limit branch runs.
        path_validity_recheck(false, false, false, true, true, false, false, false, 100.0, 10.0, 1, false, false, true, 300.0, Some((2, 1000.0)), &mut log);
        assert_eq!(log.0, vec!["solution_build()", "limit_global()", "point_at_distance(0,cell)", "set_position_sibling(&point)"]);
    }

    #[test]
    fn recheck_slow_actor_keeps_default_limit() {
        let mut log = Log::default();
        // speed 100 * 0.5 = 50, not > 100 -> default limit 128, no
        // global-limit read.
        path_validity_recheck(false, false, false, true, true, false, false, false, 100.0, 10.0, 1, false, false, true, 100.0, Some((2, 1000.0)), &mut log);
        assert_eq!(log.0, vec!["solution_build()", "point_at_distance(0,cell)", "set_position_sibling(&point)"]);
    }

    #[test]
    fn mover_stale() {
        let mut log = Log::default();
        let (mut ts, mut state, mut failed) = (0u32, 0i32, false);
        mover_load(14, 10, 100, 2, Some(true), &mut ts, &mut state, &mut failed, &mut log);
        assert_eq!(ts, 90);
        assert_eq!(state, 7);
        assert!(failed);
    }

    #[test]
    fn gate_branches() {
        let mut log = Log::default();
        let mut s = GateState { field75: 0, field40: 0, field42: 0 };
        state_gate(&mut s, 0, true, false, 0, false, false, 0, &mut log);
        assert_eq!(s.field75, 1);
        state_gate(&mut s, 4, true, false, 0, true, false, 0, &mut log);
        assert_eq!(s.field75, 1);
    }
}
