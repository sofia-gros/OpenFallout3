//! CG00 出産シーンの imod 連鎖の実データ回帰テスト。
//!
//! 正典: Fallout3.esm の CG00 ステージ Result Script と IMAD 実レコード。
//! - ステージ 5: `imod CG00BlackScreenISFX` (12 秒: 黒 → 白フェード)
//! - ステージ 8 (約 12 秒後): `imod CG00BirthISFX` + `imod CG00BirthBaseISFX`
//!   (同スクリプトの `imod FadeInFromWhiteISFX` はコメントアウトされており
//!   原典では適用されない)
//!
//! 検証する不具合: ステージ 8 以降、画面が一様な白/灰色のまま固まった。
//! 原因は ImageSpaceState が IAD スロットの推測対応 (スロット番号 =
//! IMGS フィールド番号) で彩度・明度・コントラストを絶対値 0 に潰して
//! いたこと (実 IMAD は当該スロットが 0 トラック)。フェード完了後に
//! 通常のシーン表示へ戻ることをここで固定する。

use fo3_esm::{EsmMasterContext, EsmReader, ImadRecord};
use fo3_render::{ImageSpaceState, PostParams};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn get(master: &EsmMasterContext, name: &str) -> ImadRecord {
    let fid = master
        .imad_edid_map
        .get(&name.to_ascii_uppercase())
        .expect("edid が解決できること");
    master.imad_map.get(fid).expect("IMAD が存在すること").clone()
}

/// post.rs COMPOSITE_FS の数式の CPU 再現 (ブルーム加算と全画面ブラーの
/// 混合は、対象アサーションに影響しない範囲で省略する)。
/// Step 18D 以降、シネマティック項は HDR 空間でトーンマップ前に
/// 適用される (彩度は NTSC 輝度 0.299/0.587/0.114 で lerp)。
/// ティントも S18D-2 是正 (2026-12-17) で HDR 空間へ移り、目標は
/// 彩度適用前の輝度 × Tint.rgb、位置は彩度と明度/コントラストの間。
fn composite(scene: [f32; 3], p: &PostParams) -> [f32; 3] {
    let mut c = scene;
    for i in 0..3 {
        c[i] *= p.exposure;
    }
    let luma = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
    for i in 0..3 {
        c[i] = luma + (c[i] - luma) * p.saturation;
    }
    for i in 0..3 {
        let target = luma * p.tint[i];
        c[i] = c[i] + (target - c[i]) * p.tint[3].clamp(0.0, 1.0);
    }
    for i in 0..3 {
        c[i] = (c[i] * p.brightness - 0.5) * p.contrast + 0.5;
    }
    for i in 0..3 {
        c[i] = c[i].max(0.0);
    }
    let w = p.white;
    for i in 0..3 {
        c[i] = c[i] * (1.0 + c[i] / (w * w)) / (1.0 + c[i]);
    }
    for i in 0..3 {
        c[i] = c[i] + (p.fade[i] - c[i]) * p.fade[3].clamp(0.0, 1.0);
    }
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)]
}

#[test]
fn cg00_birth_scene_recovers_from_white_fade() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut st = ImageSpaceState::new();
    // ステージ 5: 黒画面 ISFX
    st.push_imad(get(&master, "CG00BlackScreenISFX"));

    st.update(4.0); // 黒画面の最中
    let p = st.evaluate();
    assert!((p.fade[3] - 1.0).abs() < 0.01, "黒フェード量 1: {:?}", p.fade);
    assert!(p.fade[0] < 0.01, "黒であること: {:?}", p.fade);

    st.update(7.0); // t=11: 黒→白フェードの終端付近
    let p = st.evaluate();
    assert!((p.fade[3] - 1.0).abs() < 0.01, "白フェード量 1: {:?}", p.fade);
    assert!(p.fade[0] > 0.99, "白であること: {:?}", p.fade);

    // ステージ 8 (t=12): 出産 ISFX 2 件を適用
    st.update(1.0);
    st.push_imad(get(&master, "CG00BirthISFX"));
    st.push_imad(get(&master, "CG00BirthBaseISFX"));

    st.update(10.0); // t=22: Birth の白フェード (約 7.7 秒) は完了している
    let p = st.evaluate();
    assert!(
        p.fade[3].abs() < 0.01,
        "フェードが完了して量 0 に戻ること: {:?}",
        p.fade
    );
    // 白固まりの回帰防止: グレード系が 0 に潰れず基礎値 (既定 1.0) を保つ
    assert_eq!(p.brightness, 1.0, "明度が 0 に潰れないこと");
    assert_eq!(p.contrast, 1.0, "コントラストが 0 に潰れないこと");
    assert_eq!(p.saturation, 1.0, "彩度が 0 に潰れないこと");
    // 合成後の色が一様グレーでなく、シーンの色差を保つこと
    let out = composite([0.45, 0.35, 0.25], &p);
    assert!(
        out[0] > out[1] && out[1] > out[2],
        "シーンの色差が保たれること (一様グレーでない): {:?}",
        out
    );

    st.update(38.0); // t=60: その後も固まらないこと
    let p = st.evaluate();
    assert!(p.fade[3].abs() < 0.01);
    assert_eq!(p.brightness, 1.0);
    assert_eq!(p.contrast, 1.0);
    assert_eq!(p.saturation, 1.0);
}
