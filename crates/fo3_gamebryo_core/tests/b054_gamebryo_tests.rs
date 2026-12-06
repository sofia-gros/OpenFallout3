//! B054 の独立期待値テスト (トレース式から計算)。
use fo3_gamebryo_core::b054_camera::*;
use fo3_gamebryo_core::b054_sphere_bv::*;
use fo3_gamebryo_core::b054_switch_node::*;
use glam::Vec3;

#[test]
fn swept_sphere_static_overlap() {
    let a = SphereBound { center: Vec3::ZERO, radius: 1.0 };
    let b = SphereBound { center: Vec3::new(1.5, 0.0, 0.0), radius: 1.0 };
    assert!(check_swept_sphere_overlap(1.0, a, Vec3::ZERO, b, Vec3::ZERO));
    let far = SphereBound { center: Vec3::new(3.0, 0.0, 0.0), radius: 1.0 };
    assert!(!check_swept_sphere_overlap(1.0, a, Vec3::ZERO, far, Vec3::ZERO));
}

#[test]
fn distance_point_triangle_origin() {
    let (d, s, t) = squared_distance_point_triangle(Vec3::ZERO, Vec3::ZERO, Vec3::X, Vec3::Y);
    assert_eq!(d, 0.0);
    assert_eq!((s, t), (0.0, 0.0));
}

#[test]
fn camera_default_and_frustum_clamp() {
    let mut cam = new_camera(100.0);
    assert_eq!(cam.view_frustum.near, 1.0);
    assert_eq!(cam.view_frustum.far, 2.0);
    let f = CameraFrustum { near: 1.0, far: 1000.0, ..cam.view_frustum };
    update_view_frustum(&mut cam, &f);
    assert_eq!(cam.view_frustum.near, 10.0);
}

#[test]
fn switch_ctor_and_load_legacy() {
    let mut node = new_switch_node();
    assert_eq!(node.active_index, -1);
    assert_eq!(node.switch_flags & 3, 3);
    load_switch_binary(&mut node, 0x0a00_0101, 0b111111111 << 6, 0, 5);
    assert_eq!(node.switch_flags & 0x1ff, 0x1ff);
    assert_eq!(node.active_index, 5);
}
