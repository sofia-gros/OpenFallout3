//! m01: 0x00469230 (decal projection camera update), 0x0047bbc0 (destructor).
//! Unidentified callees are named seams (parameters / event log).

/// 3-component float vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
}

impl Vec3 {
    /// Construct.
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    /// Source unitize: length > 1e-06 divides by length, else zeroed.
    pub fn unitize(&mut self) {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if length > 1e-06 {
            let inv = 1.0 / length;
            self.x *= inv; self.y *= inv; self.z *= inv;
        } else { self.x = 0.0; self.y = 0.0; self.z = 0.0; }
    }
    /// Componentwise add.
    pub fn add(self, o: Vec3) -> Vec3 { Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    /// Scalar multiply.
    pub fn scale(self, s: f32) -> Vec3 { Vec3::new(self.x * s, self.y * s, self.z * s) }
}

/// Row-major 3x3 matrix as nested rows.
pub type Mat3 = [[f32; 3]; 3];

/// Z-rotation matrix (sin/cos seam is f32::sin_cos, matching source helper's outputs).
pub fn make_z_rotation(angle: f32) -> Mat3 {
    let (sn, cs) = angle.sin_cos();
    [[cs, sn, 0.0], [-sn, cs, 0.0], [0.0, 0.0, 1.0]]
}

/// Matrix product a * b (source Multiply semantics: self applied after argument rows).
pub fn multiply(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 { for j in 0..3 { out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]; } }
    out
}

/// Computed camera/frustum values of 0x00469230.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraCalc {
    /// Camera origin (position + unitized direction * 50).
    pub origin: Vec3,
    /// Basis matrix columns are (row2, row0, row1) of the combined rotation.
    pub basis: Mat3,
    /// Half width.
    pub width: f32,
    /// Half height.
    pub height: f32,
    /// Near plane (0.1).
    pub near: f32,
    /// Far plane (depth + 50).
    pub far: f32,
    /// Left (-width).
    pub left: f32,
    /// Right (width).
    pub right: f32,
    /// Top (height).
    pub top: f32,
    /// Bottom (-height).
    pub bottom: f32,
}

/// 0x00469230 computation trace. `base_rotation` is the seam result of the
/// unidentified rotation-from-direction helper applied to -direction.
pub fn compute_camera(direction_in: Vec3, position: Vec3, angle: f32, base_rotation: Mat3, width_in: f32, height_in: f32, world_scale: f32, depth: f32) -> CameraCalc {
    let mut direction = direction_in;
    direction.unitize();
    direction.x *= 50.0; direction.y *= 50.0; direction.z *= 50.0;
    let origin = position.add(direction);
    let scale_rot = make_z_rotation(angle);
    let rotation = multiply(&scale_rot, &base_rotation);
    let column0 = Vec3::new(rotation[0][0], rotation[0][1], rotation[0][2]);
    let column1 = Vec3::new(rotation[1][0], rotation[1][1], rotation[1][2]);
    let row2 = Vec3::new(rotation[2][0], rotation[2][1], rotation[2][2]);
    // basis.SetCol(0, row2); SetCol(1, column0); SetCol(2, column1)
    let basis = [
        [row2.x, column0.x, column1.x],
        [row2.y, column0.y, column1.y],
        [row2.z, column0.z, column1.z],
    ];
    let width = (width_in / 2.0) * (1.0f32 / world_scale);
    let height = (height_in / 2.0) * (1.0f32 / world_scale);
    let far = depth + 50.0;
    CameraCalc { origin, basis, width, height, near: 0.1, far, left: -width, right: width, top: height, bottom: -height }
}

/// Side-effect order of 0x00469230 after the computation: camera set/frustum,
/// update, optional debug line (flag & 4), optional log block, texture fetch
/// if absent, alternate/group select, query begin, viewport, cull render, query end.
pub fn camera_side_effect_order(debug_line: bool, log_block: bool, has_texture: bool, alternate: bool, log: &mut Vec<&'static str>) {
    log.push("set_translate"); log.push("set_rotate"); log.push("update_view_frustum"); log.push("camera_update");
    if debug_line { log.push("debug_line"); log.push("add_debug_object"); }
    if log_block { log.push("log_occlusion"); log.push("log_origin"); log.push("log_direction"); log.push("log_frustum"); }
    if !has_texture { log.push("get_render_target"); }
    log.push(if alternate { "select_group_7" } else { "select_group_0" });
    log.push("query_begin"); log.push("apply_viewport"); log.push("set_accumulator");
    log.push("set_shadow_node"); log.push("set_render_mode_15"); log.push("cull_process");
    log.push("set_render_camera"); log.push("clear_accumulator"); log.push("query_end"); log.push("render_flush");
}

/// 0x0047bbc0 destructor trace: first cleanup call, second cleanup call,
/// then heap-free of the stored data pointer, in that order.
pub fn destroy_bbc0(log: &mut Vec<&'static str>) {
    log.push("clear_a");
    log.push("clear_b");
    log.push("free_data");
}
