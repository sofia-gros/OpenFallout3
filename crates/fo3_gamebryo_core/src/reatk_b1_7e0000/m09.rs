//! Module m09: batch 10 (registry erase, handler load, target pick, tiles).
use super::Stream;

// ---- v007e6990: erase a ref: when it equals the second slot, clear both
// slots. Actors only: remove every occurrence from the global array seam
// (compacting seam + count decrement per hit); when the watch list contains
// it, erase it there too, and when the list becomes empty set state=1,
// clear the list seam and zero both float fields.
pub fn v007e6990(
    slots: &mut (Option<u32>, Option<u32>),
    array: &mut Vec<u32>,
    list: &mut Vec<u32>,
    is_actor: bool,
    ref_id: u32,
    state: &mut (i32, f32, f32),
    log: &mut Vec<String>,
) {
    if slots.1 == Some(ref_id) {
        slots.0 = None;
        slots.1 = None;
    }
    if is_actor {
        // Canon scan advances the index even after a removal, so the
        // element shifted into the removed slot is not re-examined.
        let mut count = array.len();
        let mut i = 0usize;
        while i < count {
            if array[i] == ref_id {
                array.remove(i);
                log.push("array_compact".into());
                count -= 1;
            }
            i += 1;
        }
        if list.contains(&ref_id) {
            list.retain(|&x| x != ref_id);
            if list.is_empty() {
                state.0 = 1;
                log.push("list_clear".into());
                state.1 = 0.0;
                state.2 = 0.0;
            }
        }
    }
}

// ---- v007e5df0: handler load: 25 field reads (first five are 12-byte
// vectors by stride), version>=4 adds two reads, four 4-byte reads, four
// 1-byte reads, three trailing reads in body order (E0, E2, E1),
// version>=12 adds three reads, version>=18 adds two reads; then a form
// ref read and a counted list whose non-zero ids are PREPENDED in order.
pub fn v007e5df0(s: &mut Stream, version: u32, ids: &[u32]) -> Vec<u32> {
    for _ in 0..5 { s.read(12); }
    for _ in 0..20 { s.read(4); }
    if version >= 4 { s.read(4); s.read(4); }
    for _ in 0..4 { s.read(4); }
    for _ in 0..4 { s.read(1); }
    for _ in 0..3 { s.read(1); }
    if version >= 12 { s.read(1); s.read(1); s.read(4); }
    if version >= 18 { s.read(12); s.read(4); }
    let _ = s.read(4); // form ref read (seam)
    let mut list: Vec<u32> = Vec::new();
    for &id in ids {
        if id != 0 { list.insert(0, id); }
    }
    list
}

// ---- v007e1330: chained target pick: holder's object -> info seam ->
// table seam lookup [type][index] must equal 6 -> target seam must exist
// and be ready. Any null step yields none.
pub fn v007e1330(table_value: Option<i32>, target: Option<u32>, target_ready: bool) -> Option<u32> {
    if table_value? == 6 {
        if target.is_some() && target_ready { return target; }
    }
    None
}

// ---- v007efa30: sandbox holder post-load: resolve location, current and
// previous targets (refcount seam on the latter two when non-null), resolve
// every potential target (refcount each), then sweep-remove entries whose
// target is null and whose procedure is removable (state-reset flag). When
// a current target exists: marker seam when its check passes, else reset
// flag. Reset (or no current target) restores the idle state tuple. The
// location timer is recomputed when the location exists and the timer
// field is 0 (sentinel -1 unless the extra data yields a time).
pub fn v007efa30(
    targets: Vec<(Option<u32>, bool)>,
    resolve: &dyn Fn(u32) -> Option<u32>,
    location_extra: bool,
    current_check_ok: bool,
    has_current: bool,
    has_location: bool,
    timer_field: u32,
    location_time: Option<f32>,
    clock: i32,
    scale: f64,
    log: &mut Vec<String>,
) -> (Vec<(Option<u32>, bool)>, bool, i32) {
    let mut targets = targets;
    for t in targets.iter_mut() {
        t.0 = t.0.and_then(resolve);
    }
    let mut reset = false;
    let mut i = 0usize;
    while i < targets.len() {
        if targets[i].0.is_none() && targets[i].1 {
            targets.remove(i);
            reset = true;
        } else {
            i += 1;
        }
    }
    if has_current {
        if current_check_ok { log.push("set_marker".into()); } else { reset = true; }
    }
    let did_reset = reset || !has_current;
    if did_reset { log.push("reset_state".into()); }
    let mut next_change = timer_field;
    if has_location && timer_field == 0 {
        next_change = 0xFFFF_FFFF;
        if location_extra {
            next_change = 0;
            if let Some(t) = location_time {
                next_change = (clock - (t as f64 * scale) as u32 as i32) as u32;
            }
        }
    }
    (targets, did_reset, next_change as i32)
}

// ---- v007e2440: scaled position query: when the mode byte is 0 and the
// linked object exists with a non-null sub-object: pick the factor seam by
// flags&0x200, scale *= factor, return the position seam; all other paths
// return the actor position seam.
pub fn v007e2440(mode: u8, linked: bool, sub: bool, flags: u32, factor_a: f32, factor_b: f32, scale: f32, pos: [f32; 3], seam: &mut dyn FnMut(f32) -> [f32; 3]) -> [f32; 3] {
    if mode == 0 && linked && sub {
        let f = if (flags & 0x200) != 0 { factor_a } else { factor_b };
        return seam(scale * f);
    }
    pos
}

// ---- v007fa220: tiled texture allocation: pitch = align16(width*bpp);
// the rounding helper maps remainders to the next power-of-two bucket
// (identity above 1024 via the nested comparisons); counts and the tile
// texture creation loop are seam level: any tile failure frees the whole
// grid (cleanup seam) and returns none.
pub fn round_up_bucket(value: u32) -> u32 {
    if value > 16 {
        if value > 64 {
            if value > 128 {
                if value > 256 {
                    if value > 512 { return 1024; }
                    return 512;
                }
                return 256;
            }
            return 128;
        }
        if value > 32 { return 64; }
        return 32;
    }
    if value > 4 {
        if value > 8 { return 16; }
        return 8;
    }
    if value > 2 { return 4; }
    value
}
pub fn v007fa220(width: u32, height: u32, bpp: u32, tile: u32, device: u32, format: u32, tiles_ok: bool, log: &mut Vec<String>) -> Option<(Vec<u32>, Vec<(u32, u32)>, u32, u32)> {
    let edge_width = (width * bpp + 15) & !15u32;
    let column = round_up_bucket(width % tile);
    let edge_pitch = round_up_bucket(height % tile);
    let next = (column * bpp).max(edge_width);
    let row = height.max(edge_pitch);
    let tiles = ((width + tile - 1) / tile) * ((height + tile - 1) / tile);
    log.push(format!("alloc:{}", 0x48 + tiles * 4));
    if !tiles_ok {
        log.push("cleanup_all".into());
        return None;
    }
    // Header fields in canon assignment order: device, tile count,
    // row pitch, width, height, bytes-per-pixel, full columns, full rows,
    // partial column width, partial row height, width remainder,
    // height remainder, tile size, format.
    let header = vec![
        device, tiles, edge_width, width, height, bpp,
        width / tile, height / tile, column, edge_pitch,
        width % tile, height % tile, tile, format,
    ];
    // Tile generation: full rows (with partial right edge), then the
    // partial bottom row (with its corner).
    let mut generated: Vec<(u32, u32)> = Vec::new();
    for _ in 0..(height / tile) {
        for _ in 0..(width / tile) {
            generated.push((tile, tile));
        }
        if column != 0 {
            generated.push((column, tile));
        }
    }
    if edge_pitch != 0 {
        for _ in 0..(width / tile) {
            generated.push((tile, edge_pitch));
        }
        if column != 0 {
            generated.push((column, edge_pitch));
        }
    }
    Some((header, generated, next, row))
}

// ---- v007e3050: next-point query: with a solution that has nodes: the
// node after the current index when it exists, else the last node; without
// one, the actor position seam.
pub fn v007e3050(node_count: usize, index: usize, nodes: &[[f32; 3]], actor_pos: [f32; 3]) -> [f32; 3] {
    if node_count > 0 {
        if index + 1 < node_count { return nodes[index + 1]; }
        return nodes[node_count - 1];
    }
    actor_pos
}

// ---- v007e4ac0: update completion check (seam-level compression of the
// two branches): endUpdate branch: index+2 beyond the end (with the
// waypoint distance gate at equality) runs the mover query seam: 1 -> 5,
// 2/3 -> adopt end flag + index seams and 0, other -> clear endUpdate, 0.
// Normal branch: within the goal radius and the request/Z checks pass ->
// 5 (or 2 for the far-Z diagnostic case); the special-actor variant uses
// the scaled limit seam. Returns the status code.
pub fn v007e4ac0(
    end_update: bool,
    node_index: usize,
    node_count: usize,
    at_waypoint: bool,
    mover_result: i32,
    within_goal: bool,
    z_ok: bool,
    far_z_diagnostic: bool,
    state: &mut bool,
    head_flags: u32,
    list_index: u16,
    mover_index: &mut u16,
) -> i32 {
    if end_update {
        let index = node_index + 2;
        if index < node_count { return 0; }
        if index == node_count && !at_waypoint { return 0; }
        match mover_result {
            1 => return 5,
            2 | 3 => {
                *state = (head_flags & 4) == 4;
                *mover_index = list_index;
                return 0;
            }
            _ => {
                *state = false;
                return 0;
            }
        }
    }
    if within_goal && z_ok { return 5; }
    if within_goal && far_z_diagnostic { return 2; }
    0
}
