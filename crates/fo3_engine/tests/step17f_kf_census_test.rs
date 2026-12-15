//! Step 17 スライス 6 (S17-5) の回帰テスト: 出荷 KF / スケルトンの
//! カメラノード実測センサス。
//!
//! 実測で確定した事実 (2026-12-16、実 Meshes BSA 全数走査):
//! - 出生シーケンス KF (cg00playersection00〜05) が動かすノードは
//!   {Bip, Bip01 Neck1, Bip01 NonAccum, Camera1st} の 4 つだけ。
//!   カメラノードは Camera3rd ではなく **Camera1st**。
//! - characters\ 配下の全 KF 1,730 件のうちカメラ名ノードを持つのは
//!   260 件で、全て Camera1st。Camera3rd を動かす KF は 0 件。
//! - _male\skeleton.nif に Camera1st は無く Camera3rd のみ
//!   (バインド位置 Z = 118.358)。_1stperson\skeleton.nif は逆で
//!   Camera1st のみ (Z = 118.000)。出生 KF の 4 ノードは全て
//!   一人称スケルトン側に存在する。
//!
//! 旧前提 (WR-1 / S17-4: 「パッケージ Idle の姿勢は三人称モデル側に
//! 載るため chargen カメラは Camera3rd を読む」) はこの実測で否定
//! された。詳細は STEP17F-REPORT.md と SEAMS.md S17-5 を参照。
//! 実 BSA が無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::player::camera_node_pose;
use fo3_gamebryo_core::NiTransform;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::animation::{AnimationClip, SkeletonPose};
use fo3_vfs::VfsManager;
use std::io::Cursor;
use std::path::Path;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

fn meshes_vfs() -> Option<VfsManager> {
    let path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !Path::new(&path).exists() {
        eprintln!("Meshes BSA が無いためスキップ: {}", path);
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(&path).expect("open bsa"));
    Some(vfs)
}

fn load_nif(vfs: &mut VfsManager, path: &str) -> Option<NifFile> {
    let bytes = vfs.read(path).ok()?;
    NifFile::read(&mut Cursor::new(bytes)).ok()
}

fn sequence_nodes(nif: &NifFile) -> Vec<String> {
    let mut nodes = Vec::new();
    for block in &nif.blocks {
        if let NifBlock::NiControllerSequence(seq) = block {
            for cb in &seq.controlled_blocks {
                if let Some(name) = nif.get_string(cb.node_name_index as u32) {
                    nodes.push(name.to_string());
                }
            }
        }
    }
    nodes.sort();
    nodes.dedup();
    nodes
}

fn node_exists(skel: &NifFile, node: &str) -> bool {
    camera_node_pose(skel, &SkeletonPose::default(), &NiTransform::default(), node).is_some()
}

#[test]
fn cg00_player_sections_animate_camera1st_not_camera3rd() {
    let Some(mut vfs) = meshes_vfs() else { return };
    let first = load_nif(&mut vfs, "meshes\\characters\\_1stperson\\skeleton.nif")
        .expect("一人称スケルトンが読めること");
    for i in 0..6 {
        let path = format!(
            "meshes\\characters\\_male\\idleanims\\cg00playersection0{}.kf",
            i
        );
        let kf = load_nif(&mut vfs, &path).expect("出生 KF が読めること");
        let nodes = sequence_nodes(&kf);
        assert!(
            nodes.iter().any(|n| n == "Camera1st"),
            "{} は Camera1st を動かすこと: {:?}",
            path, nodes
        );
        assert!(
            !nodes.iter().any(|n| n == "Camera3rd"),
            "{} は Camera3rd を動かさないこと",
            path
        );
        // KF の全ノードが一人称スケルトンに存在すること
        // (この KF は一人称モデル側のグラフへ適用される前提で作られている)。
        for n in &nodes {
            assert!(
                node_exists(&first, n),
                "ノード {} は一人称スケルトンに存在すること",
                n
            );
        }
    }
}

#[test]
fn no_shipped_kf_animates_camera3rd() {
    let Some(mut vfs) = meshes_vfs() else { return };
    let mut total = 0usize;
    let mut camera1st_files = 0usize;
    for path in vfs.all_file_paths() {
        let l = path.to_ascii_lowercase();
        if !l.contains("\\characters\\") || !l.ends_with(".kf") {
            continue;
        }
        total += 1;
        let Some(nif) = load_nif(&mut vfs, &path) else { continue };
        let nodes = sequence_nodes(&nif);
        assert!(
            !nodes.iter().any(|n| n == "Camera3rd"),
            "{} が Camera3rd を動かしている (実測では 0 件のはず)",
            path
        );
        if nodes.iter().any(|n| n == "Camera1st") {
            camera1st_files += 1;
        }
    }
    assert!(total > 1500, "KF 総数の前提: {}", total);
    assert!(camera1st_files > 200, "Camera1st KF 件数の前提: {}", camera1st_files);
}

#[test]
fn skeleton_camera_bind_positions_match_measured_values() {
    let Some(mut vfs) = meshes_vfs() else { return };
    let male = load_nif(&mut vfs, "meshes\\characters\\_male\\skeleton.nif")
        .expect("三人称スケルトンが読めること");
    let first = load_nif(&mut vfs, "meshes\\characters\\_1stperson\\skeleton.nif")
        .expect("一人称スケルトンが読めること");

    let c3 = camera_node_pose(&male, &SkeletonPose::default(), &NiTransform::default(), "Camera3rd")
        .expect("_male に Camera3rd があること");
    assert!(
        (c3.world_position.z - 118.358).abs() < 0.01,
        "Camera3rd バインド Z 実測 118.358: {}",
        c3.world_position.z
    );
    assert!(!node_exists(&male, "Camera1st"), "_male に Camera1st は無いこと");

    let c1 = camera_node_pose(&first, &SkeletonPose::default(), &NiTransform::default(), "Camera1st")
        .expect("_1stperson に Camera1st があること");
    assert!(
        (c1.world_position.z - 118.000).abs() < 0.01,
        "Camera1st バインド Z 実測 118.000: {}",
        c1.world_position.z
    );
    assert!(!node_exists(&first, "Camera3rd"), "_1stperson に Camera3rd は無いこと");
}

#[test]
fn cg00_section01_camera_channel_is_sampleable_and_moves() {
    let Some(mut vfs) = meshes_vfs() else { return };
    let kf = load_nif(
        &mut vfs,
        "meshes\\characters\\_male\\idleanims\\cg00playersection01.kf",
    )
    .expect("出生 KF が読めること");
    let clip = AnimationClip::from_kf(&kf).expect("クリップが構築できること");
    assert!(clip.channels.contains_key("Camera1st"), "Camera1st チャンネルが残ること");
    let at = |t: f32| {
        clip.sample_bone_transform("Camera1st", t, &kf)
            .and_then(|o| o.translation)
    };
    let start = at(0.001).expect("開始直後の移動がサンプルできること");
    let mid = at(1.0).expect("中盤の移動がサンプルできること");
    let hold = at(2.5).expect("保持区間の移動がサンプルできること");
    // 曲線は保持姿勢 (≒ start) から中盤で実際に動く (実測: Z -38.87 → -39.34)。
    assert!(
        (mid.z - hold.z).abs() > 0.3,
        "Camera1st チャンネルは実際に動くこと: mid.z={} hold.z={}",
        mid.z, hold.z
    );
    assert!(
        (start.z - hold.z).abs() < 0.05,
        "曲線の開始は保持姿勢と一致すること: start.z={} hold.z={}",
        start.z, hold.z
    );
}
