//! ジャンプの本番経路回帰テスト (2026-12-18 オーナー実機報告
//! 「ジャンプすると天井に張り付く」の是正固定)。
//!
//! 本番の [`PlayerController::update`] を実フレーム駆動し、
//! 到達高さ・滞空時間・天井張り付きの不在を測る。原典の初速は
//! FUN_0096ba00 の sqrt(2·|g|·h) (h = GMST fJumpHeightMin 64.0、
//! |g| = 68.5906) で初速 ≒ 93.70、到達高さ ≒ 64.8 単位、
//! 滞空 ≒ 164 フレーム (dt 1/60)。旧移植値 350.0 では到達
//! 高さ約 893 単位・滞空約 613 フレームとなり、天井下では
//! 約 294 フレーム天井へ押し付けられ続けた (プローブ実測)。

use fo3_engine::player::{PlayerController, PlayerInput};
use fo3_nif::collision::{CollisionShape, NifCollisionData, RigidBodyData};
use fo3_nif::{Fallout3HavokMaterial, Fallout3Layer};
use fo3_physics::RapierPhysicsWorld;
use glam::{Quat, Vec3};
use std::time::{Duration, Instant};

/// 上面が z = top_z の静的ボックスを 1 つ置いた物理ワールド。
fn world_with_box(top_z: f32) -> RapierPhysicsWorld {
    let mut world = RapierPhysicsWorld::new();
    let shape = CollisionShape::Box {
        half_extents: [500.0, 500.0, 10.0],
        center: [0.0, 0.0, 0.0],
        material: Fallout3HavokMaterial::Stone,
    };
    let body = RigidBodyData {
        shape,
        mass: 0.0,
        friction: 0.5,
        restitution: 0.0,
        linear_damping: 0.0,
        angular_damping: 0.0,
        layer: Fallout3Layer::Static,
        translation: [0.0, 0.0, top_z - 10.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
    };
    world.add_nif_collision(
        &NifCollisionData { bodies: vec![body] },
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    world
}

/// dt を 1/60 秒へ固定して 1 フレーム進める。
fn step(c: &mut PlayerController, input: &PlayerInput) {
    c.last_frame_time = Instant::now() - Duration::from_micros(16_667);
    c.update(input);
}

fn settled_controller(with_ceiling: bool) -> PlayerController {
    let mut world = world_with_box(0.0);
    if with_ceiling {
        // 下面 z = 200 の天井。
        let shape = CollisionShape::Box {
            half_extents: [500.0, 500.0, 10.0],
            center: [0.0, 0.0, 0.0],
            material: Fallout3HavokMaterial::Stone,
        };
        let body = RigidBodyData {
            shape,
            mass: 0.0,
            friction: 0.5,
            restitution: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            layer: Fallout3Layer::Static,
            translation: [0.0, 0.0, 210.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        world.add_nif_collision(
            &NifCollisionData { bodies: vec![body] },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
    // 出現点はカプセル中心 (feet = 中心 - 64)。床の少し上から落とす。
    let mut c = PlayerController::new(1.0, Vec3::new(0.0, 0.0, 74.0), world);
    let idle = PlayerInput::default();
    for _ in 0..300 {
        step(&mut c, &idle);
        if c.character_controller.is_grounded {
            return c;
        }
    }
    panic!("プレイヤーが接地しなかった");
}

#[test]
fn ジャンプの到達高さと滞空時間は原典式の範囲内() {
    let mut c = settled_controller(false);
    let rest_feet = c.character_controller.feet_position().z;
    let jump = PlayerInput {
        jump: true,
        ..PlayerInput::default()
    };
    step(&mut c, &jump);
    let idle = PlayerInput::default();
    let mut apex = rest_feet;
    let mut air_frames = 0usize;
    for _ in 0..600 {
        step(&mut c, &idle);
        let feet = c.character_controller.feet_position().z;
        apex = apex.max(feet);
        if c.character_controller.is_grounded {
            break;
        }
        air_frames += 1;
    }
    assert!(
        c.character_controller.is_grounded,
        "600 フレーム以内に着地しなかった (滞空 {air_frames})"
    );
    let rise = apex - rest_feet;
    assert!(
        (50.0..=80.0).contains(&rise),
        "ジャンプ到達高さが原典の 64 単位から外れた: {rise}"
    );
    assert!(
        (120..=210).contains(&air_frames),
        "滞空時間が原典の約 164 フレームから外れた: {air_frames}"
    );
}

#[test]
fn 低い天井の下でも張り付かずに着地する() {
    let mut c = settled_controller(true);
    let jump = PlayerInput {
        jump: true,
        ..PlayerInput::default()
    };
    step(&mut c, &jump);
    let idle = PlayerInput::default();
    let capsule_height = 2.0 * c.character_controller.feet_offset();
    let mut pressed_frames = 0usize;
    let mut landed = false;
    for _ in 0..300 {
        let prev_feet = c.character_controller.feet_position().z;
        step(&mut c, &idle);
        let feet = c.character_controller.feet_position().z;
        // 天井張り付き = 頭が天井近傍で上向き速度が残り、上進が潰れる。
        if feet + capsule_height > 199.0
            && c.vertical_velocity > 0.0
            && (feet - prev_feet).abs() < 0.01
        {
            pressed_frames += 1;
        }
        if c.character_controller.is_grounded {
            landed = true;
            break;
        }
    }
    assert!(landed, "天井下で 300 フレーム以内に着地しなかった");
    assert_eq!(
        pressed_frames, 0,
        "天井へ張り付いたフレームが存在する: {pressed_frames}"
    );
}
