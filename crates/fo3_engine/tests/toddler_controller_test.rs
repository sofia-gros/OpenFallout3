//! CG01 幼児区間のプレイヤー移動の回帰テスト (2026-12-17、
//! TODDLER-CONTROLLER-REPORT)。
//!
//! 実機報告の 2 症状を対象とする:
//! 1. 前進キーで後ろへ進む: 移動計算 (calculate_character_movement)
//!    が希望速度をサーフェスフレームへ写さず基底を取り違えていた。
//!    本番ポリシー (player/controller.rs の移動計算の再現) を実セル
//!    Vault101d の実衝突形状の上で駆動し、出現マーカーの向きへ
//!    前進入力を与えたとき変位がその向きに正であること、柵の手前
//!    (見えない障害物ではなく実在の柵) で止まることを固定する。
//! 2. トリガー体積が固体化する: KCC の問い合わせフィルタが
//!    全グループ対象だったため、検知専用の Trigger レイヤー
//!    (bhkSimpleShapePhantom) も移動を阻んでいた。合成ワールドで
//!    トリガーは通過でき、Static の壁は阻むことを固定する。
//!
//! 実データが無い環境ではパート 1 をスキップする。

use fo3_engine::physics_backend::PhysicsBackend;
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::collision::{CollisionShape, NifCollisionData, RigidBodyData};
use fo3_nif::Fallout3Layer;
use fo3_physics::{
    calculate_character_movement, CharacterMovementInput, RapierCharacterController,
    RapierPhysicsWorld, CHARACTER_MAX_VELOCITY_DELTA, CHARACTER_MOVEMENT_GAIN, WORLD_GRAVITY_Z,
};
use fo3_render::NifCache;
use fo3_vfs::VfsManager;
use glam::Vec3;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
/// CG01PlayerStartMarker (REFR 0x0002EA4F) の実測位置と Rot.z。
const START: Vec3 = Vec3::new(-2582.588, -5798.251, 7424.0);
const START_ROTZ: f32 = 0.046023402;

/// 本番 PlayerController::update の速度ポリシー再現
/// (crates/fo3_engine/src/player/controller.rs の移動計算部と同一)。
struct Policy {
    character_velocity: Vec3,
    vertical_velocity: f32,
}

impl Policy {
    fn step(
        &mut self,
        world: &mut RapierPhysicsWorld,
        ctrl: &mut RapierCharacterController,
        dt: f32,
        camera_yaw: f32,
        forward_input: bool,
    ) {
        let forward = Vec3::new(camera_yaw.cos(), camera_yaw.sin(), 0.0);
        let horiz_velocity = if forward_input {
            forward * 77.0
        } else {
            Vec3::ZERO
        };
        if ctrl.is_grounded {
            self.vertical_velocity = 0.0;
        } else {
            self.vertical_velocity =
                (self.vertical_velocity + WORLD_GRAVITY_Z * dt).clamp(-1200.0, 500.0);
        }
        let velocity = if ctrl.is_grounded {
            let current_velocity = Vec3::new(
                self.character_velocity.x,
                self.character_velocity.y,
                self.vertical_velocity,
            );
            let input_calc = CharacterMovementInput {
                gain: CHARACTER_MOVEMENT_GAIN,
                forward,
                up: Vec3::Z,
                surface_normal: ctrl.surface_normal,
                current_velocity,
                desired_velocity: horiz_velocity,
                max_velocity_delta: CHARACTER_MAX_VELOCITY_DELTA,
                surface_velocity: Vec3::ZERO,
            };
            let mut new_velocity = current_velocity;
            calculate_character_movement(&input_calc, &mut new_velocity);
            new_velocity.z = current_velocity.z;
            self.character_velocity = new_velocity;
            new_velocity
        } else {
            self.character_velocity = horiz_velocity;
            horiz_velocity + Vec3::new(0.0, 0.0, self.vertical_velocity)
        };
        world.move_character(ctrl, dt, velocity * dt);
    }
}

fn build_world() -> Option<RapierPhysicsWorld> {
    if !Path::new(ESM_PATH).exists() {
        eprintln!("Fallout3.esm が無いためスキップ");
        return None;
    }
    let bsa_path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !Path::new(&bsa_path).exists() {
        eprintln!("Meshes BSA が無いためスキップ");
        return None;
    }
    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    let mc = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let (_cell, refrs, _land) = reader
        .find_cell_by_edid("Vault101d")
        .expect("find cell")
        .expect("Vault101d があること");
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&bsa_path).expect("open bsa"));
    let mut cache = NifCache::new();
    let mut world = RapierPhysicsWorld::default();
    for r in &refrs {
        if r.initially_disabled() {
            continue;
        }
        let Some(info) = mc.model_map.get(&r.base_object) else { continue };
        if info.model.is_empty() {
            continue;
        }
        let Ok(nif) = cache.get_or_load(&info.model, &mut vfs) else { continue };
        let col = fo3_nif::collision::extract_collision_data(&nif);
        if col.bodies.is_empty() {
            continue;
        }
        let t = NiTransform::from_euler_xyz(
            Vec3::from_array(r.position),
            Vec3::from_array(r.rotation),
            r.scale,
        );
        let quat = glam::Quat::from_mat3(&t.rotation);
        world.add_nif_collision_with_user_data(&col, t.translation, quat, r.form_id.0 as u128);
    }
    world.query_pipeline.update(&world.collider_set);
    Some(world)
}

/// 出現直後、前進入力 (W) はマーカーの向き (北、お父さん方向) へ
/// 進み、プレイペンの柵の手前で止まる。途中に見えない障害物は無い。
#[test]
fn toddler_forward_input_moves_toward_facing_in_playpen() {
    let Some(mut world) = build_world() else { return };
    // 本番テレポートと同じ配置: カプセル中心 = マーカー位置 + 64、
    // カメラ yaw は ψ = π/2 − θ (update.rs のプレイヤー配置の約束事)。
    let mut ctrl = RapierCharacterController::new(START + Vec3::new(0.0, 0.0, 64.0));
    let camera_yaw = std::f32::consts::FRAC_PI_2 - START_ROTZ;
    let facing = Vec3::new(START_ROTZ.sin(), START_ROTZ.cos(), 0.0);
    let mut policy = Policy { character_velocity: Vec3::ZERO, vertical_velocity: 0.0 };
    let start_feet = ctrl.feet_position();
    let dt = 1.0 / 60.0;
    let mut mid_feet = start_feet;
    for i in 0..600 {
        policy.step(&mut world, &mut ctrl, dt, camera_yaw, true);
        if i == 120 {
            mid_feet = ctrl.feet_position();
        }
    }
    let end_feet = ctrl.feet_position();
    let disp = end_feet - start_feet;
    // 前進: 変位は顔向きに正で、十分な距離を進む。
    let along = disp.dot(facing);
    assert!(
        along > 150.0,
        "前進入力で顔向きへ 150 以上進むこと (実測 along={along:.1}, disp={disp:?})"
    );
    // 柵へ到達する前 (120 フレーム時点) の横ずれは顔向きの直線から
    // 数単位以内 (基底取り違えでは横行・後退する)。柵到達後は
    // 顔向きの横成分ぶん柵沿いに滑るのが正しい KCC 挙動のため、
    // 終端位置では横ずれを問わない。
    let mid_disp = mid_feet - start_feet;
    let predicted_x = start_feet.x + mid_disp.y * (facing.x / facing.y);
    assert!(
        (mid_feet.x - predicted_x).abs() < 6.0,
        "柵到達前の軌道が顔向きの直線上にあること (実測 x={:.1}, 予測 {predicted_x:.1})",
        mid_feet.x
    );
    // 停止位置は柵 (y ≒ -5591、カプセル半径 20) の手前。
    assert!(
        end_feet.y > -5645.0 && end_feet.y < -5595.0,
        "柵の手前で止まること (実測 y={:.1})",
        end_feet.y
    );
    assert!(ctrl.is_grounded, "停止時点で接地していること");
}

/// 合成ワールド: Trigger レイヤーの体積は通過でき、Static の壁は阻む。
#[test]
fn character_controller_passes_triggers_but_not_walls() {
    fn box_body(layer: Fallout3Layer, half: [f32; 3]) -> NifCollisionData {
        NifCollisionData {
            bodies: vec![RigidBodyData {
                shape: CollisionShape::Box {
                    half_extents: half,
                    center: [0.0, 0.0, 0.0],
                    material: fo3_nif::Fallout3HavokMaterial::Stone,
                },
                mass: 0.0,
                friction: 0.5,
                restitution: 0.0,
                linear_damping: 0.0,
                angular_damping: 0.0,
                layer,
                translation: [0.0, 0.0, 0.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
            }],
        }
    }
    let mut world = RapierPhysicsWorld::default();
    // +X 側にトリガー体積、-X 側に Static の壁 (どちらも厚さ 20)。
    world.add_nif_collision_with_user_data(
        &box_body(Fallout3Layer::Trigger, [10.0, 100.0, 100.0]),
        Vec3::new(60.0, 0.0, 66.0),
        glam::Quat::IDENTITY,
        1,
    );
    world.add_nif_collision_with_user_data(
        &box_body(Fallout3Layer::Static, [10.0, 100.0, 100.0]),
        Vec3::new(-60.0, 0.0, 66.0),
        glam::Quat::IDENTITY,
        2,
    );
    world.query_pipeline.update(&world.collider_set);

    let drive = |world: &mut RapierPhysicsWorld, dir: f32| -> f32 {
        let mut ctrl = RapierCharacterController::new(Vec3::new(0.0, 0.0, 66.0));
        for _ in 0..120 {
            world.move_character(&mut ctrl, 1.0 / 60.0, Vec3::new(dir * 77.0 / 60.0, 0.0, 0.0));
        }
        ctrl.feet_position().x
    };
    let through = drive(&mut world, 1.0);
    assert!(
        through > 80.0,
        "トリガー体積は通過できること (実測 x={through:.1})"
    );
    let blocked = drive(&mut world, -1.0);
    assert!(
        blocked < -25.0 && blocked > -45.0,
        "Static の壁には阻まれること (実測 x={blocked:.1})"
    );
}
