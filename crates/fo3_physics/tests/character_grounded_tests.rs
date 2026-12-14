//! キャラクタコントローラーの接地安定性テスト。
//!
//! 平らな地面へ落下させた後、ビューア側と同じ速度ロジック
//! (接地時は鉛直速度ゼロ、空中では重力を加算) で静止を続け、
//! 接地判定がフレームごとに反転せず安定することを確認する。
//! 移動量ゼロのフレームで move_shape が地面衝突を生成しないことに
//! 起因する 2 フレーム周期の振動 (Megaton 実地でも観測) の回帰防止。

use fo3_physics::{RapierCharacterController, WORLD_GRAVITY_Z};
use glam::Vec3;
use rapier3d::prelude::*;

/// 上面が z=0 の固定地面だけを持つ最小ワールドを構築する。
fn flat_world() -> (RigidBodySet, ColliderSet, QueryPipeline) {
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let ground = RigidBodyBuilder::fixed().translation(vector![0.0, 0.0, -10.0]);
    let handle = bodies.insert(ground);
    let collider = ColliderBuilder::cuboid(500.0, 500.0, 10.0);
    colliders.insert_with_parent(collider, handle, &mut bodies);
    let mut queries = QueryPipeline::new();
    queries.update(&colliders);
    (bodies, colliders, queries)
}

#[test]
fn grounded_stays_true_after_landing() {
    let (bodies, colliders, queries) = flat_world();
    // 足元が地面の 30 単位上から落下を開始する。
    let start = Vec3::new(0.0, 0.0, 64.0 + 30.0);
    let mut controller = RapierCharacterController::new(start);
    let dt = 1.0 / 60.0;
    let mut vertical_velocity = 0.0f32;
    let mut landed_at: Option<usize> = None;
    for frame in 0..600 {
        // ビューア側コントローラーと同じ鉛直速度の決め方。
        if controller.is_grounded {
            vertical_velocity = 0.0;
        } else {
            vertical_velocity =
                (vertical_velocity + WORLD_GRAVITY_Z * dt).clamp(-1200.0, 500.0);
        }
        let desired = Vec3::new(0.0, 0.0, vertical_velocity * dt);
        let state = controller.step_move(dt, desired, &bodies, &colliders, &queries);
        if state.is_grounded && landed_at.is_none() {
            landed_at = Some(frame);
        }
        if landed_at.is_some() {
            assert!(
                state.is_grounded,
                "着地後フレーム {} で接地が外れた (feet_z={})",
                frame,
                controller.feet_position().z
            );
            let feet_z = controller.feet_position().z;
            assert!(
                (0.05..=0.15).contains(&feet_z),
                "着地後の足元高さが安定しない: feet_z={} (フレーム {})",
                feet_z,
                frame
            );
        }
    }
    assert!(landed_at.is_some(), "600 フレーム以内に着地しなかった");
}
