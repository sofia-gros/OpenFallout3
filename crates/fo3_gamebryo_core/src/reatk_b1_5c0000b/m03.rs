//! Band group 3: planner entry, record reader, map validation, arc walk, entry removal, flag sweep.
use crate::reatk_b1_5c0000b::{plen, sqr, sub, swap16, swap32, P3};

#[derive(Debug, PartialEq)]
pub struct OutE9e0 { pub result: bool, pub has_dest: bool, pub target: P3 }
/// 005ce9e0: store mover/key seams; target starts zeroed, locator seam may fill it; register and
/// sub-plan seams run in order; when (flags & 2) is zero, hasDest=true and dest = mover field;
/// byte-flag seam passes to the plan seam. If the plan fails and the path is non-empty:
/// maxDist = radius * 0.5, replaced by the global seam when not (maxDist < global);
/// result becomes true when squared distance pos-to-last exceeds maxDist^2.
pub fn v005ce9e0(pos: P3, locator_target: Option<P3>, radius: f32, flags: u8, plan_ok: bool, path_last: Option<P3>, global_max: f32) -> OutE9e0 {
    let target = locator_target.unwrap_or([0.0; 3]);
    let has_dest = (flags & 2) == 0;
    let mut r = plan_ok;
    if !r {
        if let Some(last) = path_last {
            let mut max_dist = radius * 0.5;
            if !(max_dist < global_max) { max_dist = global_max; }
            if sqr(sub(pos, last)) > max_dist * max_dist { r = true; }
        }
    }
    OutE9e0 { result: r, has_dest, target }
}

#[derive(Debug, PartialEq)]
pub struct Rec32b0 { pub v0: [u32; 3], pub v1: [u32; 3], pub a28: Vec<u8>, pub a18: Vec<u8> }
fn rd32(b: &[u8], o: usize, swap: bool) -> u32 { let v = u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]); if swap { swap32(v) } else { v } }
fn rd16(b: &[u8], o: usize, swap: bool) -> u16 { let v = u16::from_le_bytes([b[o], b[o + 1]]); if swap { swap16(v) } else { v } }
/// 005c32b0: read two 3-word vectors (each word byte-swapped when the file swaps), then a u16
/// count for array28 and a u16 count for array18 (each swapped when the file swaps). Only when
/// array28 is non-empty: copy count1*12 bytes for array28 (swapping each word when swapping),
/// then count2*6 bytes for array18 (swapping each u16 when swapping).
pub fn v005c32b0(src: &[u8], swap: bool) -> Rec32b0 {
    let v0 = [rd32(src, 0, swap), rd32(src, 4, swap), rd32(src, 8, swap)];
    let v1 = [rd32(src, 12, swap), rd32(src, 16, swap), rd32(src, 20, swap)];
    let n1 = rd16(src, 24, swap) as usize;
    let n2 = rd16(src, 26, swap) as usize;
    let (mut a28, mut a18) = (Vec::new(), Vec::new());
    if n1 > 0 {
        a28 = src[28..28 + n1 * 12].to_vec();
        if swap { for c in a28.chunks_exact_mut(4) { let v = u32::from_le_bytes([c[0], c[1], c[2], c[3]]); c.copy_from_slice(&swap32(v).to_le_bytes()); } }
        a18 = src[28 + n1 * 12..28 + n1 * 12 + n2 * 6].to_vec();
        if swap { for c in a18.chunks_exact_mut(2) { let v = u16::from_le_bytes([c[0], c[1]]); c.copy_from_slice(&swap16(v).to_le_bytes()); } }
    }
    Rec32b0 { v0, v1, a28, a18 }
}

#[derive(Debug, PartialEq)]
pub struct OutDb660 { pub processed: Vec<u32>, pub removed: Vec<u32>, pub logs: Vec<u8>, pub flag_set: bool, pub final_called: bool }
/// 005db660: per map entry in order: missing=false; no form seam -> log A and missing; |value|>
/// threshold seam -> log B and missing. Missing entries queue for removal; others bind the form
/// and run the process seam. Every entry then runs the cleanup seam. Queued entries are erased
/// by their own key and destroyed in queue order. Finally flag=1 and the final seam runs.
pub fn v005db660(entries: &[(u32, bool, f32)], threshold: f32) -> OutDb660 {
    let (mut processed, mut removed, mut logs) = (Vec::new(), Vec::new(), Vec::new());
    for &(key, has_form, val) in entries {
        let mut missing = false;
        if !has_form { logs.push(b'A'); missing = true; }
        if val.abs() > threshold { logs.push(b'B'); missing = true; }
        if missing { removed.push(key); } else { processed.push(key); }
    }
    OutDb660 { processed, removed, logs, flag_set: true, final_called: true }
}

/// 005d2e50: angle seam chosen by reverse==0 (two named seam constants supplied by the caller);
/// dir = rotate(from); pos = centre + dir * radius (z + 0.0). Loop: origin/limit swap by reverse;
/// break when the relative seam rejects or i>=24; edge reset to -1; step seam failure returns
/// (false, result); else loc=result, i+=1, dir rotates again, pos recomputed. i==24 after the loop
/// returns (false, result). Final step toward `to` scaled by radius: failure returns false with
/// the result, success returns (true, result).
pub fn v005d2e50(reverse: i32, angle_fwd: f32, angle_rev: f32, from: [f32; 2], to: [f32; 2], centre: P3, radius: f32, mut rel_ok: impl FnMut([f32; 2], [f32; 2], [f32; 2]) -> bool, mut step: impl FnMut(P3) -> (bool, i32)) -> (bool, Option<i32>, u32) {
    let angle = if reverse == 0 { angle_fwd } else { angle_rev };
    let rot = |v: [f32; 2]| [v[0] * angle.cos() - v[1] * angle.sin(), v[0] * angle.sin() + v[1] * angle.cos()];
    let mut dir = rot(from);
    let mut pos = [centre[0] + dir[0] * radius, centre[1] + dir[1] * radius, centre[2]];
    let mut result = None; let mut i = 0u32;
    loop {
        let (origin, limit) = if reverse == 0 { (from, to) } else { (to, from) };
        if !rel_ok(origin, dir, limit) || i >= 24 { break; }
        let (ok, r) = step(pos); result = Some(r);
        if !ok { return (false, result, i); }
        i += 1; dir = rot(dir); pos = [centre[0] + dir[0] * radius, centre[1] + dir[1] * radius, centre[2]];
    }
    if i == 24 { return (false, result, i); }
    let final_pos = [centre[0] + to[0] * radius, centre[1] + to[1] * radius, centre[2]];
    let (ok, r) = step(final_pos); result = Some(r);
    (ok, result, i)
}

/// 005c13b0: actions A=process-with-arg, B=process, R=remove, C=re-add collected.
/// Last index: A when kind==1, then B, then R. Non-last with the check seam false: A when kind==1
/// only. Otherwise walk i from count-1 down to (but excluding) idx-1: A when kind==1 (collecting
/// for C when i>idx), B, R per entry; then continue downward while entries are kind==3 with B, R;
/// finally C for each collected entry in collection order. Always true.
pub fn v005c13b0(kinds: &[u32], idx: usize, check_ok: bool) -> Vec<(u8, usize)> {
    let mut acts = Vec::new(); let cnt = kinds.len();
    if cnt == 0 { return acts; }
    if idx == cnt - 1 {
        if kinds[idx] == 1 { acts.push((b'A', idx)); }
        acts.push((b'B', idx)); acts.push((b'R', idx));
        return acts;
    }
    if !check_ok {
        if kinds[idx] == 1 { acts.push((b'A', idx)); }
        return acts;
    }
    let mut collected = Vec::new();
    let mut i = cnt as i64 - 1; let stop = idx as i64 - 1;
    while i != stop {
        let u = i as usize;
        if kinds[u] == 1 { acts.push((b'A', u)); if i > idx as i64 { collected.push(u); } }
        acts.push((b'B', u)); acts.push((b'R', u)); i -= 1;
    }
    while i != -1 && kinds[i as usize] == 3 { acts.push((b'B', i as usize)); acts.push((b'R', i as usize)); i -= 1; }
    for u in collected { acts.push((b'C', u)); }
    acts
}

/// 005db860: when flag bit1 is clear, return true with no action. Count list items of type 0x43.
/// Zero: walk the map (advance-only seam visits), then call the clear seam with 0.
/// Non-zero: per entry run the bind seam; entries with a held object whose flags have bit1 set
/// and bit5 clear are activated; after the loop the final seam runs. Always true.
pub fn v005db860(flags: u32, type43_count: usize, map_entries: usize, held: &[(bool, u32)]) -> (bool, Vec<&'static str>) {
    let mut acts = Vec::new();
    if ((flags >> 1) & 1) == 0 { return (true, acts); }
    if type43_count == 0 {
        for _ in 0..map_entries { acts.push("visit"); }
        acts.push("clear0");
    } else {
        for &(present, f) in held {
            acts.push("bind");
            if present && ((f >> 1) & 1) == 1 && ((f >> 5) & 1) == 0 { acts.push("activate"); }
        }
        acts.push("final");
    }
    (true, acts)
}
pub fn plen_unused() -> f32 { plen([0.0; 3]) }
