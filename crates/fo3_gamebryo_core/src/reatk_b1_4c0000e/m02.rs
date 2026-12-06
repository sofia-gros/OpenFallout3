//! Orthographic cell snapshot render (canon body at 0x004dbee0).
//!
//! Trace notes: non-interior cells and cells without a 3D root write
//! a null result and return immediately. Otherwise an orthographic
//! camera is built over the cell: the rotation is set from the three
//! fixed -/+90-degree constants (named seam values in the canon's
//! globals for the frustum edges and the two double-precision
//! offsets stay parameters), the position starts from the global
//! default position seam, its x/y are overwritten from the grid
//! coordinates, its z from the world bound's top plus the double
//! offset, and the whole position is passed through the cell
//! transform seam. Children 0 and 1 and the player are culled for
//! the duration of the render and restored in reverse order
//! (player first, then child 0, then child 1); child 6 is fetched
//! but, as in the canon, never used afterwards. The render lock is
//! cleared for the render call and restored afterwards.

#[derive(Clone, Copy)]
pub struct Bound {
    pub center: [f32; 3],
    pub radius: f32,
}

pub struct OrthoArgs {
    pub is_interior: bool,
    pub has_3d: bool,
    pub default_pos: [f32; 3],
    pub bound: Bound,
    /// Double-precision z offset global (canon: added to the bound
    /// top in double precision, then narrowed to float).
    pub z_extra: f64,
    /// Double-precision far-plane offset global.
    pub far_extra: f64,
    /// Frustum edge global A: left and bottom.
    pub frustum_a: f32,
    /// Frustum edge global B: right and top.
    pub frustum_b: f32,
    /// Marker z-rotation seam: `None` when there is no marker.
    pub marker_angle: Option<f32>,
    pub child0_cull: Option<bool>,
    pub child1_cull: Option<bool>,
    pub child6_present: bool,
    pub player_cull: Option<bool>,
    pub old_lock: bool,
    pub result: Option<u32>,
}

pub fn render_cell_ortho(
    a: &OrthoArgs,
    grid_x: i32,
    grid_y: i32,
    ev: &mut dyn FnMut(&str),
    transform_pos: &mut dyn FnMut([f32; 3]) -> [f32; 3],
    render: &mut dyn FnMut(&mut dyn FnMut(&str)) -> Option<u32>,
) -> Option<u32> {
    if !a.is_interior || !a.has_3d {
        return None;
    }
    ev("rotate_euler");
    let z_range = [a.bound.center[2] - a.bound.radius, a.bound.center[2] + a.bound.radius];
    let mut pos = a.default_pos;
    pos[0] = (grid_x.wrapping_shl(12).wrapping_add(0x1080)) as f32;
    pos[1] = (grid_y.wrapping_shl(12).wrapping_add(0x1080)) as f32;
    pos[2] = (z_range[1] as f64 + a.z_extra) as f32;
    pos = transform_pos(pos);
    let far = (pos[2] as f64 - z_range[0] as f64 + a.far_extra) as f32;
    ev(&format!(
        "setup:{}:{}:{}:{}:{}:{}:{}:{}:{}",
        pos[0], pos[1], pos[2], a.frustum_a, a.frustum_b, a.frustum_b, a.frustum_a, 100.0, far
    ));
    ev("new_camera");
    ev("new_node");
    ev("attach_child_to_node");
    ev("set_translate");
    ev("attach_node_to_shadow");
    ev("marker_lookup");
    if let Some(angle) = a.marker_angle {
        if angle != 0.0 {
            ev(&format!("zrot_compose:{angle}"));
        }
    }
    ev("set_camera_rotate");
    ev("set_frustum");
    ev("update_node");
    ev("update_camera");
    if a.child0_cull.is_some() {
        ev("cull_child0");
    }
    if a.child1_cull.is_some() {
        ev("cull_child1");
    }
    let _child6_fetched = a.child6_present;
    ev("fetch_child6");
    if a.player_cull.is_some() {
        ev("cull_player");
    }
    ev("lock_set:false");
    ev("render");
    let result = render(&mut *ev);
    ev(&format!("lock_restore:{}", a.old_lock));
    if a.player_cull.is_some() {
        ev("restore_player");
    }
    if a.child0_cull.is_some() {
        ev("restore_child0");
    }
    if a.child1_cull.is_some() {
        ev("restore_child1");
    }
    ev("detach_node");
    ev("clear_node");
    ev("clear_camera");
    result
}
