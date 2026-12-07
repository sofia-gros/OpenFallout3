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
    let mut entity_flags = 0b1u32;
    let (n, _) = process_contact_atom(&mut points, &mut props, &body, &other, Vec3::ZERO, Vec3::ZERO,
        0.5, &constants, |_| 0.5, |_| {}, |_, _| {}, |_, _| 0.0, |_, _| {}, &mut entity_flags);
    assert_eq!(entity_flags & 1, 0);
    assert_eq!(n, 1);
    assert!((props[0].impulse + 12.0).abs() < 1e-3, "{}", props[0].impulse);
    assert!((props[0].projected_velocity + 0.75).abs() < 1e-5);
    assert_eq!(props[0].flags & 1, 0);
}

#[test]
fn class_copy_growth() {
    let mut owner = ClassCopyOwner { capacity_and_flags: 0, records: Vec::new() };
    let src = ClassDef { name: "A".into(), ..Default::default() };
    assert_eq!(owner.copy_class(&src, None, |p| p.to_string(), |e| e.to_vec(),
        |m, _, _| m.to_vec(), |d| d.to_vec()), 0);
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
    assert_eq!(fo3_physics::b054_havok_manifold::gsk_manifold_convert_feature(0, 0, |_| 99), 1);
    assert_eq!(fo3_physics::b054_havok_manifold::gsk_manifold_convert_feature(1, 1, |k| k as i32 + 10), 10);
    let (f, _) = fo3_physics::b054_havok_boxbox::box_box_best_sep_feature(&[Vec4::new(1.0,5.0,0.0,0.0), Vec4::ZERO, Vec4::ZERO, Vec4::ZERO, Vec4::ZERO]);
    assert_eq!(f, 1);
}

#[test]
fn stream_command_enum_matches_canon() {
    use fo3_physics::b054_havok_agent::AgentStreamCommand;
    // 正典の列挙: NULL=0, END=1, CALL=2, CALL_FLIPPED=3, CALL_WITH_TIM=4, _FLIPPED=5, CALL_AGENT=6。
    assert_eq!(AgentStreamCommand::from_byte(0), AgentStreamCommand::Null);
    assert_eq!(AgentStreamCommand::from_byte(1), AgentStreamCommand::End);
    assert_eq!(AgentStreamCommand::from_byte(2), AgentStreamCommand::Call);
    assert_eq!(AgentStreamCommand::from_byte(3), AgentStreamCommand::CallFlipped);
    assert_eq!(AgentStreamCommand::from_byte(4), AgentStreamCommand::CallWithTim);
    assert_eq!(AgentStreamCommand::from_byte(5), AgentStreamCommand::CallWithTimFlipped);
    assert_eq!(AgentStreamCommand::from_byte(6), AgentStreamCommand::CallAgent);
}

#[test]
fn gsk_point_point_fallback_branch_w() {
    use fo3_physics::b054_havok_gsk::*;
    use glam::Vec4;
    // 0x09: dot*1000 < lenSq の分岐では w = lastNormal · (A0-B0)。
    // A0-B0 = (0,0,4): dot with lastNormal (0,0,1) = 4, lenSq = 16, 4000 !< 16 → 通常分岐。
    // lastNormal を (1,0,0) にすると dot=0, 0 < 16 → フォールバック分岐で w = 0。
    let a = [Vec4::new(0.0, 0.0, 4.0, 0.0)];
    let b = [Vec4::ZERO];
    let (pt, n) = gsk_closest_point_normal(&a, &b, 1, 1, Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::ZERO, Vec4::ZERO, |_, _, _, _| ClosestSegSegResult::default());
    assert_eq!(pt, a[0]);
    assert_eq!(n, Vec4::new(1.0, 0.0, 0.0, 0.0));
    // 未対応の次元組合せでは出力を変更しない。
    let (pt2, n2) = gsk_closest_point_normal(&a, &b, 3, 3, Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(9.0, 9.0, 9.0, 9.0), Vec4::new(8.0, 8.0, 8.0, 8.0), |_, _, _, _| ClosestSegSegResult::default());
    assert_eq!(pt2, Vec4::new(9.0, 9.0, 9.0, 9.0));
    assert_eq!(n2, Vec4::new(8.0, 8.0, 8.0, 8.0));
}

#[test]
fn box_box_identity_intersection() {
    use fo3_physics::b054_havok_boxbox::*;
    use glam::{Vec3, Vec4};
    // 恒等回転・同位置の単位箱同士: 全軸で分離量は負 → Success。
    let cols = [Vec3::X, Vec3::Y, Vec3::Z];
    let mut sep = [Vec4::ZERO; 5];
    let r = box_box_check_intersection(cols, Vec3::splat(0.5), Vec3::splat(0.5),
        Vec3::ZERO, Vec3::ZERO, Vec4::splat(0.001), Vec4::splat(0.001), &mut sep);
    assert_eq!(r, BoxBoxResult::Success);
    // 大きく離れた箱: 面軸で Failure。
    let r2 = box_box_check_intersection(cols, Vec3::splat(0.5), Vec3::splat(0.5),
        Vec3::new(10.0, 0.0, 0.0), Vec3::new(-10.0, 0.0, 0.0), Vec4::splat(0.001), Vec4::splat(0.001), &mut sep);
    assert_eq!(r2, BoxBoxResult::Failure);
}

#[test]
fn box_box_find_closest_rejects_then_finds() {
    use fo3_physics::b054_havok_boxbox::*;
    use glam::Vec4;
    // 最大分離は sep[0].y (特徴 1, 面A)。1 回目は無効、棄却後に次の特徴が有効になる想定の
    // シームで、2 回目の面A 検証が通ることを確認する (棄却マーク -3.40282e+38 の効果)。
    let mut sep = [Vec4::new(0.0, 5.0, 0.0, 0.0), Vec4::new(4.0, 0.0, 0.0, 0.0),
        Vec4::ZERO, Vec4::ZERO, Vec4::ZERO];
    let mut ids = (0u8, 0u8);
    let mut cache = FeaturePointCache::default();
    let mut calls = 0;
    let result = box_box_find_closest_point(&mut sep, &mut ids, &mut cache,
        |_, _| {}, |_, _| {}, |_| {}, |_| 0, |_| 0, |_, _| {},
        |_, _| false,
        |_| { calls += 1; calls >= 2 },
        |_| false, |_| false);
    assert_eq!(result, 2);
    assert_eq!(sep[0].y, -3.40282e+38f32);
}
