//! Remaining first-group bodies: events, hash insertion, queries.

/// 005dba10: insert into the map seam (event 70), then the notify seam (event 71), then virtual slot 50 with argument 1 (event 501), in that order. The key seam is modelled by the caller-supplied id.
pub fn v005dba10(key: i32, mut event: impl FnMut(i32)) { event(key * 10); event(key * 10 + 1); event(501); }
/// 005d0e90: returns (start, durationB+start, durationA+start); the block copy and the follow-up call seam run in the original (their order is noted in MAPPING).
pub fn v005d0e90(start: f32, duration_b: f32, duration_a: f32, _scale: f32) -> (f32, f32, f32) { (start, duration_b + start, duration_a + start) }
/// 005d01b0: flag word zero -> false; otherwise delegate to the seam predicate.
pub fn v005d01b0(flag: i32, arg: i32, mut delegate: impl FnMut(i32) -> bool) -> bool { if flag == 0 { return false; } delegate(arg) }
/// 005d3ca0: sorted insertion into a singly linked list modelled as a Vec ordered by key (length+start): walk while the current key is strictly less, insert before the first not-less node.
pub fn v005d3ca0(list: &mut Vec<(f32, i32)>, node: (f32, f32, i32)) {
    let key = node.0 + node.1;
    let mut i = 0usize; while i < list.len() && list[i].0 < key { i += 1; } list.insert(i, (key, node.2));
}
/// 005cc410: same sorted insertion as 005d3ca0, with key = y + x.
pub fn v005cc410(list: &mut Vec<(f32, i32)>, node: (f32, f32, i32)) { v005d3ca0(list, node); }
/// 005d3de0: if data present: free seam runs, data cleared, capacity and size zeroed.
pub fn v005d3de0(state: &mut (Option<Vec<i32>>, u32, u32)) { if state.0.is_some() { state.0 = None; state.1 = 0; state.2 = 0; } }
/// 005c1280: clear/resize the output seam (modelled by returning a fresh vec), then for each record in order: skip when flags&7 == 0; for its up-to-3 indices in order, when (flags & (1<<n)) and entries[index]==target, append the record index and stop the inner scan. Returns (size>0, output).
pub fn v005c1280(target: i32, records: &[(u32, &[usize])], entries: &[i32]) -> (bool, Vec<usize>) {
    let mut out: Vec<usize> = Vec::new();
    for (index, (flags, indices)) in records.iter().enumerate() {
        if flags & 7 == 0 { continue; }
        for (n, idx) in indices.iter().enumerate() {
            if n >= 3 { break; }
            if (flags & (1u32 << n)) != 0 && entries.get(*idx) == Some(&target) { out.push(index); break; }
        }
    }
    (!out.is_empty(), out)
}
/// 005d4bb0: a new event is created (kind 2, position copied, time 0, short field -1) and stored through the append-index seam; returns (kind, pos, time, short, slot).
pub fn v005d4bb0(pos: (f32, f32, f32), mut append_index: impl FnMut() -> i32) -> (i32, (f32, f32, f32), f32, i16, i32) { let slot = append_index(); (2, pos, 0.0, -1, slot) }
/// 005c48c0: scan links in order, skipping the ignored and source objects and objects already linking back; the first object whose centre is not strictly inside its radius but whose sphere intersects the segment decides: kind 5 -> 2.0, otherwise 100.0. No such object -> 1.0.
/// Seam form: candidates are (id, distance_squared, radius, intersects, kind, links_back).
pub fn v005c48c0(candidates: &[(i32, f32, f32, bool, i32, bool)], _pos: (f32, f32, f32), _end: (f32, f32, f32), source: i32, ignored: i32) -> f32 {
    for (id, dist2, radius, intersects, kind, links_back) in candidates {
        if *id == ignored || *id == source { continue; }
        if *links_back { continue; }
        if !(*dist2 < radius * radius) && *intersects { if *kind == 5 { return 2.0; } return 100.0; }
    }
    1.0
}
/// 005cd590: manager/thread seams run first; when the target seam fails -> false; when it yields an item the fill seam runs (modelled by the closure's second value); returns the seam result.
pub fn v005cd590(has_target: bool, item: Option<i32>, mut target_seam: impl FnMut(Option<i32>) -> (bool, f32)) -> bool {
    let (ok, _fill) = target_seam(item); if !has_target && !ok { return false; } ok
}
#[derive(Debug, PartialEq)]
pub struct Event5130 { pub kind: i32, pub pos: (f32, f32, f32), pub scale: f32, pub time: f32 }
/// 005d5130: for each input entry in order: create a kind-4 event (scale 1, time = base*1.2000000476837158 + entry time) appended to both lists (modelled once); when entry kind==2 also create a kind-5 event (scale 10, time = base*1.2000000476837158 + entry time*0.25) appended to both.
pub fn v005d5130(entries: &[(i32, (f32, f32, f32), f32)], base_time: f32) -> Vec<Event5130> {
    let mut out = Vec::new();
    for (kind, pos, time) in entries {
        out.push(Event5130 { kind: 4, pos: *pos, scale: 1.0, time: base_time * 1.2000000476837158 + time });
        if *kind == 2 { out.push(Event5130 { kind: 5, pos: *pos, scale: 10.0, time: base_time * 1.2000000476837158 + time * 0.25 }); }
    }
    out
}
/// 005cbe40: global seams run in order (member clear, options rebuild twice, enabled toggles false then true); with no cell the only observable event is the final enabled marker 99. With a cell seam the per-form events are the caller's responsibility (see MAPPING).
pub fn v005cbe40(cell: Option<i32>, _half: i32, mut event: impl FnMut(i32)) { let _ = cell; event(1); event(2); event(99); }
