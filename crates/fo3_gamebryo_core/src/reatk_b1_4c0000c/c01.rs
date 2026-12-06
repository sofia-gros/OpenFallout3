//! Collection routing, list pruning, name formatting, modifier
//! lookup, climate defaults, sky snapshots and sky blending
//! (addresses in MAPPING.md).

/// 0x004c0260: enters allocation context 0x2c, then routes the
/// reference: when the type gate passes, add to `all` and insert into
/// the type bucket (0x29 ammo / 0x28 weapons, otherwise none); type
/// 0x1b goes to containers, else 0x2a/0x2b to actors; the special form
/// token goes to special; type 0x51 with the extra present inserts
/// into special; type 0x1c with the flag inserts into doors.
#[derive(Default)]
pub struct RefCollection { pub events: Vec<String> }
pub fn categorize_ref(col: &mut RefCollection, ty: u32, gate: bool, is_special_form: bool, has_extra: bool, door_flag: bool) {
    col.events.push("memctx:44".into());
    if gate {
        col.events.push("all".into());
        match ty {
            0x29 => col.events.push("insert:ammo".into()),
            0x28 => col.events.push("insert:weapons".into()),
            _ => {}
        }
    }
    if ty == 0x1b { col.events.push("containers".into()); }
    else if ty == 0x2a || ty == 0x2b { col.events.push("actors".into()); }
    if is_special_form { col.events.push("special".into()); }
    if ty == 0x51 && has_extra { col.events.push("insert:special".into()); }
    if ty == 0x1c && door_flag { col.events.push("insert:doors".into()); }
}

/// 0x004c16f0: copies the first `source_count * 3` entry ids, then
/// walks the list: nodes absent from the copy are released and
/// deleted, kept nodes are prepended (reversing their order) and
/// counted. Returns (new head ids, new count, events).
pub fn prune_list(nodes: Vec<i32>, source_count: usize, entries: &[i32]) -> (Vec<i32>, usize, Vec<String>) {
    let mut ev = vec!["guard:6".to_string()];
    let n = source_count * 3;
    let kept_set = &entries[..n.min(entries.len())];
    let mut head: Vec<i32> = Vec::new();
    let mut count = 0usize;
    for id in nodes {
        if kept_set.contains(&id) {
            head.insert(0, id);
            count += 1;
        } else {
            ev.push(format!("release:{}", id));
            ev.push(format!("delete:{}", id));
        }
    }
    (head, count, ev)
}

/// 0x004c1dc0: with a second object, formats (first, second) with the
/// two-name format token; otherwise formats (flag string, first,
/// value) with the single format token. `first` falls back to the
/// fallback token when the first object is absent. Tokens:
/// [fallback, flagged, plain, two-format, one-format]. Returns
/// (format token, string args in order, float arg if any).
pub fn describe_name(first: Option<&str>, second: Option<&str>, flag: bool, value: f32, tokens: &[&str; 5]) -> (String, Vec<String>, Option<f32>) {
    let first_s = first.unwrap_or(tokens[0]);
    if let Some(second_s) = second {
        return (tokens[3].into(), vec![first_s.into(), second_s.into()], None);
    }
    let second_s = if flag { tokens[1] } else { tokens[2] };
    (tokens[4].into(), vec![second_s.into(), first_s.into()], Some(value))
}

/// 0x004c27e0: scans the manager list for an instance whose form's
/// previous modifier equals `modifier`; if none is found, creates one
/// with (modifier, strength-constant seam, strength, target) and
/// appends it. Returns the created modifier id, or None (null
/// modifier, or an existing match — the body returns null then too).
pub fn find_or_create_modifier_logged(modifier: Option<i32>, items: &[Option<i32>], strength: f32, strength_const: f32, ev: &mut Vec<String>) -> Option<i32> {
    let modifier = modifier?;
    let mut found = false;
    for item in items {
        if let Some(prev) = item {
            if *prev == modifier { found = true; break; }
        }
    }
    if !found {
        ev.push(format!("create:{}:{}:{}", modifier, strength_const, strength));
        ev.push("append".into());
        return Some(modifier);
    }
    None
}

/// 0x004c3240: assigns the two sun texture names and the star model
/// path (string seams, recorded as events), writes the six time
/// bytes [36, 42, 108, 114, 0, 255], clears the weather list, creates
/// an entry with the cast result of form 0x15e and chance 100, then
/// inserts it when the cast succeeded, else deletes it and logs.
/// Returns (events, inserted chance).
pub fn climate_init(cast_ok: bool) -> (Vec<String>, Option<u32>) {
    let mut ev = vec![
        "tex0".to_string(), "tex1".to_string(), "model".to_string(),
        "times:36,42,108,114,0,255".to_string(), "clear-list".to_string(),
        "lookup:350".to_string(),
    ];
    if cast_ok {
        ev.push("insert".into());
        (ev, Some(100))
    } else {
        ev.push("delete".into());
        ev.push("log".into());
        (ev, None)
    }
}

/// 0x004c3920: copies GetA(0)/GetB(0) of the 21x2 grid in i,j order,
/// then of the 13 named objects in body order. Returns the copies
/// plus the event trace (one event per grid cell / named object).
pub fn sky_snapshot(grid: &[[(i32, i32); 2]; 21], singles: &[(i32, i32); 13]) -> ([[(i32, i32); 2]; 21], [(i32, i32); 13], Vec<String>) {
    let mut ev = Vec::new();
    let mut g = [[(0, 0); 2]; 21];
    for i in 0..21 {
        for j in 0..2 {
            g[i][j] = grid[i][j];
            ev.push(format!("a:{}:{}", i, j));
        }
    }
    let mut s = [(0, 0); 13];
    for k in 0..13 {
        s[k] = singles[k];
        ev.push(format!("a:{}", k));
        ev.push(format!("b:{}", k));
    }
    (g, s, ev)
}

/// 0x004c4730: evaluates the 21x2 pair tracks at the effect time
/// ((global-time seam - time) / duration when animated, else 0) and
/// routes each pair by index band (0..=13 -> band 1 same index,
/// 14..=16 -> band 0 index-14, 17..=20 -> band 3 index-17); then the
/// two colour tracks (scaled by weight), then the eleven scalar
/// tracks in order into their manager calls. All evaluations and
/// manager calls are recorded as events in body order.
pub fn blend_sky(animated: bool, global_time: f32, time: f32, duration: f32, weight: f32,
                 pair_value: &dyn Fn(usize, usize, f32) -> f32,
                 colour_value: &dyn Fn(usize, f32) -> [f32; 4],
                 track_value: &dyn Fn(usize, f32) -> f32,
                 offset: [f32; 3], mode: u8) -> Vec<String> {
    let effect_time = if animated { (global_time - time) / duration } else { 0.0 };
    let mut ev = Vec::new();
    let mut values = [0.0f32; 2];
    for i in 0..21usize {
        for j in 0..2usize {
            values[j] = pair_value(i, j, effect_time);
            ev.push(format!("eval-pair:{}:{}", i, j));
        }
        if i <= 13 { ev.push(format!("band:1:{}:{}", i, weight)); }
        if (14..=16).contains(&i) { ev.push(format!("band:0:{}:{}", i - 14, weight)); }
        if (17..=20).contains(&i) { ev.push(format!("band:3:{}:{}", i - 17, weight)); }
    }
    for c in 0..2usize {
        let col = colour_value(c, effect_time);
        ev.push(format!("colour:{}:{}:{}:{}:{}", c, col[0] * weight, col[1] * weight, col[2] * weight, col[3] * weight));
    }
    let mut t = [0.0f32; 11];
    for k in 0..11usize { t[k] = track_value(k, effect_time); }
    ev.push(format!("set-a:{}", t[0] * weight));
    ev.push(format!("set-b:{}", t[1] * weight));
    ev.push(format!("set-group:{}:{}:{}:{}:{}:{:?}", t[2] * weight, t[3] * weight, t[4] * weight, t[5] * weight, t[6] * weight,
                     [offset[0] * weight, offset[1] * weight, offset[2] * weight]));
    ev.push(format!("set-mode:{}:{}:{}:{}:{}", t[7] * weight, mode, 0, t[8] * weight, t[9] * weight));
    ev.push(format!("set-k:{}", t[10] * weight));
    ev
}
