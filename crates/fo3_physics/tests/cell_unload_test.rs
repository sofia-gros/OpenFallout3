//! セル単位の物理アンロード (Worldstreaming 所有権) の検証。
//!
//! 旧 `unload_cell_physics` はコライダーだけを消して剛体を残していた
//! (剛体リーク)。本テストは剛体・コライダー双方がセル単位で登録・破棄され、
//! ロード/アンロードを繰り返しても件数がベースラインへ戻ることを固定する。

use fo3_nif::collision::{CollisionShape, NifCollisionData, RigidBodyData};
use fo3_nif::{Fallout3HavokMaterial, Fallout3Layer};
use fo3_physics::RapierPhysicsWorld;
use glam::{Quat, Vec3};

fn box_body_data() -> NifCollisionData {
    NifCollisionData {
        bodies: vec![RigidBodyData {
            shape: CollisionShape::Box {
                half_extents: [10.0, 10.0, 10.0],
                center: [0.0, 0.0, 0.0],
                material: Fallout3HavokMaterial::Stone,
            },
            mass: 0.0,
            friction: 0.5,
            restitution: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            layer: Fallout3Layer::Static,
            translation: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        }],
    }
}

/// セル 1 件分の物理 (LAND 1 剛体 + REFR `refr_count` 剛体) を登録する。
/// build_cell_physics が行う登録と同じ経路を使う。
fn add_cell(world: &mut RapierPhysicsWorld, cell: u32, grid: (i32, i32), refr_count: usize) {
    let heights = vec![0.0f32; 33 * 33];
    if let Some((rb, col)) = world.add_land_collision(&heights, grid.0, grid.1) {
        world.register_cell_objects(cell, &[rb], &[col]);
    }
    for i in 0..refr_count {
        let pos = Vec3::new(i as f32 * 100.0, 0.0, 50.0);
        let handles =
            world.add_nif_collision_with_user_data(&box_body_data(), pos, Quat::IDENTITY, 0);
        let (rbs, cols): (Vec<_>, Vec<_>) = handles.into_iter().unzip();
        world.register_cell_objects(cell, &rbs, &cols);
    }
}

fn counts(world: &RapierPhysicsWorld) -> (usize, usize) {
    (world.rigid_body_set.len(), world.collider_set.len())
}

#[test]
fn cell_unload_removes_bodies_and_colliders_and_cycles_cleanly() {
    let mut world = RapierPhysicsWorld::new();
    let cell_a = 0xAAAAu32;
    let cell_b = 0xBBBBu32;

    add_cell(&mut world, cell_a, (0, 0), 3); // LAND + 3 REFR = 4
    add_cell(&mut world, cell_b, (5, 5), 2); // LAND + 2 REFR = 3
    assert_eq!(counts(&world), (7, 7));

    // A をアンロードすると B の分だけが残る (剛体も消えること)
    world.unload_cell_physics(cell_a);
    assert_eq!(counts(&world), (3, 3), "A の剛体・コライダーが残留した");
    assert!(!world.cell_rigid_bodies.contains_key(&cell_a));
    assert!(!world.cell_colliders.contains_key(&cell_a));
    assert!(world.cell_rigid_bodies.contains_key(&cell_b));

    // B の地形はまだレイキャストでヒットする (残存セルの物理が壊れていない)
    let origin = Vec3::new(5.0 * 4096.0 + 2048.0, 5.0 * 4096.0 + 2048.0, 100.0);
    let hit = world.cast_ray(origin, Vec3::new(0.0, 0.0, -1.0), 200.0);
    assert!(hit.is_some(), "残存セル B の地形コライダーが失われた");

    // ロード/アンロードを繰り返してもベースラインへ戻る (リークなし)
    for _ in 0..3 {
        add_cell(&mut world, cell_a, (0, 0), 3);
        assert_eq!(counts(&world), (7, 7));
        world.unload_cell_physics(cell_a);
        assert_eq!(counts(&world), (3, 3), "サイクル後に件数が戻らない");
    }

    // 未登録セルのアンロードは無害
    world.unload_cell_physics(0xFFFF);
    assert_eq!(counts(&world), (3, 3));

    // 個別削除済みの剛体が残っていてもアンロードで panic しない
    add_cell(&mut world, cell_a, (0, 0), 1);
    let stale = world.cell_rigid_bodies[&cell_a][0];
    world.remove_rigid_body(stale);
    world.unload_cell_physics(cell_a);
    assert_eq!(counts(&world), (3, 3));
}
