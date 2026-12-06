// Module D: scaling, remap, geometry build, profiled effect pairs, unused-index scan.
use crate::measured_a::Vec4;

// --- 0x0094e0a0: scale eleven data fields when scale != 1.
pub fn scale_fields(fields: &mut [f32; 11], scale: f32, base: &mut dyn FnMut()) {
    if scale != 1.0 {
        for f in fields.iter_mut() { *f *= scale; }
        // Canon computes m1c/m20 as (n * x) * 1 — identical value to x * n.
    }
    base();
}
// --- 0x0095b610: remap source through an index map when counts differ, else direct.
pub fn remap_or_direct(inner_count: i32, map_count: i32, map: &[i32], src: &[Vec4]) -> (Vec<Vec4>, bool) {
    if map_count != inner_count {
        let mut buf = vec![Vec4::default(); map.len()];
        for i in 0..inner_count.max(0) as usize {
            let k = map[i];
            if k >= 0 { buf[k as usize] = src[i]; }
        }
        (buf, true)
    } else { (src.to_vec(), false) }
}
pub fn select_slot(flag_equal: bool, a: i32, _b: i32) -> i32 { if flag_equal { a } else { 0 } }
// --- 0x00951850: scale node, or query sub when scale is 1.
pub fn scale_or_query(node_fields: &mut [f32; 4], scale: f32, has_sub: bool, sub_accepts: bool,
    replace_mid: &mut dyn FnMut(), base: &mut dyn FnMut()) {
    let mut done = false;
    if scale != 1.0 {
        for f in node_fields.iter_mut() { *f *= scale; }
    } else if !has_sub || sub_accepts {
        done = true;
    }
    if !done { replace_mid(); }
    base();
}
// --- 0x00951330: copy shape vertices and build geometry.
pub fn build_geometry(vertices: &[Vec4], arg: i32, build: &mut dyn FnMut(i32, &[Vec4], i32)) -> Vec<Vec4> {
    let verts = vertices.to_vec();
    build(arg, &verts, 1);
    verts
}
// --- 0x009493d0: clone a 29-field block (offsets 20..7c, a0, b0, b4, 88, 8c in canon order).
pub fn clone_block29(source: &[i32; 29], dest: Option<&mut [i32; 29]>,
    make: &mut dyn FnMut() -> [i32; 29], finish: &mut dyn FnMut(&mut [i32; 29])) -> Option<[i32; 29]> {
    let mut owned = None;
    let d: &mut [i32; 29] = match dest { Some(d) => d, None => { owned = Some(make()); owned.as_mut().unwrap() } };
    *d = *source;
    finish(d);
    owned
}
// --- 0x0094bba0: choose result kind by threshold, filling holder fields from sources.
pub struct HolderFields { pub f04: i32, pub f0c: i32, pub f10: i32 }
pub fn choose_result(x: f32, src_cc_key: Option<i32>, src_c8_key: Option<i32>, src_c8_present: bool,
    init_b: &mut dyn FnMut(&HolderFields, f32)) -> (bool, HolderFields) {
    let mut a = HolderFields { f04: 0, f0c: 0, f10: 0 };
    a.f0c = src_c8_key.unwrap_or(0);
    a.f10 = src_cc_key.unwrap_or(0);
    let _ = src_c8_present;
    if x < 1.0 { init_b(&a, x); (false, a) } else { (true, a) }
}
// --- 0x00959480: indices not used by the word list.
pub fn unused_indices(size: i16, words: &[i32]) -> Vec<i16> {
    let mut used = vec![false; size.max(0) as usize];
    for w in words { if *w != -1 { used[*w as usize] = true; } }
    let mut out = Vec::new();
    for i in 0..size { if !used[i as usize] { out.push(i); } }
    out
}
// --- 0x00951b50: gated walk.
pub fn gated_walk(value: i32, gate: &mut dyn FnMut(i32) -> bool, walk: &mut dyn FnMut(i32, bool) -> bool) -> bool {
    let r = gate(value);
    if r { return walk(value, r); }
    r
}
// --- 0x00952840: fold child processing while result stays true.
pub fn process_children(initial: bool, child_shapes: &[Option<bool>], process: &mut dyn FnMut() -> bool) -> bool {
    let mut result = initial;
    if result {
        let count = child_shapes.len();
        let mut i = 0;
        while result && i < count {
            if child_shapes[i].is_some() { result &= process(); }
            i += 1;
        }
    }
    result
}
// --- Profiled pair setters (0x0095a990 mass with conditional swap; 0x0095aac0 soft contact direct;
//     0x0095ade0 in module B is the no-field variant).
pub fn profiled_pair(has_holder: bool, swap_needed: bool, f1: f32, f2: f32,
    existing: Option<&mut (f32, f32)>, profile: &mut dyn FnMut(&str), create: &mut dyn FnMut(f32, f32)) {
    if !has_holder { return; }
    profile("Tt");
    let (t1, t2) = if swap_needed { (f2, f1) } else { (f1, f2) };
    match existing { Some(e) => { e.0 = t1; e.1 = t2; }, None => create(t1, t2) }
    profile("Et");
}
// --- 0x009470f0: create an item from a source, add it, release, finish (null source = nothing).
pub fn create_item(has_src: bool, steps: &mut dyn FnMut(&str)) {
    if !has_src { return; }
    steps("create"); steps("set_bound"); steps("set_fields"); steps("add"); steps("release"); steps("finish");
}
// --- 0x00952630: create a shape from two source ints, add as child, release, finish.
pub fn create_shape(has_src: bool, steps: &mut dyn FnMut(&str)) {
    if !has_src { return; }
    steps("create"); steps("add_child"); steps("remove_reference"); steps("finish");
}
