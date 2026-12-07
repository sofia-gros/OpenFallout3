//! Module m08: batch 9 (block save, spline tether, door step, diagnostics).
use super::Stream;

// ---- v007ed0d0: counted block save: base seam; chunked mode writes the
// 0x424c4f4b tag + length placeholder; count placeholder, then one form-id
// write per list node until the empty tail node, backpatch count; then the
// a4 form id and a0 form id (0 when absent) through the id seam; then field
// writes 1,1,1,4,12,1,1 bytes; debug report seam; length backpatch.
pub fn v007ed0d0(
    chunked: bool,
    items: &[u32],
    ref_a4: Option<u32>,
    ref_a0: Option<u32>,
    fields: [u8; 4],
    a9_value: u8,
    debug_on: bool,
    has_header: bool,
    log: &mut Vec<String>,
) -> (Vec<u8>, u16) {
    log.push("base".into());
    let mut out: Vec<u8> = Vec::new();
    let mut len_pos: Option<usize> = None;
    if chunked {
        out.extend_from_slice(&0x424c4f4bu32.to_le_bytes());
        len_pos = Some(out.len());
        out.extend_from_slice(&[0, 0]);
    }
    let count_pos = out.len();
    out.extend_from_slice(&[0, 0]);
    let mut count: u16 = 0;
    for &id in items {
        out.extend_from_slice(&id.to_le_bytes());
        count += 1;
    }
    out[count_pos] = count as u8;
    out[count_pos + 1] = (count >> 8) as u8;
    out.extend_from_slice(&ref_a4.unwrap_or(0).to_le_bytes());
    out.extend_from_slice(&ref_a0.unwrap_or(0).to_le_bytes());
    out.push(fields[0]); out.push(fields[1]); out.push(fields[2]);
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&[0; 12]);
    out.push(fields[3]); out.push(a9_value);
    log.push("fields_written".into());
    if debug_on && has_header { log.push(format!("debug_report:{:#x}", 0x26a)); }
    if let Some(lp) = len_pos {
        let len = (out.len() - lp) as u16;
        out[lp] = len as u8;
        out[lp + 1] = (len >> 8) as u8;
    }
    (out, count)
}

// ---- v007e3220: spline tether advance: empty path -> nothing; at/past the
// last node -> tether = last waypoint position. Direction gates: mode bits
// 1/2/4/8 reject matching delta signs. Otherwise rotate delta by the
// heading matrix seam, sample ahead, and when the actor is behind or too
// close (nearest = max(speed2*4, radius^2)), walk splineT forward in 0.1
// steps while the conditions hold, then commit nodeIndex and notify seam.
// Modelled with point seams supplied by the caller.
pub fn v007e3220(
    count: usize,
    node_index: usize,
    move_mode: u32,
    delta: [f32; 3],
    radius: f32,
    spline_t: f32,
    sample: &dyn Fn(f32) -> [f32; 3],
    actor_pos: [f32; 3],
    rotate: &dyn Fn([f32; 3]) -> [f32; 3],
    path_length: &dyn Fn(f32) -> f32,
    state: &mut (f32, usize, [f32; 3], u32, f32, [f32; 3]),
) {
    if count == 0 { return; }
    if node_index + 1 >= count {
        state.2 = sample((count - 1) as f32);
        return;
    }
    if (move_mode & 1) != 0 && delta[1] < 0.0 { return; }
    if (move_mode & 2) != 0 && delta[1] > 0.0 { return; }
    if (move_mode & 4) != 0 && delta[0] > 0.0 { return; }
    if (move_mode & 8) != 0 && delta[0] < 0.0 { return; }
    let direction = rotate(delta);
    let mut tether = state.2;
    let mut d = [tether[0] - actor_pos[0], tether[1] - actor_pos[1], 0.0];
    let mut next = sample(spline_t + 0.1);
    for k in 0..3 { next[k] -= tether[k]; }
    d[2] = 0.0;
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut ahead = dot(direction, d);
    let mut along = dot(next, d);
    let mut dist2 = d[0] * d[0] + d[1] * d[1];
    let speed2 = dot(delta, delta);
    let nearest = (speed2 * 4.0).max(radius * radius);
    if ahead < 0.0 || along < 0.0 || dist2 < nearest {
        state.4 = path_length(spline_t);
        state.5 = tether;
        let last = (count - 1) as f32;
        let mut t = spline_t;
        if t >= last {
            state.0 = last;
            state.1 = last as usize;
            state.2 = sample(last);
            return;
        }
        let mut previous = ahead;
        t += 0.1;
        loop {
            tether = sample(t);
            let mut nx = sample(t + 0.1);
            for k in 0..3 { nx[k] -= tether[k]; }
            d = [tether[0] - actor_pos[0], tether[1] - actor_pos[1], 0.0];
            ahead = dot(direction, d);
            along = dot(nx, d);
            dist2 = d[0] * d[0] + d[1] * d[1];
            if t >= last { t = last; break; }
            if ahead < 0.0 || along < 0.0 {
                if previous > ahead { break; }
            } else if dist2 >= nearest { break; }
            previous = ahead;
            t += 0.1;
        }
        state.0 = t;
        state.1 = t as usize;
        state.2 = tether;
        state.3 += 1; // notify seam
    }
}

// ---- v007e92d0: path point step: move the actor (door-manager pair of
// seams when the global predicate holds, else the direct move seam); take
// the door at the current index and advance the index; a door whose open
// seam fails -> -1. When more points remain and the squared XY distance to
// the next node exceeds 10000: when the position differs from the actor
// position, emit the diagnostic seam (names via seams); return -2. Commit
// position = actor position; when the actor is idle and the global check
// seam is clear: reset value16, advance index again, return 1; else 0.
pub fn v007e92d0(
    door_mode: bool,
    door_ok: Option<bool>,
    index: &mut usize,
    total: usize,
    dist2_xy: f32,
    position_differs: bool,
    actor_idle: bool,
    global_clear: bool,
    actor_pos: [f32; 3],
    position: &mut [f32; 3],
    log: &mut Vec<String>,
) -> i32 {
    if door_mode {
        log.push("door_move".into());
        log.push("door_stop".into());
    } else {
        log.push("direct_move".into());
    }
    *index += 1;
    if let Some(ok) = door_ok {
        if !ok { return -1; }
    }
    if *index < total {
        if dist2_xy > 10000.0 {
            if position_differs { log.push("diagnostic".into()); }
            return -2;
        }
    }
    *position = actor_pos;
    if actor_idle && global_clear {
        log.push("reset_value16".into());
        *index += 1;
        return 1;
    }
    0
}

// ---- v007e50d0: path state save: five 12-byte vectors, then 25 four-byte
// fields in body order, two more 4-byte fields, state + two params + one
// value, nine 1-byte flags in the body's exact order (flag7 before flag6),
// elapsed, one 12-byte vector, one 4-byte field, target ref, counted
// avoid list. Sizes recorded on the stream.
pub fn v007e50d0(s: &mut Stream, avoid_items: &[u32], refs: &mut Vec<&'static str>, patches: &mut Vec<u32>) {
    for _ in 0..5 { s.write(0, 12); }
    for _ in 0..26 { s.write(0, 4); }
    for _ in 0..9 { s.write(0, 1); }
    s.write(0, 4);
    s.write(0, 12);
    s.write(0, 4);
    refs.push("target");
    let mut count = 0u32;
    for &it in avoid_items { if it != 0 { refs.push("avoid"); count += 1; } }
    patches.push(count);
}

// ---- v007ed640: diagnostic load: base seam; chunked mode reads the tag
// word: a mismatch with a bolt-sound record emits the error seam; reads the
// 2-byte count field; reads count ids head-inserting each (zero ids are
// dropped by the list itself); reads two ids into fields in reverse order
// (first read -> fa4, second -> fa0); reads 1,1,1,4,12,1 bytes; version
// >= 0x71 adds a byte; chunked mode compares the timestamp against
// w18+flag and emits the ahead/behind diagnostic seam (with or without a
// sound record). Returns the ref list.
pub fn v007ed640(
    chunked: bool,
    tag_ok: bool,
    has_sound: bool,
    ids: &[u32],
    version: u32,
    timestamp: u32,
    w18: u16,
    flag_ts: u32,
    fa4: u32,
    fa0: u32,
    fields_out: &mut [u32; 2],
    log: &mut Vec<String>,
) -> Vec<u32> {
    log.push("base".into());
    if chunked {
        if !tag_ok && has_sound { log.push("error_bad_tag".into()); }
        log.push("read_count_field".into());
    }
    let mut refs: Vec<u32> = Vec::new();
    for &id in ids {
        refs.insert(0, id);
    }
    log.push("read_fa4".into());
    fields_out[0] = fa4;
    log.push("read_fa0".into());
    fields_out[1] = fa0;
    log.push("read_field_block".into());
    if version >= 0x71 { log.push("read_fa9".into()); }
    if chunked {
        let expect = w18 as u32 + flag_ts;
        if timestamp > expect { log.push("diag_ahead".into()); }
        else if timestamp < expect { log.push("diag_behind".into()); }
    }
    refs
}

// ---- v007eacc0: destructor cleanup: only when the global manager exists
// and is not exiting: self-remove seam, unregister seam, erase this from
// the ref's receiver seam when present; for each extra node: unregister
// check seam, on failure the notify seam (0x10, 0); when the main ref is
// an actor, erase this from its receiver seam too; then walk the manager's
// node list for this object: clear busy seam when set, erase from each
// receiver seam. Finally clear + delete the extra list seam and clear the
// own list seam (both unconditional).
pub fn v007eacc0(
    manager_active: bool,
    extras: &[(u32, bool)],
    main_is_actor: bool,
    main_has_receiver: bool,
    nodes: &[(bool, bool)],
    log: &mut Vec<String>,
) {
    if manager_active {
        log.push("self_remove".into());
        log.push("unregister".into());
        if main_has_receiver { log.push("erase_from_main_receiver".into()); }
        for &(id, registered) in extras {
            if !registered { log.push(format!("notify:{}", id)); }
        }
        if main_is_actor && main_has_receiver { log.push("erase_from_main_receiver".into()); }
        for &(busy, has_recv) in nodes {
            if busy { log.push("clear_busy".into()); }
            if has_recv { log.push("erase_from_receiver".into()); }
        }
    }
    log.push("clear_extra".into());
    log.push("clear_list".into());
}

// ---- v007e41e0: request origin update: invalid solution or the global
// check -> state=0, return. value=0. When flag5: set the request origin
// from the stored origin and return. When state != 2: return. Set flag5;
// door-follow cases (flag3 / door path / flag1) snap origin+current to the
// actor, state=4, set origin from actor, return. Else compute the wait
// distance (setting seam, doubled when flags&0x200, times 2, capped by
// newLen * ratio seam) and step the spline seam forward or backward by
// the difference; then the tether fixup (skipped in interiors or when the
// cell check seam passes) snaps to the actor with state=4; the remaining
// path (new origin + avoidance scan + tangent set/clear) is seam level.
pub fn v007e41e0(
    valid: bool,
    global_check: bool,
    flag5: bool,
    state: i32,
    door_case: bool,
    flags: u32,
    new_len: f32,
    diff: f32,
    wait_setting: f32,
    ratio: f32,
    interior_or_cell_ok: bool,
    value: &mut f32,
    log: &mut Vec<String>,
) -> i32 {
    if !valid || global_check { return 0; }
    *value = 0.0;
    if flag5 {
        log.push("set_origin_stored".into());
        return state;
    }
    if state != 2 { return state; }
    log.push("flag5_set".into());
    if door_case {
        log.push("snap_to_actor".into());
        log.push("set_origin_actor".into());
        return 4;
    }
    let mut wait = wait_setting;
    if (flags & 0x200) != 0 { wait += wait_setting; }
    wait *= 2.0;
    if new_len < wait { wait = new_len * ratio; }
    if diff < wait {
        log.push(format!("step:+{}", wait - diff));
    } else {
        log.push(format!("step:-{}", diff - wait));
    }
    if !interior_or_cell_ok {
        log.push("snap_to_actor".into());
        return 4;
    }
    log.push("set_origin_new".into());
    log.push("tangent".into());
    3
}

// ---- v007e2a70: player-reachability scan: no/invalid solution -> false.
// Player cell seam, falling back to the interior cell seam (disabling the
// cell compare when both are null); without cell compare, the world seam
// chain must yield a world or return false. Scan nodes from index+1: a
// node whose cell (or world) matches the player's returns true; door nodes
// follow their linked door's cell/world the same way.
pub fn v007e2a70(
    valid: bool,
    player_cell: Option<u32>,
    interior_cell: Option<u32>,
    player_world: Option<u32>,
    fallback_world: Option<u32>,
    nodes: &[(Option<u32>, Option<u32>, Option<(Option<u32>, Option<u32>)>)],
) -> bool {
    if !valid { return false; }
    let mut compare_cells = true;
    let mut cell = player_cell;
    if cell.is_none() {
        cell = interior_cell;
        if cell.is_none() { compare_cells = false; }
    }
    let mut world = player_world;
    if !compare_cells && world.is_none() {
        world = fallback_world;
        if world.is_none() { return false; }
    }
    for (node_cell, node_world, door) in nodes {
        if compare_cells {
            if *node_cell == cell { return true; }
        } else if *node_world == world {
            return true;
        }
        if let Some((door_cell, door_world)) = door {
            if compare_cells {
                if *door_cell == cell { return true; }
            } else if *door_world == world {
                return true;
            }
        }
    }
    false
}
