// 0x0095d370 (aim bone at target), 0x0095de50 (change rigid-body pivot),
// 0x0095ef20 (reorder bodies/constraints for a ragdoll).
use crate::common::{Quat, QsTransform, Vec4};

pub struct AimLimits {
    pub forward: Vec4,
    pub up: Vec4,
    pub cone_axis: Vec4,
    pub cone_angle: f32,
}

pub struct AimSeams {
    // set-from-axis-angle quaternion construction (canon helper)
    pub axis_angle: Box<dyn Fn(&Vec4, f32) -> Quat>,
    // arc-length style scalar helper (canon helper at the twist step)
    pub twist_scalar: Box<dyn Fn(f32) -> f32>,
}

// Canon acos: clamps |r| >= 1 to 0 or pi (as f32).
pub fn aim_acos(r: f32) -> f32 {
    if r.abs() >= 1.0f32 {
        if r > 0.0 {
            0.0
        } else {
            3.14159265358979f32
        }
    } else {
        (r as f64).acos() as f32
    }
}

// Returns (result_flag, new_rotation).
pub fn aim_bone_at_target(
    limits: &AimLimits,
    target: &Vec4,
    gain: f32,
    translation: &Vec4,
    rotation: &Quat,
    seams: &AimSeams,
) -> (bool, Quat) {
    let mut dir = target.sub4(translation);
    let dist = dir.length3();
    dir = dir.normalize3();

    let mut result = true;
    let cos_dot = limits.cone_axis.dot3(&dir);
    if cos_dot < (limits.cone_angle as f64).cos() as f32 {
        let mut axis = limits.cone_axis.cross(&dir);
        axis = axis.normalize3();
        let q = (seams.axis_angle)(&axis, limits.cone_angle);
        dir = limits.cone_axis.rotated_dir(&q);
        result = false;
    }

    let fwd = limits.forward.rotated_dir(rotation);
    let mut axis2 = fwd.cross(&dir);
    axis2 = axis2.normalize3();
    let mut rot = (seams.axis_angle)(&axis2, aim_acos(dir.dot3(&fwd)) * gain);

    if limits.up.length3() > 0.0 {
        let mut side = limits.forward.cross(&limits.up);
        side = side.normalize3();
        let mut up = side.cross(&limits.forward);
        up = up.normalize3();
        let c = up.dot3(&limits.up) / up.length3();
        let a = dist * dist;
        let cc = c * c;
        let s = (a - cc).sqrt();
        let b = s * s;
        let r = ((a * a + (2.0f32 * b * cc - 2.0f32 * a * b) + 2.0f32 * a * cc + b * b + cc * cc)
            .sqrt()
            * 0.5f32)
            / s;
        let mut twist = 0.0f32;
        if r != 0.0 {
            twist = (seams.twist_scalar)(c / r);
        }
        let up_w = limits.up.rotated_dir(rotation);
        let mut axis3 = fwd.cross(&up_w);
        axis3 = axis3.normalize3();
        let q3 = (seams.axis_angle)(&axis3, -twist);
        rot = Quat::mul_of(&rot, &q3);
    }

    let new_rotation = Quat::mul_of(&rot, rotation);
    (result, new_rotation)
}

// ---- 0x0095de50 ----

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PivotBody {
    pub transform: QsTransform,      // body transform (offset 0xe0 region)
    pub com_local: Vec4,              // centre of mass in local space (offset 0x130)
    pub motion_type: u8,              // byte at offset 0xd8
    pub shape_present: bool,          // shape pointer at offset 0x10
    pub log: Vec<&'static str>,
    pub new_shape_size: u32,
    pub applied_transform: Option<QsTransform>,
    pub applied_com: Option<Vec4>,
    pub shape_ref_removed: bool,
    pub mass_props_computed: bool,
}

pub struct PivotSeams {
    pub identity_transform: QsTransform, // canon global identity transform
    pub error_id_enabled: bool,          // error channel state for id 0x2ff8c16f
}

// Canon compares with tolerance 0.001 per component (approx-equal helper seam
// reproduced as: every component of (a - b) within 0.001 in absolute value,
// translation, rotation and scale alike).
fn approx_equal(a: &QsTransform, b: &QsTransform, tol: f32) -> bool {
    let d = [
        a.translation.sub4(&b.translation),
        a.rotation.vec.sub4(&b.rotation.vec),
        a.scale.sub4(&b.scale),
    ];
    d.iter().all(|v| {
        v.x.abs() <= tol && v.y.abs() <= tol && v.z.abs() <= tol && v.w.abs() <= tol
    })
}

pub fn change_pivot(body: &mut PivotBody, new_pivot_from_old: &QsTransform, seams: &PivotSeams) -> i32 {
    if !approx_equal(new_pivot_from_old, &seams.identity_transform, 0.001f32) {
        let rb_transform = body.transform;
        let new_rb_transform = QsTransform::mul_of(&rb_transform, new_pivot_from_old);
        let old_from_new = QsTransform::inverse_of(new_pivot_from_old);
        let com_local = body.com_local;
        body.log.push("error_query");
        let was_enabled = seams.error_id_enabled;
        body.log.push("error_disable");
        body.log.push("alloc_shape");
        body.new_shape_size = 0x70;
        body.log.push("make_transform_shape");
        body.log.push("set_shape");
        body.shape_ref_removed = true;
        body.log.push("remove_reference");
        body.mass_props_computed = true;
        body.log.push("mass_properties");
        let _ = was_enabled;
        body.log.push("error_restore");
        body.applied_transform = Some(new_rb_transform);
        body.log.push("set_transform");
        if body.motion_type != 7 {
            // translate centre of mass by the new transform (rotation * v + t)
            let rotated = com_local.rotated_dir(&new_rb_transform.rotation);
            let new_com = rotated.add4(&new_rb_transform.translation);
            body.applied_com = Some(new_com);
            body.log.push("set_com");
        }
        let _ = old_from_new;
    }
    0
}

// ---- 0x0095ef20 ----

// Returns (result_code, error_message_recorded).
// bodies: entity ids in order; constraints: (entity_a, entity_b) pairs.
pub fn reorder_for_ragdoll(
    bodies: &mut Vec<i32>,
    constraints: &mut Vec<(i32, i32)>,
) -> (i32, bool) {
    let num_bodies = bodies.len() as i32;
    let num_constraints = constraints.len() as i32;
    if num_constraints != num_bodies - 1 {
        return (1, true);
    }
    let n = num_bodies as usize;
    let mut constraint_of_body = vec![0i32; n];
    let mut parent_of_body = vec![-1i32; n];
    for i in 0..constraints.len() {
        let (ent_a, ent_b) = constraints[i];
        let a = bodies.iter().position(|&e| e == ent_a).map(|p| p as i32).unwrap_or(-1);
        let b = bodies.iter().position(|&e| e == ent_b).map(|p| p as i32).unwrap_or(-1);
        if a < 0 || b < 0 {
            return (1, false);
        }
        if parent_of_body[a as usize] != -1 || constraint_of_body[a as usize] != 0 {
            return (1, false);
        }
        constraint_of_body[a as usize] = i as i32;
        parent_of_body[a as usize] = b;
    }
    let mut depth = vec![0i32; n];
    for i in 0..n {
        let mut p = parent_of_body[i];
        while p != -1 {
            depth[i] += 1;
            p = parent_of_body[p as usize];
        }
    }
    let mut order: Vec<i32> = (0..num_bodies).collect();
    // canon double loop runs i in 0..num_bodies-1 (signed); with 0 bodies the
    // mismatch check above already returned.
    for i in 0..(n - 1) {
        for j in (i + 1)..n {
            if depth[i] > depth[j] {
                depth.swap(i, j);
                order.swap(i, j);
            }
        }
    }
    let mut new_bodies = vec![0i32; n];
    let mut new_constraints: Vec<(i32, i32)> = vec![(0, 0); constraints.len()];
    let mut new_constraints_filled = vec![false; constraints.len()];
    for i in 0..n {
        let bi = order[i] as usize;
        new_bodies[i] = bodies[bi];
        if i > 0 {
            let ci = constraint_of_body[bi];
            if ci >= 0 {
                new_constraints[i - 1] = constraints[ci as usize];
                new_constraints_filled[i - 1] = true;
            }
        }
    }
    let _ = new_constraints_filled;
    *bodies = new_bodies;
    *constraints = new_constraints;
    (0, false)
}
