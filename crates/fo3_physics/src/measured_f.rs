// Module F: remaining group-1 bodies — saves, pose chains, descriptor build, property lists.

// --- 0x00952ae0: save linked-object ids and trailing fields.
pub fn save_linked(has_data: bool, flag: u8, linked: &[Option<usize>], count_seam: usize,
    save: &mut dyn FnMut(&str, usize), base: &mut dyn FnMut(), fixup: &mut dyn FnMut()) {
    // Canon: count saved is the swapped-out array's element count; the id loop bound is GetCount().
    let arr_count = linked.len();
    if has_data && flag != 1 { fixup(); }
    save("count", arr_count);
    for i in 0..count_seam { save("link", linked[i].unwrap_or(0)); }
    base();
    save("tail08", 0); save("tail0c", 0);
}
// --- 0x0094c120: read two 0x30 blocks and two floats, then swap the blocks if foreign.
pub fn read_blocks(endian_flag: u8, block_a: &mut [u32; 12], block_b: &mut [u32; 12],
    read: &mut dyn FnMut(&mut [u32]) -> usize, base: &mut dyn FnMut()) -> usize {
    base();
    let mut pos = 0usize;
    pos += read(block_a);
    pos += read(block_b);
    let mut fa = [0u32; 1]; pos += read(&mut fa);
    let mut fb = [0u32; 1]; pos += read(&mut fb);
    if endian_flag != 1 {
        for w in block_a.iter_mut().chain(block_b.iter_mut()) { *w = w.swap_bytes(); }
    }
    pos
}
// --- 0x0094f840: save counted arrays.
pub fn save_counted(count_a: u32, count_b: u32, save: &mut dyn FnMut(&str, u32)) {
    save("countA", 1); save("arrayA", count_a * 3);
    save("countB", 1); save("arrayB", count_b * 3);
    save("ptrA", 1); save("ptrB", 1);
}
// --- 0x0095a470: cone centre/half-range and basis twist rotation.
pub fn cone_center_half(min: f32, max: f32) -> (f32, f32) { ((max + min) * 0.5, (max - min) * 0.5) }
pub fn set_cone_limit(min: f32, max: f32, rotate_twist: &mut dyn FnMut(f32), set_limit: &mut dyn FnMut(f32)) {
    let (center, diff) = cone_center_half(min, max);
    rotate_twist(-center);
    set_limit(diff);
}
// --- 0x00947580: base, then swap six words if foreign.
pub fn base_then_swap(flag: u8, words: Option<&mut [u32; 6]>, base: &mut dyn FnMut()) {
    base();
    if flag != 1 { if let Some(w) = words { for x in w.iter_mut() { *x = x.swap_bytes(); } } }
}
// --- 0x009505b0: display geometry build for a cylinder (steps are seams).
pub fn build_cylinder_display(has_geometry: bool, steps: &mut dyn FnMut(&str)) {
    steps("init_cinfo"); steps("create_display_9_1"); steps("build_geometry");
    if has_geometry { steps("build_display_node"); }
}
// --- 0x00958ae0: model pose = inverse(world-from-model) * world pose (token seam, as in module E).
pub fn pose_to_model(n: i32, mul_inv_mul: &mut dyn FnMut(usize) -> i32) -> Vec<i32> {
    let mut out = Vec::new();
    for i in 0..n.max(0) { out.push(mul_inv_mul(i as usize)); }
    out
}
// --- 0x0094e160 / 0x0094e8a0: base, then swap twelve words unless same-endian.
pub fn swap_twelve(same_endian: u8, block: Option<&mut [u32; 12]>, base: &mut dyn FnMut()) {
    base();
    if same_endian == 1 { return; }
    if let Some(b) = block { for w in b.iter_mut() { *w = w.swap_bytes(); } }
}
// --- 0x00956b90: accessor that dirties a bone's local pose.
pub fn access_bone(propagate: i32, bone: usize, local_dirty: &mut [bool], sync: &mut bool,
    steps: &mut dyn FnMut(&str)) {
    if propagate == 0 { steps("make_first_children_model"); } else { steps("make_all_children_local"); }
    steps("get_bone_model");
    local_dirty[bone] = true;
    *sync = false;
}
// --- 0x00944eb0: load two counted arrays.
pub fn load_two_arrays(count_a: u32, count_b: u32, base: &mut dyn FnMut(),
    load_a: &mut dyn FnMut(u32), load_b: &mut dyn FnMut(u32)) -> usize {
    base();
    let mut pos = 0usize;
    pos += 4; load_a(count_a);
    pos += 4; load_b(count_b);
    pos
}
// --- 0x0094aaf0: ragdoll property list (6 vec entries, then 6 scaled/float entries).
pub fn ragdoll_properties(has_constraint: bool, angles: [f32; 5], friction: f32, angle_scale: f32,
    append: &mut dyn FnMut(String), base: &mut dyn FnMut()) {
    base();
    if !has_constraint { return; }
    for name in ["PivotInA", "planeAxisA", "twistAxisA", "PivotInB", "planeAxisB", "twistAxisB"] {
        append(format!("vec:{}", name));
    }
    let names = ["ConeMinAngle", "PlaneMinAngle", "PlaneMaxAngle", "TwistMinAngle", "TwistMaxAngle"];
    for (i, name) in names.iter().enumerate() { append(format!("float:{}:{}", name, angles[i] * angle_scale)); }
    append(format!("float:MaxFrictionTrq:{}", friction));
}
// --- 0x009550e0: lazy model-space pose for one bone.
pub fn model_pose(bone: usize, parents: &[i16], local: &[i32], model: &mut [i32],
    dirty: &mut [bool], internal: &mut [bool], mul: &mut dyn FnMut(i32, i32) -> i32) -> i32 {
    let mut first = bone;
    while dirty[first] {
        let parent = parents[first];
        if parent == -1 { model[first] = local[first]; dirty[first] = false; break; }
        internal[first] = true;
        first = parent as usize;
    }
    let mut idx = first + 1;
    while idx <= bone {
        if internal[idx] {
            let parent = parents[idx] as usize;
            model[idx] = mul(model[parent], local[idx]);
            internal[idx] = false; dirty[idx] = false;
        }
        idx += 1;
    }
    model[bone]
}
// --- 0x0094c860: read pairs and four trailing fields.
pub fn read_pairs(count: i32, steps: &mut dyn FnMut(&str), base: &mut dyn FnMut()) {
    steps("self_call"); base();
    let mut index = 0;
    while index < count { steps("read_pair"); index += 2; }
    for _ in 0..4 { steps("read_field"); }
    steps("recurse");
}
// --- 0x0094f420: descriptor build from 5-word elements (stride 0x14 = 5 x i32).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Desc { pub b25: bool, pub w2e: u16, pub f44: f32, pub f48: f32, pub f4c: f32, pub f50: f32,
    pub w2c: u16, pub w26: u16, pub d30: i32, pub b24: u8, pub d28: i32, pub b5d: u8,
    pub d3c: i32, pub d38: i32, pub d40: i32, pub d34: i32, pub b5c: u8, pub d58: i32, pub d54: i32 }
pub fn build_descriptors(elements: &[[i32; 5]]) -> Vec<Desc> {
    let mut out = Vec::new();
    for e in elements {
        let mut dd = Desc::default();
        dd.b25 = true; dd.w2e = 1;
        dd.d3c = 12; dd.d38 = e[1]; dd.d40 = e[0]; dd.d34 = e[2];
        dd.b5c = 1; dd.d58 = 6; dd.d54 = e[3];
        dd.d30 = e[4]; dd.w2c = 1; dd.w26 = 8;
        out.push(dd);
    }
    out
}
// --- 0x0094e200: swap twelve words around a base call (flag-guarded, as in module C pattern).
pub fn swap_twelve_around(flag: u8, mut words: Option<&mut [u32; 12]>, base: &mut dyn FnMut()) {
    if flag != 1 { if let Some(w) = words.as_deref_mut() { for x in w.iter_mut() { *x = x.swap_bytes(); } } }
    base();
    if flag != 1 { if let Some(w) = words { for x in w.iter_mut() { *x = x.swap_bytes(); } } }
}
// --- 0x0094f320: copy a point into obtained data, refcount-swap the clone's ref, then base.
pub fn clone_point(has_data: bool, src_point: [f32; 3], data_point: &mut [f32; 3],
    dst_ref: &mut Option<usize>, self_ref: Option<usize>, ref_counts: &mut [i32], delete_calls: &mut [i32],
    base: &mut dyn FnMut()) {
    if has_data { *data_point = src_point; }
    let old = *dst_ref;
    if old != self_ref {
        if let Some(o) = old { ref_counts[o] -= 1; if ref_counts[o] == 0 { delete_calls[o] += 1; } }
        *dst_ref = self_ref;
        if let Some(n) = self_ref { ref_counts[n] += 1; }
    }
    base();
}
