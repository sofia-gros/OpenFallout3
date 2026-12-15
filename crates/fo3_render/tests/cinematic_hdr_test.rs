//! シネマティック項 (彩度・明度・コントラスト) が HDR 空間で
//! トーンマップ前に適用されることの回帰テスト (Step 18D)。
//!
//! 正典 (実シェーダパッケージ shaderpackage002.sdp の命令列から確定):
//! - ISHDRBLENDINSHADERCIN.pso: Cinematic float4 は c19 (Tint c20、
//!   Fade c22)。ブルーム加算後の HDR 値に対し、まず NTSC 輝度
//!   (def c3 = 0.299/0.587/0.114) と Cinematic.x で lerp し (彩度)、
//!   続いて Cz·(Cw·c − Cy) + Cy の変換を行う (明度/コントラスト)。
//! - ISCinematic.pso (LDR パス、Cinematic は c0) も同一構造。
//! つまり原典のシネマティック項は HDR ブレンドパスの中で HDR 値に
//! 掛かる。本作の旧合成はトーンマップ後の LDR で明度 ×1.5 を掛けて
//! おり、Reinhard 通過後に 0.667 を超えた画素が全て 1.0 に潰れた
//! (出産シーン白飛ばし: 実測 p95 = 1.000、6.8% が 240 超)。
//!
//! ピボット Cy = 0.5 はシーム S18D-1 (供給源は未同定)。本テストの
//! レコードはコントラスト 1.0 であり、その場合 Cy は結果に影響
//! しないため、シームは本テストの判定に干渉しない。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::{ImageSpaceState, PostParams};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

/// post.rs COMPOSITE_FS の現行数式の CPU 再現 (Step 18D 以降:
/// シネマティック項は HDR 空間でトーンマップ前。ブルーム加算は
/// 基礎 IMGS のブルーム閾値 3.0 に対し対象入力が最大 1.05 のため
/// 寄与せず省略する)。
fn composite_new(scene: [f32; 3], p: &PostParams) -> [f32; 3] {
    let mut c = scene;
    for i in 0..3 {
        c[i] *= p.exposure;
    }
    let luma = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
    for i in 0..3 {
        c[i] = luma + (c[i] - luma) * p.saturation;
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
        c[i] = c[i] + (p.tint[i] - c[i]) * p.tint[3].clamp(0.0, 1.0);
    }
    for i in 0..3 {
        c[i] = c[i] + (p.fade[i] - c[i]) * p.fade[3].clamp(0.0, 1.0);
    }
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)]
}

/// Step 18D 以前の合成数式の CPU 再現 (トーンマップ後に LDR で
/// 明度 → コントラスト → 彩度 (Rec.709 輝度))。白飛ばしの発生源
/// であり、対照としてのみ用いる。
fn composite_old(scene: [f32; 3], p: &PostParams) -> [f32; 3] {
    let mut c = scene;
    for i in 0..3 {
        c[i] *= p.exposure;
    }
    let w = p.white;
    for i in 0..3 {
        c[i] = c[i] * (1.0 + c[i] / (w * w)) / (1.0 + c[i]);
    }
    for i in 0..3 {
        c[i] *= p.brightness;
    }
    for i in 0..3 {
        c[i] = (c[i] - 0.5) * p.contrast + 0.5;
    }
    let luma = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    for i in 0..3 {
        c[i] = luma + (c[i] - luma) * p.saturation;
    }
    for i in 0..3 {
        c[i] = c[i] + (p.tint[i] - c[i]) * p.tint[3].clamp(0.0, 1.0);
    }
    for i in 0..3 {
        c[i] = c[i] + (p.fade[i] - c[i]) * p.fade[3].clamp(0.0, 1.0);
    }
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)]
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
fn cinematic_math_matches_hand_computed_hdr_result() {
    // VaultImageSpace01 のシネマティック項と同値のパラメータを
    // 直接構成する (彩度 2.0 / 明度 1.5 / コントラスト 1.0 /
    // ホワイト 1.6、露出 1.0、tint・fade は無効)。
    let p = PostParams {
        saturation: 2.0,
        brightness: 1.5,
        contrast: 1.0,
        white: 1.6,
        ..Default::default()
    };
    let input = [0.5f32, 0.3, 0.1];

    // 手計算 (実シェーダの命令列どおり):
    // 輝度 = 0.299*0.5 + 0.587*0.3 + 0.114*0.1 = 0.337
    let luma = 0.337f32;
    // 彩度 lerp: c = 輝度 + (c − 輝度) * 2.0
    let sat = [
        luma + (input[0] - luma) * 2.0, // 0.663
        luma + (input[1] - luma) * 2.0, // 0.263
        luma + (input[2] - luma) * 2.0, // -0.137
    ];
    // 明度/コントラスト: Cz·(Cw·c − Cy) + Cy、Cw=1.5, Cz=1.0, Cy=0.5
    // → (c*1.5 − 0.5)*1.0 + 0.5 = c*1.5
    let bc = [sat[0] * 1.5, sat[1] * 1.5, sat[2] * 1.5]; // 0.9945, 0.3945, -0.2055
    // 負値は 0 に揃えてから Reinhard (w = 1.6): c*(1 + c/2.56)/(1 + c)
    let w2 = 1.6f32 * 1.6;
    let expected = [
        (bc[0].max(0.0)) * (1.0 + bc[0].max(0.0) / w2) / (1.0 + bc[0].max(0.0)),
        (bc[1].max(0.0)) * (1.0 + bc[1].max(0.0) / w2) / (1.0 + bc[1].max(0.0)),
        0.0,
    ];
    // expected ≈ (0.69232, 0.32649, 0.0)

    let out = composite_new(input, &p);
    for i in 0..3 {
        assert!(
            (out[i] - expected[i]).abs() < 1e-4,
            "HDR 空間シネマティックの手計算一致 (ch {}): {} vs {}",
            i,
            out[i],
            expected[i]
        );
    }
    // 旧数式 (LDR 適用) では同じ入力が別の値になり、本テストが
    // 適用空間の違いを検出できることの確認。
    let old = composite_old(input, &p);
    assert!(
        (old[0] - out[0]).abs() > 0.05,
        "新旧で結果が分かれること: new {:?} vs old {:?}",
        out,
        old
    );
}

#[test]
fn bright_frame_no_longer_clips_with_vault_imagespace01() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    // Vault101d の XCIM が指す実レコード VaultImageSpace01
    let imgs = master
        .imgs_map
        .get(&FormId(0x00014B9F))
        .expect("VaultImageSpace01 が存在すること")
        .clone();
    assert_eq!(imgs.edid, "VaultImageSpace01");

    let mut st = ImageSpaceState::new();
    st.base = Some(imgs);
    // 露出は初期値 1.0 のまま (決定的条件)。tint / fade はシネマ
    // ティック項の検証対象ではないため無効化して分離する。
    let mut p = st.evaluate();
    assert!((p.saturation - 2.0).abs() < 1e-6, "彩度: {}", p.saturation);
    assert!((p.brightness - 1.5).abs() < 1e-6, "明度: {}", p.brightness);
    assert!((p.contrast - 1.0).abs() < 1e-6, "コントラスト: {}", p.contrast);
    assert!((p.white - 1.6).abs() < 1e-6, "ホワイト: {}", p.white);
    p.tint = [0.0, 0.0, 0.0, 0.0];
    p.fade = [0.0, 0.0, 0.0, 0.0];

    // 明るい室内を模した HDR グレーフレーム (1000 画素、低輝度側に
    // 密度が寄る分布で最大 1.05)。
    let n = 1000usize;
    let mut old_lin: Vec<f32> = Vec::with_capacity(n);
    let mut new_lin: Vec<f32> = Vec::with_capacity(n);
    let mut old_enc: Vec<f32> = Vec::with_capacity(n);
    let mut new_enc: Vec<f32> = Vec::with_capacity(n);
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32;
        let v = 0.55 + 0.5 * u * u * u;
        let px = [v, v, v];
        let o = composite_old(px, &p)[0];
        let w = composite_new(px, &p)[0];
        old_lin.push(o);
        new_lin.push(w);
        old_enc.push(srgb_encode(o));
        new_enc.push(srgb_encode(w));
    }
    // クリップ率は線形出力で数える (sRGB エンコード後の 1.0 は
    // f32 丸めで 0.99999994 になり、>= 1.0 では数えられないため)。
    let profile = |lin: &Vec<f32>, enc: &mut Vec<f32>| -> (f32, f32, f32) {
        enc.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p95 = enc[((n as f32 * 0.95) as usize).min(n - 1)];
        let clipped = lin.iter().filter(|&&x| x >= 1.0).count() as f32 / n as f32;
        let over240 = enc.iter().filter(|&&x| x > 240.0 / 255.0).count() as f32 / n as f32;
        (p95, clipped, over240)
    };
    let (old_p95, old_clip, old_240) = profile(&old_lin, &mut old_enc);
    let (new_p95, new_clip, new_240) = profile(&new_lin, &mut new_enc);

    // 旧数式は実測された欠陥の署名 (p95 = 1.000 のクリップ plateau)
    // をこのフレームで再現する。
    assert!(
        (old_p95 - 1.0).abs() < 1e-6,
        "旧数式の p95 が 1.000 に張り付くこと: {}",
        old_p95
    );
    assert!(old_clip > 0.05, "旧数式のクリップ率: {}", old_clip);
    // 新数式では同じフレームが 1.0 に到達せず、240 超の割合も減る。
    assert_eq!(new_clip, 0.0, "新数式でクリップする画素が無いこと");
    assert!(new_p95 < 1.0, "新数式の p95: {}", new_p95);
    assert!(
        new_240 < old_240,
        "240 超の割合が減ること: new {} vs old {}",
        new_240,
        old_240
    );
}
