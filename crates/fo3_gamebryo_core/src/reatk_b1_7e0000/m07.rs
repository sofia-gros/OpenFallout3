//! Module m07: batch 8 (dialogue resolve, candidate check, tiles, patrol).
use super::Stream;

// ---- v007eb7f0: dialogue post-load: base seam; resolve target (from its
// stored id), speaker, listener in that order (note the body's crossed
// local names: target is resolved first). Version >= 32 with a conversation
// -> refresh seam only. Version < 32 with a marker: build a new conversation
// from speaker+listener+topic seams; item = marker index (short of the old
// item field) via the item seam unless -1; response likewise from the item
// unless item null or index -1; then set-item and set-response seams.
pub fn v007eb7f0(
    ids: [u32; 3],
    version: u32,
    has_conversation: bool,
    item_index: i16,
    response_index: i16,
    resolve: &dyn Fn(u32) -> Option<u32>,
    log: &mut Vec<String>,
) -> [Option<u32>; 3] {
    log.push("base".into());
    let resolved = [resolve(ids[0]), resolve(ids[1]), resolve(ids[2])];
    if version >= 32 && has_conversation {
        log.push("refresh_conversation".into());
    }
    if version < 32 && has_conversation {
        log.push("new_conversation".into());
        if item_index != -1 {
            log.push(format!("item:{}", item_index));
            if response_index != -1 { log.push(format!("response:{}", response_index)); }
        }
        log.push("set_item".into());
        log.push("set_response".into());
    }
    resolved
}

// ---- v007ecd70: candidate predicate: reject null/disabled/deleted/
// persistent subject, null other, the sentinel base-form seam, or a null
// parent seam. Threshold b = (global target set and its predicate seam)
// ? big constant seam : small constant seam. When dist(subject, global) > b
// or > dist(subject, other): optional linked-ref detour (flag bit0 set and
// not already linked: destination required and the reach seam must pass),
// then the path seam must pass; publish the subject seam and return true.
pub fn v007ecd70(
    subject: Option<u32>,
    flags: u32,
    other: Option<u32>,
    base_is_sentinel: bool,
    has_parent: bool,
    threshold_b: f32,
    p_obj: f32,
    dist_other: f32,
    linked: Option<(u32, bool)>,
    reach_ok: bool,
    path_ok: bool,
    published: &mut Option<u32>,
) -> bool {
    let a1 = match subject { Some(v) => v, None => return false };
    if (flags >> 5) & 1 == 1 { return false; }
    if (flags >> 14) & 1 == 1 { return false; }
    if (flags >> 11) & 1 == 1 { return false; }
    if other.is_none() { return false; }
    if base_is_sentinel { return false; }
    if !has_parent { return false; }
    // threshold_b is the named seam for the two global constant floats,
    // chosen by the caller from the global target state exactly as the
    // body does; p_obj is the distance seam to that global target.
    if p_obj > threshold_b || p_obj > dist_other {
        if let Some((dest, flag_ok)) = linked {
            if flag_ok {
                let _ = dest;
                if !reach_ok { return false; }
            }
        }
        if !path_ok { return false; }
        *published = Some(a1);
        return true;
    }
    false
}

// ---- v007f9a40: tile cursor: when u14 < u20 and the lock seam succeeds,
// write bits/pitch outs, k = (u2c!=0) + u24, row = u14/k, col = u14 - k*row,
// x = col*tile, y = row*tile, w = col>=u24 ? u2c : tile, h = row>=u28 ?
// u30 : tile; advance u14 and return 1. Otherwise (incl. lock failure)
// reset u14 to 0 and return 0.
pub fn v007f9a40(
    state: &mut (u32, u32),
    u24: u32,
    u28: u32,
    u2c: u32,
    u30: u32,
    tile: u32,
    lock_ok: bool,
) -> Option<(u32, u32, u32, u32)> {
    let (u14, u20) = *state;
    if u14 < u20 {
        if !lock_ok {
            state.0 = 0;
            return None;
        }
        let k = (u2c != 0) as u32 + u24;
        let row = u14 / k;
        let col = u14 - k * row;
        let x = col * tile;
        let y = row * tile;
        let w = if col >= u24 { u2c } else { tile };
        let h = if row >= u28 { u30 } else { tile };
        state.0 = u14 + 1;
        return Some((x, y, w, h));
    }
    state.0 = 0;
    None
}

// ---- v007f2cc0: register a ref pair: linked = ref's linked seam; scan for
// an existing (ref, linked) pair; grow the array seam when absent; write
// ref, re-read linked (hasLinked = non-null), active = true; refcount seam
// on ref and on linked when present; pair update seam; bounds seam.
pub fn v007f2cc0(
    pairs: &mut Vec<(u32, Option<u32>, bool, bool)>,
    ref_id: u32,
    linked: Option<u32>,
    log: &mut Vec<String>,
) {
    let mut idx = pairs.iter().position(|p| p.0 == ref_id && p.1 == linked);
    if idx.is_none() {
        log.push("grow".into());
        pairs.push((0, None, false, false));
        idx = Some(pairs.len() - 1);
    }
    let i = idx.unwrap();
    pairs[i].0 = ref_id;
    pairs[i].1 = linked;
    pairs[i].2 = linked.is_some();
    pairs[i].3 = true;
    log.push(format!("refcount:{}", ref_id));
    if let Some(l) = linked { log.push(format!("refcount:{}", l)); }
    log.push("pair_update".into());
    log.push("bounds".into());
}

// ---- v007fa450: tiled grid draw: setup seam, three render-state seams
// (z off, zwrite off, colorwrite 15); per row: per column set texture seam
// (advancing) + quad seam (tile x tile); optional right-edge quad per row;
// optional bottom row of quads + corner; restore z/zwrite on, texture null.
// Returns the quad list as (x, y, w, h) in draw order.
pub fn v007fa450(
    columns: u32,
    rows: u32,
    edge_w: i32,
    edge_h: i32,
    tile: i32,
    start: (f32, f32),
    scale: (f32, f32),
    log: &mut Vec<String>,
) -> Vec<(f32, f32, i32, i32)> {
    log.push("setup".into());
    log.push("rs_z_off".into());
    log.push("rs_zwrite_off".into());
    log.push("rs_color_15".into());
    let step_x = tile as f32 * scale.0;
    let step_y = tile as f32 * scale.1;
    let mut quads = Vec::new();
    let mut y = start.1;
    for _ in 0..rows {
        let mut x = start.0;
        for _ in 0..columns {
            quads.push((x, y, tile, tile));
            x += step_x;
        }
        if edge_w != 0 { quads.push((x, y, edge_w, tile)); }
        y += step_y;
    }
    if edge_h != 0 {
        let mut x = start.0;
        for _ in 0..columns {
            quads.push((x, y, tile, edge_h));
            x += step_x;
        }
        if edge_w != 0 { quads.push((x, y, edge_w, edge_h)); }
    }
    log.push("rs_z_on".into());
    log.push("rs_zwrite_on".into());
    log.push("texture_null".into());
    quads
}

// ---- v007eeb40: patrol chain build: start = location's start seam, else
// the actor's linked seam. Clear the node list, looping=false. Walk: mark
// + append each ref, advance via linked seam; on revisiting a known ref:
// when not patrolling, overwrite the last slot (size-1 seam index) with it;
// when patrolling set looping and record the loop index; stop either way.
// Returns whether any node was collected.
pub fn v007eeb40(
    start: Option<u32>,
    patrolling: bool,
    next: &dyn Fn(u32) -> Option<u32>,
    state: &mut (bool, i32),
    log: &mut Vec<String>,
) -> Vec<u32> {
    let mut nodes: Vec<u32> = Vec::new();
    state.0 = false;
    let mut cur = start;
    while let Some(r) = cur {
        log.push(format!("register:{}", r));
        nodes.push(r);
        let nxt = next(r);
        let nxt = match nxt { Some(v) => v, None => break };
        if let Some(pos) = nodes.iter().position(|&x| x == nxt) {
            if !patrolling {
                let last = nodes.len() - 1;
                nodes[last] = nxt;
            } else {
                state.0 = true;
                state.1 = pos as i32;
            }
            break;
        }
        cur = Some(nxt);
    }
    nodes
}

// ---- v007ebbd0: dialogue package load: base seam; five form reads, topic
// resolve seam; scalar reads (4, then ten 1-byte/4-byte in body order);
// version >= 3 adds one byte; has-responses byte; when set: build the list
// seam, read the response index (u16, 0xffff = none) and select, then the
// child index likewise (only when a response was selected).
pub fn v007ebbd0(
    s: &mut Stream,
    version: u32,
    has_responses: bool,
    response_index: u16,
    child_index: u16,
    log: &mut Vec<String>,
) -> (Option<u16>, Option<u16>) {
    log.push("base".into());
    for _ in 0..5 { s.read(4); }
    log.push("resolve_topic".into());
    s.read(4);
    for sz in [4usize, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 1] { s.read(sz); }
    if version >= 3 { s.read(1); }
    let _ = has_responses;
    s.read(1); // hasResponses flag byte read by the body
    if !has_responses { return (None, None); }
    log.push("build_list".into());
    s.read(2);
    let selected = if response_index != 0xffff { Some(response_index) } else { None };
    s.read(2);
    let child = if selected.is_some() && child_index != 0xffff { Some(child_index) } else { None };
    (selected, child)
}

// ---- v007e13a0: heading turn check: busy -> false. Normalize time into
// [0, 2pi) via fmod (negative times get +2pi first). diff = |angle-diff
// seam|; limit = force ? limit A seam : (weapon limit flag 0x200 and the
// useWeaponLimit arg ? limit B seam : limit A). When diff > limit: set
// positive from the seam's signed out, store angle = time, result = true,
// run the approach seam, set the field from the global seam when the actor
// sub-check fails, notify the weapon seam, return true.
pub fn v007e13a0(
    busy: bool,
    mut time: f32,
    force: bool,
    use_weapon_limit: bool,
    weapon_flags: u32,
    heading_diff: (f32, f32),
    limit_a: f32,
    limit_b: f32,
    sub_check_ok: bool,
    state: &mut (f32, bool, bool),
    log: &mut Vec<String>,
) -> bool {
    if busy { return false; }
    const TAU: f32 = 6.2831855;
    if time < 0.0 { time = (time + TAU) % TAU; }
    else if time >= TAU { time = time % TAU; }
    let diff = heading_diff.0.abs();
    let limit = if force { limit_a } else if use_weapon_limit && (weapon_flags & 0x200) != 0 { limit_b } else { limit_a };
    if diff > limit {
        state.1 = heading_diff.1 > 0.0;
        state.0 = time;
        state.2 = true;
        log.push("approach".into());
        if !sub_check_ok { log.push("set_field94".into()); }
        log.push("weapon_notify".into());
        return true;
    }
    false
}
