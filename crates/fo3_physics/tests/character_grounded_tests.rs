//! キャラクタコントローラーの接地安定性テスト。
//!
//! 平らな地面へ落下させた後、ビューア側と同じ速度ロジック
//! (接地時は鉛直速度ゼロ、空中では重力を加算) で静止を続け、
//! 接地判定がフレームごとに反転せず安定することを確認する。
//! 移動量ゼロのフレームで move_shape が地面衝突を生成しないことに
//! 起因する 2 フレーム周期の振動 (Megaton 実地でも観測) の回帰防止。
//!
//! 重力は正典値 `WORLD_GRAVITY_Z` (-68.5906 units/s^2、原典 exe の
//! Havok→Gamebryo 変換係数で換算) を使う。30 単位の自由落下は
//! 約 0.94 秒 (約 56 フレーム) で着地するのが正典値での期待であり、
//! 旧重力 (-700) 前提の着地フレーム (約 17) とは大きく異なる。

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
    let mut landed_feet_z: Option<f32> = None;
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
            landed_feet_z = Some(controller.feet_position().z);
        }
        if landed_at.is_some() {
            assert!(
                state.is_grounded,
                "着地後フレーム {} で接地が外れた (feet_z={})",
                frame,
                controller.feet_position().z
            );
            let feet_z = controller.feet_position().z;
            // 静止高さの許容帯: 下限は KCC の接触余裕 offset (0.1) 付近、
            // 上限は接地の再判定キャスト距離 (0.2)。接地はこの範囲でしか
            // 成立し得ない (character.rs の再判定仕様)。
            // 正典重力では着地直前の 1 フレーム落下量が小さいため、
            // move_shape の形状キャスト (parry の保守的前進) が offset
            // 手前で早期停止し、静止高さは約 0.155 になる (実測)。
            // 旧重力では最終ステップが大きく開始ギャップが小さかったため
            // 約 0.099 に収束していた。静止高さそのものより「着地後に
            // 高さが変動しないこと」がこのテストの本題 (振動の回帰防止)。
            assert!(
                (0.05..=0.20).contains(&feet_z),
                "着地後の足元高さが許容帯の外: feet_z={} (フレーム {})",
                feet_z,
                frame
            );
            let rest_z = landed_feet_z.unwrap();
            assert!(
                (feet_z - rest_z).abs() <= 0.001,
                "着地後の足元高さが変動した: feet_z={} (着地時 {}, フレーム {})",
                feet_z,
                rest_z,
                frame
            );
        }
    }
    // 着地フレームは正典重力での自由落下時間から決まる
    // (30 単位 / 68.5906 units/s^2 で約 56 フレーム、実測 55)。
    // 旧重力 (-700) では約 17 フレームで着地していたため、
    // この範囲は重力値の回帰検出も兼ねる。
    let landed = landed_at.expect("600 フレーム以内に着地しなかった");
    assert!(
        (50..=60).contains(&landed),
        "着地フレームが正典重力の期待範囲外: {}",
        landed
    );
}
