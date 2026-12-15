//! Step 17 スライス 6 (S17-6) の回帰テスト: CG01 プレイペン区間の
//! 足元 Z 振動は、実セル (Vault101d) の実衝突形状の上では再現しない。
//!
//! 実測 (2026-12-16、実 ESM + 実 Meshes BSA):
//! - 対象セルは Vault101d (EDID "Vault101" のセルは REFR 0 件の殻)。
//!   幼児の出現点は CG01PlayerStartMarker (-2582.6, -5798.3, 7424.0)。
//! - 本番と同じ組み立て (全 REFR の bhk 衝突抽出 → Rapier 静的登録、
//!   993 件 / 剛体 1,145 件) の上で本番コントローラ + 本番速度ポリシー
//!   (player/controller.rs の移動計算の再現) を駆動すると、静止時の
//!   足元 Z は 7424.10 (床 7424 + KCC offset 0.1) で全 dt 帯
//!   (1/60、0.14、実機相当の 0.11〜0.17 ジッタ) を通じて範囲 0.0000、
//!   符号反転 0、接地外れ 0。
//! - 柵内静止も同値で安定。ゲート方向への歩行では低い柵土台へ
//!   一方向に 37.04 乗り上げる (カプセル球底の乗り上げ) が、
//!   乗り上げ後の足元 Z は再び完全安定し、持続する上下振動は無い。
//!
//! 詳細は STEP17F-REPORT.md と SEAMS.md S17-6 を参照。
//! 実データが無い環境ではスキップする。

use fo3_engine::physics_backend::PhysicsBackend;
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::collision::extract_collision_data;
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
/// CG01PlayerStartMarker の実測位置。
const START: Vec3 = Vec3::new(-2582.588, -5798.251, 7424.0);
/// プレイペン内側 (玩具クラスタ付近) の実測代表点。
const INNER: Vec3 = Vec3::new(-2500.0, -5715.0, 7424.0);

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
        input_dir: Option<Vec3>,
    ) {
        let forward = Vec3::X;
        let horiz_velocity = input_dir.map(|d| d * 77.0).unwrap_or(Vec3::ZERO);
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

/// Vault101d の全 REFR から本番と同じ手順で衝突ワールドを構築する。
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
        let col = extract_collision_data(&nif);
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

/// 出現 (足元 = 与えた Z + 2) から駆動し、定常区間 (91 フレーム以降) の
/// 足元 Z 系列を返す。
fn drive(
    world: &mut RapierPhysicsWorld,
    at: Vec3,
    frames: usize,
    dt_fn: &dyn Fn(usize) -> f32,
    input: Option<Vec3>,
) -> Vec<f32> {
    let spawn = Vec3::new(at.x, at.y, at.z + 64.0 + 2.0);
    let mut ctrl = RapierCharacterController::new(spawn);
    let mut policy = Policy { character_velocity: Vec3::ZERO, vertical_velocity: 0.0 };
    let mut zs = Vec::with_capacity(frames);
    for f in 0..frames {
        policy.step(world, &mut ctrl, dt_fn(f), input);
        zs.push(ctrl.feet_position().z);
    }
    zs.split_off(90.min(zs.len()))
}

fn assert_stable(series: &[f32], what: &str) {
    let (mut mn, mut mx) = (f32::MAX, f32::MIN);
    for v in series {
        mn = mn.min(*v);
        mx = mx.max(*v);
    }
    assert!(
        mx - mn < 0.001,
        "{}: 定常区間の足元 Z 範囲は 0.001 未満であること (実測 {:.4})",
        what, mx - mn
    );
}

#[test]
fn playpen_feet_z_is_stable_on_real_geometry() {
    let Some(mut world) = build_world() else { return };

    // 静止 @ 開始マーカー (dt=0.14 = 実機相当)
    let s = drive(&mut world, START, 300, &|_| 0.14, None);
    assert_stable(&s, "静止@開始 dt=0.14");
    assert!(
        (s[0] - 7424.10).abs() < 0.05,
        "静止位置は床 7424 + offset: {}",
        s[0]
    );

    // 静止 @ 開始マーカー (dt ジッタ 0.11〜0.17 = 実機フレーム時間の揺れ)
    let s = drive(
        &mut world, START, 300,
        &|f| 0.11 + ((f * 7919) % 60) as f32 / 1000.0, None,
    );
    assert_stable(&s, "静止@開始 dt ジッタ");

    // 静止 @ プレイペン内側
    let s = drive(&mut world, INNER, 300, &|_| 0.14, None);
    assert_stable(&s, "静止@柵内 dt=0.14");

    // ゲート方向へ歩き続ける: 柵土台への乗り上げ (一方向) の後、
    // 末尾 100 フレームは再び完全安定すること (持続振動が無いこと)。
    let s = drive(
        &mut world, INNER, 300, &|_| 0.14,
        Some(Vec3::new(-0.765, 0.644, 0.0)),
    );
    let tail = &s[s.len() - 100..];
    assert_stable(tail, "ゲート押し歩行の末尾");
}
