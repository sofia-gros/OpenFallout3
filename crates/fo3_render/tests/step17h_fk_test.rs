//! Step 17H の回帰テスト: 出産シーン (CG00) の Section クリップを
//! 本番 FK (`recompute_bone_world_maps_with_pose`) で再生し、
//! マーカー配置と合成したワールド位置・向きが実データ正典と一致する
//! ことを固定する。
//!
//! 乖離 (STEP17H-FACING-REPORT §2.2): FK が _male スケルトンの
//! Bip01 バインド回転 RotZ(+90°) をクリップ再生時にも合成していた
//! ため、全 NPC のクリップが俳優空間で +90° 回転して再生されていた。
//! クリップの NonAccum 値はマーカー (ref) 空間で著述されている:
//! - 父 Section0 の素変位は (0,0,66.33) -> (95.74, 108.11, 66.33) で、
//!   DadStartMarker (-5360.4, -7332.1, rotz 6.19592) と合成すると
//!   終端は寝台のほとり (-5274, -7216) になり、赤ん坊の方を向く。
//!   バインド回転を合成すると (-5460, -7227) で西を向く (赤ん坊に背)。
//! - 母 Section0 は横臥ポーズ (NonAccum 四元数 (0.5,-0.5,0.5,0.5)
//!   一定、平行移動 (0.66, 0, 79.08))。合成後の頭は (-5222, -7113,
//!   7643)、体軸は分娩台 (CG00Gurney (-5220.8, -7179.4)) の中心線に
//!   乗り、頭は骨盤より約 21 高い (半坐位で顔は上向き)。
//! - Dr. Li Section0 はほぼ静止で、向きはマーカー facing
//!   (sin 0.20673, cos 0.20673) = (0.205, 0.979) = 赤ん坊方向。
//!
//! 実 BSA が無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::io::Cursor;

use fo3_bsa::BsaArchive;
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::{apply_clip_pose, AnimationClip, SkeletonPose};
use fo3_render::scene::bones::recompute_bone_world_maps_with_pose;
use fo3_vfs::VfsManager;
use glam::{Mat4, Vec3};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const SKELETON: &str = "meshes\\characters\\_male\\skeleton.nif";

fn load_vfs() -> Option<VfsManager> {
    let path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !std::path::Path::new(&path).exists() {
        eprintln!("Meshes BSA が無いためスキップ: {}", path);
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(&path).expect("open bsa"));
    Some(vfs)
}

fn read_nif(vfs: &mut VfsManager, name: &str) -> NifFile {
    let bytes = vfs.read(name).expect("NIF が読めること");
    NifFile::read(&mut Cursor::new(bytes)).expect("NIF パース")
}

/// クリップ終端の姿勢で FK を計算し、マーカー変換と合成した
/// ボーン名 -> ワールド行列を返す。
fn fk_at_clip_end(
    vfs: &mut VfsManager,
    skel: &NifFile,
    kf_name: &str,
    marker_pos: Vec3,
    marker_rotz: f32,
) -> HashMap<String, Mat4> {
    let kf = read_nif(vfs, kf_name);
    let clip = AnimationClip::from_kf(&kf).expect("クリップ構築");
    let mut pose = SkeletonPose::default();
    apply_clip_pose(&clip, &kf, &mut pose, clip.stop_time);
    let mut by_idx = HashMap::new();
    let mut by_name = HashMap::new();
    recompute_bone_world_maps_with_pose(skel, &pose, &mut by_idx, &mut by_name);
    let marker = NiTransform::from_euler_xyz(marker_pos, Vec3::new(0.0, 0.0, marker_rotz), 1.0)
        .to_mat4();
    by_name
        .into_iter()
        .map(|(name, m)| (name, marker * m))
        .collect()
}

fn pos(m: &Mat4) -> Vec3 {
    m.w_axis.truncate()
}

/// モデル正面 (+Y 軸) のワールド方向 (XY 成分)。
fn facing(m: &Mat4) -> glam::Vec2 {
    let y = m.y_axis.truncate();
    glam::Vec2::new(y.x, y.y)
}

fn assert_xy(actual: Vec3, expected: glam::Vec2, tol: f32, what: &str) {
    let d = (glam::Vec2::new(actual.x, actual.y) - expected).length();
    assert!(
        d < tol,
        "{}: ワールド XY {:?} が正典 {:?} と {} 以内で一致すること (差 {})",
        what,
        actual,
        expected,
        tol,
        d
    );
}

#[test]
fn dad_section0_endpoint_lands_at_bedside_facing_baby() {
    let Some(mut vfs) = load_vfs() else { return };
    let skel = read_nif(&mut vfs, SKELETON);
    // CG00DadStartMarker 0x0003A17B: (-5360.4, -7332.1, 7542.5) rotz 6.19592
    let world = fk_at_clip_end(
        &mut vfs,
        &skel,
        "meshes\\characters\\_male\\idleanims\\cg00dadsection00.kf",
        Vec3::new(-5360.4, -7332.1, 7542.5),
        6.19592,
    );
    let root = pos(world.get("Bip01 NonAccum").expect("NonAccum ボーン"));
    assert_xy(root, glam::Vec2::new(-5274.0, -7216.0), 4.0, "父 Section0 終端");
    let pelvis = world.get("Bip01 Pelvis").expect("Pelvis ボーン");
    let f = facing(pelvis);
    let expected = glam::Vec2::new(-0.09, 1.00);
    assert!(
        (f - expected).length() < 0.08,
        "父 Section0 終端の向き {:?} が赤ん坊方向 {:?} と一致すること",
        f,
        expected
    );
}

#[test]
fn mom_section0_body_axis_lies_on_gurney_face_up() {
    let Some(mut vfs) = load_vfs() else { return };
    let skel = read_nif(&mut vfs, SKELETON);
    // CG00MomStartMarker 0x0006A810: (-5220.8, -7153.0, 7542.5) rotz 3.13365
    let world = fk_at_clip_end(
        &mut vfs,
        &skel,
        "meshes\\characters\\_male\\idleanims\\cg00momsection00.kf",
        Vec3::new(-5220.8, -7153.0, 7542.5),
        3.13365,
    );
    let head = pos(world.get("Bip01 Head").expect("Head ボーン"));
    assert_xy(head, glam::Vec2::new(-5222.0, -7113.0), 4.0, "母 Section0 頭");
    assert!(
        (head.z - 7643.0).abs() < 5.0,
        "母の頭の高さ {} が実測 7643 と一致すること",
        head.z
    );
    let l_foot = pos(world.get("Bip01 L Foot").expect("L Foot ボーン"));
    let r_foot = pos(world.get("Bip01 R Foot").expect("R Foot ボーン"));
    // STEP17H §2.2 の実測は左足 (-5199, -7208)。両足は台の上で
    // 左右に開いており (右足は (-5245, -7205))、中点は体軸上にある。
    assert_xy(l_foot, glam::Vec2::new(-5199.0, -7208.0), 4.0, "母 Section0 左足");
    assert_xy(r_foot, glam::Vec2::new(-5245.0, -7205.0), 5.0, "母 Section0 右足");
    let feet = (l_foot + r_foot) * 0.5;
    // 体軸 (頭->足) が分娩台中心 (-5220.8, -7179.4) の近くを通ること
    let axis = glam::Vec2::new(feet.x - head.x, feet.y - head.y);
    let to_center = glam::Vec2::new(-5220.8 - head.x, -7179.4 - head.y);
    let cross = (axis.x * to_center.y - axis.y * to_center.x).abs() / axis.length();
    assert!(
        cross < 16.0,
        "母の体軸と分娩台中心の距離 {} が小さいこと",
        cross
    );
    // 骨盤は台の高さ (マーカー + 79.08)、頭は骨盤より約 21 高い (半坐位)
    let pelvis = pos(world.get("Bip01 Pelvis").expect("Pelvis ボーン"));
    assert!(
        (pelvis.z - (7542.5 + 79.08)).abs() < 4.0,
        "母の骨盤高 {} が台上 (7621.6) と一致すること",
        pelvis.z
    );
    assert!(
        head.z - pelvis.z > 10.0,
        "母の頭が骨盤より高いこと (頭 {} vs 骨盤 {})",
        head.z,
        pelvis.z
    );
}

#[test]
fn drli_section0_faces_the_baby() {
    let Some(mut vfs) = load_vfs() else { return };
    let skel = read_nif(&mut vfs, SKELETON);
    // CG00DoctorLiStartMarker 0x000290A4: (-5286.8, -7202.2, 7542.5) rotz 0.20673
    let world = fk_at_clip_end(
        &mut vfs,
        &skel,
        "meshes\\characters\\_male\\idleanims\\cg00drlisection00.kf",
        Vec3::new(-5286.8, -7202.2, 7542.5),
        0.20673,
    );
    let pelvis = world.get("Bip01 Pelvis").expect("Pelvis ボーン");
    let f = facing(pelvis);
    // マーカー facing = (sin 0.20673, cos 0.20673) は赤ん坊への方向
    // (0.197, 0.980) とほぼ完全一致する (STEP17H §1.2 実測)
    let expected = glam::Vec2::new(0.205, 0.979);
    assert!(
        (f - expected).length() < 0.08,
        "Dr. Li の向き {:?} が赤ん坊方向 {:?} と一致すること",
        f,
        expected
    );
}
