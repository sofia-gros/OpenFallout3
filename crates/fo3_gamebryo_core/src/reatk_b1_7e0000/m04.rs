//! Module m04: batch 5 (resolve-and-prune lists, activity pick, arrays).

// ---- shared resolve-and-prune trace (v007eab40 / v007e6a90): resolve the
// head-side reference first; then walk the list while non-empty: resolve
// each item; unresolved or null items are removed (head removal pulls the
// next node's item up; mid-list removal goes through the erase seam with
// the item value); finally refcount seam on the surviving head reference.
// Items are modelled as ids; resolve maps id -> Option<new id>.
pub fn prune_resolve(
    head_ref: Option<u32>,
    items: Vec<Option<u32>>,
    resolve: &dyn Fn(u32) -> Option<u32>,
    log: &mut Vec<String>,
) -> (Option<u32>, Vec<Option<u32>>) {
    let new_head = head_ref.and_then(resolve);
    let mut list = items;
    let mut i = 0usize;
    while i < list.len() {
        let cur = list[i];
        let resolved = cur.and_then(resolve);
        if resolved.is_some() {
            list[i] = resolved;
            i += 1;
        } else if i == 0 {
            log.push("remove_head".into());
            if list.len() > 1 { list[0] = list[1]; list.remove(1); } else { list[0] = None; break; }
        } else {
            log.push(format!("erase:{}", cur.unwrap_or(0)));
            list.remove(i);
        }
    }
    if new_head.is_some() { log.push("refcount_head".into()); }
    (new_head, list)
}
pub fn v007eab40(head_ref: Option<u32>, extra_refs: [Option<u32>; 2], items: Vec<Option<u32>>, resolve: &dyn Fn(u32) -> Option<u32>, log: &mut Vec<String>) -> ((Option<u32>, Option<u32>, Option<u32>), Vec<Option<u32>>) {
    let resolved_extra = [extra_refs[0].and_then(resolve), extra_refs[1].and_then(resolve)];
    let (new_head, list) = prune_resolve(head_ref, items, resolve, log);
    ((new_head, resolved_extra[0], resolved_extra[1]), list)
}
pub fn v007e6a90(current: Option<u32>, items: Vec<Option<u32>>, resolve: &dyn Fn(u32) -> Option<u32>, log: &mut Vec<String>) -> (Option<u32>, Vec<Option<u32>>) {
    prune_resolve(current, items, resolve, log)
}

// ---- v007eefe0: pick the next activity among 4: query seam per activity
// gives (found, start); skip the current activity when starting and its
// slot has not started yet; difference = (started ? found+24 : found) -
// now; tomorrow = difference <= 0; adopt when tomorrow or difference is
// the best so far; break on tomorrow; commit the four fields only when
// something was adopted.
pub fn v007eefe0(
    gate_ok: bool,
    start: bool,
    current_activity: i32,
    today: u32,
    now: f32,
    query: &dyn Fn(i32) -> (f32, f32),
    out: &mut (i32, f32, u32, f32),
) {
    if !gate_ok { return; }
    let mut best_diff = f32::MAX;
    let mut best_activity = -2i32;
    let mut best_hour = f32::MAX;
    let mut best_day = f32::MAX;
    let mut best_end_day = 0u32;
    let mut adopted = false;
    for activity in 0..4 {
        let (found, start_hour) = query(activity);
        let already_started = found + start_hour <= now;
        if start && !already_started && activity == current_activity { continue; }
        let next_start = if already_started { found + 24.0 } else { found };
        let difference = next_start - now;
        let tomorrow = difference <= 0.0;
        if tomorrow || difference < best_diff {
            best_diff = difference;
            best_activity = activity;
            best_hour = found;
            best_end_day = if already_started { today + 1 } else { today };
            best_day = start_hour;
            adopted = true;
            if tomorrow { break; }
        }
    }
    if adopted {
        out.0 = best_activity;
        out.1 = best_hour;
        out.2 = best_end_day;
        out.3 = best_day;
    }
}

// ---- v007f2be0: base init seam; deep-copy seam may return nothing (then
// stop); copy the 8 sub fields in body order (s10 last), resize the array
// to the source count, copy each element via the element seam in order.
pub fn v007f2be0(
    src: Option<([i32; 7], u8, i32)>,
    log: &mut Vec<String>,
) -> Option<([i32; 7], u8, Vec<i32>)> {
    log.push("base_init".into());
    let (fields, s10, count) = src?;
    log.push(format!("resize:{}", count));
    let mut elems = Vec::new();
    for i in 0..count { elems.push(i); }
    Some((fields, s10, elems))
}

// ---- v007f2960: pooled array resize: 0 -> clear seam; grow beyond
// capacity -> alloc (when empty) or regrow seam, then init the new tail;
// shrink -> destroy tail seam, then quarter-shrink seam when requested;
// equal-ish -> init tail only. State = (count, capacity).
pub fn v007f2960(state: &mut (u32, u32), new_count: u32, shrink: bool, events: &mut Vec<String>) {
    let (count, capacity) = *state;
    if new_count == 0 {
        events.push("clear".into());
        *state = (0, if shrink { 0 } else { capacity });
        return;
    }
    if new_count > capacity {
        if capacity == 0 { events.push("alloc".into()); } else { events.push("regrow".into()); }
        events.push("init_tail".into());
        *state = (new_count, new_count);
        return;
    }
    if new_count < count {
        events.push("destroy_tail".into());
        *state = (new_count, capacity);
        if shrink && new_count <= capacity / 4 {
            events.push("shrink".into());
            *state = (new_count, new_count);
        }
        return;
    }
    events.push("init_tail".into());
    *state = (new_count, capacity);
}

// ---- v007eb9c0: save: base seam; six refs in order 94,b0,b4,b8,9c,8c;
// value90 (4B), then nine 1-byte flags with two 4B floats interleaved in
// body order, tree-exists byte; when a tree exists: save tree seam and two
// 2-byte indices (-1 fallbacks per body conditions).
pub fn v007eb9c0(
    s: &mut super::Stream,
    value90: u32,
    flags9: [u8; 10],
    floats: [u32; 2],
    has_tree: bool,
    idx0: Option<i16>,
    idx1: Option<i16>,
    refs: &mut Vec<&'static str>,
    base: &mut dyn FnMut(&mut super::Stream),
) {
    base(s);
    for r in ["ref94", "refb0", "refb4", "refb8", "ref9c", "ref8c"] { refs.push(r); }
    s.write(value90 as u64, 4);
    s.write(flags9[0] as u64, 1); // flag98
    s.write(flags9[1] as u64, 1); // flagbc
    s.write(flags9[2] as u64, 1); // flagbd
    s.write(flags9[3] as u64, 1); // flagbe
    s.write(flags9[4] as u64, 1); // flagbf
    s.write(flags9[5] as u64, 1); // flagc0
    s.write(flags9[6] as u64, 1); // flagc1
    s.write(floats[0] as u64, 4);
    s.write(floats[1] as u64, 4);
    s.write(flags9[7] as u64, 1); // flaga0
    s.write(flags9[8] as u64, 1); // flagcc
    s.write(flags9[9] as u64, 1); // flagc2
    s.write(if has_tree { 1 } else { 0 }, 1);
    if has_tree {
        refs.push("tree_save");
        s.write(idx0.unwrap_or(-1) as i64 as u64, 2);
        s.write(idx1.unwrap_or(-1) as i64 as u64, 2);
    }
}

// ---- v007ee9f0: load: kind read then clamped to [0,2] (out of range -> 0),
// three field reads (4,4,1,1,4 in body order incl. kind), form resolve seam
// from the id-read seam, count seam, inline resize (same trace as the
// pooled u32 array), then count ref reads into the elements.
pub fn v007ee9f0(s: &mut super::Stream, form_id: u32, count: u32, resolved: &mut Vec<u32>) -> i32 {
    let kind_raw = s.read(4) as i32;
    let kind = if kind_raw < 0 || kind_raw > 2 { 0 } else { kind_raw };
    s.read(4); s.read(4); s.read(1); s.read(1); s.read(4);
    resolved.push(form_id); // resolve seam result stored in the form field
    for _ in 0..count { s.read(4); }
    kind
}

// ---- v007f2360: inactive -> stop seam + actor reset seam, return. Active
// with count>0: roll = rng seam % 100 (rng called with -1); when the item
// exists and its check seam passes and the process is not busy and roll <
// chance seam and timer <= 0: pick seam in [0,6); when nonzero: set target,
// invoke seam, reset timer from the setting seam. The timer decrement by
// the frame-delta seam happens whenever the item check passed.
pub fn v007f2360(
    active: bool,
    count: u32,
    roll_raw: u32,
    has_item: bool,
    item_ok: bool,
    busy: bool,
    chance: i32,
    timer: &mut f32,
    pick: i32,
    new_timer: f32,
    delta: f32,
    log: &mut Vec<String>,
) -> Option<i32> {
    if !active {
        log.push("stop".into());
        log.push("actor_reset".into());
        return None;
    }
    let mut target = None;
    if count > 0 {
        let roll = (roll_raw % 100) as i32;
        if has_item && item_ok {
            if !busy && roll < chance && *timer <= 0.0 {
                if pick != 0 {
                    target = Some(pick);
                    log.push(format!("invoke:{}", pick));
                    *timer = new_timer;
                }
            }
            *timer -= delta;
        }
    }
    target
}

// ---- v007f26b0: sweep entries: entries whose actor matches are removed
// fast (swap-remove seam; index and count step back); entries whose target
// matches get target=0 and the byte at +0x2D cleared.
pub fn v007f26b0(entries: &mut Vec<(u32, u32, u8)>, arg: u32) {
    let mut i = 0usize;
    while i < entries.len() {
        if entries[i].0 == arg {
            entries.swap_remove(i);
            continue;
        } else if entries[i].1 == arg {
            entries[i].1 = 0;
            entries[i].2 = 0;
        }
        i += 1;
    }
}

// ---- v007e2fa0: reset action: point = global point seam; field60 =
// movement flags & 0xff00; float field 0; release both refcounted pointers
// (delete seam at zero) and null them; clear three fields, active=1, reset
// path state seam, phase=5.
pub fn v007e2fa0(
    flags34: u32,
    wp_refs: Option<i32>,
    ov_refs: Option<i32>,
    log: &mut Vec<String>,
) -> (u32, f32, i32, i32, i32) {
    log.push("point_zero".into());
    let f60 = flags34 & 0xff00;
    let b4 = 0.0f32;
    if let Some(r) = wp_refs { if r - 1 == 0 { log.push("delete_waypoints".into()); } }
    if let Some(r) = ov_refs { if r - 1 == 0 { log.push("delete_override".into()); } }
    log.push("reset_path_state".into());
    (f60, b4, 1, 5, 0)
}
