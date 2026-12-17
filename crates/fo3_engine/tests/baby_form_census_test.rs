//! 幼児・子供形態クラスタの実データ回帰テスト (2026-12-17、
//! BABY-FORM-REPORT)。実機報告 3 件 (一人称で成人の体が見える /
//! 幼児の移動が速すぎる / 幼児の移動が引っかかる) への修正を固定する。
//!
//! 固定する実測と規則:
//! - 一人称パーツ解決: 無装備の子供種族 (CaucasianChild) では
//!   一人称の付属物は種族体部 (ChildUpperBody) と種族の手のみで、
//!   成人 Vault スーツの衣装 (Pip-Boy を含む outfit) を含まない。
//!   装備がある場合はその防具モデルが胴体になる。成人形態では
//!   従来の候補列 (衣装を含む) が返る。
//! - ロコモーション固有速度: 出荷 KF のルート速度は成人・
//!   子供とも同一 (85 / 354 u/s) で形態差はクリップ側に無い。
//!   形態差はアクターの実効スケールにのみあり、コントローラの
//!   水平速度は GMST 速度 × 実効スケールになる (幼児 0.32 で
//!   走行 98.56 u/s、成人 1.0 で従来どおり 308)。
//! - カプセル: 形態スケール (幼児の実効 0.32) へ resize_to_scale
//!   すると寸法が基準 × 倍率になり、足元位置は不変。
//!
//! 実データが無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::player_age::resolve_player_first_person_parts;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_physics::RapierCharacterController;
use fo3_vfs::VfsManager;
use glam::Vec3;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

const CAUCASIAN: FormId = FormId(0x00000019);
const CAUCASIAN_CHILD: FormId = FormId(0x000042C2);

fn load_master() -> Option<EsmMasterContext> {
    if !Path::new(ESM_PATH).exists() {
        eprintln!("実データ (Fallout3.esm) が無いためスキップ");
        return None;
    }
    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    EsmMasterContext::load_from_reader(&mut reader).ok()
}

fn meshes_vfs() -> Option<VfsManager> {
    if !Path::new(BSA_PATH).exists() {
        eprintln!("実データ (Meshes.bsa) が無いためスキップ");
        return None;
    }
    let mut vfs = VfsManager::new();
    let archive = BsaArchive::open(Path::new(BSA_PATH)).expect("open bsa");
    vfs.add_bsa(archive);
    Some(vfs)
}

#[test]
fn 一人称パーツは子供形態で成人衣装を含まない() {
    let Some(master) = load_master() else { return };
    // 無装備の子供形態: 胴体は種族体部 (ChildUpperBody)、手は
    // 種族の手。成人 Vault スーツ衣装 (Pip-Boy を含む) は入らない。
    // パスの大文字小文字は ESM の格納形に依存するため小文字化して比べる。
    let has = |parts: &[String], needle: &str| {
        parts.iter().any(|p| p.to_lowercase().contains(needle))
    };
    let child =
        resolve_player_first_person_parts(&master, CAUCASIAN_CHILD, false, Some(CAUCASIAN), None);
    println!("子供形態の一人称パーツ: {child:?}");
    assert!(
        has(&child, "childupperbody"),
        "種族体部を含むこと: {child:?}"
    );
    assert!(
        !has(&child, "vaultsuit") && !has(&child, "outfit"),
        "子供形態の一人称に成人衣装を含まないこと: {child:?}"
    );
    assert_eq!(child.len(), 3, "種族体部 + 左右の手のみ: {child:?}");

    // 装備がある場合はその防具モデルが一人称の胴体になる
    // (CG02 の子供用 Vault スーツ等)。
    let equipped = resolve_player_first_person_parts(
        &master,
        CAUCASIAN_CHILD,
        false,
        Some(CAUCASIAN),
        Some("armor\\vaultsuitchild\\vaultsuitboy.nif"),
    );
    assert!(
        has(&equipped, "vaultsuitboy"),
        "装備モデルが一人称の胴体になること: {equipped:?}"
    );
    assert!(
        !has(&equipped, "childupperbody"),
        "装備中は種族体部が衣装へ置き換わること: {equipped:?}"
    );

    let adult =
        resolve_player_first_person_parts(&master, CAUCASIAN, false, Some(CAUCASIAN), None);
    assert!(
        has(&adult, "vaultsuit"),
        "成人形態では従来どおり Vault スーツ衣装を含むこと: {adult:?}"
    );
}

/// KF のルート ("Bip01") 移動速度を実測する (水平変位 ÷ 再生時間)。
fn kf_root_speed(vfs: &mut VfsManager, path: &str) -> Option<f32> {
    let bytes = vfs.read(path).ok()?;
    let kf = fo3_nif::NifFile::read(&mut std::io::Cursor::new(bytes)).ok()?;
    let clip = fo3_render::AnimationClip::from_kf(&kf)?;
    let duration = clip.stop_time - clip.start_time;
    if duration <= 0.0 {
        return None;
    }
    let start = clip
        .sample_bone_transform("Bip01", clip.start_time, &kf)?
        .translation?;
    let stop = clip
        .sample_bone_transform("Bip01", clip.stop_time, &kf)?
        .translation?;
    let dx = stop.x - start.x;
    let dy = stop.y - start.y;
    Some((dx * dx + dy * dy).sqrt() / duration)
}

#[test]
fn ロコモーション固有速度は形態で変わらず速度はスケールで決まる() {
    let Some(mut vfs) = meshes_vfs() else { return };
    // センサス: 出荷 KF のルート速度は成人・子供で同一であり、
    // 形態差はクリップ側に存在しないことを固定する。
    let adult_walk = kf_root_speed(
        &mut vfs,
        "meshes\\characters\\_male\\locomotion\\male\\mtforward.kf",
    )
    .expect("成人歩行 KF のルート速度");
    let child_walk = kf_root_speed(
        &mut vfs,
        "meshes\\characters\\_male\\locomotion\\child\\mtforward.kf",
    )
    .expect("子供歩行 KF のルート速度");
    let adult_run = kf_root_speed(
        &mut vfs,
        "meshes\\characters\\_male\\locomotion\\male\\mtfastforward.kf",
    )
    .expect("成人走行 KF のルート速度");
    let child_run = kf_root_speed(
        &mut vfs,
        "meshes\\characters\\_male\\locomotion\\child\\mtfastforward.kf",
    )
    .expect("子供走行 KF のルート速度");
    println!(
        "ルート速度実測: 成人 walk={adult_walk:.2} run={adult_run:.2} / 子供 walk={child_walk:.2} run={child_run:.2}"
    );
    assert!(
        (adult_walk - 85.0).abs() < 2.0,
        "成人歩行の固有速度は exe 既定 85 付近: {adult_walk:.2}"
    );
    assert!(
        (child_walk - adult_walk).abs() < 1.0,
        "子供歩行の固有速度は成人と同一: {child_walk:.2} vs {adult_walk:.2}"
    );
    assert!(
        (child_run - adult_run).abs() < 1.0,
        "子供走行の固有速度は成人と同一: {child_run:.2} vs {adult_run:.2}"
    );

    // コントローラ: 実効スケール 0.32 (幼児) では水平速度が
    // GMST 走行 308 × 0.32 = 98.56 になり、成人 (1.0) では 308
    // のままであること。初回更新は空中経路で速度がそのまま
    // character_velocity へ出る (dt に依存しない)。
    let mut actor = fo3_engine::player::PlayerActor::new(
        Vec3::ZERO,
        0.0,
        &mut vfs,
        0,
        None,
        Vec::new(),
        Vec::new(),
    );
    actor.set_scale(0.4);
    actor.set_race_scale(0.8);
    assert!((actor.scale - 0.32).abs() < 1e-6);
    let mut controller = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    controller.player_actor = Some(actor);
    let input = fo3_engine::player::PlayerInput {
        forward: true,
        run: true,
        ..Default::default()
    };
    controller.update(&input);
    let speed = controller.character_velocity.truncate().length();
    println!("幼児形態の走行速度 (実効): {speed:.2}");
    assert!(
        (speed - 308.0 * 0.32).abs() < 1.0,
        "幼児の走行速度は 308 × 0.32 = 98.56 付近: {speed:.2}"
    );

    let mut actor = fo3_engine::player::PlayerActor::new(
        Vec3::ZERO,
        0.0,
        &mut vfs,
        0,
        None,
        Vec::new(),
        Vec::new(),
    );
    actor.set_scale(1.0);
    let mut controller = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    controller.player_actor = Some(actor);
    controller.update(&input);
    let speed = controller.character_velocity.truncate().length();
    assert!(
        (speed - 308.0).abs() < 1.0,
        "成人の走行速度は従来どおり 308: {speed:.2}"
    );
}

#[test]
fn カプセルは形態スケールで縮み足元が不変() {
    let mut kcc = RapierCharacterController::new(Vec3::new(10.0, 20.0, 100.0));
    let feet_before = kcc.feet_position();
    assert!((kcc.feet_offset() - 64.0).abs() < 0.01, "成人 feet_offset は 64");

    // 幼児の実効スケール (SetScale 0.4 × 種族係数 0.8)。
    kcc.resize_to_scale(0.32);
    assert!(
        (kcc.half_height - 44.0 * 0.32).abs() < 0.01,
        "半身高は基準 × 倍率: {}",
        kcc.half_height
    );
    assert!(
        (kcc.radius - 20.0 * 0.32).abs() < 0.01,
        "半径は基準 × 倍率: {}",
        kcc.radius
    );
    let feet_after = kcc.feet_position();
    assert!(
        (feet_after - feet_before).length() < 0.01,
        "寸法変更で足元が動かないこと: {feet_before:?} -> {feet_after:?}"
    );

    // 同じ値の再適用は冪等、成人へ戻すと基準寸法へ復帰する。
    kcc.resize_to_scale(0.32);
    assert!((kcc.feet_position() - feet_before).length() < 0.01);
    kcc.resize_to_scale(1.0);
    assert!((kcc.half_height - 44.0).abs() < 0.01);
    assert!((kcc.feet_position() - feet_before).length() < 0.01);
}
