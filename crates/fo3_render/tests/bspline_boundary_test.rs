//! S17-7 の回帰テスト: NiBSplineCompTransformInterpolator の
//! サンプリングが t == start_time ちょうどで曲線値ではなく
//! translation_offset の 3 成分複製を返していた境界欠陥。
//!
//! 原因: CubicSplineBasis の前回時刻キャッシュ初期値が 0.0 で、
//! 生成直後の最初の評価が正規化時刻 0.0 のときに「計算済み」と
//! 誤判定され、未計算の重み (全て 0) が返っていた。重み 0 の
//! 合成は復元式 (値 x half_range + offset) で offset そのものに
//! なる。実測 (cg00playersection01.kf の Camera1st チャンネル):
//! 修正前は t=0 で (-18.624554, -18.624554, -18.624554)
//! (= translation_offset の複製)、t=0.001 では正規の曲線値
//! (2.0996, -3.4943, -38.8743) だった。
//!
//! 実 BSA が無い環境ではスキップする。

use std::io::Cursor;

use fo3_bsa::BsaArchive;
use fo3_nif::NifFile;
use fo3_render::animation::AnimationClip;
use fo3_vfs::VfsManager;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

fn load_section01() -> Option<(NifFile, AnimationClip)> {
    let path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !std::path::Path::new(&path).exists() {
        eprintln!("Meshes BSA が無いためスキップ: {}", path);
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(&path).expect("open bsa"));
    let bytes = vfs
        .read("meshes\\characters\\_male\\idleanims\\cg00playersection01.kf")
        .expect("出生 KF が読めること");
    let kf = NifFile::read(&mut Cursor::new(bytes)).expect("KF パース");
    let clip = AnimationClip::from_kf(&kf).expect("クリップ構築");
    Some((kf, clip))
}

#[test]
fn bspline_sample_at_start_time_equals_curve_start_value() {
    let Some((kf, clip)) = load_section01() else { return };
    assert_eq!(clip.start_time, 0.0, "本 KF の開始時刻は 0.0");
    let at_start = clip
        .sample_bone_transform("Camera1st", clip.start_time, &kf)
        .and_then(|o| o.translation)
        .expect("開始時刻のサンプルが取れること");
    let just_after = clip
        .sample_bone_transform("Camera1st", clip.start_time + 0.001, &kf)
        .and_then(|o| o.translation)
        .expect("開始直後のサンプルが取れること");

    // 境界値は曲線の開始値そのもの (t->start の極限) でなければ
    // ならない。修正前は offset 複製 (-18.624554 x3) が返り、
    // 開始直後と 20 以上ずれた。
    let d = (at_start - just_after).length();
    assert!(
        d < 0.005,
        "t == start_time のサンプルが曲線開始値と一致すること: {:?} vs {:?} (差 {})",
        at_start, just_after, d
    );
    // 実測の曲線開始値 (STEP17F / 本テスト導入時の実測):
    // (2.0996, -3.4943, -38.8743)。offset 複製とは全成分が異なる。
    assert!(
        (at_start.x - 2.0996).abs() < 0.01
            && (at_start.y - (-3.4943)).abs() < 0.01
            && (at_start.z - (-38.8743)).abs() < 0.01,
        "開始値は実測の曲線値であること: {:?}",
        at_start
    );
}
