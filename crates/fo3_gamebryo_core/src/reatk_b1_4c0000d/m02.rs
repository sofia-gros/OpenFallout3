//! Cell shadow texture, land property build, quad refresh, land node build.
use crate::reatk_b1_4c0000d::{push, Ev};

/// 0x004db930: exterior-only shadow texture capture. Interior cells set
/// the output to none and return. Otherwise an ortho camera is built:
/// rotation seam with (-1.57079637, -1.57079637, 1.57079637), frustum near
/// 100, ortho, position x = (grid_x << 12) + 2176, y = (grid_y << 12) +
/// 2176 - seam_a, z = range_high + seam_b; frustum left/bottom = seam_c,
/// right/top = seam_d, far = z - range_low + seam_e. Camera and node are
/// created, attached (camera to node, node to shadow root), transforms
/// set, both updated, the flag object is set to 1 and the camera
/// registered, the refresh seam runs, children 0..2 and the sky root are
/// culled (saving prior state; the extra node is culled under the
/// sky-root check exactly as in the body, restored under its own check),
/// the render lock is cleared, the capture seam runs, the lock is
/// restored, cull states are restored in reverse order (other, extra,
/// sky, child0, child1, child2), the flag is cleared with the tail
/// object, refresh runs again, the node is detached, and the result
/// pointer is move-assigned to the output (refcount seam events).
#[allow(clippy::too_many_arguments)]
pub fn capture_shadow(ev: &mut Ev, interior: bool, grid: (i32, i32), range: (f32, f32),
                      seams: [f64; 5], frustum_lr: (f32, f32),
                      children: [Option<bool>; 3], sky: Option<bool>,
                      extra: bool, other: Option<bool>, old_lock: bool,
                      had_old_result: bool) -> bool {
    if interior { push(ev, "out:none".into()); return false; }
    push(ev, "rotate:-1.57079637:-1.57079637:1.57079637".into());
    let x = ((grid.0 << 12) + 2176) as f32;
    let y = ((grid.1 << 12) + 2176) as f64 - seams[0];
    let z = range.1 as f64 + seams[1];
    let far = z - range.0 as f64 + seams[2];
    let _ = seams[3]; let _ = seams[4];
    push(ev, format!("frustum:near=100:ortho=1:left={}:right={}:top={}:bottom={}:far={far}",
                     frustum_lr.0, frustum_lr.1, frustum_lr.1, frustum_lr.0));
    push(ev, format!("pos:{x}:{y}:{z}"));
    push(ev, "attach:camera->node".into());
    push(ev, "attach:node->shadow_root".into());
    push(ev, "update:node".into());
    push(ev, "update:camera".into());
    push(ev, "flag:1".into());
    push(ev, "register_camera".into());
    push(ev, "refresh".into());
    let mut saved = [false; 3];
    for (i, c) in children.iter().enumerate() {
        if let Some(v) = c { saved[i] = *v; push(ev, format!("cull:child{i}")); }
    }
    let mut sky_saved = false;
    if let Some(v) = sky { sky_saved = v; push(ev, "cull:sky".into()); }
    let mut extra_saved = false;
    if sky.is_some() { extra_saved = extra; push(ev, "cull:extra".into()); }
    let mut other_saved = false;
    if let Some(v) = other { other_saved = v; push(ev, "cull:other".into()); }
    push(ev, "lock:0".into());
    push(ev, "capture".into());
    push(ev, format!("lock:{}", old_lock as u8));
    if other.is_some() { push(ev, format!("restore:other:{other_saved}")); }
    if extra { push(ev, format!("restore:extra:{extra_saved}")); }
    if sky.is_some() { push(ev, format!("restore:sky:{sky_saved}")); }
    for (i, c) in children.iter().enumerate() {
        if c.is_some() { push(ev, format!("restore:child{i}:{}", saved[i])); }
    }
    push(ev, "register_tail".into());
    push(ev, "flag:0".into());
    push(ev, "refresh".into());
    push(ev, "detach:node".into());
    if had_old_result { push(ev, "dec_old".into()); }
    push(ev, "assign_result".into());
    push(ev, "inc_new".into());
    true
}

/// Texture choice for one layer slot: the texture's source seam when the
/// texture exists and has a source, else none.
pub fn layer_source(tex: &Option<Option<i32>>) -> Option<i32> {
    match tex { Some(Some(v)) => Some(*v), _ => None }
}

/// 0x004ce6b0: build land rendering. Returns false when there is no data,
/// no node array, or an empty first node. When flag bit 1 is clear, all
/// 4x17x17 vertex colours are reset to (1,1,1,0) in a,p,h order. Flag
/// bit 3 is set. Then per quad: a binary extra (size 0x2420) is attached
/// when the binary table exists; a property is created (field set to 1),
/// slot 0 takes the base texture source (falling back to the global
/// default texture's source), slots 1..6 take layer sources or none, the
/// 10-argument setup call receives the seven present-flags in order, and
/// geometry/shader/attach/update seams run in body order.
pub fn build_land(ev: &mut Ev, has_data: bool, has_nodes: bool, first_node: bool,
                  flags: u32, has_binary: bool,
                  base: &[Option<Option<i32>>; 4], layers: &[[Option<Option<i32>>; 6]; 4],
                  present: &[[bool; 7]; 4]) -> bool {
    push(ev, "tag_scope:27".into());
    if !has_data || !has_nodes || !first_node { return false; }
    if flags & 2 == 0 {
        for a in 0..4 { for p in 0..17 { for h in 0..17 {
            push(ev, format!("colour:{a}:{}:1,1,1,0", p * 17 + h));
        } } }
    }
    push(ev, "set_flag8:1".into());
    for a in 0..4usize {
        if has_binary { push(ev, format!("binary_extra:{a}:9280")); }
        push(ev, format!("property_new:{a}"));
        push(ev, format!("property_field:{a}:1"));
        match layer_source(&base[a]) {
            Some(v) => push(ev, format!("slot:{a}:0:src{v}")),
            None => push(ev, format!("slot:{a}:0:default_src")),
        }
        for layer in 1..7usize {
            match layer_source(&layers[a][layer - 1]) {
                Some(v) => push(ev, format!("slot:{a}:{layer}:src{v}")),
                None => push(ev, format!("slot:{a}:{layer}:none")),
            }
        }
        push(ev, format!("setup10:{a}:{:?}", present[a]));
        push(ev, format!("geometry:{a}"));
        push(ev, format!("shader:{a}"));
        push(ev, format!("attach_property:{a}"));
        push(ev, format!("update_node:{a}"));
    }
    true
}

/// 0x004d0820: refresh four quads. With nodes: per quad with a node, when
/// first is set and child 0 has a shape, the bound is recomputed, dirty
/// flags 15 set, the property is fetched (kept only when its field is in
/// 7..=11), normals are copied (0xd8c bytes), refresh and the slot setup
/// (same texture trace as build_land) run. Every present node is then
/// updated, and refreshed again when first is set. After the loop, when
/// first is set, the global seam runs. Without nodes: the two fallback
/// seams run in order. `second` is unused in the body.
pub fn refresh_quads(ev: &mut Ev, has_nodes: bool, first: bool,
                     nodes: &[bool; 4], shapes: &[bool; 4], prop_field: &[i32; 4],
                     base: &[Option<Option<i32>>; 4], layers: &[[Option<Option<i32>>; 6]; 4],
                     present: &[[bool; 7]; 4]) {
    if !has_nodes {
        push(ev, "fallback_a".into());
        push(ev, "fallback_b".into());
        return;
    }
    for quad in 0..4usize {
        if !nodes[quad] { continue; }
        if first && shapes[quad] {
            push(ev, format!("bound:{quad}"));
            push(ev, format!("dirty:{quad}:15"));
            let valid = (7..=11).contains(&prop_field[quad]);
            if valid {
                push(ev, format!("copy_normals:{quad}:3468"));
                push(ev, format!("refresh_geom:{quad}"));
                push(ev, format!("property_apply:{quad}"));
                match layer_source(&base[quad]) {
                    Some(v) => push(ev, format!("slot:{quad}:0:src{v}")),
                    None => push(ev, format!("slot:{quad}:0:default_src")),
                }
                for layer in 1..7usize {
                    match layer_source(&layers[quad][layer - 1]) {
                        Some(v) => push(ev, format!("slot:{quad}:{layer}:src{v}")),
                        None => push(ev, format!("slot:{quad}:{layer}:none")),
                    }
                }
                push(ev, format!("setup10:{quad}:{:?}", present[quad]));
                push(ev, format!("finalise:{quad}"));
            }
        }
        push(ev, format!("update:{quad}"));
        if first { push(ev, format!("refresh_node:{quad}")); }
    }
    if first { push(ev, "global_seam".into()); }
}

/// 0x004cfe50: build land nodes. Guards: a cell that reports present,
/// and no existing node array. Per quad with a node: save cull state,
/// cull it, attach the global property, create the shape, compute the
/// bound, set dirty 15, set the child extent (1024, 1024, (max-min)/2)
/// and position (origin_x + 1024 + ((quad%2)<<11), origin_y + 1024 +
/// ((quad/2)<<11), (min+max)/2), and fold the range into the total.
/// Then the physics seams, the grass seam, the texture seam and the
/// property seam run; per present shape the consistency fields are set
/// (0x4000, keep 1, 0x17) and a shader of type 1..=5 is rendered; per
/// node the saved cull state is restored and updates run. Finally, when
/// nodes and a cell exist, each node's cull is set to
/// hidden-and-has-land or the per-quad cell flag.
#[allow(clippy::too_many_arguments)]
pub fn build_land_nodes(ev: &mut Ev, cell_present: bool, has_nodes: bool,
                        nodes: [bool; 4], ranges: [(f32, f32); 4],
                        origin: (f32, f32), shader_types: [i32; 4],
                        cell_exists: bool, hidden: bool, has_no_land: bool,
                        quad_flags: [bool; 4]) {
    if !cell_present { return; }
    if !has_nodes {
        push(ev, "alloc_nodes".into());
        let mut total = (f32::INFINITY, f32::NEG_INFINITY);
        let mut saved = [false; 4];
        for quad in 0..4usize {
            if !nodes[quad] { continue; }
            saved[quad] = false;
            push(ev, format!("cull:{quad}"));
            push(ev, format!("attach_global:{quad}"));
            push(ev, format!("shape:{quad}"));
            push(ev, format!("bound:{quad}"));
            push(ev, format!("dirty:{quad}:15"));
            let (mn, mx) = ranges[quad];
            push(ev, format!("extent:{quad}:1024:1024:{}", (mx - mn) / 2.0));
            push(ev, format!("pos:{quad}:{}:{}:{}",
                origin.0 + 1024.0 + ((quad % 2) << 11) as f32,
                origin.1 + 1024.0 + ((quad / 2) << 11) as f32,
                (mn + mx) / 2.0));
            if total.0 > mn { total.0 = mn; }
            if total.1 < mx { total.1 = mx; }
        }
        push(ev, "physics_build".into());
        push(ev, "physics_fill".into());
        push(ev, "grass".into());
        push(ev, "textures".into());
        push(ev, "properties".into());
        for i in 0..4usize {
            if nodes[i] {
                push(ev, format!("consistency:{i}:16384:1:23"));
                if (1..=5).contains(&shader_types[i]) {
                    push(ev, format!("render:{i}"));
                    push(ev, format!("render_flush:{i}"));
                }
            }
            if nodes[i] {
                push(ev, format!("restore_cull:{i}:{}", saved[i]));
                push(ev, format!("update:{i}"));
                push(ev, format!("update_scene:{i}"));
            }
        }
    }
    if cell_exists {
            let hidden_now = hidden && !has_no_land;
            for i in 0..4usize {
                push(ev, format!("final_cull:{i}:{}", hidden_now || quad_flags[i]));
            }
    }
}
