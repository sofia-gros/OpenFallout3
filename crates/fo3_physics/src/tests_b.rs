use crate::band_b::*;
use crate::common::{Quat, QsTransform, Vec4};

fn axis_angle(axis: &Vec4, angle: f32) -> Quat {
    let s = ((angle as f64) / 2.0).sin() as f32;
    let c = ((angle as f64) / 2.0).cos() as f32;
    Quat::new(axis.x * s, axis.y * s, axis.z * s, c)
}

fn seams() -> AimSeams {
    AimSeams {
        axis_angle: Box::new(axis_angle),
        twist_scalar: Box::new(|x| (x as f64).asin() as f32),
    }
}

fn limits(up: Vec4) -> AimLimits {
    AimLimits {
        forward: Vec4::new(1.0, 0.0, 0.0, 0.0),
        up,
        cone_axis: Vec4::new(1.0, 0.0, 0.0, 0.0),
        cone_angle: 1.0,
    }
}

#[test]
fn reorder_chain() {
    let mut bodies = vec![10, 11, 12];
    let mut cons = vec![(11, 12), (10, 11)];
    let (code, err) = reorder_for_ragdoll(&mut bodies, &mut cons);
    assert_eq!((code, err), (0, false));
    assert_eq!(bodies, vec![12, 11, 10]);
    assert_eq!(cons, vec![(11, 12), (10, 11)]);
}

#[test]
fn reorder_mismatch() {
    let mut bodies = vec![10, 11, 12];
    let mut cons = vec![(11, 12)];
    let (code, err) = reorder_for_ragdoll(&mut bodies, &mut cons);
    assert_eq!((code, err), (1, true));
    assert_eq!(bodies, vec![10, 11, 12]);
}

#[test]
fn reorder_dup_parent() {
    let mut bodies = vec![10, 11, 12];
    let mut cons = vec![(11, 10), (11, 12)];
    let (code, err) = reorder_for_ragdoll(&mut bodies, &mut cons);
    assert_eq!((code, err), (1, false));
}

#[test]
fn aim_straight() {
    let (result, rot) = aim_bone_at_target(
        &limits(Vec4::new(0.0, 0.0, 0.0, 0.0)),
        &Vec4::new(4.0, 0.0, 0.0, 0.0),
        1.0,
        &Vec4::new(1.0, 0.0, 0.0, 0.0),
        &Quat::new(0.0, 0.0, 0.0, 1.0),
        &seams(),
    );
    assert!(result);
    assert_eq!(rot, Quat::new(0.0, 0.0, 0.0, 1.0));
}

#[test]
fn aim_clamped() {
    let mut lim = limits(Vec4::new(0.0, 0.0, 0.0, 0.0));
    lim.cone_angle = 0.5;
    let (result, rot) = aim_bone_at_target(
        &lim,
        &Vec4::new(0.0, 3.0, 0.0, 0.0),
        1.0,
        &Vec4::new(0.0, 0.0, 0.0, 0.0),
        &Quat::new(0.0, 0.0, 0.0, 1.0),
        &seams(),
    );
    assert!(!result);
    let tol = 1e-4;
    assert!(rot.vec.x.abs() < tol && rot.vec.y.abs() < tol);
    assert!((rot.vec.z - 0.247404).abs() < tol, "z={}", rot.vec.z);
    assert!((rot.vec.w - 0.968912).abs() < tol, "w={}", rot.vec.w);
}

fn identity_qs() -> QsTransform {
    QsTransform {
        translation: Vec4::new(0.0, 0.0, 0.0, 0.0),
        rotation: Quat::new(0.0, 0.0, 0.0, 1.0),
        scale: Vec4::new(1.0, 1.0, 1.0, 1.0),
    }
}

fn pivot_seams() -> PivotSeams {
    PivotSeams { identity_transform: identity_qs(), error_id_enabled: true }
}

#[test]
fn pivot_identity() {
    let mut body = PivotBody::default();
    body.transform = identity_qs();
    let code = change_pivot(&mut body, &identity_qs(), &pivot_seams());
    assert_eq!(code, 0);
    assert!(body.log.is_empty());
}

#[test]
fn pivot_shift() {
    let mut body = PivotBody::default();
    body.transform = identity_qs();
    body.com_local = Vec4::new(1.0, 2.0, 3.0, 0.0);
    body.motion_type = 0;
    let mut pivot = identity_qs();
    pivot.translation = Vec4::new(1.0, 0.0, 0.0, 0.0);
    let code = change_pivot(&mut body, &pivot, &pivot_seams());
    assert_eq!(code, 0);
    assert_eq!(
        body.log,
        vec![
            "error_query",
            "error_disable",
            "alloc_shape",
            "make_transform_shape",
            "set_shape",
            "remove_reference",
            "mass_properties",
            "error_restore",
            "set_transform",
            "set_com"
        ]
    );
    assert_eq!(body.new_shape_size, 0x70);
    assert_eq!(body.applied_com, Some(Vec4::new(2.0, 2.0, 3.0, 0.0)));
    assert_eq!(
        body.applied_transform.unwrap().translation,
        Vec4::new(1.0, 0.0, 0.0, 0.0)
    );
}

#[test]
fn pivot_shift_motion7() {
    let mut body = PivotBody::default();
    body.transform = identity_qs();
    body.com_local = Vec4::new(1.0, 2.0, 3.0, 0.0);
    body.motion_type = 7;
    let mut pivot = identity_qs();
    pivot.translation = Vec4::new(1.0, 0.0, 0.0, 0.0);
    change_pivot(&mut body, &pivot, &pivot_seams());
    assert_eq!(body.applied_com, None);
    assert!(!body.log.contains(&"set_com"));
}
