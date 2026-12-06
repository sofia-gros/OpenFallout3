//! B054 接触アトムの独立期待値テスト (トレース式から計算)。
use fo3_physics::b054_havok_contact::*;
use glam::{Vec3, Vec4};

#[test]
fn contact_atom_else_branch_impulse() {
    // inverse=1/(0.5+0.5)=1, impulse=(1*2*(-4))*(1+0.5)=-12
    let constants = ContactAtomConstants {
        restitution_gate: 0.0, default_max_impulse: 10.0, impulse_scale: 2.0,
        projected_scale: 1.0, decode_table: [0.0; 256], velocity_threshold: 100.0,
    };
    let body = ContactBody { linear: Vec3::new(-4.0, 0.0, 0.0), angular: Vec3::ZERO, inverse_mass: 0.5, callback_flags: 0 };
    let other = ContactBody { inverse_mass: 0.5, ..Default::default() };
    let mut points = [ContactPointData { location: Vec4::ZERO, direction: Vec4::new(1.0, 0.0, 0.0, 0.25) }];
    let mut props = [ContactPropertyData { flags: 1, restitution: 3, ..Default::default() }];
    let (n, _) = process_contact_atom(&mut points, &mut props, &body, &other, Vec3::ZERO, Vec3::ZERO,
        0.5, &constants, |_| 0.5, |_| {}, |_, _| {}, |_, _| 0.0, |_, _| {});
    assert_eq!(n, 1);
    assert!((props[0].impulse + 12.0).abs() < 1e-3, "{}", props[0].impulse);
    assert!((props[0].projected_velocity + 0.75).abs() < 1e-5);
    assert_eq!(props[0].flags & 1, 0);
}

#[test]
fn class_copy_growth() {
    let mut owner = ClassCopyOwner { capacity_and_flags: 0, records: Vec::new() };
    let src = ClassDef { name: "A".into(), ..Default::default() };
    assert_eq!(owner.copy_class(&src, None, |p| p.to_string()), 0);
    assert_eq!(owner.capacity_and_flags & 0x3fff_ffff, 1);
}

#[test]
fn gsk_plane_and_convert() {
    use fo3_physics::b054_havok_gsk::*;
    use glam::Vec4;
    // 平面 z=0、点 (0,0,2) => 距離 2。
    let v = [Vec4::new(0.0,0.0,0.0,0.0), Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0)];
    let d = triangle_plane_distance(Vec4::new(0.0,0.0,2.0,0.0), &v, Vec4::new(0.0,0.0,1.0,0.0));
    assert!((d.abs() - 2.0).abs() < 1e-5 || (d - 2.0).abs() < 1e-5, "{d}");
    assert_eq!(gsk_manifold_convert_feature(0, 0, |_| 99), 1);
    assert_eq!(gsk_manifold_convert_feature(1, 1, |k| k as i32 + 10), 10);
    let (f, _) = box_box_best_sep_feature(&[Vec4::new(1.0,5.0,0.0,0.0), Vec4::ZERO, Vec4::ZERO, Vec4::ZERO, Vec4::ZERO]);
    assert_eq!(f, 1);
}
