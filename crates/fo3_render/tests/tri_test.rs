//! .tri (FRTRI003) パーサ/評価器のテスト。
//!
//! 前半は合成データ、後半は実データ (Phase 12-C レーンが Meshes BSA から
//! 抽出した頭部パーツ .tri、`~/workspace/openfallout3/p12-3-scratch/tri/`)
//! による検証。実データが無い環境では後半はスキップする。
//! 原典根拠: TriLoader `FUN_00be34c0`、チャンネル名テーブルは exe
//! @0xF65AA0 (音素) / @0xF65A58 (モディファイア) / @0xF65A1C (表情)。

use fo3_render::lip::LipFrame;
use fo3_render::tri::{
    evaluate_tri_positions, parse_tri_model, FaceMorphWeights, TriModel, MODIFIER_CHANNEL_NAMES,
    PHONEME_MORPH_NAMES,
};

fn build_tri() -> Vec<u8> {
    // コア 3 頂点 + 代替 1 頂点 (モディファイア BlinkLeft が頂点 0 を指す)
    let mut b = Vec::new();
    b.extend_from_slice(b"FRTRI003");
    let hdr: [u32; 10] = [3, 1, 0, 0, 0, 3, 1, 1, 1, 1];
    for v in hdr {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&[0u8; 16]);
    // 頂点: コア (0,0,0) (1,0,0) (0,1,0)、代替 (0,-0.5,0)
    for v in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -0.5, 0.0]] {
        for c in v {
            b.extend_from_slice(&c.to_le_bytes());
        }
    }
    // 三角形
    for i in [0u32, 1, 2] {
        b.extend_from_slice(&i.to_le_bytes());
    }
    // テクスチャ: textures=3 → UV 3 件 + textureTriangles 1 件
    for _ in 0..3 {
        b.extend_from_slice(&0.5f32.to_le_bytes());
        b.extend_from_slice(&0.25f32.to_le_bytes());
    }
    for i in [0u32, 1, 2] {
        b.extend_from_slice(&i.to_le_bytes());
    }
    // モーフ "Aah": name (len 4 = "Aah\0"), scale 0.5, deltas i16
    b.extend_from_slice(&4u32.to_le_bytes());
    b.extend_from_slice(b"Aah\0");
    b.extend_from_slice(&0.5f32.to_le_bytes());
    for d in [[2i16, 0, 0], [0, 2, 0], [0, 0, 2]] {
        for c in d {
            b.extend_from_slice(&c.to_le_bytes());
        }
    }
    // モディファイア "BlinkLeft": len 10, count 1, index 0
    b.extend_from_slice(&10u32.to_le_bytes());
    b.extend_from_slice(b"BlinkLeft\0");
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b
}

#[test]
fn parse_and_evaluate_synthetic() {
    let bytes = build_tri();
    let model = parse_tri_model(&bytes).expect("parse synthetic tri");
    assert_eq!(model.core_count, 3);
    assert_eq!(model.vertex_total(), 4);
    assert_eq!(model.morphs.len(), 1);
    assert_eq!(model.morphs[0].name, "Aah");
    assert_eq!(model.morphs[0].deltas[0], [1.0, 0.0, 0.0]);
    assert_eq!(model.modifiers.len(), 1);
    assert_eq!(model.modifiers[0].extra_offset, 3);

    let mut weights = FaceMorphWeights::default();
    weights.phonemes[0] = 1.0; // Aah
    weights.modifiers[0] = 1.0; // BlinkLeft
    let out = evaluate_tri_positions(&model, &model.vertices, &weights);
    // コア 0: (0,0,0) + Aah delta (1,0,0)
    assert_eq!(out[0], [1.0, 0.0, 0.0]);
    // 代替 3: コア 0 の評価結果 + 1.0 × (格納代替 − 格納コア) = (1,-0.5,0)
    assert_eq!(out[3], [1.0, -0.5, 0.0]);

    // 重み 0 では代替頂点はコア評価結果 (= コア位置) へ寄る
    let rest = evaluate_tri_positions(&model, &model.vertices, &FaceMorphWeights::default());
    assert_eq!(rest[0], [0.0, 0.0, 0.0]);
    assert_eq!(rest[3], [0.0, 0.0, 0.0]);
}

#[test]
fn rejects_bad_magic_and_modifier_total_mismatch() {
    let mut bad = build_tri();
    bad[0] = b'X';
    assert!(parse_tri_model(&bad).is_err());
    let mut bad2 = build_tri();
    // extraVertices を 2 に書き換えると合計検査で落ちる
    bad2[8 + 36..8 + 40].copy_from_slice(&2u32.to_le_bytes());
    assert!(parse_tri_model(&bad2).is_err());
}

#[test]
fn lip_frame_weights_mapping() {
    let mut frame = LipFrame::ZERO;
    frame.phonemes[3] = 0.7;
    frame.generic[14] = 0.25;
    let w = FaceMorphWeights::from_lip_frame(&frame);
    assert_eq!(w.phonemes[3], 0.7);
    assert_eq!(w.modifiers[14], 0.25);
    assert_eq!(PHONEME_MORPH_NAMES[3], "ChJSh");
    assert_eq!(MODIFIER_CHANNEL_NAMES[14], "HeadPitch");
}

// ---- 実データ (抽出済み .tri) ----

const TRI_DIR: &str = "/home/hatch/workspace/openfallout3/p12-3-scratch/tri";

fn load_real(name: &str) -> Option<TriModel> {
    let path = format!("{TRI_DIR}/{name}");
    let bytes = std::fs::read(&path).ok()?;
    Some(parse_tri_model(&bytes).unwrap_or_else(|e| panic!("{name} のパースに失敗: {e}")))
}

#[test]
fn real_head_tri_parses_and_resolves_all_phonemes() {
    let Some(head) = load_real("meshes_characters_head_headhuman.tri") else {
        return; // 実データ抽出が無い環境ではスキップ
    };
    // 実測 (2026-12-15): コア 1211 + 代替 238、モーフ 38、モディファイア 8
    assert_eq!(head.core_count, 1211);
    assert_eq!(head.vertex_total(), 1449);
    assert_eq!(head.morphs.len(), 38);
    assert_eq!(head.modifiers.len(), 8);
    // 音素 16 チャンネル全てがモーフ名で解決できる (Eee は Ee エイリアス)
    for name in PHONEME_MORPH_NAMES {
        assert!(head.morph_index(name).is_some(), "音素モーフ {name} が解決できない");
    }
    // 眉はモーフ、瞬き/視線/スクイントはモディファイアとして存在する
    assert!(head.morph_index("BrowDownLeft").is_some());
    assert!(head.modifier_index("BlinkLeft").is_some());
    assert!(head.modifier_index("LookUp").is_some());
}

#[test]
fn real_head_tri_evaluation_rest_and_blink() {
    let Some(head) = load_real("meshes_characters_head_headhuman.tri") else {
        return;
    };
    // 重み 0: コアは格納位置そのまま、代替は対応コアへ一致する
    let rest = evaluate_tri_positions(&head, &head.vertices, &FaceMorphWeights::default());
    for v in 0..head.core_count {
        assert_eq!(rest[v], head.vertices[v]);
    }
    let blink = &head.modifiers[head.modifier_index("BlinkLeft").unwrap()];
    for (k, &c) in blink.core_indices.iter().enumerate() {
        assert_eq!(rest[blink.extra_offset + k], rest[c as usize]);
    }
    // BlinkLeft = 1: 代替頂点は格納オフセット分だけコアからずれる。
    // 実測した格納オフセットの平均ノルムは 0.491 (≈0.5、蓋の沈下量)。
    let mut w = FaceMorphWeights::default();
    w.modifiers[0] = 1.0; // BlinkLeft
    let out = evaluate_tri_positions(&head, &head.vertices, &w);
    let mut sum = 0.0f32;
    for (k, &c) in blink.core_indices.iter().enumerate() {
        let e = blink.extra_offset + k;
        let c = c as usize;
        for axis in 0..3 {
            let expect = out[c][axis] + (head.vertices[e][axis] - head.vertices[c][axis]);
            assert!((out[e][axis] - expect).abs() < 1e-6);
        }
        let d = (0..3).map(|a| (head.vertices[e][a] - head.vertices[c][a]).powi(2)).sum::<f32>();
        sum += d.sqrt();
    }
    let mean = sum / blink.core_indices.len() as f32;
    assert!((0.3..0.7).contains(&mean), "BlinkLeft 平均オフセット {mean} が実測範囲外");
}

#[test]
fn real_head_tri_aah_moves_vertices() {
    let Some(head) = load_real("meshes_characters_head_headhuman.tri") else {
        return;
    };
    let mut w = FaceMorphWeights::default();
    w.phonemes[0] = 1.0; // Aah
    let out = evaluate_tri_positions(&head, &head.vertices, &w);
    let moved = (0..head.core_count).filter(|&v| out[v] != head.vertices[v]).count();
    assert!(moved > 0, "Aah 重みで動くコア頂点が無い");
    // 口パーツ側: Aah モーフは存在するがデルタは全ゼロ (実測 — 口腔パーツは
    // Aah では動かず、BigAah/W で動くのが実データの姿)。
    let Some(mouth) = load_real("meshes_characters_head_mouthhuman.tri") else {
        return;
    };
    assert_eq!(mouth.morphs.len(), 5);
    let aah = &mouth.morphs[mouth.morph_index("Aah").unwrap()];
    assert!(aah.deltas.iter().all(|d| *d == [0.0, 0.0, 0.0]));
    let mut w2 = FaceMorphWeights::default();
    w2.phonemes[1] = 1.0; // BigAah
    let out_m = evaluate_tri_positions(&mouth, &mouth.vertices, &w2);
    assert!((0..mouth.core_count).any(|v| out_m[v] != mouth.vertices[v]));
}

#[test]
fn real_eye_tri_look_modifiers() {
    let Some(eye) = load_real("meshes_characters_head_eyelefthuman.tri") else {
        return;
    };
    assert_eq!(eye.core_count, 49);
    assert_eq!(eye.morphs.len(), 0);
    assert_eq!(eye.modifiers.len(), 4);
    let mut w = FaceMorphWeights::default();
    w.modifiers[11] = 1.0; // LookUp
    let out = evaluate_tri_positions(&eye, &eye.vertices, &w);
    let look = &eye.modifiers[eye.modifier_index("LookUp").unwrap()];
    // 全代替頂点が格納オフセット分ずれる (実測平均ノルム 0.215)
    for (k, &c) in look.core_indices.iter().enumerate() {
        let e = look.extra_offset + k;
        assert_ne!(out[e], out[c as usize], "LookUp で動かない代替頂点がある");
    }
}
