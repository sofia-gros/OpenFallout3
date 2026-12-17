//! 映画 (Bink) 提示がセルのイメージスペースでグレーディングされない
//! ことの実データ回帰テスト (Step 18A 調査報告 §1a・§2、シーム A19)。
//!
//! 正典: 原典の映画提示はメインループ FUN_00872570 が BGSMoviePlayer で
//! 行う 2D 経路であり、現在のセルの TESImageSpace と結び付かない。
//! セルが存在しない局面での ImageSpaceManager のコンパイル済み既定
//! ブロック (DAT_011ff940) は tint 量 0.0 で、原典の既定提示では映画に
//! ベールは発生し得ない。
//!
//! 検証する不具合: 本作は映画フレームまで基礎 IMGS (NewGame では
//! Vault101d の XCIM = VaultImageSpace01) でグレーディングしていた。
//! 実機キャプチャの映画フレームには RGB (0.557, 0.635, 0.643) の固定
//! 平坦色が過半を占め、同レコードの旧 tint 数学 (トーンマップ後に
//! Tint.rgb へ混合) で 0.005 以内に再現される「ベール」になっていた。
//! 映画提示モード (PASSTHROUGH_FS) では入力がそのまま出ることと、
//! 通常モード (COMPOSITE_FS) では原典式グレード (HDR 空間の
//! 輝度×Tint.rgb ティント、S18D-2 是正後) が効いて暗部が暗いまま
//! 色味だけ乗ることの両面をここで固定する。旧床の再現は旧式が
//! 映画にまで適用されていた同定証拠として本文コメントに残す。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::{ImageSpaceState, PostParams};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

/// post.rs COMPOSITE_FS の数式の CPU 再現 (cg00_imagespace_test と同型。
/// ブルーム加算と全画面ブラーは対象入力では寄与しないため省略する:
/// 基礎 IMGS のブルーム閾値 3.0 に対し入力は最大 0.45)。
/// Step 18D 以降、シネマティック項は HDR 空間でトーンマップ前に
/// 適用される (彩度は NTSC 輝度 0.299/0.587/0.114 で lerp)。
/// ティントも 2026-12-17 の是正 (S18D-2 解消) で HDR 空間へ移り、
/// 目標は 輝度×Tint.rgb (輝度は彩度適用前の NTSC 輝度)、適用位置は
/// 彩度と明度/コントラスト変換の間 (ISHDRBLENDINSHADERCIN 手順 6)。
fn composite_game(scene: [f32; 3], p: &PostParams) -> [f32; 3] {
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

/// post.rs PASSTHROUGH_FS (映画提示モード) の CPU 再現。
/// グレーディングを一切行わず、クランプのみ。
fn composite_movie(scene: [f32; 3]) -> [f32; 3] {
    [
        scene[0].clamp(0.0, 1.0),
        scene[1].clamp(0.0, 1.0),
        scene[2].clamp(0.0, 1.0),
    ]
}

/// 線形 → sRGB エンコード (提示サーフェスのハードウェア変換の再現)。
fn srgb_encode(x: f32) -> f32 {
    if x <= 0.0031308 {
        12.92 * x
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

#[test]
fn movie_frames_bypass_the_cell_image_space_grade() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    // Vault101d (0x00028138) の XCIM が指す実レコード VaultImageSpace01
    let imgs = master
        .imgs_map
        .get(&FormId(0x00014B9F))
        .expect("VaultImageSpace01 が存在すること")
        .clone();
    assert_eq!(imgs.edid, "VaultImageSpace01");
    // Step 18A 報告で実測された tint (ベール床の発生源)
    let tint = imgs.tint();
    assert!((tint.0 - 0.41569).abs() < 1e-4, "tint r: {:?}", tint);
    assert!((tint.1 - 0.55686).abs() < 1e-4, "tint g: {:?}", tint);
    assert!((tint.2 - 0.56863).abs() < 1e-4, "tint b: {:?}", tint);
    assert!((tint.3 - 0.65).abs() < 1e-4, "tint amount: {:?}", tint);

    let mut st = ImageSpaceState::new();
    st.base = Some(imgs);
    // 露出は初期値 1.0 のまま (update を回さない決定的条件で固定する)
    let p = st.evaluate();

    // 暗い映画フレーム (線形 0.01): 実機キャプチャのベール床に対応する入力
    let dark = [0.01, 0.01, 0.01];
    let movie_out = composite_movie(dark);
    for i in 0..3 {
        assert!(
            (movie_out[i] - dark[i]).abs() < 1e-6,
            "映画モードでは入力がそのまま出ること: {:?}",
            movie_out
        );
    }
    let game_out = composite_game(dark, &p);
    // 通常モードのグレード (原典式ティント) では暗部は暗いままになり、
    // ティントの色味だけが乗る (目標 = 輝度×Tint.rgb のため)。
    // 旧実装 (トーンマップ後に Tint.rgb へ混合) では暗部が Tint 色の床
    // まで持ち上がり、その床の sRGB 値 (0.561, 0.640, 0.646) が実機
    // キャプチャの固定平坦色 (0.557, 0.635, 0.643) と 0.005 以内で
    // 一致したことが、映画まで旧グレードで描かれていた同定証拠だった
    // (Step 18A §2)。是正後はその床が現れないことをここで固定する。
    for i in 0..3 {
        assert!(
            game_out[i] < 0.05,
            "原典式では暗部が床まで持ち上がらないこと: {:?}",
            game_out
        );
    }
    assert!(
        game_out[2] > game_out[1] && game_out[1] > game_out[0],
        "ティントの色味 (b > g > r) が乗ること: {:?}",
        game_out
    );
    // 是正後の床色の実測固定値 (線形 → sRGB 提示の再現)。
    // 導出: 入力 0.01 → 輝度 0.01 → ティント目標 0.01×Tint.rgb を
    // 量 0.65 で混合 → 明度 1.5 / コントラスト 1.0 → Reinhard (白点
    // 1.6) → sRGB 符号化。
    let expected_floor = [0.0949, 0.1037, 0.1044];
    for i in 0..3 {
        let enc = srgb_encode(game_out[i]);
        assert!(
            (enc - expected_floor[i]).abs() < 0.01,
            "是正後の床色の sRGB 再現 (ch {}): {} vs 期待 {}",
            i,
            enc,
            expected_floor[i]
        );
    }
    // 旧床 (実機キャプチャの平坦色) とは大きく異なること (回帰防止)
    let measured_old_floor = [0.557, 0.635, 0.643];
    assert!(
        (srgb_encode(game_out[0]) - measured_old_floor[0]).abs() > 0.3,
        "旧ティント式の床に戻っていないこと: {:?}",
        game_out
    );

    // 色のある映画フレーム: 映画モードは色差をそのまま保ち、
    // 通常モードはグレードで大きく変質する
    let colored = [0.45, 0.35, 0.25];
    let movie_out = composite_movie(colored);
    for i in 0..3 {
        assert!(
            (movie_out[i] - colored[i]).abs() < 1e-6,
            "映画モードでは色が無変換であること: {:?}",
            movie_out
        );
    }
    assert!(movie_out[0] > movie_out[1] && movie_out[1] > movie_out[2]);
    let game_out = composite_game(colored, &p);
    let max_shift = (0..3)
        .map(|i| (game_out[i] - colored[i]).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_shift > 0.05,
        "通常モードではグレードが効くこと: {:?} vs 入力 {:?}",
        game_out,
        colored
    );
}
