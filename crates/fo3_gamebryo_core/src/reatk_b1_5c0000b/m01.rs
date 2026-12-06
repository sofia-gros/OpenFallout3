//! Band group 1: nested-map check, neighbour sweep, request setup, route walk, map removal, volume query.
use crate::reatk_b1_5c0000b::{add, cross, dot, mul, plen, sqr, sub, P3};

/// 005d9b60: result starts true; iterate outer entries in order, inner lists in order;
/// for a list with count>1 count flagged elements in order; if count < len-1 result=false. Iteration continues.
pub fn v005d9b60(lists: &[Vec<bool>]) -> bool {
    let mut result = true;
    for list in lists {
        if list.len() > 1 {
            let n = list.iter().filter(|&&f| f).count();
            if n < list.len() - 1 { result = false; }
        }
    }
    result
}

/// Kind tags for 005d79d0 sweep: 0=primary, 1=secondary, 2=extra, 3=self entry.
fn sweep_miss_limited(mut call: impl FnMut(u8, u32) -> bool, kind: u8, start: u32, count: u32) {
    let mut misses = 0u32;
    let mut i = start;
    while i < count {
        if !call(kind, i) { misses += 1; if misses == 4 { break; } }
        i += 1;
    }
}
fn sweep_all(mut call: impl FnMut(u8, u32) -> bool, kind: u8, count: u32) {
    for i in 0..count { call(kind, i); }
}
/// 005d79d0: self call first (result ignored); then by type 0/1/2 the two lists are swept in the
/// traced orders with a 4-miss break per list (starts: index3c+1 for the first list, index40 for the
/// second; type 2 starts both at 0); other types sweep secondary then primary from 0 without the
/// miss limit; finally extras from 0 without the limit. Always returns true.
pub fn v005d79d0(ty: i32, i3c: u32, i40: u32, pc: u32, sc: u32, ec: u32, mut call: impl FnMut(u8, u32) -> bool) -> bool {
    call(3, 0);
    match ty {
        0 => { sweep_miss_limited(&mut call, 0, i3c + 1, pc); sweep_miss_limited(&mut call, 1, i40, sc); }
        1 => { sweep_miss_limited(&mut call, 1, i3c + 1, sc); sweep_miss_limited(&mut call, 0, i40, pc); }
        2 => { sweep_miss_limited(&mut call, 1, 0, sc); sweep_miss_limited(&mut call, 0, 0, pc); }
        _ => { sweep_all(&mut call, 1, sc); sweep_all(&mut call, 0, pc); }
    }
    sweep_all(&mut call, 2, ec);
    true
}

#[derive(Debug, PartialEq)]
pub struct Req1d10 { pub pos: P3, pub height: f32, pub max_z: f32, pub min_z: f32, pub radius: f32, pub scratch_cap: usize }
/// 005d1d10: copy start position, then height, maxZ = maxDrop + height, minZ = maxClimb + height,
/// radius (in that evaluation order); two scratch arrays of capacity 0x20 are made; delegate seam runs last.
pub fn v005d1d10(start: P3, height: f32, max_drop: f32, max_climb: f32, radius: f32, delegate: impl FnOnce(&Req1d10) -> bool) -> (Req1d10, bool) {
    let r = Req1d10 { pos: start, height, max_z: max_drop + height, min_z: max_climb + height, radius, scratch_cap: 0x20 };
    let ok = delegate(&r);
    (r, ok)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step4250 { pub crossed: i32, pub has_next: bool, pub mesh_changed: bool, pub normal_dot: f32, pub seg_hit: bool, pub hit: P3, pub back: Option<P3>, pub height: f32, pub proj: P3, pub ends: (P3, P3) }
/// 005d4250: do-while walk, steps counted first, stops at 1000. Per step: cross seam; -1 or no-next
/// breaks; on mesh change current = projection seam + (midpoint - projection) * 0.01;
/// if normal dot < 0.9 and segment seam hits and squared distances hit-to-start, hit-to-end and
/// hit-to-route-back all exceed the 1024.0 seam constant, then optionally raise hit.z to the height
/// seam (when height >= hit.z) and append (hit, direction * scale) to the route. Direction is the
/// normalised end-start seam value supplied by the caller model (start/end here).
pub fn v005d4250(start: P3, end: P3, direction: P3, scale: f32, use_height: bool, steps: &[Step4250]) -> Vec<(P3, P3)> {
    let mut out = Vec::new();
    let mut current = start;
    let mut n = 0usize;
    loop {
        n += 1;
        let Some(st) = steps.get(n - 1) else { break };
        if st.crossed == -1 { break; }
        if !st.has_next { break; }
        if st.mesh_changed {
            let mid = mul(add(st.ends.0, st.ends.1), 0.5);
            current = add(st.proj, mul(sub(mid, st.proj), 0.01));
        }
        let _ = current;
        if st.normal_dot < 0.9 && st.seg_hit
            && sqr(sub(st.hit, start)) > 1024.0 && sqr(sub(st.hit, end)) > 1024.0 {
            if let Some(back) = st.back {
                if sqr(sub(st.hit, back)) > 1024.0 {
                    let mut hit = st.hit;
                    if use_height && st.height >= hit[2] { hit[2] = st.height; }
                    out.push((hit, mul(direction, scale)));
                }
            }
        }
        if n >= 1000 { break; }
    }
    out
}

/// 005d9f90: obj = cast seam result if present else entry field C; key = 0 if the second cast seam
/// succeeds else entry field 4. Look up container by key (miss: return no actions), item by obj
/// (miss: return no actions), find index (=-1: return no actions), remove one at index; if the item
/// count then reaches 0: erase obj from container, release item, and if the container count then
/// reaches 0: erase key from the map and release the container. Actions recorded in order.
pub fn v005d9f90(cast_obj: Option<u32>, field_c: u32, cast_ok: bool, field_4: u32, has_container: bool, has_item: bool, index: i32, item_len: usize, container_len: usize) -> (u32, u32, Vec<&'static str>) {
    let obj = cast_obj.unwrap_or(field_c);
    let key = if cast_ok { 0 } else { field_4 };
    let mut acts = Vec::new();
    if !has_container { return (obj, key, acts); }
    if !has_item { return (obj, key, acts); }
    if index == -1 { return (obj, key, acts); }
    acts.push("remove_at_index");
    if item_len.saturating_sub(1) == 0 {
        acts.push("erase_obj_from_container");
        acts.push("release_item");
        if container_len.saturating_sub(1) == 0 {
            acts.push("erase_key_from_map");
            acts.push("release_container");
        }
    }
    (obj, key, acts)
}

/// 005d1610: planar (x/y) distance from centre to triangle centre; radius = length of
/// (first vertex - triangle centre). If planar <= (outer+radius)^2: if inner-radius > 0 and its
/// square > planar, false; point hit seam wins; wide = radius > spacing, else false; project the
/// three vertices (relative to centre) on the axis for low/high, sample the segment at
/// count = ceil(length/spacing) steps, t = step/2 then += step, first hit seam wins. Else false.
/// EndPoint/ScalePoint seams are modelled as origin + axis * t and normalised-segment * t
/// (verification handoff in MAPPING.md).
pub fn v005d1610(center: P3, inner: f32, outer: f32, spacing: f32, axis: P3, origin: P3, tri_center: P3, first_vertex: P3, vertices: [P3; 3], point: P3, mut hit_seam: impl FnMut(P3) -> Option<P3>) -> Option<P3> {
    let mut d = center; d[0] -= tri_center[0]; d[1] -= tri_center[1];
    let planar = d[1] * d[1] + d[0] * d[0];
    let radius = plen(sub(first_vertex, tri_center));
    let outer_bound = outer + radius;
    if planar > outer_bound * outer_bound { return None; }
    let inner_bound = inner - radius;
    if inner_bound > 0.0 && inner_bound * inner_bound > planar { return None; }
    if let Some(h) = hit_seam(point) { return Some(h); }
    if !(radius > spacing) { return None; }
    let mut low = dot(sub(vertices[0], center), axis);
    let mut high = low;
    for v in &vertices[1..] {
        let value = dot(sub(*v, center), axis);
        if value > high { high = value; } else if value < low { low = value; }
    }
    let start = add(origin, mul(axis, low));
    let end = add(origin, mul(axis, high));
    let temp = sub(end, start);
    let length = plen(temp);
    let count = (length / spacing).ceil();
    let n = count as i32;
    let step = length / count;
    let mut t = step * 0.5;
    for _ in 0..n {
        let sample = if length != 0.0 { add(start, mul(temp, t / length)) } else { start };
        if let Some(h) = hit_seam(sample) { return Some(h); }
        t += step;
    }
    let _ = cross(axis, axis);
    None
}
