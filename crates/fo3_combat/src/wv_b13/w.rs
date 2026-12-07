//! Batch W drafts.
use super::Log;

// 0x007ddbc0: set actor position: if the global pathing check true:
// manager set position (actor, p); manager update (actor). Else actor
// virtual at 0x2a8 (p). actor set position copy (p). cell = actor cell;
// if cell present: current = actor field at 0x3c; if current != cell
// grid value (p): call the cell-change helper (actor, 0, cell). If
// actor check or player check true: return true; return false. No
// cell: return true.
pub fn set_actor_position(
    global_check: bool,
    has_cell: bool,
    actor_field3c: i32,
    cell_grid_value: i32,
    actor_check: bool,
    player_check: bool,
    log: &mut Log,
) -> bool {
    if global_check {
        log.rec("manager_set_position(actor,p)");
        log.rec("manager_update(actor)");
    } else {
        log.rec("actor_virtual_2a8(p)");
    }
    log.rec("actor_set_position(p)");
    log.rec("actor_cell()");
    if has_cell {
        if actor_field3c != cell_grid_value {
            log.rec("cell_change_helper(actor,0,cell)");
        }
        if actor_check || player_check {
            return true;
        }
        return false;
    }
    true
}

// 0x007ddc90: build path request (free function): construct the
// location from (x, y, z) ints; request init (actor); request set end
// (loc); if radius <= 0: set radius 25 else set radius (radius); set
// target (target) — the refcounted assignment decrements the old and
// increments the new in canon. If actor virtual (0x135) true: request
// byte 0x98 = actor projectile's sub-object virtual. Request byte 0x9d
// = projectile check A; byte 0x9e = projectile check B (both called
// unconditionally in canon).
pub fn build_path_request(
    radius: f32,
    actor_virtual: bool,
    sub_virtual: bool,
    check_a: bool,
    check_b: bool,
    log: &mut Log,
) -> (f32, Option<bool>, bool, bool) {
    log.rec("location_construct(x,y,z)");
    log.rec("request_init(actor)");
    log.rec("request_set_end(loc)");
    let r = if radius <= 0.0 {
        log.rec("request_set_radius(25)");
        25.0
    } else {
        log.rec("request_set_radius(radius)");
        radius
    };
    log.rec("request_set_target(target)");
    let b98 = if actor_virtual {
        log.rec("request_set_98(proj_sub_virtual)");
        Some(sub_virtual)
    } else {
        None
    };
    log.rec("request_set_9d(proj_check_a)");
    log.rec("request_set_9e(proj_check_b)");
    (r, b98, check_a, check_b)
}

// 0x007dde60: can-proceed check: if byte at 0x74 set, return false.
// state = field at 0x6c; if state != 6 and state != 7: if sub-object
// present and its check true: return false; if state == 4: return
// false. Return true.
pub fn can_proceed(flag74: bool, state: i32, has_sub: bool, sub_check: bool) -> bool {
    if flag74 {
        return false;
    }
    if state != 6 && state != 7 {
        if has_sub && sub_check {
            return false;
        }
        if state == 4 {
            return false;
        }
    }
    true
}

// 0x007de1c0: get position out-param: if field at 0x20 nonzero and the
// child pointer present: child virtual (out); return out. Else *out =
// *parent position (virtual); return out.
pub fn get_position_out(field20: i32, has_child: bool, parent_pos: [f32; 3], log: &mut Log) -> [f32; 3] {
    if field20 != 0 && has_child {
        log.rec("child_virtual(out)");
        return [f32::NAN; 3];
    }
    log.rec("parent_position()");
    parent_pos
}

// 0x007de880: path controller save: write in canon order: movement40
// (2), movement42 (2), pathing failed (1), movement34 (4), force move
// (1), movement38 (4), stop next (1), face target (1), look-at point
// (12), cached delta (12), movement3c (4), waiting (1), level changed
// (1), valid delta (1), in dialog (1), field78 (1), state (4), elapsed
// = global tick - timestamp (4), field84 (4). location save (buffer).
// Write the reference via the ref writer. flags = 0; if request
// pointer: flags |= 1; if path pointer: flags |= 2; if handler: flags
// |= handler virtual ? 8 : 4. Write flags (1). If request: write its
// type byte (1); request save. If path: path save. If handler: handler
// save.
pub fn path_controller_save(
    has_request: bool,
    has_path: bool,
    handler: Option<bool>,
    log: &mut Log,
) -> u8 {
    for tag in [
        "w_movement40", "w_movement42", "w_pathing_failed", "w_movement34", "w_force_move",
        "w_movement38", "w_stop_next", "w_face_target", "w_look_at", "w_cached_delta",
        "w_movement3c", "w_waiting", "w_level_changed", "w_valid_delta", "w_in_dialog",
        "w_field78", "w_state", "w_elapsed", "w_field84",
    ] {
        log.rec(tag);
    }
    log.rec("location_save(buf)");
    log.rec("write_reference()");
    let mut flags = 0u8;
    if has_request {
        flags |= 1;
    }
    if has_path {
        flags |= 2;
    }
    if let Some(v) = handler {
        flags |= if v { 8 } else { 4 };
    }
    log.rec("w_flags");
    if has_request {
        log.rec("w_request_type");
        log.rec("request_save(buf)");
    }
    if has_path {
        log.rec("path_save(buf)");
    }
    if handler.is_some() {
        log.rec("handler_save(buf)");
    }
    flags
}

// 0x007defe0: throttled update (arg): field70 = arg. If !arg: byte at
// 0x6a |= 2; return. If actor sibling value == 3: cell = actor cell
// field; if no cell or cell not interior: x = (int)pos.x >> 12; y =
// (int)pos.y >> 12 (the position getter is called twice in canon); if
// x == 0 and y == 0: if the world lookup's check returns false: read
// info.b fields (1c, 18) and info.b position; call actor teleport
// helper (&p, 0, b, c, 0, 1). limit = actor query (7) ? 3.0 : 1.5. If
// info present: refA/refB = the two spot handles resolved; if both:
// farA = distance (info.a pos copy, refA) > pos.z copy; farB likewise;
// if farA != farB: limit = 1. sinceA = (tick - field80) * 0.001
// (double); sinceB = (tick - field7c) * 0.001. If sinceB >= limit:
// field84 = 0; field7c = tick; field80 = tick; return. If sinceA >=
// limit and field84 >= 2: call sibling; field84 = 0; field7c = tick;
// field80 = tick; return. field84 += 1; field7c = tick.
pub struct ThrottleState {
    pub field70: bool,
    pub byte6a: u8,
    pub field7c: u32,
    pub field80: u32,
    pub field84: i32,
}
#[allow(clippy::too_many_arguments)]
pub fn throttled_update(
    s: &mut ThrottleState,
    arg: bool,
    actor_value: i32,
    has_cell: bool,
    cell_interior: bool,
    actor_pos: [f32; 3],
    world_check: bool,
    actor_query7: bool,
    has_info: bool,
    has_refs: bool,
    far_a: bool,
    far_b: bool,
    tick: u32,
    log: &mut Log,
) {
    s.field70 = arg;
    if !arg {
        s.byte6a |= 2;
        return;
    }
    if actor_value == 3 {
        if !has_cell || !cell_interior {
            let x = actor_pos[0] as i32 >> 12;
            let y = actor_pos[1] as i32 >> 12;
            if x == 0 && y == 0 && !world_check {
                log.rec("world_lookup(cell,grid)");
                log.rec("actor_teleport(&p,0,b,c,0,1)");
            }
        }
    }
    let mut limit = if actor_query7 { 3.0f32 } else { 1.5 };
    if has_info && has_refs && far_a != far_b {
        limit = 1.0;
    }
    let since_a = ((tick.wrapping_sub(s.field80) as f32) as f64 * (0.001f32 as f64)) as f32;
    let since_b = ((tick.wrapping_sub(s.field7c) as f32) as f64 * (0.001f32 as f64)) as f32;
    if since_b >= limit {
        s.field84 = 0;
        s.field7c = tick;
        s.field80 = tick;
        return;
    }
    if since_a >= limit && s.field84 >= 2 {
        log.rec("sibling_de400()");
        s.field84 = 0;
        s.field7c = tick;
        s.field80 = tick;
        return;
    }
    s.field84 += 1;
    s.field7c = tick;
}

// 0x007df2a0: path controller constructor defaults (member-init order
// first: pos04 = zero point, pos10 = zero point, field6c = 0, sub-object
// constructed): field28 = arg; clear ref1c; clear ref20; clear
// resource30; field24 = 0; field2c = 0; field34 = 0x101; flag70 = 0;
// sub flags |= 2; short40 = 0xffff; short42 = 0xffff; flag75 = 0;
// flag77 = 0; flag72 = 0; flag74 = 0; flag76 = 0; flag73 = 0; flag71 =
// 0; flag78 = 0; field38 = 0; field3c = 0; field7c = 0; field80 = 0;
// field84 = 0.
#[derive(Default, PartialEq, Debug)]
pub struct ControllerDefaults {
    pub field28: i32,
    pub field24: i32,
    pub field2c: i32,
    pub field34: i32,
    pub sub_flags: u8,
    pub short40: u16,
    pub short42: u16,
    pub field38: i32,
    pub field3c: i32,
    pub field7c: i32,
    pub field80: i32,
    pub field84: i32,
    pub flags_cleared: [bool; 9],
}
pub fn controller_construct(arg: i32, log: &mut Log) -> ControllerDefaults {
    log.rec("ref1c_clear()");
    log.rec("ref20_clear()");
    log.rec("resource_clear()");
    ControllerDefaults {
        field28: arg,
        field24: 0,
        field2c: 0,
        field34: 0x101,
        sub_flags: 2,
        short40: 0xffff,
        short42: 0xffff,
        field38: 0,
        field3c: 0,
        field7c: 0,
        field80: 0,
        field84: 0,
        flags_cleared: [true; 9],
    }
}

// 0x007df4d0: reset with pending: state72 = 0; call the update virtual.
// old = first pointer; if present: decrement, on zero delete-this;
// first = null. If pending74: allocate the resource (may be null);
// construct it if allocated; resource pointer set (resource). If
// clear_pending argument: pending74 = 0. old = second pointer; same
// release; second = null. control flags: the byte at (flags + 8) = 0;
// flags byte 2 |= 2.
pub fn reset_with_pending(
    has_first: bool,
    first_count: i32,
    pending: &mut bool,
    clear_pending: bool,
    alloc_ok: bool,
    has_second: bool,
    second_count: i32,
    flags68: &mut [u8; 16],
    log: &mut Log,
) {
    log.rec("state72_clear()");
    log.rec("update_virtual()");
    if has_first {
        if first_count - 1 == 0 {
            log.rec("first_delete_this()");
        }
        log.rec("first_clear()");
    }
    if *pending {
        log.rec("alloc_resource()");
        if alloc_ok {
            log.rec("resource_construct()");
        }
        log.rec("resource_set()");
        if clear_pending {
            *pending = false;
        }
    }
    if has_second {
        if second_count - 1 == 0 {
            log.rec("second_delete_this()");
        }
        log.rec("second_clear()");
    }
    flags68[8] = 0;
    flags68[2] |= 2;
}

// 0x007df860: submit-or-fallback (unused arg): if !enabled74 or no
// subject, return. skip = subject type == 5 and subject state at 0xb0
// == 0. If no resource: create one into the pointer. If !skip: if the
// manager submit (subject, resource, true) succeeds, return. Call the
// throttle sibling (true); enabled74 = false.
pub fn submit_or_fallback(
    enabled: &mut bool,
    has_subject: bool,
    subject_type: i32,
    subject_state: u32,
    has_resource: bool,
    submit_ok: bool,
    log: &mut Log,
) {
    if !*enabled || !has_subject {
        return;
    }
    let skip = subject_type == 5 && subject_state == 0;
    if !has_resource {
        log.rec("create_resource()");
    }
    if !skip {
        log.rec("manager_submit(subject,resource,true)");
        if submit_ok {
            return;
        }
    }
    log.rec("throttle_sibling(true)");
    *enabled = false;
}

// 0x007df970: reset controller (full body verified against the canon
// file): if enabled74: resource set (new resource). field6c = 0; ref1c
// set null; ref20 set null; delete the object at 0x24; it = null;
// flag70 = false; (barriers in canon between the writes) field34 =
// 0x101; flags6a |= 2; flag75 = false; flag72 = false; enabled74 =
// false; flag76 = false; short40 = 0xffff; short42 = 0xffff; pos04 =
// zero point; pos10 = zero point; flag73 = false; flag71 = false;
// flag78 = false; flag77 = false; field38 = 0; field3c = 0; field2c =
// 0; field84 = 0; field7c = 0; field80 = 0.
#[derive(Default)]
pub struct ResetControllerState {
    pub enabled74: bool,
    pub has_resource: bool,
    pub field6c: i32,
    pub has_obj24: bool,
    pub flag70: bool,
    pub field34: i32,
    pub flags6a: u8,
    pub flag75: bool,
    pub flag72: bool,
    pub flag76: bool,
    pub short40: u16,
    pub short42: u16,
    pub pos04: [f32; 3],
    pub pos10: [f32; 3],
    pub flag73: bool,
    pub flag71: bool,
    pub flag78: bool,
    pub flag77: bool,
    pub field38: i32,
    pub field3c: i32,
    pub field2c: i32,
    pub field84: i32,
    pub field7c: i32,
    pub field80: i32,
}
pub fn reset_controller(s: &mut ResetControllerState, log: &mut Log) {
    if s.enabled74 {
        log.rec("resource_set(new)");
        s.has_resource = true;
    }
    s.field6c = 0;
    log.rec("ref1c_set_null()");
    log.rec("ref20_set_null()");
    if s.has_obj24 {
        log.rec("delete_obj24()");
        s.has_obj24 = false;
    }
    s.flag70 = false;
    s.field34 = 0x101;
    s.flags6a |= 2;
    s.flag75 = false;
    s.flag72 = false;
    s.enabled74 = false;
    s.flag76 = false;
    s.short40 = 0xffff;
    s.short42 = 0xffff;
    s.pos04 = [0.0; 3];
    s.pos10 = [0.0; 3];
    s.flag73 = false;
    s.flag71 = false;
    s.flag78 = false;
    s.flag77 = false;
    s.field38 = 0;
    s.field3c = 0;
    s.field2c = 0;
    s.field84 = 0;
    s.field7c = 0;
    s.field80 = 0;
}

// 0x007dfb70: submit path request: result = false; request prepare;
// field6c = 1; call reset sibling (0). If (end flags & 2) == 0 (canon
// spells it (flags & 2) <= 0 as unsigned): start/end locations; same =
// start same-place check (end); above = start pos z < actor height +
// 50; above_end likewise for end. If same and !above and !above_end:
// dest = end position; origin = start position; x/y/dz differences;
// p = x^2 + y^2 (radius read twice in canon); if p <= r1 * r2:
// distance = |dz|; if distance <= vertical limit: call sibling 780
// (1); value = true; if request speed-changed != above (above known
// false): value = speed sibling (request speed, 1); return value.
// Switch on request kind: 0/3/4/5/6/7/8 create the corresponding
// derived request into the holder; other kinds create nothing. Call
// start init and end init on the stored request; set count (field84 +
// 3). If !no-attach and manager: manager attach (request). If manager
// and manager query: notify helper (actor, request, manager); else if
// actor info present and info kind == 6: notify (actor, request, null).
// b = player check; if aux pointer null: aux = new resource object. If
// manager submit (request, aux, !b) fails: call cleanup sibling;
// field6c = 7; call throttle sibling (1); else success = true; result
// = true. Return result.
pub struct SubmitState {
    pub field6c: i32,
    pub success: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn submit_path_request(
    s: &mut SubmitState,
    end_flags: u8,
    same_place: bool,
    start_pos: [f32; 3],
    end_pos: [f32; 3],
    actor_height: f32,
    radius: f32,
    vertical: f32,
    speed_changed: bool,
    speed_result: bool,
    kind: i32,
    no_attach: bool,
    has_manager: bool,
    manager_query: bool,
    actor_info_kind: Option<u8>,
    player_check: bool,
    has_aux: bool,
    submit_ok: bool,
    field84: i32,
    log: &mut Log,
) -> bool {
    log.rec("request_prepare()");
    s.field6c = 1;
    log.rec("reset_sibling(0)");
    if (end_flags & 2) == 0 {
        let above = start_pos[2] < actor_height + 50.0;
        let above_end = end_pos[2] < actor_height + 50.0;
        if same_place && !above && !above_end {
            let x = start_pos[0] - end_pos[0];
            let y = start_pos[1] - end_pos[1];
            let dz = start_pos[2] - end_pos[2];
            let p = x * x + y * y;
            if p <= radius * radius {
                let distance = dz.abs();
                if distance <= vertical {
                    log.rec("sibling_780(1)");
                    let mut value = true;
                    if speed_changed != above {
                        value = speed_result;
                        log.rec("speed_sibling(speed,1)");
                    }
                    return value;
                }
            }
        }
    }
    match kind {
        0 => log.rec("create_derived_0()"),
        3 => log.rec("create_derived_3()"),
        4 => log.rec("create_derived_4()"),
        5 => log.rec("create_derived_5()"),
        6 => log.rec("create_derived_6()"),
        7 => log.rec("create_derived_7()"),
        8 => log.rec("create_derived_8()"),
        _ => {}
    }
    log.rec("stored_start_init()");
    log.rec("stored_end_init()");
    let _ = field84;
    log.rec("set_count(field84+3)");
    if !no_attach && has_manager {
        log.rec("manager_attach(request)");
    }
    if has_manager && manager_query {
        log.rec("notify(actor,request,manager)");
    } else if actor_info_kind == Some(6) {
        log.rec("notify(actor,request,null)");
    }
    if !has_aux {
        log.rec("aux_create()");
    }
    if !submit_ok {
        log.rec("manager_submit(request,aux,!player)");
        log.rec("cleanup_sibling()");
        s.field6c = 7;
        log.rec("throttle_sibling(1)");
        false
    } else {
        log.rec("manager_submit(request,aux,!player)");
        s.success = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proceed_states() {
        assert!(!can_proceed(true, 0, false, false));
        assert!(!can_proceed(false, 4, false, false));
        assert!(can_proceed(false, 6, true, true));
        assert!(can_proceed(false, 0, false, false));
        assert!(!can_proceed(false, 0, true, true));
    }

    #[test]
    fn path_flags() {
        let mut log = Log::default();
        let f = path_controller_save(true, true, Some(false), &mut log);
        assert_eq!(f, 0b0111);
        let f2 = path_controller_save(false, false, Some(true), &mut log);
        assert_eq!(f2, 0b1000);
    }

    #[test]
    fn throttle_branches() {
        let mut log = Log::default();
        let mut s = ThrottleState { field70: false, byte6a: 0, field7c: 0, field80: 0, field84: 0 };
        throttled_update(&mut s, false, 0, false, false, [0.0; 3], false, false, false, false, false, false, 100, &mut log);
        assert_eq!(s.byte6a, 2);
        let mut s2 = ThrottleState { field70: false, byte6a: 0, field7c: 0, field80: 0, field84: 0 };
        throttled_update(&mut s2, true, 0, false, false, [0.0; 3], false, false, false, false, false, false, 5000, &mut log);
        assert_eq!(s2.field84, 0);
        assert_eq!(s2.field7c, 5000);
    }

    #[test]
    fn submit_shortcut() {
        let mut log = Log::default();
        let mut s = SubmitState { field6c: 0, success: false };
        let r = submit_path_request(&mut s, 0, true, [0.0, 0.0, 100.0], [1.0, 0.0, 100.0], 0.0, 5.0, 2.0, false, true, 1, false, false, false, None, false, true, true, 0, &mut log);
        assert!(r);
        let mut s2 = SubmitState { field6c: 0, success: false };
        let r2 = submit_path_request(&mut s2, 0, false, [0.0; 3], [0.0; 3], 0.0, 5.0, 2.0, false, true, 1, false, true, false, None, false, true, false, 0, &mut log);
        assert!(!r2);
        assert_eq!(s2.field6c, 7);
    }
}
