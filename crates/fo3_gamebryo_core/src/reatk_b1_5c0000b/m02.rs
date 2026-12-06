//! Band group 2: target setup, three search loops, scored hash insert, arc drawing.
use crate::reatk_b1_5c0000b::P3;

#[derive(Debug, PartialEq)]
pub struct OutFe10 { pub distance: f32, pub has_previous: bool, pub prev_center: P3, pub prev_triangle: u16, pub depth: i8, pub registered_key: u32, pub dispatched: bool }
/// 005cfe10: no component -> false immediately. Otherwise: build object seam, clear field,
/// copy location, read centre for its triangle; distance = planar distance to previous centre
/// when hasPrevious else 0; register seam with key (mesh<<16)|triangle and that distance;
/// hasPrevious=false, then the iterator seam may set it and replace previous (mesh/triangle/centre);
/// depth = object depth + 1, forced to -1 when >= -1, stored as char; thread seam runs;
/// data seam present -> dispatch seam and true, absent -> false.
pub fn v005cfe10(has_component: bool, mesh: u32, triangle: u16, center: P3, has_previous: bool, prev_center: P3, iter_hit: Option<(u16, P3)>, object_depth: i32, data_present: bool) -> Option<OutFe10> {
    if !has_component { return None; }
    let dx = center[0] - prev_center[0]; let dy = center[1] - prev_center[1];
    let distance = if has_previous { (dx * dx + dy * dy).sqrt() } else { 0.0 };
    let registered_key = (mesh << 16) | triangle as u32;
    let mut hp = false; let mut pc = prev_center; let mut pt = triangle;
    if let Some((t2, c2)) = iter_hit { hp = true; pc = c2; pt = t2; }
    let mut d = object_depth + 1; if d >= -1 { d = -1; }
    if !data_present { return Some(OutFe10 { distance, has_previous: hp, prev_center: pc, prev_triangle: pt, depth: d as i8, registered_key, dispatched: false }); }
    Some(OutFe10 { distance, has_previous: hp, prev_center: pc, prev_triangle: pt, depth: d as i8, registered_key, dispatched: true })
}

#[derive(Debug, PartialEq)]
pub struct SearchOut { pub result: Option<usize>, pub best: Option<usize>, pub parents: Vec<Option<usize>>, pub sleeps: u32, pub final_current: Option<usize> }
/// Shared trace of the three search loops (005d4880 / 005c5f90 / 005dbf60, differing only in
/// node link/parent field offsets, modelled abstractly): first open element becomes current and
/// best (none -> return none); loop: goal -> best=current, return current; neighbours in order:
/// unlink seam, if current's parent is the neighbour return none at once, set parent=current,
/// insert into open seam, best replaced when neighbour heuristic < best heuristic; yield seam:
/// every 50th iteration sleeps once and resets the counter; current = pop seam; on exhaustion
/// current is restored to the last saved value and none is returned.
pub fn search_loop(initial: Option<usize>, heuristics: &[f32], mut is_goal: impl FnMut(usize) -> bool, mut neighbours: impl FnMut(usize) -> Vec<usize>, mut pop: impl FnMut() -> Option<usize>, yield_enabled: bool) -> SearchOut {
    let mut parents = vec![None; heuristics.len()];
    let mut current = match initial { None => return SearchOut { result: None, best: None, parents, sleeps: 0, final_current: None }, Some(c) => c };
    let mut best = current;
    let mut iterations = 0u32; let mut sleeps = 0u32; let mut saved = current;
    while let Some(cur) = Some(current) {
        if is_goal(cur) { best = cur; return SearchOut { result: Some(cur), best: Some(best), parents, sleeps, final_current: Some(cur) }; }
        for node in neighbours(cur) {
            if parents[cur] == Some(node) { return SearchOut { result: None, best: Some(best), parents, sleeps, final_current: Some(cur) }; }
            parents[node] = Some(cur);
            if heuristics[node] < heuristics[best] { best = node; }
        }
        if yield_enabled { iterations += 1; if iterations == 50 { iterations = 0; sleeps += 1; } }
        saved = cur;
        match pop() { Some(n) => current = n, None => break }
    }
    SearchOut { result: None, best: Some(best), parents, sleeps, final_current: Some(saved) }
}
pub fn v005d4880(initial: Option<usize>, h: &[f32], g: impl FnMut(usize) -> bool, n: impl FnMut(usize) -> Vec<usize>, p: impl FnMut() -> Option<usize>, y: bool) -> SearchOut { search_loop(initial, h, g, n, p, y) }
pub fn v005c5f90(initial: Option<usize>, h: &[f32], g: impl FnMut(usize) -> bool, n: impl FnMut(usize) -> Vec<usize>, p: impl FnMut() -> Option<usize>, y: bool) -> SearchOut { search_loop(initial, h, g, n, p, y) }
pub fn v005dbf60(initial: Option<usize>, h: &[f32], g: impl FnMut(usize) -> bool, n: impl FnMut(usize) -> Vec<usize>, p: impl FnMut() -> Option<usize>, y: bool) -> SearchOut { search_loop(initial, h, g, n, p, y) }

/// 005c5e80: bucket = id % 2039 (seam modulus constant as traced). Walk the bucket chain in order:
/// on a match, if stored score > new score: relink-to-list seam, store new score, return 1;
/// otherwise return 2. On no match: create at bucket head with the id and score, return 0.
pub fn v005c5e80(buckets: &mut Vec<Vec<(usize, f32)>>, id: usize, score: f32) -> i32 {
    if buckets.len() < 2039 { buckets.resize(2039, Vec::new()); }
    let b = id % 2039;
    for e in buckets[b].iter_mut() {
        if e.0 == id {
            if e.1 > score { e.1 = score; return 1; }
            return 2;
        }
    }
    buckets[b].insert(0, (id, score));
    0
}

/// 005c5410: step = +0.2617993950843811 when direction==0 else its negation. current=start,
/// next=current+step; from/to are centre + offset(angle)*radius seam points (modelled as planar
/// cos/sin offsets). While the arc-contains seam accepts next and count<24: draw (from,to),
/// advance. If count==24 stop without the final segment; otherwise draw the final (from,to).
pub fn v005c5410(centre: P3, radius: f32, start: f32, direction: i32, mut contains: impl FnMut(f32) -> bool) -> Vec<(P3, P3)> {
    let step = if direction == 0 { 0.2617993950843811f32 } else { -0.2617993950843811f32 };
    let off = |a: f32| P3::from([centre[0] + radius * a.cos(), centre[1] + radius * a.sin(), centre[2]]);
    let mut current = start; let mut next = current + step;
    let mut from = off(current); let mut to = off(next);
    let mut segs = Vec::new(); let mut count = 0u32;
    while contains(next) && count < 24 { segs.push((from, to)); from = to; current = next; next = current + step; to = off(next); count += 1; }
    if count == 24 { return segs; }
    segs.push((from, to));
    segs
}
