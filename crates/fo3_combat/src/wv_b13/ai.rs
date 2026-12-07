//! Batch AI drafts (250-600-line bodies).
use super::Log;

// 0x007d53c0: grenade state-0 update: state != 0 returns. ctx = getter
// A; getter B called (discarded). If the group check (ctx anim group
// (4)): if ctx anim slot (4) == 3: set state 3; call sibling 4ec0.
// item = owner item; if item and the attack check (item attack): ctx
// call (item attack) — the attack getter is called twice in canon.
// Else set state 3. SetState here uses the shared setter semantics.
pub fn grenade_state0(state: &mut i32, group_ok: bool, slot_is3: bool, has_item: bool, item_attack: Option<i32>, attack_check: bool, log: &mut Log) {
    if *state != 0 {
        return;
    }
    if group_ok {
        log.rec("group_check(anim_group_4)");
        if slot_is3 {
            *state = 3;
            log.rec("set_state(3)");
            log.rec("sibling_4ec0()");
        }
        if has_item && attack_check {
            log.rec("ctx_call(item_attack)");
            let _ = item_attack;
        }
    } else {
        *state = 3;
        log.rec("set_state(3)");
    }
}

// 0x007d5470: melee state dispatch: actor = getter B. Switch state:
// 0 -> sibling 53c0; 1 -> sibling 45b0; 2 -> sibling 3430; 3: proc =
// actor ? actor process : null (short-circuit in canon); inv = proc ?
// proc inventory (virtual) : null; if ctx check false and !inv: if
// !actor or !actor virtual (0x22c)(inv): call sibling 4ec0.
pub fn melee_state_dispatch(state: i32, has_actor: bool, has_inv: bool, ctx_check: bool, actor_virtual: bool, log: &mut Log) {
    match state {
        0 => log.rec("sibling_53c0()"),
        1 => log.rec("sibling_45b0()"),
        2 => log.rec("sibling_3430()"),
        3 => {
            if !ctx_check && !has_inv {
                if !has_actor || !actor_virtual {
                    log.rec("sibling_4ec0()");
                }
            }
        }
        _ => {}
    }
}

// 0x007d5860: request move to point (pos): actor = getter A; target =
// getter B; request default; path constructed (pos, actor). If path
// validate (actor cell id) and the direct-path helper (actor, target,
// pos, target position, 0, 30): allocate route; entry: pos = target
// position; a = global const A; b = global const B; c = 0; route
// append (entry) via the route size call; dest = path position; actor
// fill request (request, &dest, path cell, path space, 5.0, route).
// Else: dist = 10; flags = data flags; if flags enabled: cur = getter
// A again; if stored < 0: value = data field f0; stored = range
// helper (cur, value); range = stored; dist = approach helper
// (actor, target, range). target send-from (actor, &request, dist).
// actor submit (request).
pub struct MoveRequestState {
    pub stored: f32,
}
pub fn request_move(
    s: &mut MoveRequestState,
    path_valid: bool,
    direct_ok: bool,
    flags_enabled: bool,
    range_result: f32,
    approach_result: f32,
    log: &mut Log,
) -> f32 {
    log.rec("path_construct(pos,actor)");
    if path_valid && direct_ok {
        log.rec("route_alloc()");
        log.rec("entry_fill(target_pos,const_a,const_b,0)");
        log.rec("route_append(entry)");
        log.rec("actor_fill_request(&dest,cell,space,5,route)");
        log.rec("actor_submit(&request)");
        return 0.0;
    }
    let mut dist = 10.0f32;
    if flags_enabled {
        if s.stored < 0.0 {
            s.stored = range_result;
            log.rec("range_helper(cur,data_f0)");
        }
        dist = approach_result;
        log.rec("approach_helper(actor,target,range)");
    }
    log.rec("target_send_from(actor,&request,dist)");
    log.rec("actor_submit(&request)");
    dist
}

// 0x007d5b00: melee state-3 update: state != 3 returns. ctx = getter
// A; target = getter B; reach = range getter (caching); dist = dist
// getter; flags = ctx movement flags. If ctx not pathing: reset
// sibling; return. Compute point2 via point helper (ctx, target,
// target position virtual, dist getter again). If reach > global
// limit * 2: if !field14: call sibling 4ba0; return. getter A
// (discarded). threshold = dist + shared double const. If reach >=
// threshold and owner check: if ctx check A: return. If ctx position
// out (&pos): radius = radius helper (ctx, target); target pos
// (virtual); diff = pos - target pos; if the within sibling (2d
// length (diff) - radius, dist, 0): return. Call move sibling
// (&point2); return. getter A (discarded). If reach <= threshold: if
// (flags & 2) and reach < *global pointer value: call stage sibling;
// else reset sibling.
#[allow(clippy::too_many_arguments)]
pub fn melee_state3_update(
    state: i32,
    reach: f32,
    dist: f32,
    ctx_pathing: bool,
    flags: u16,
    global_limit: f32,
    field14: bool,
    shared_const: f64,
    owner_check: bool,
    ctx_check_a: bool,
    has_pos: bool,
    within_result: bool,
    global_ptr_value: f32,
    log: &mut Log,
) {
    if state != 3 {
        return;
    }
    if !ctx_pathing {
        log.rec("reset_sibling()");
        return;
    }
    log.rec("point_helper(ctx,target,target_pos,dist)");
    if reach > global_limit * 2.0 {
        if !field14 {
            log.rec("sibling_4ba0()");
        }
        return;
    }
    let threshold = dist as f64 + shared_const;
    if (reach as f64) >= threshold && owner_check {
        if ctx_check_a {
            return;
        }
        if has_pos {
            log.rec("radius_helper(ctx,target)");
            if within_result {
                log.rec("within_sibling(len-radius,dist,0)");
                return;
            }
        }
        log.rec("move_sibling(&point2)");
        return;
    }
    if (reach as f64) <= threshold {
        if (flags & 2) != 0 && reach < global_ptr_value {
            log.rec("stage_sibling()");
        } else {
            log.rec("reset_sibling()");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_table() {
        let mut log = Log::default();
        melee_state_dispatch(3, false, false, false, false, &mut log);
        assert_eq!(log.0, vec!["sibling_4ec0()"]);
        let mut log2 = Log::default();
        melee_state_dispatch(2, true, false, false, false, &mut log2);
        assert_eq!(log2.0, vec!["sibling_3430()"]);
    }

    #[test]
    fn move_request_branches() {
        let mut log = Log::default();
        let mut s = MoveRequestState { stored: -1.0 };
        let d = request_move(&mut s, false, false, true, 42.0, 7.0, &mut log);
        assert_eq!(d, 7.0);
        assert_eq!(s.stored, 42.0);
        let d2 = request_move(&mut s, true, true, false, 0.0, 0.0, &mut log);
        assert_eq!(d2, 0.0);
    }

    #[test]
    fn state3_flow() {
        let mut log = Log::default();
        melee_state3_update(3, 100.0, 10.0, true, 0, 30.0, false, 0.0, false, false, false, false, 0.0, &mut log);
        assert!(log.0.iter().any(|t| *t == "sibling_4ba0()"));
    }
}

// 0x007d6560: link state set (mode): link = data link; link state
// first (mode); link state second (1); value = 0.
// 0x007d65a0: link target reset: holder = link holder; holder target
// reset A (0); holder target reset B (0); value at 0x2c = 0.
// 0x007d6890: full reset: getter A (discarded); finish sibling; data
// flagged = 0; link = data link; link state first (0); link state
// second (0); value = 0; data mode = 0xff.
pub fn link_state_set(mode: i32, value: &mut f32, log: &mut Log) {
    log.rec("link_state_first(mode)");
    log.rec("link_state_second(1)");
    *value = 0.0;
}
pub fn link_target_reset(value2c: &mut f32, log: &mut Log) {
    log.rec("target_reset_a(0)");
    log.rec("target_reset_b(0)");
    *value2c = 0.0;
}
pub fn link_full_reset(value: &mut f32, data_flagged: &mut u8, data_mode: &mut u8, log: &mut Log) {
    log.rec("getter_a()");
    log.rec("finish_sibling()");
    *data_flagged = 0;
    log.rec("link_state_first(0)");
    log.rec("link_state_second(0)");
    *value = 0.0;
    *data_mode = 0xff;
}
