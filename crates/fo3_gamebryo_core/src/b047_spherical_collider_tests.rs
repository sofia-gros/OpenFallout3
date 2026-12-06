//! b047_spherical_collider のテスト（期待値は台帳トレース由来の独立リテラル）。

use crate::b047_spherical_collider::*;
use crate::{NiTransform, Vec3};


#[test]
fn create_uses_defaults() {
    let collider = SphericalCollider::create();
    assert_eq!(collider.radius, 1.0);
    assert_eq!(collider.squared_radius, 1.0);
    assert!(!collider.spawn_on_collision);
}

#[test]
fn ctor_keeps_squared_radius_at_one() {
    // 半径を設定しても半径二乗は 1 のまま（原典の据え置き仕様）。
    let collider = SphericalCollider::new(0.5, false, false, 0, 0, 3.0);
    assert_eq!(collider.radius, 3.0);
    assert_eq!(collider.squared_radius, 1.0);
}

#[test]
fn ctor_negative_radius_keeps_one() {
    let collider = SphericalCollider::new(1.0, false, false, 0, 0, -2.0);
    assert_eq!(collider.radius, 1.0);
}

#[test]
fn sphere_hit_updates_earliest() {
    let mut collider = SphericalCollider::create();
    collider.center = Vec3::ZERO;
    collider.squared_radius = 1.0;
    let positions = vec![Vec3::new(-5.0, 0.0, 0.0)];
    let velocities = vec![Vec3::new(1.0, 0.0, 0.0)];
    let mut earliest = 100.0f32;
    assert!(collider.test_sphere_collision(0.0, &mut earliest, &positions, &velocities, 0));
    assert_eq!(earliest, 4.0);
    assert_eq!(collider.hit_point, Vec3::new(-1.0, 0.0, 0.0));
}

#[test]
fn sphere_miss_keeps_earliest() {
    let mut collider = SphericalCollider::create();
    collider.center = Vec3::ZERO;
    collider.squared_radius = 1.0;
    let positions = vec![Vec3::new(-5.0, 5.0, 0.0)];
    let velocities = vec![Vec3::new(1.0, 0.0, 0.0)];
    let mut earliest = 100.0f32;
    assert!(!collider.test_sphere_collision(0.0, &mut earliest, &positions, &velocities, 0));
    assert_eq!(earliest, 100.0);
}

#[test]
fn resolve_reflects_velocity() {
    let mut collider = SphericalCollider::create();
    collider.bounce_factor = 1.0;
    let mut velocity = Vec3::new(-1.0, 0.0, 0.0);
    collider.resolve_spherical_collision(0.0, &mut velocity, Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO, 0);
    assert_eq!(velocity, Vec3::new(1.0, 0.0, 0.0));
}

#[test]
fn planar_update_computes_plane_and_squares() {
    let mut collider = PlanarCollider {
        width: 4.0,
        height: 2.0,
        axis1: Vec3::new(1.0, 0.0, 0.0),
        axis2: Vec3::new(0.0, 1.0, 0.0),
        ..Default::default()
    };
    collider.update();
    assert_eq!(collider.plane.normal, Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(collider.square_width, 4.0);
    assert_eq!(collider.square_height, 1.0);
}

#[test]
fn process_clone_planar_maps_link() {
    let mut map = std::collections::HashMap::new();
    map.insert(7u32, 9u32);
    let mut dest = 0u32;
    process_clone_planar(7, &mut dest, &map);
    assert_eq!(dest, 9);
    process_clone_planar(3, &mut dest, &map);
    assert_eq!(dest, 3);
}

#[test]
fn update_collider_transform_uses_cache() {
    let mut collider = SphericalCollider::create();
    collider.radius = 2.0;
    collider.owner_world = NiTransform::default();
    collider.node_world = Some(NiTransform { translation: Vec3::new(5.0, 0.0, 0.0), ..Default::default() });
    collider.update_collider_transform();
    assert_eq!(collider.center, Vec3::new(5.0, 0.0, 0.0));
    assert_eq!(collider.squared_radius, 4.0);
}
