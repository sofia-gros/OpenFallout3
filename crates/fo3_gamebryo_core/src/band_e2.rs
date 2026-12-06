//! Band E2: debug decal box build 0x005b6bd0.

pub use crate::band_e::{Color4, Matrix3, Point3};

// ---- 0x005b6bd0: debug decal box build -----------------------------------
// Trace: template loaded on first use (path/options inside the seam),
// adopted only when the loaded count is exactly 1; still absent ->
// return. Clone, find named child geometry, detach seam, vertices
// scaled (x*scale.x, y*scale.y, z*scale.z*2.0), colors overwritten.
// Direction components within 0.001 of 0 zeroed; a direction equal to
// the global zero-direction seam value is replaced by the secondary
// direction field and inverse-rotated by the model rotation (local when
// attached, else world). Spin uses sin/cos of -angle. Attached: box
// takes the model local transform, geometry rotation =
// multiply(facing, spin), translation = field4c. Detached: rotation =
// multiply(multiply(world, facing), spin), translation = field34. Then
// properties cleared, alpha property (flags |= 1) to the box, shader
// property to the geometry (flag 0x10000 when requested), mark seam,
// holder attach chain or timed lookup seam, parent upward update, and
// a no-op update (time 0, all booleans false). Multiply is a seam here
// because this body only declares it.
pub trait DebugDecalSeams {
    fn template_present(&mut self) -> bool;
    fn load_template(&mut self) -> bool;
    fn loaded_object_count(&mut self) -> u32;
    fn adopt_template(&mut self);
    fn rename_template(&mut self);
    fn clone_template(&mut self) -> u32;
    fn find_geometry(&mut self, box_node: u32) -> u32;
    fn detach(&mut self, box_node: u32);
    fn vertices_mut(&mut self, geometry: u32) -> &mut Vec<Point3>;
    fn colors_mut(&mut self, geometry: u32) -> &mut Vec<Color4>;
    fn zero_direction(&mut self) -> Point3;
    fn model_local_rotate(&mut self) -> Matrix3;
    fn model_world_rotate(&mut self) -> Matrix3;
    fn try_invert(&mut self, m: &Matrix3) -> Option<Matrix3>;
    fn facing_from_direction(&mut self, direction: Point3) -> Matrix3;
    fn sin_cos(&mut self, angle: f32) -> (f32, f32);
    fn multiply(&mut self, a: Matrix3, b: Matrix3) -> Matrix3;
    fn model_translate(&mut self) -> Point3;
    fn model_rotate(&mut self) -> Matrix3;
    fn model_scale(&mut self) -> f32;
    fn set_box_transform(&mut self, box_node: u32, t: Point3, r: Matrix3, s: f32);
    fn set_geometry_transform(&mut self, geometry: u32, r: Matrix3, t: Point3);
    fn clear_properties(&mut self, box_node: u32);
    fn add_alpha_property(&mut self, box_node: u32);
    fn add_shader_property(&mut self, geometry: u32, set_flag: bool);
    fn mark(&mut self, geometry: u32);
    fn attach_via_holder(&mut self, box_node: u32);
    fn timed_lookup(&mut self, box_node: u32, seconds: f32);
    fn parent_update_upward(&mut self, box_node: u32);
    fn update_node(&mut self, box_node: u32);
}

fn near_zero(x: f32) -> bool {
    if x > 0.0 {
        x - 0.0 < 0.001
    } else {
        0.0 - x < 0.001
    }
}

pub struct DebugDecal {
    pub field34: Point3,
    pub field40: Point3,
    pub field4c: Point3,
    pub direction: Point3,
    pub model: u32,
    pub angle: f32,
    pub scale: Point3,
    pub attach_to_parent: bool,
}

pub fn debug_decal_build<S: DebugDecalSeams>(
    decal: &mut DebugDecal,
    color: &Color4,
    shader_flag: bool,
    seams: &mut S,
) {
    if !seams.template_present() {
        if seams.load_template() {
            if seams.loaded_object_count() == 1 {
                seams.adopt_template();
            }
            seams.rename_template();
        }
    }
    if !seams.template_present() {
        return;
    }
    let box_node = seams.clone_template();
    let geometry = seams.find_geometry(box_node);
    seams.detach(box_node);
    let scale = decal.scale;
    for v in seams.vertices_mut(geometry).iter_mut() {
        v.x *= scale.x;
        v.y *= scale.y;
        v.z *= scale.z * 2.0;
    }
    for c in seams.colors_mut(geometry).iter_mut() {
        *c = *color;
    }
    if near_zero(decal.direction.x) {
        decal.direction.x = 0.0;
    }
    if near_zero(decal.direction.y) {
        decal.direction.y = 0.0;
    }
    if near_zero(decal.direction.z) {
        decal.direction.z = 0.0;
    }
    let mut dir = decal.direction;
    if dir == seams.zero_direction() {
        dir = decal.field40;
        let m = if decal.attach_to_parent {
            seams.model_local_rotate()
        } else {
            seams.model_world_rotate()
        };
        let inverse = match seams.try_invert(&m) {
            Some(inv) => inv,
            None => Matrix3::default(),
        };
        dir = inverse.apply(dir);
    }
    let facing = seams.facing_from_direction(dir);
    let (sin, cos) = seams.sin_cos(-decal.angle);
    let spin = Matrix3::z_rotation(sin, cos);
    if decal.attach_to_parent {
        let t = seams.model_translate();
        let r = seams.model_rotate();
        let s = seams.model_scale();
        seams.set_box_transform(box_node, t, r, s);
        let result = seams.multiply(facing, spin);
        let t2 = decal.field4c;
        seams.set_geometry_transform(geometry, result, t2);
    } else {
        let world = seams.model_world_rotate();
        let step = seams.multiply(world, facing);
        let result = seams.multiply(step, spin);
        let t2 = decal.field34;
        seams.set_geometry_transform(geometry, result, t2);
    }
    seams.clear_properties(box_node);
    seams.add_alpha_property(box_node);
    seams.add_shader_property(geometry, shader_flag);
    seams.mark(geometry);
    if decal.attach_to_parent {
        seams.attach_via_holder(box_node);
    } else {
        seams.timed_lookup(box_node, 30.0);
    }
    seams.parent_update_upward(box_node);
    seams.update_node(box_node);
}
