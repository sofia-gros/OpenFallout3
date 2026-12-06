use super::*;

#[test]
fn slerp_midpoint_of_identity_and_half_turn() {
    // 恒等と x 軸180度回転の中点は x 軸90度回転 (x=w=√2/2)。
    let r = quaternion_slerp(
        Vec4::new(0.0, 0.0, 0.0, 1.0),
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        0.5,
        0.9999,
    );
    assert!((r.x - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert!((r.w - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
}

#[test]
fn tolerance_ignores_fourth_component() {
    let a = Vec4::new(0.0, 0.0, 0.0, 0.0);
    let b = Vec4::new(0.5, 0.5, 0.5, 99.0);
    assert!(translation_within_tolerance(a, b, 0.5));
    assert!(!translation_within_tolerance(a, b, 0.25));
}

#[test]
fn compose_with_identity_right() {
    let left = Transform {
        rotation: Rotation {
            col0: Vec4::new(1.0, 0.0, 0.0, 0.0),
            col1: Vec4::new(0.0, 1.0, 0.0, 0.0),
            col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
        },
        translation: Vec4::new(1.0, 2.0, 3.0, 0.0),
    };
    let out = compose_transform(&left, &left);
    assert_eq!(out.translation, Vec4::new(2.0, 4.0, 6.0, 0.0));
}

#[test]
fn perpendicular_basis_for_x_axis() {
    let (t, c) = perpendicular_basis([1.0, 0.0, 0.0]);
    // 最小成分は y/z のいずれか。長さは 1 になる。
    assert!((t.length_squared3() - 1.0).abs() < 1e-6);
    assert!((c.length_squared3() - 1.0).abs() < 1e-6);
}

#[test]
fn aabb_of_two_points() {
    let pts = [1.0, 5.0, -2.0, 0.0, 4.0, -1.0, 3.0, 0.0];
    let (mn, mx) = strided_points_aabb(&pts, 2, 16);
    assert_eq!(mn, Vec4::new(1.0, -1.0, -2.0, 0.0));
    assert_eq!(mx, Vec4::new(4.0, 5.0, 3.0, 0.0));
}

#[test]
fn orthonormal_identity() {
    let r = Rotation {
        col0: Vec4::new(1.0, 0.0, 0.0, 0.0),
        col1: Vec4::new(0.0, 1.0, 0.0, 0.0),
        col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
    };
    assert!(rotation_is_orthonormal(&r, 0.001));
}
