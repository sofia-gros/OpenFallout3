//! ラグドール構築の単体検証。
//!
//! 合成 3 ボーン鎖 (関節間隔 30、直立) を床のあるワールドへ
//! 生成し、重力 (原典値 -68.5906 units/s^2、`WORLD_GRAVITY_Z`)
//! の下で倒れて静定すること、関節の接続が保たれることを固定する。

use glam::{Mat4, Quat, Vec3};
use rapier3d::prelude::*;

use super::{RagdollBoneDef, RagdollBuildParams, RagdollInstance};
use crate::rapier::world::RapierPhysicsWorld;

/// テスト用の生成パラメータ (減衰は静定観測のために付ける)。
fn test_params() -> RagdollBuildParams {
    RagdollBuildParams {
        density: 1.0,
        linear_damping: 0.1,
        angular_damping: 0.5,
    }
}

/// 床 (上面 z=0 の固定直方体) を持つワールドを作る。
fn world_with_floor() -> RapierPhysicsWorld {
    let mut world = RapierPhysicsWorld::new();
    let floor = RigidBodyBuilder::fixed()
        .position(rapier3d::na::Isometry3::translation(0.0, 0.0, -5.0))
        .build();
    let floor_handle = world.rigid_body_set.insert(floor);
    // 床は本番の地形と同じ静的レイヤーのグループで作り、
    // DeadBip (死体ボーン) との相互衝突ペアを本番条件で検証する。
    let collider = ColliderBuilder::cuboid(500.0, 500.0, 5.0)
        .collision_groups(crate::collision_layers::layer_to_interaction_groups(
            fo3_nif::Fallout3Layer::Static,
        ))
        .build();
    world
        .collider_set
        .insert_with_parent(collider, floor_handle, &mut world.rigid_body_set);
    world
}

/// わずかに傾けた 3 ボーン鎖の定義とワールド変換。
///
/// 完全に直立したカプセル鎖は半球端で釣り合う準安定状態になり
/// 倒れるまでに時間がかかるため、実データの死体 (完全に釣り
/// 合う姿勢では落ちてこない) と同様に初期傾斜を与えておく。
fn standing_chain() -> (Vec<RagdollBoneDef>, Vec<Mat4>) {
    let bones = vec![
        RagdollBoneDef {
            name: "Root".into(),
            parent: None,
            radius: 7.0,
        },
        RagdollBoneDef {
            name: "Mid".into(),
            parent: Some(0),
            radius: 7.0,
        },
        RagdollBoneDef {
            name: "Top".into(),
            parent: Some(1),
            radius: 7.0,
        },
    ];
    let tilt = Quat::from_axis_angle(Vec3::X, 0.12);
    let dir = Vec3::new(0.0, -0.119_712_21, 0.992_808_3);
    let base = Vec3::new(0.0, 0.0, 100.0);
    let transforms = (0..3)
        .map(|i| {
            Mat4::from_rotation_translation(tilt, base + dir * (30.0 * i as f32))
        })
        .collect();
    (bones, transforms)
}

fn positions(world: &RapierPhysicsWorld, inst: &RagdollInstance) -> Vec<Vec3> {
    world
        .ragdoll_body_transforms(inst)
        .iter()
        .map(|m| m.transform_point3(Vec3::ZERO))
        .collect()
}

#[test]
fn ragdoll_falls_and_settles_on_floor_keeping_joints() {
    let mut world = world_with_floor();
    let (bones, transforms) = standing_chain();
    let inst = world.spawn_ragdoll(&bones, &transforms, test_params());
    assert_eq!(inst.bodies.len(), 3);
    assert_eq!(inst.colliders.len(), 3);
    assert_eq!(inst.joints.len(), 2, "非ルートボーンごとに関節 1 つ");

    let spawn_pos = positions(&world, &inst);
    assert!(spawn_pos[0].z > 99.0 && spawn_pos[0].z < 101.0);

    // 6 秒分ステップし、最後の 0.5 秒の移動量で静定を見る。
    let dt = 1.0 / 60.0;
    let mut late_travel = 0.0f32;
    let mut prev = spawn_pos.clone();
    for step in 0..360 {
        world.step(dt);
        let now = positions(&world, &inst);
        if step >= 330 {
            for i in 0..3 {
                late_travel += (now[i] - prev[i]).length();
            }
        }
        prev = now;
    }
    let end_pos = prev;

    // 落下した: ルートは床付近まで下がる (床上面 0 + カプセル半径級)。
    assert!(
        end_pos[0].z < 40.0,
        "ルートが落下していること: z={}",
        end_pos[0].z
    );
    assert!(
        end_pos[0].z > -2.0,
        "床を突き抜けていないこと: z={}",
        end_pos[0].z
    );
    // 静定した: 終盤 30 ステップの総移動量が小さい。
    assert!(
        late_travel < 1.0,
        "終盤の総移動量が静定域にあること: {}",
        late_travel
    );
    // 接続が保たれる: 隣接ボーン原点間距離は区間長 30 を保つ。
    for (a, b) in [(0usize, 1usize), (1, 2)] {
        let d = (end_pos[b] - end_pos[a]).length();
        assert!(
            (d - 30.0).abs() < 3.0,
            "関節接続の維持: bones {}-{} distance {}",
            a,
            b,
            d
        );
    }
}

#[test]
fn remove_ragdoll_clears_world() {
    let mut world = world_with_floor();
    let bodies_before = world.rigid_body_set.len();
    let (bones, transforms) = standing_chain();
    let inst = world.spawn_ragdoll(&bones, &transforms, test_params());
    assert_eq!(world.rigid_body_set.len(), bodies_before + 3);
    world.remove_ragdoll(inst);
    assert_eq!(world.rigid_body_set.len(), bodies_before);
    assert_eq!(world.impulse_joint_set.len(), 0);
}
