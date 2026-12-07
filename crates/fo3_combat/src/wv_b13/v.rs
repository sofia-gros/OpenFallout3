//! Batch V drafts.
use super::Log;

// 0x007d8b20: request firing position: if elapsed (combat time - start
// at 0x60) < 5 return false. If the global pathing flag set: busy flag
// (byte 0x33) = true; actor = getter A; target = getter B; build an
// attack request; actor fill request (request, target position, actor
// cell, actor object, 16.0, 0); request fields: b0 = field14; b4 =
// field18; b8 = field14 * 0.5; bc = field1c. If actor submit (request)
// fails, return false (busy stays true in canon). stored target world
// = target world location; call state sibling (arg ? 3 : 1); busy =
// false; return true. Else (flag clear): busy = true; actor/target
// getters; spot default-constructed; data = owner data; if data find
// spot (field14, field18, field14 * 0.5, field1c, &spot, 1) fails,
// return false; if data validate (&spot, 1, 0) fails, return false;
// build a plain request; actor fill (request, spot position, actor
// cell, actor object, 16.0, 0); if submit fails return false; stored
// spot world = spot.where; stored target world = target world; call
// state sibling (arg ? 3 : 1); return true (busy stays true in this
// branch in canon).
pub struct FiringState {
    pub busy: bool,
    pub start: f32,
    pub field14: f32,
    pub field18: f32,
    pub field1c: f32,
}
pub fn request_firing_position(
    s: &mut FiringState,
    combat_time: f32,
    global_flag: bool,
    submit_ok: bool,
    find_ok: bool,
    validate_ok: bool,
    arg: bool,
    log: &mut Log,
) -> bool {
    if combat_time - s.start < 5.0 {
        return false;
    }
    if global_flag {
        s.busy = true;
        log.rec("fill_attack_request(target_pos,cell,obj,16,0)");
        log.rec("request_fields(b0=f14,b4=f18,b8=f14*0.5,bc=f1c)");
        if !submit_ok {
            log.rec("submit_request()");
            return false;
        }
        log.rec("submit_request()");
        log.rec("store_target_world()");
        log.rec(if arg { "state_sibling(3)" } else { "state_sibling(1)" });
        s.busy = false;
        return true;
    }
    s.busy = true;
    if !find_ok {
        log.rec("data_find_spot(f14,f18,f14*0.5,f1c,&spot,1)");
        return false;
    }
    log.rec("data_find_spot(f14,f18,f14*0.5,f1c,&spot,1)");
    if !validate_ok {
        log.rec("data_validate(&spot,1,0)");
        return false;
    }
    log.rec("data_validate(&spot,1,0)");
    log.rec("fill_request(spot_pos,cell,obj,16,0)");
    if !submit_ok {
        log.rec("submit_request()");
        return false;
    }
    log.rec("submit_request()");
    log.rec("store_spot_world()");
    log.rec("store_target_world()");
    log.rec(if arg { "state_sibling(3)" } else { "state_sibling(1)" });
    true
}

// 0x007d8e30: engage debug text: target = target getter. State: 0
// "INITIALIZING"; 1 "HOLDING" + holding timer line; 2 "CROUCHING" +
// "Crouching Timer" (same hold timer); 3 "MOVING_OPTIMAL_CLOSE" +
// "Range: %.2f - %.2f" + if target: location = target world; "Target
// movement distance: %.2f/%.2f" (distance to last target, 256.0); 4
// same with "MOVING_OPTIMAL_FAR"; 5 "APPROACHING_TARGET"; 8
// "MOVING_TO_TARGET"; 6 "DODGING FORWARD/BACKWARD"; 7 "DODGING
// LEFT/RIGHT" + if had LOS and the dodge timer check: "Lost LOS.  Stop
// Moving Timer: ...". After: if last-failed elapsed < 5: by fallback
// state: -1 "Optimal location pathing CheckMovement failed: %.02f/
// %.02f" (clamped elapsed, 5.0); -2 "... LOS check failed: ..."; else
// "Optimal location path building failed: ...". The clamped elapsed is
// min(1000, elapsed) computed as (1000 < e ? 1000 : e).
pub struct EngageDebug {
    pub state: u32,
    pub min_range: f32,
    pub max_range: f32,
    pub hold: (f32, f32),
    pub dodge: (f32, f32),
    pub had_los: bool,
    pub dodge_check: bool,
    pub has_target: bool,
    pub target_distance: f32,
    pub last_failed_start: f32,
    pub fallback_state: i8,
}
pub fn engage_debug_text(d: &EngageDebug, combat_time: f32, log: &mut Log) -> Vec<String> {
    let mut lines = Vec::new();
    let el = |t: (f32, f32)| (combat_time - t.0, t.1);
    match d.state {
        0 => lines.push("INITIALIZING".to_string()),
        1 => {
            lines.push("HOLDING".to_string());
            let (e, t) = el(d.hold);
            lines.push(format!("Holding Timer: {:.2}/{:.2}", e, t));
        }
        2 => {
            lines.push("CROUCHING".to_string());
            let (e, t) = el(d.hold);
            lines.push(format!("Crouching Timer: {:.2}/{:.2}", e, t));
        }
        3 | 4 => {
            lines.push(if d.state == 3 { "MOVING_OPTIMAL_CLOSE" } else { "MOVING_OPTIMAL_FAR" }.to_string());
            lines.push(format!("Range: {:.2} - {:.2}", d.min_range, d.max_range));
            if d.has_target {
                lines.push(format!("Target movement distance: {:.2}/{:.2}", d.target_distance, 256.0));
            }
        }
        5 => lines.push("APPROACHING_TARGET".to_string()),
        8 => lines.push("MOVING_TO_TARGET".to_string()),
        6 => lines.push("DODGING FORWARD/BACKWARD".to_string()),
        7 => {
            lines.push("DODGING LEFT/RIGHT".to_string());
            if d.had_los && d.dodge_check {
                let (e, t) = el(d.dodge);
                lines.push(format!("Lost LOS.  Stop Moving Timer: {:.2}/{:.2}", e, t));
            }
        }
        _ => {}
    }
    let failed_elapsed = combat_time - d.last_failed_start;
    if failed_elapsed < 5.0 {
        let clamped = if 1000.0 < failed_elapsed { 1000.0 } else { failed_elapsed };
        match d.fallback_state {
            -1 => lines.push(format!("Optimal location pathing CheckMovement failed: {:.2}/{:.2}", clamped, 5.0)),
            -2 => lines.push(format!("Optimal location pathing LOS check failed: {:.2}/{:.2}", clamped, 5.0)),
            _ => lines.push(format!("Optimal location path building failed: {:.2}/{:.2}", clamped, 5.0)),
        }
    }
    for line in &lines {
        log.rec("debug_line");
    }
    lines
}

// 0x007da850: refresh dispatch: related = parent.related; if state ==
// 1 or state == 2: if mode != 2: related call. Else if state == 3: call
// the finish sibling. Call the reset sibling. If flag byte set: context
// = parent.context; context call (context value).
pub fn refresh_dispatch(state: i32, mode: i32, flag: bool, log: &mut Log) {
    if state == 1 || state == 2 {
        if mode != 2 {
            log.rec("related_call()");
        }
    } else if state == 3 {
        log.rec("finish_sibling()");
    }
    log.rec("reset_sibling()");
    if flag {
        log.rec("context_call(context_value)");
    }
}

// 0x007dace0: move-procedure debug text: state: 0 "INITIALIZING"; 1
// "MOVING"; 2 "MOVING_USING_COVER" + cover timer line; 3
// "HIDING_BEHIND_COVER" + hiding timer + cover timer lines. Position =
// destination position; cell = destination cell; if cell present and
// cell != controller ref's parent cell (a call chain in canon): print
// "Destination: %s (%.02f,%.02f,%.02f)" (cell debug name, position);
// else print "Destination: (%.02f,%.02f,%.02f)". If target present:
// target position = target debug position; print "Target: '%s' ({:08X})
// - Position: (%.02f,%.02f,%.02f)" with the name chosen by the
// editor-id length helper (nonzero: debug name; zero: fallback name)
// and the form id. If the destination timer is set (duration != 0):
// print "Check Destination Timer: ...".
pub struct MoveDebug {
    pub state: i32,
    pub cover: (f32, f32),
    pub hide: (f32, f32),
    pub dest_timer: (f32, f32),
    pub dest_pos: [f32; 3],
    pub cell_differs: bool,
    pub has_target: bool,
    pub editor_len: usize,
    pub target_pos: [f32; 3],
    pub target_form_id: u32,
}
pub fn move_debug_text(d: &MoveDebug, combat_time: f32, log: &mut Log) -> Vec<String> {
    let mut lines = Vec::new();
    let el = |t: (f32, f32)| (combat_time - t.0, t.1);
    match d.state {
        0 => lines.push("INITIALIZING".to_string()),
        1 => lines.push("MOVING".to_string()),
        2 => {
            lines.push("MOVING_USING_COVER".to_string());
            let (e, t) = el(d.cover);
            lines.push(format!("Check Cover Timer: {:.2}/{:.2}", e, t));
        }
        3 => {
            lines.push("HIDING_BEHIND_COVER".to_string());
            let (e, t) = el(d.hide);
            lines.push(format!("Hiding Timer: {:.2}/{:.2}", e, t));
            let (e, t) = el(d.cover);
            lines.push(format!("Check Cover Timer: {:.2}/{:.2}", e, t));
        }
        _ => {}
    }
    if d.cell_differs {
        lines.push(format!("Destination: <cell-name> ({:.2},{:.2},{:.2})", d.dest_pos[0], d.dest_pos[1], d.dest_pos[2]));
    } else {
        lines.push(format!("Destination: ({:.2},{:.2},{:.2})", d.dest_pos[0], d.dest_pos[1], d.dest_pos[2]));
    }
    if d.has_target {
        lines.push(format!(
            "Target: '{}' ({:08X}) - Position: ({:.2},{:.2},{:.2})",
            if d.editor_len > 0 { "<debug-name>" } else { "<fallback-name>" },
            d.target_form_id,
            d.target_pos[0], d.target_pos[1], d.target_pos[2]
        ));
    }
    if d.dest_timer.1 != 0.0 {
        let (e, t) = el(d.dest_timer);
        lines.push(format!("Check Destination Timer: {:.2}/{:.2}", e, t));
    }
    for line in &lines {
        log.rec("debug_line");
    }
    lines
}

// 0x007dc4d0: search debug text: attacker = getter; group = controller
// group. State: 0 "INITIALIZING"; 1 "INVESTIGATING" + point line +
// "Space: %s" (investigate space name); 2 "SEARCHING DOOR" + if door:
// "Door: %s (pos)"; 3 "SEARCHING"; 4 "LOOKING DOOR FADE" + looking
// timer; 5 "LOOKING DOOR" + timer; 6 "LOOKING" + timer; 7
// "SEARCH_STATE_LOOKING_AROUND_NEW_SPACE" + timer + if group area
// timer start < looking start and group center space != attacker
// parent cell: "Search Area Update Timer: ..."; 8
// "SEARCH_STATE_MOVING_TO_SEARCH_CENTER" + point + space. After:
// percent = group search percent (graph ? percent : -1); if percent >=
// 0: print "Search: %i %.2f %.1f%% %.2fs" (searching count, group field
// at 0x10c, percent * 100, group search start clamped elapsed).
pub struct SearchDebug {
    pub state: u32,
    pub looking: (f32, f32),
    pub area: (f32, f32),
    pub area_before_looking: bool,
    pub space_differs: bool,
    pub has_door: bool,
    pub percent: f32,
    pub searching: u32,
    pub field10c: f32,
    pub search_start: f32,
}
pub fn search_debug_text(d: &SearchDebug, combat_time: f32, log: &mut Log) -> Vec<String> {
    let mut lines = Vec::new();
    let looking_line = |lines: &mut Vec<String>| {
        lines.push(format!("Looking Timer: {:.2}/{:.2}", combat_time - d.looking.0, d.looking.1));
    };
    match d.state {
        0 => lines.push("INITIALIZING".to_string()),
        1 => {
            lines.push("INVESTIGATING".to_string());
            lines.push("Point: (<investigate>)".to_string());
            lines.push("Space: <name>".to_string());
        }
        2 => {
            lines.push("SEARCHING DOOR".to_string());
            if d.has_door {
                lines.push("Door: <name> (<pos>)".to_string());
            }
        }
        3 => lines.push("SEARCHING".to_string()),
        4 => {
            lines.push("LOOKING DOOR FADE".to_string());
            looking_line(&mut lines);
        }
        5 => {
            lines.push("LOOKING DOOR".to_string());
            looking_line(&mut lines);
        }
        6 => {
            lines.push("LOOKING".to_string());
            looking_line(&mut lines);
        }
        7 => {
            lines.push("SEARCH_STATE_LOOKING_AROUND_NEW_SPACE".to_string());
            looking_line(&mut lines);
            if d.area_before_looking && d.space_differs {
                lines.push(format!("Search Area Update Timer: {:.2}/{:.2}", combat_time - d.area.0, d.area.1));
            }
        }
        8 => {
            lines.push("SEARCH_STATE_MOVING_TO_SEARCH_CENTER".to_string());
            lines.push("Point: (<investigate>)".to_string());
            lines.push("Space: <name>".to_string());
        }
        _ => {}
    }
    if d.percent >= 0.0 {
        let clamped = if combat_time - d.search_start > 1000.0 { 1000.0 } else { combat_time - d.search_start };
        lines.push(format!("Search: {} {:.2} {:.1}% {:.2}s", d.searching, d.field10c, d.percent * 100.0, clamped));
    }
    for line in &lines {
        log.rec("debug_line");
    }
    lines
}

// 0x007dd7b0: use combat item: actor = getter; controller = combat
// controller. If actor process field at 0x28 == 0: equip = actor equip
// virtual; if equip present: if equip check A false, return; if equip
// check B (0) true, return. If !started: process use call (actor, item,
// 0); started = true; return. controller use (item). type = item type
// byte; switch: 0x2f: actor apply (item, 0, 1); controller byte 0x6f =
// true; default: print the unhandled-type message with the type-name
// table entry. state = 2.
pub fn use_combat_item(
    process_field: i32,
    has_equip: bool,
    equip_a: bool,
    equip_b: bool,
    started: &mut bool,
    item_type: u8,
    state: &mut i32,
    controller_flag: &mut bool,
    log: &mut Log,
) {
    if process_field == 0 {
        if has_equip {
            log.rec("equip_virtual()");
            if !equip_a {
                return;
            }
            if equip_b {
                return;
            }
        }
        if !*started {
            log.rec("process_use(actor,item,0)");
            *started = true;
            return;
        }
    }
    log.rec("controller_use(item)");
    match item_type {
        0x2f => {
            log.rec("actor_apply(item,0,1)");
            *controller_flag = true;
        }
        _ => log.rec("print(unhandled_form_type)"),
    }
    *state = 2;
}

// 0x007dd8c0: use-item debug text: if animating: print the animating
// text. form = this form; null returns. Name resolution: if the global
// guard byte clear: set it; s = form virtual name; clear it; if s
// length > 0: name = form virtual name (again); go to print. Otherwise
// (or guard set): the full-name lookup via the global cast helper
// (form, 0, type ids, 0): if it yields a name holder with a name: name
// = it; else name = the shared empty/default string. Print (format,
// name, form id). The strings are canon text resources (seam tags).
pub fn use_item_debug(animating: bool, has_form: bool, guard_set: bool, name_len: usize, fullname_name: Option<bool>, log: &mut Log) {
    if animating {
        log.rec("print(text_animating)");
    }
    if !has_form {
        return;
    }
    if !guard_set {
        log.rec("guard_set()");
        log.rec("form_virtual_name()");
        log.rec("guard_clear()");
        if name_len > 0 {
            log.rec("form_virtual_name()");
            log.rec("print(fmt_item,name,form_id)");
            return;
        }
    }
    log.rec("fullname_lookup(form)");
    match fullname_name {
        Some(true) => log.rec("name_from_fullname()"),
        _ => log.rec("name_default_string()"),
    }
    log.rec("print(fmt_item,name,form_id)");
}

// 0x007dda70: vector out-param: if the first stub pointer present: call
// its virtual (out, f); return out. Else: *out = *second stub's virtual
// result; return out.
pub fn vector_out(has_first: bool, second_value: [u32; 3], log: &mut Log) -> [u32; 3] {
    if has_first {
        log.rec("stub_a_virtual(out,f)");
        [0; 3]
    } else {
        log.rec("stub_b_virtual()");
        second_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firing_branches() {
        let mut log = Log::default();
        let mut s = FiringState { busy: false, start: 0.0, field14: 4.0, field18: 2.0, field1c: 1.0 };
        assert!(!request_firing_position(&mut s, 3.0, true, true, true, true, false, &mut log));
        assert!(request_firing_position(&mut s, 9.0, true, true, true, true, true, &mut log));
        assert!(!s.busy);
        assert!(request_firing_position(&mut s, 9.0, false, true, true, true, false, &mut log));
        assert!(s.busy); // canon leaves busy set in the spot branch
    }

    #[test]
    fn engage_lines() {
        let mut log = Log::default();
        let d = EngageDebug {
            state: 7, min_range: 0.0, max_range: 0.0, hold: (0.0, 1.0), dodge: (0.0, 2.0),
            had_los: true, dodge_check: true, has_target: false, target_distance: 0.0,
            last_failed_start: 0.0, fallback_state: -2,
        };
        let lines = engage_debug_text(&d, 1.0, &mut log);
        assert_eq!(lines.len(), 3);
        assert!(lines[2].contains("LOS check failed"));
    }

    #[test]
    fn use_item_flow() {
        let mut log = Log::default();
        let mut started = false;
        let mut state = 0;
        let mut flag = false;
        use_combat_item(0, true, true, false, &mut started, 0x2f, &mut state, &mut flag, &mut log);
        assert!(started && state == 0);
        use_combat_item(0, true, true, false, &mut started, 0x2f, &mut state, &mut flag, &mut log);
        assert_eq!(state, 2);
        assert!(flag);
    }

    #[test]
    fn refresh_and_vector() {
        let mut log = Log::default();
        refresh_dispatch(3, 0, true, &mut log);
        assert_eq!(log.0, vec!["finish_sibling()", "reset_sibling()", "context_call(context_value)"]);
        assert_eq!(vector_out(false, [1, 2, 3], &mut log), [1, 2, 3]);
    }
}
