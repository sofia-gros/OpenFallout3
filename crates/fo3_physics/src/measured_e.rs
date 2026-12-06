// Module E: pose transforms, array load, graph descendants, binary save/load.
// Transforms are opaque tokens; composition is a seam (modernisation-layer algebra).

// --- 0x00958900: world pose = world-from-model * model pose, per transform.
pub fn pose_to_world(n: i32, mul: &mut dyn FnMut(usize) -> i32) -> Vec<i32> {
    let mut out = Vec::new();
    for i in 0..n.max(0) { out.push(mul(i as usize)); }
    out
}
// --- 0x009584e0: local pose = inverse(parent world) * own world.
pub fn pose_to_local(parents: &[i32], mul_inv_mul: &mut dyn FnMut(Option<usize>, usize) -> i32) -> Vec<i32> {
    let mut out = Vec::new();
    for i in 0..parents.len() {
        let parent = if parents[i] != -1 { Some(parents[i] as usize) } else { None };
        out.push(mul_inv_mul(parent, i));
    }
    out
}
// --- 0x00955810: propagate model pose for flagged bones.
pub fn propagate_pose(pose_flag: bool, bone_flags: &mut [u8], parents: &[i16], local: &[i32],
    model: &mut [i32], mul: &mut dyn FnMut(i32, i32) -> i32) -> bool {
    if pose_flag { return true; }
    for b in 0..local.len() {
        if bone_flags[b] & 2 != 0 {
            let parent = parents[b];
            if parent != -1 { model[b] = mul(model[parent as usize], local[b]); } else { model[b] = local[b]; }
            bone_flags[b] &= !2;
        }
    }
    true
}
// --- 0x00958ec0 / 0x009590a0: locked-translation fixup (reference pose / constraint local).
pub fn locked_translation(lock: &[bool], parents: &[i16], local_t: &[[f32;3]], model_t: &mut [[f32;3]],
    rotate: &mut dyn FnMut(usize, [f32;3]) -> [f32;3]) {
    for b in 0..local_t.len() {
        if lock[b] {
            let parent = parents[b];
            if parent != -1 {
                let p = parent as usize;
                let rotated = rotate(p, local_t[b]);
                model_t[b] = [rotated[0] + model_t[p][0], rotated[1] + model_t[p][1], rotated[2] + model_t[p][2]];
            } else { model_t[b] = local_t[b]; }
        }
    }
}
// --- 0x00952d10: load an array of entry fields.
pub fn load_array(has_object: bool, count: u32, entries: &[Option<i32>], out: &mut Vec<i32>, base: &mut dyn FnMut()) {
    if has_object {
        out.clear();
        out.reserve(count as usize);
        for i in 0..count { if let Some(e) = entries[i as usize] { out.push(e); } }
    }
    base();
}
// --- 0x00959300: descendants of a start node in parent order.
pub fn descendants(parents: &[i16], start: i16) -> Vec<i16> {
    let mut visited = vec![false; parents.len()];
    visited[start as usize] = true;
    let mut out = Vec::new();
    for i in (start + 1)..(parents.len() as i16) {
        if visited[parents[i as usize] as usize] { visited[i as usize] = true; out.push(i); }
    }
    out
}
// --- 0x009487d0: save with transform/vector swaps around the writes.
pub fn save_swapped(endian: u8, swap: &mut dyn FnMut(&str), save: &mut dyn FnMut(&str), base: &mut dyn FnMut()) {
    base();
    let names = ["frameA","frameB","rotD0","rot100","vec140","vec150"];
    if endian != 1 { for n in names { swap(n); } }
    for n in names { save(n); }
    for n in ["fA4","fA8","fB0","fB4"] { save(n); }
    if endian != 1 { for n in names { swap(n); } }
}
// --- 0x00950ba0: post-load bounds and vector reads.
pub fn post_load_bounds(has_data: bool, platform: u8, steps: &mut dyn FnMut(&str), base: &mut dyn FnMut()) {
    base();
    if has_data {
        steps("set_scale");
        if platform != 1 { steps("bounds_min"); steps("bounds_max"); }
        steps("read_min"); steps("read_max");
    }
}
// --- 0x009598b0: ragdoll basis construction.
pub fn normalize3(v: &mut [f32; 4]) {
    let l2 = v[0]*v[0] + v[1]*v[1] + v[2]*v[2];
    let s = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    v[0] *= s; v[1] *= s; v[2] *= s;
}
pub fn ragdoll_basis(twist_a: [f32;4], plane_a: [f32;4], twist_b: [f32;4], plane_b: [f32;4])
    -> ([[f32;4];3], [[f32;4];3]) {
    let build = |twist: [f32;4], plane: [f32;4]| {
        let mut t = twist; normalize3(&mut t);
        let mut p = plane; normalize3(&mut p);
        let cross = [t[1]*p[2]-t[2]*p[1], t[2]*p[0]-t[0]*p[2], t[0]*p[1]-t[1]*p[0], 0.0];
        // Column order in canon access: twist, planes, cross-product.
        [t, p, cross]
    };
    (build(twist_a, plane_a), build(twist_b, plane_b))
}
// --- 0x00947770: create-and-release pattern with a counter gate.
pub fn create_release(has_input: bool, counter_a: u16, counter_b: u16, steps: &mut dyn FnMut(&str)) -> Option<u16> {
    if !has_input { return None; }
    steps("create"); steps("set_fields"); steps("register");
    let mut b = counter_b;
    if counter_a != 0 { b -= 1; if b == 0 { steps("destroy"); } }
    steps("finish_input");
    Some(b)
}
// --- 0x0094dae0: scaled node creation.
pub fn scaled_node(has_param: bool, has_node: bool, name_type: u8, scale: f32, node_vec: [f32;4],
    steps: &mut dyn FnMut(&str)) -> Option<[f32;4]> {
    if !has_param { return None; }
    if !has_node { steps(if name_type == 0xf { "create_node_flagged" } else { "create_node" }); }
    let v = [node_vec[0]*scale, node_vec[1]*scale, node_vec[2]*scale, node_vec[3]*(1.0/scale)];
    steps("create_a"); steps("create_b"); steps("release_a"); steps("add_b"); steps("release_b"); steps("finish");
    Some(v)
}
// --- 0x0094b3d0: binary load of constraint data.
pub fn load_binary(endian: u8, version: u32, has_motor: bool, steps: &mut dyn FnMut(&str)) {
    steps("base"); steps("read_frameA_64"); steps("read_frameB_64");
    steps("read_fC8"); steps("read_fCC"); steps("read_fB4");
    if endian != 1 { steps("swap_frameA"); steps("swap_frameB"); }
    if version > 0x1d {
        steps("load_motor"); steps("set_motor");
        if has_motor { steps("read_motor_enabled"); steps("motor_remove_reference"); }
    }
}
