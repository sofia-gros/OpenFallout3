//! Module m11: batch 12 (alarm save, choice callback, debug print, doors).
use super::Stream;

// ---- v007ea020: alarm block save: chunked tag + length placeholder; five
// 4-byte values; four form ids (0 when the reference is absent) via the id
// writer seam; counted form list with backpatched u16 count; debug report
// seam; chunked length backpatch with the overflow error seam.
pub fn v007ea020(
    chunked: bool,
    values: [u32; 5],
    refs4: [Option<u32>; 4],
    forms: &[u32],
    debug_on: bool,
    has_header: bool,
    log: &mut Vec<String>,
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut len_pos: Option<usize> = None;
    if chunked {
        out.extend_from_slice(&0x424c4f4bu32.to_le_bytes());
        len_pos = Some(out.len());
        out.extend_from_slice(&[0, 0]);
    }
    for v in values { out.extend_from_slice(&v.to_le_bytes()); }
    for r in refs4 { out.extend_from_slice(&r.unwrap_or(0).to_le_bytes()); }
    let count_pos = out.len();
    out.extend_from_slice(&[0, 0]);
    let mut count: u16 = 0;
    for &id in forms {
        out.extend_from_slice(&id.to_le_bytes());
        count += 1;
    }
    out[count_pos] = count as u8;
    out[count_pos + 1] = (count >> 8) as u8;
    if debug_on && has_header { log.push("report".into()); }
    if let Some(lp) = len_pos {
        if out.len() > lp + 0xffff { log.push("overflow_error".into()); }
        let len = (out.len() - lp) as u16;
        out[lp] = len as u8;
        out[lp + 1] = (len >> 8) as u8;
    }
    out
}

// ---- v007f0140: choice callback. NOTE: every path returns false; the side
// effects are the point. Gates in order: planner null, actor/base null,
// target null or any of its three flag bits (5, 14, 11), actor-can-activate
// with failed reach check, permissions null, target busy seam. Then by the
// target base type: 48 = marker choice (category 4) when flag8 clear and
// the linked checks pass and the marker-match seam hits; 42/43 = actor
// choice (5) when flag4 clear, target is an actor, and target is neither
// the player seam nor the actor; 39 = furniture: object/furniture/data
// null-or-zero early-outs (return false immediately), then three branches
// adding category 1 (flag37) or category 0 (flag36); 29/47 = choice (2,
// flag35) when flag bit0 clear and linked checks pass.
pub fn v007f0140(
    has_planner: bool,
    actor_ok: bool,
    target: Option<(u32, u32)>,
    can_activate: bool,
    reach_ok: bool,
    has_permissions: bool,
    target_busy: bool,
    base_type: u32,
    perms: u8,
    linked_ok: bool,
    marker_match: bool,
    is_actor_target: bool,
    is_player: bool,
    is_self: bool,
    furniture: Option<(u16, bool, bool)>,
    added: &mut Vec<(i32, bool, bool, bool)>,
) -> bool {
    if !has_planner { return false; }
    if !actor_ok { return false; }
    let (_, tflags) = match target { Some(t) => t, None => return false };
    if (tflags >> 5) & 1 == 1 || (tflags >> 14) & 1 == 1 || (tflags >> 11) & 1 == 1 { return false; }
    if can_activate && !reach_ok { return false; }
    if !has_permissions { return false; }
    if target_busy { return false; }
    let flag_clear = |bit: u32| (perms >> bit) & 1 == 0;
    match base_type {
        48 => {
            if flag_clear(3) && linked_ok && marker_match {
                added.push((4, false, false, false));
            }
        }
        42 | 43 => {
            if flag_clear(2) && is_actor_target && !is_player && !is_self {
                added.push((5, false, false, false));
            }
        }
        39 => {
            let (data, add40, add30) = match furniture { Some(f) => f, None => return false };
            if data == 0 { return false; }
            if flag_clear(1) && add40 && linked_ok {
                added.push((1, false, false, true));
            } else if !flag_clear(4) && add30 && linked_ok {
                added.push((0, false, true, false));
            } else if !flag_clear(4) && !add30 && !add40 && linked_ok {
                added.push((0, false, true, false));
            }
        }
        29 | 47 => {
            if flag_clear(0) && linked_ok {
                added.push((2, true, false, false));
            }
        }
        _ => {}
    }
    false
}

// ---- v007e1730: debug print: position line seam, then the path-state
// string (switch with the rotating/static-avoidance/moving sub-choice and
// the 6/7 shared label), then the avoid-state string (detect suffix with
// the value when state is 1 or 4 and the detect field > 0). Returns the
// two composed lines.
pub fn v007e1730(path_state: i32, dc: bool, de: bool, avoid_state: i32, detect: f32, pos: [f32; 3], print: &mut Vec<String>) -> (String, String) {
    print.push(format!("DetailedPathHandler: Actor's Position {:.0} {:.0} {:.0}", pos[0], pos[1], pos[2]));
    let path_label = match path_state {
        1 => "Initializing",
        2 => if dc { "Rotating" } else if de { "Static Avoidance" } else { "Moving" },
        3 => "Moving While Waiting",
        4 => "Waiting For Updated Path",
        5 => "Goal Reached",
        6 | 7 => "Rotating without path",
        _ => "Invalid",
    };
    let mut avoid = String::from("Actor Avoid State: ");
    match avoid_state {
        1 => {
            avoid.push_str("OK");
            if detect > 0.0 { avoid.push_str(&format!(" :detect {:.6}", detect)); }
        }
        2 => avoid.push_str("Waiting"),
        3 => avoid.push_str("Repathing (building)"),
        4 => {
            avoid.push_str("Repath ignore");
            if detect > 0.0 { avoid.push_str(&format!(" :detect {:.6}", detect)); }
        }
        5 => avoid.push_str("Failed"),
        _ => avoid.push_str("Invalid"),
    }
    let path_line = format!("Pathing State: {}", path_label);
    print.push(path_line.clone());
    print.push(avoid.clone());
    (path_line, avoid)
}

// ---- v007e5cd0: door state machine: state 0: with a door id whose form
// resolves as a reference and whose status seam is 3, when the request is
// not ready and the path probe seam passes: open seam failure -> state 2,
// success -> adopt + refcount seam + state 1; returns the state in that
// sub-path, else falls through to state=0. State 1: no current -> state 2;
// status 2 -> stay 1; status 1 -> clear current, state 0; other -> 0
// (state field unchanged? the body returns 0 without writing state except
// in the listed branches — modelled as returning 0 with state kept).
// State 2 -> 2. Default -> state=0, return 0.
pub fn v007e5cd0(
    state: &mut i32,
    door_status: Option<i32>,
    request_ready: bool,
    probe_ok: bool,
    open_ok: bool,
    current: &mut Option<u32>,
    log: &mut Vec<String>,
) -> i32 {
    match *state {
        0 => {
            if let Some(3) = door_status {
                if !request_ready && probe_ok {
                    if !open_ok {
                        *state = 2;
                    } else {
                        log.push("adopt_door".into());
                        *state = 1;
                    }
                    return *state;
                }
            }
            *state = 0;
            0
        }
        1 => {
            if current.is_none() {
                *state = 2;
                return *state;
            }
            match door_status {
                Some(2) => 1,
                Some(1) => {
                    *current = None;
                    *state = 0;
                    0
                }
                _ => 0,
            }
        }
        2 => 2,
        _ => {
            *state = 0;
            0
        }
    }
}

// ---- v007eb3f0: dialogue load (sibling shape of the ed640 loader): base
// seam; chunked tag check with the error seam; reads f90 (4B); version
// >= 0x6a reads a byte; three id reads land in f94, fb0, fb4 in order; the
// fourth id resolves into f8c via the cast seam. Version >= 0x20: read a
// u16 count; when non-zero build the conversation seam, read item index
// (-1 -> none) and response index (only resolved when item exists and
// index != -1). Version < 0x20 mirrors the old-conversation rebuild of the
// eb7f0 body at seam level. Chunked epilogue diagnostics as in ed640.
pub fn v007eb3f0(
    chunked: bool,
    tag_ok: bool,
    has_sound: bool,
    version: u32,
    conv_count: u16,
    item_index: i16,
    response_index: i16,
    timestamp: u32,
    w18: u16,
    flag_ts: u32,
    log: &mut Vec<String>,
) -> (Option<i32>, Option<i32>) {
    log.push("base".into());
    if chunked && !tag_ok && has_sound { log.push("error_bad_tag".into()); }
    log.push("read_f90".into());
    if version >= 0x6a { log.push("read_f98".into()); }
    log.push("read_ids".into());
    let mut item = None;
    let mut response = None;
    if version >= 0x20 {
        if conv_count != 0 {
            log.push("new_conversation".into());
            if item_index != -1 {
                item = Some(item_index as i32);
                if response_index != -1 { response = Some(response_index as i32); }
            }
        }
    } else {
        log.push("old_conversation_path".into());
        // The pre-0x20 path keeps the raw field values as read.
        item = Some(item_index as i32);
        response = Some(response_index as i32);
    }
    if chunked {
        let expect = w18 as u32 + flag_ts;
        if timestamp > expect { log.push("diag_ahead".into()); }
        else if timestamp < expect { log.push("diag_behind".into()); }
    }
    (item, response)
}

// ---- v007fa9b0: video file frame: player gate seam -> false. When not
// paused: when the wait seam says ready, run the frame pump seam (decoded
// counter++ when it produced a frame), next-frame seam, frame++. When the
// wait seam blocks and state != 2: sleep seam, return true. Then clear
// seam; optional viewport clip seam; present seams around the draw seam
// (fa450); state != 2 reset seam; optional full viewport restore seam;
// at/past the frame count without looping -> false, else true.
pub fn v007fa9b0(
    gate_ok: bool,
    paused: bool,
    wait_ready: bool,
    state: i32,
    clip_on: bool,
    frame: &mut u32,
    decoded: &mut u32,
    total_frames: u32,
    looping: bool,
    pump_produced: bool,
    log: &mut Vec<String>,
) -> bool {
    if !gate_ok { return false; }
    if !paused {
        if wait_ready {
            if pump_produced { *decoded += 1; }
            log.push("next_frame".into());
            *frame += 1;
        } else if state != 2 {
            log.push("sleep1".into());
            return true;
        }
    }
    log.push("clear".into());
    if clip_on { log.push("clip_set".into()); }
    log.push("present_a".into());
    log.push("draw".into());
    log.push("present_b".into());
    if state != 2 { log.push("reset_view".into()); }
    if clip_on { log.push("clip_restore".into()); }
    if *frame >= total_frames && !looping { return false; }
    true
}

// ---- v007e0ae0: action advance driver: phase > 0 branch: actor-ready
// seam true -> flag=false, set location seam, policy step seam A: -1/0 ->
// state 7 + apply seam + return; actor not ready -> flag=true. Phase == 0
// branch mirrors it with step seam B at index 0 and the extra actor flag
// seam before state 7. Then: flag set -> adopt first/last from the policy
// seams and create action kind A (adopting + deleting the old); else
// first=0, last=count-1, delete old, create kind B. Finally advance the
// action seam and dispatch its result through the event seam (e04c0).
pub fn v007e0ae0(
    phase: i32,
    actor_ready: bool,
    step_result: i32,
    policy_first: u16,
    policy_last: u16,
    policy_count: u32,
    has_old_action: bool,
    state: &mut i32,
    log: &mut Vec<String>,
) -> Option<(u16, u16, &'static str)> {
    let flag;
    if phase > 0 {
        if actor_ready {
            flag = false;
            log.push("set_location".into());
            match step_result {
                -1 | 0 => {
                    *state = 7;
                    log.push("apply".into());
                    return None;
                }
                _ => {}
            }
        } else {
            flag = true;
        }
    } else {
        if !actor_ready {
            flag = true;
            log.push("set_location".into());
            match step_result {
                -1 | 0 => {
                    log.push("actor_flag".into());
                    *state = 7;
                    log.push("apply".into());
                    return None;
                }
                _ => {}
            }
        } else {
            flag = false;
        }
    }
    let out = if flag {
        log.push("create_a".into());
        log.push("adopt_old".into());
        if has_old_action { log.push("delete_old".into()); }
        (policy_first, policy_last, "A")
    } else {
        if has_old_action { log.push("delete_old".into()); }
        log.push("create_b".into());
        (0, (policy_count - 1) as u16, "B")
    };
    log.push("advance".into());
    log.push("dispatch".into());
    Some(out)
}
