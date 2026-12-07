//! Module m10: batch 11 (path walk, dialogue ctor, open, cycler, events).
use super::Stream;

// ---- v007e9750: path following step: dialogue -> 0. Delta selection:
// global-check or self-check seam -> const A / timescale seam; else when
// the state byte is clear -> const B / timescale, refined by the process
// last-update computation when a process exists. Index past the end -> 5.
// Walk nodes while travel budget lasts: consume whole segments (value16
// accumulates each segment length), set heading seam, transition nodes go
// through the step seam (-2/-1 -> 3, 1 -> place seam + 0), plain nodes
// place + maybe 0 or advance; reaching the end -> 5. Partial segment:
// scale = 1 - (dist - travel)/dist (0 when dist==0), move fractionally,
// final place seam and the last-node arrival check -> maybe 5.
pub fn v007e9750(
    in_dialogue: bool,
    global_override: bool,
    state0f8: bool,
    process_last_hour: Option<f32>,
    clock_rate: f64,
    const_a: f64,
    const_b: f64,
    now_global: f64,
    index: &mut usize,
    node_count: usize,
    speed: f32,
    delta: f32,
    nodes: &[[f32; 3]],
    transitions: &[bool],
    step_results: &[i32],
    actor_pos: [f32; 3],
    idle: bool,
    center_radius: f32,
    value16: &mut f32,
    log: &mut Vec<String>,
) -> i32 {
    if in_dialogue { return 0; }
    // The time step is computed here, in three branches: a global override
    // divides the first constant by the clock rate; otherwise, when the
    // state flag is clear, the second constant is divided by the clock
    // rate and, when a process view exists, replaced by the elapsed-time
    // expression built from its last-update hour (reloaded as a float).
    let mut fdelta = delta;
    if global_override {
        fdelta = (const_a / clock_rate) as f32;
    } else if !state0f8 {
        fdelta = (const_b / clock_rate) as f32;
        if let Some(last_hour) = process_last_hour {
            let elapsed = (now_global - last_hour as f64) * const_a;
            fdelta = (elapsed / clock_rate) as f32;
        }
    }
    if *index >= node_count { return 5; }
    let mut travel = speed * fdelta;
    let mut current = actor_pos;
    let mut dist_to_node = 0.0f32;
    while travel >= 0.0 {
        let next = nodes[*index];
        let d = [next[0] - current[0], next[1] - current[1], next[2] - current[2]];
        dist_to_node = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if travel >= dist_to_node {
            *value16 += dist_to_node;
            travel -= dist_to_node;
            current = next;
            log.push("heading".into());
            if transitions[*index] {
                match step_results[*index] {
                    -2 | -1 => return 3,
                    1 => {
                        log.push("place".into());
                        return 0;
                    }
                    _ => {}
                }
            } else {
                log.push("place".into());
                if idle { return 0; }
                *index += 1;
            }
            if *index >= node_count { return 5; }
        } else {
            break;
        }
    }
    let scale = if dist_to_node != 0.0 { 1.0 - (dist_to_node - travel) / dist_to_node } else { 0.0 };
    let next = nodes[*index];
    let moved = [(next[0] - current[0]) * scale, (next[1] - current[1]) * scale, (next[2] - current[2]) * scale];
    *value16 += (moved[0] * moved[0] + moved[1] * moved[1]).sqrt();
    log.push("heading".into());
    log.push("place".into());
    if idle { return 0; }
    if *index + 1 == node_count && center_radius + travel >= dist_to_node {
        *index += 1;
        return 5;
    }
    0
}

// ---- v007eaf40: dialogue package ctor: store topic (+refcount seam),
// speaker, target; speaker reset seam; register with the player seam;
// the exact field initialisation tuple is returned in body order:
// (a8, ac, value, 8c, 94, bd, 98, be, bf, c0, bc=true, c1, 9c, c4, c8=50,
// b8=arg, a0=arg, c2, cc=true).
pub fn v007eaf40(has_topic: bool, arg_unk: i32, arg_bd: bool, arg_a0: bool, log: &mut Vec<String>) -> (i32, i32, f32, i32, i32, bool, bool, bool, bool, bool, bool, bool, i32, i32, i32, i32, bool, bool, bool) {
    if has_topic { log.push("topic_refcount".into()); }
    log.push("speaker_reset".into());
    log.push("player_register".into());
    // Field initializations in canon order: unkA8, unkAC, package value,
    // unk8C, unk94, arg BD, unk98, unkBE, unkBF, unkC0, unkBC, unkC1,
    // unk9C, unkC4, unkC8 (=50), unkB8 (=arg), arg A0, unkC2, unkCC.
    (0, 0, 0.0, 0, 0, arg_bd, false, false, false, false, true, false, 0, 0, 50, arg_unk, arg_a0, false, true)
}

// ---- v007fae30: open/play: state=1, active=true, init seam, active=false;
// failed init -> false. Optional before seams in order; selection notify
// seam when a record is selected; loop the frame seam until it fails;
// result = index >= limit; close seam; optional after seams; return result.
pub fn v007fae30(
    init_ok: bool,
    first: bool,
    second: bool,
    has_selection: bool,
    frames: &[bool],
    index: i32,
    limit: i32,
    log: &mut Vec<String>,
) -> bool {
    log.push("state1_active".into());
    log.push("init".into());
    if !init_ok { return false; }
    if first { log.push("before_first".into()); }
    if second { log.push("before_second".into()); }
    if has_selection { log.push("notify_selection".into()); }
    for &f in frames {
        if !f { break; }
        log.push("frame".into());
    }
    let result = index >= limit;
    log.push("close".into());
    if first { log.push("after_first".into()); }
    if second { log.push("after_second".into()); }
    result
}

// ---- v007ee540: nearest-entry cycler: no key -> nothing. Select index 0
// via the select seam, flag=true; empty -> return. Current ref null ->
// return. Iterate n times: remember index/flag, step seam, entry seam
// (null entry continues), filter seam rejects the key -> skip; next entry
// seam null -> break; distance squared XY from the PREVIOUS position to
// the target pos; strictly smallest wins (best starts at the global seam
// value). Finally apply the best selection seam and restore its flag;
// flag is set true at the end regardless.
pub fn v007ee540(
    has_key: bool,
    count: usize,
    positions: &[[f32; 3]],
    filter_ok: &[bool],
    target: [f32; 3],
    state: &mut (usize, bool),
    log: &mut Vec<String>,
) {
    if !has_key { return; }
    log.push("select0".into());
    state.1 = true;
    if count == 0 { return; }
    let mut best = f32::MAX; // global threshold seam value
    let mut best_index = 0usize;
    let mut best_flag = true;
    let mut found = false;
    let mut last = positions[0];
    for i in 0..count {
        let cur_index = state.0;
        let cur_flag = state.1;
        let p = last;
        log.push("step".into());
        if !filter_ok[i] { continue; }
        if i + 1 >= positions.len() { break; }
        last = positions[i + 1];
        let d = [p[0] - target[0], p[1] - target[1]];
        let dist_sq = d[1] * d[1] + d[0] * d[0];
        if dist_sq < best {
            best = dist_sq;
            best_index = cur_index;
            best_flag = cur_flag;
            found = true;
        }
    }
    if found {
        log.push(format!("select:{}", best_index));
        state.0 = best_index;
        state.1 = best_flag;
    }
    state.1 = true;
}

// ---- v007ee690: resolve the reference array in place: resolved entries
// get the refcount seam; unresolved entries decrement the index (floor 0),
// are fast-removed, and the loop index/count step back. Then target = the
// buffer's current seam; no sub-object -> return. Lazy-init the cached sub
// seam; when the select seam fails, run the cycler seam; when references
// remain and the flag is set, apply the target to the current entry's list
// seam when both exist.
pub fn v007ee690(
    refs_in: Vec<Option<u32>>,
    resolve: &dyn Fn(u32) -> Option<u32>,
    index: &mut usize,
    has_sub: bool,
    unk18: &mut Option<u32>,
    sub_token: u32,
    select_ok: bool,
    flag: bool,
    log: &mut Vec<String>,
) -> Vec<u32> {
    let mut refs: Vec<u32> = Vec::new();
    let mut i = 0usize;
    let mut items: Vec<Option<u32>> = refs_in;
    while i < items.len() {
        match items[i] {
            Some(id) => match resolve(id) {
                Some(nid) => {
                    log.push(format!("refcount:{}", nid));
                    items[i] = Some(nid);
                    i += 1;
                }
                None => {
                    *index = index.saturating_sub(1);
                    items.swap_remove(i);
                }
            },
            None => {
                *index = index.saturating_sub(1);
                items.swap_remove(i);
            }
        }
    }
    for it in items.into_iter().flatten() { refs.push(it); }
    log.push("take_target".into());
    if !has_sub { return refs; }
    if unk18.is_none() {
        *unk18 = Some(sub_token);
        log.push("init_unk18".into());
    }
    if !select_ok { log.push("cycle".into()); }
    if !refs.is_empty() && flag { log.push("apply_to_list".into()); }
    refs
}

// ---- v007e9c40: counted list load with block diagnostics: base seam;
// chunked mode reads the tag: mismatch with a header emits the error seam;
// reads blockStart (cursor) and blockLength. Reads count (2B); per entry
// reads a signed byte type + u16 index and registers via the manager seam.
// Non-chunked mode returns here. Chunked epilogue: compare cursor against
// blockStart+blockLength and emit the ahead/behind diagnostic seam (two
// variants with/without a header). Modelled on positions.
pub fn v007e9c40(
    chunked: bool,
    tag_ok: bool,
    has_header: bool,
    entries: &[(i8, u16)],
    end_pos: u32,
    block_start: u32,
    block_len: u16,
    log: &mut Vec<String>,
) {
    log.push("base".into());
    if chunked && !tag_ok && has_header { log.push("error_bad_tag".into()); }
    for &(t, ix) in entries {
        log.push(format!("register:{}:{}", t, ix));
    }
    if !chunked { return; }
    let expect = block_start + block_len as u32;
    if end_pos > expect { log.push("diag_ahead".into()); }
    else if end_pos < expect { log.push("diag_behind".into()); }
}

// ---- v007e04c0: event dispatch: events 1-4 -> state 7, update seam,
// apply seam (1), return. Events 5/6: run the check seam; when the path
// flag is clear: event 6 with state != 7 sets state 3 + update seam;
// either way update seam and return. When the check returns 1 -> return.
// When the path has entries and the current entry is within the squared
// radius seam of the target position -> return. Else state 7, apply seam,
// extra update seams in body order.
pub fn v007e04c0(
    event: i32,
    state: &mut i32,
    check_result: i32,
    path_flag: bool,
    path_entries: i32,
    within_radius: bool,
    log: &mut Vec<String>,
) {
    match event {
        1 | 2 | 3 | 4 => {
            *state = 7;
            log.push("update_a".into());
            log.push("apply1".into());
        }
        5 | 6 => {
            if !path_flag {
                if event == 6 && *state != 7 {
                    *state = 3;
                    log.push("update_a".into());
                    return;
                }
                log.push("update_a".into());
                return;
            }
            if check_result == 1 { return; }
            if path_entries > 0 && within_radius { return; }
            *state = 7;
            log.push("apply1".into());
            log.push("update_b".into());
            log.push("update_a".into());
        }
        _ => {}
    }
}

// ---- v007f0470: area scan setup: clear the array, clear three flags;
// radius = global seam; position/id from the actor; when a cell exists use
// its position seam and its count seam as radius when positive; when the
// leader field exists, override position/id with it. Run the finder seam
// with the callback (the f0140 seam). Then cell flag bit0 with an extra
// object whose byte is set: append item kind 2 and set flag35; cell flag
// bit5: append item kind 3. (The body dereferences the cell after the
// finder even when it was null — original UB, recorded; draft guards it.)
pub fn v007f0470(
    cell: Option<(u32, i32, u32, [f32; 3])>,
    leader: Option<(u32, [f32; 3])>,
    actor: (u32, [f32; 3]),
    extra_ok: bool,
    radius_seam: f32,
    log: &mut Vec<String>,
) -> (Vec<i32>, [bool; 3], f32) {
    let mut items: Vec<i32> = Vec::new();
    let mut flags = [false; 3];
    let mut radius = radius_seam; // global radius seam (named constant)
    let (mut id, mut pos) = actor;
    let mut cell_flags = 0u32;
    if let Some((cf, n, cid, cell_pos)) = cell {
        cell_flags = cf;
        pos = cell_pos;
        let _ = cid;
        if n > 0 { radius = n as f32; }
    }
    if let Some((lid, lpos)) = leader {
        pos = lpos;
        id = lid;
    }
    let _ = (id, pos);
    log.push("find".into());
    if let Some((cf, _, _, _)) = cell { let _ = cf; }
    if (cell_flags & 1) != 0 && extra_ok {
        items.push(2);
        flags[0] = true;
    }
    if (cell_flags >> 5) & 1 != 0 {
        items.push(3);
    }
    let _ = &mut flags;
    (items, flags, radius)
}
