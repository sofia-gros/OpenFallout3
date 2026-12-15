//! 顔モーフ幾何適用 (Step 18 / S18-LIP-GEOM) の回帰テスト。
//!
//! 実データ (`~/workspace/openfallout3/game-data/Fallout - Meshes.bsa`)
//! で NIF ↔ TRI の恒等対応センサスと、`evaluate_face_core_positions`
//! の評価意味論を検証する。BSA が無い環境では実データ部はスキップする。
//! 検証内容:
//! - 頭部 (headhuman): NIF 頂点数 == TRI コア数 (1211)、三角形リスト一致
//! - 目 (eyelefthuman): NIF 頂点数 == TRI コア数 (49)、格納位置が一致
//! - BlinkLeft 重み 1.0: グループのコア頂点だけが格納オフセット分移動し、
//!   `evaluate_tri_positions` の代替スロット値と一致する
//! - 重み 0: バインドポーズと完全一致する
//! - 音素モーフ (Aah): コア頂点へデルタがそのまま加算される
//! - `skinned_with_positions`: 頂点写像経由で位置だけが差し替わる

use std::io::Cursor;

use fo3_bsa::BsaArchive;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::face_binding::{evaluate_face_core_positions, skinned_with_positions};
use fo3_render::tri::{evaluate_tri_positions, parse_tri_model, FaceMorphWeights, TriModel};
use fo3_render::vertex::SkinnedVertex;
use fo3_vfs::VfsManager;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

fn vfs_meshes() -> Option<VfsManager> {
    let path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !std::path::Path::new(&path).exists() {
        return None;
    }
    let bsa = BsaArchive::open(&path).unwrap_or_else(|e| panic!("open {}: {:?}", path, e));
    let mut vfs = VfsManager::new();
    vfs.add_bsa(bsa);
    Some(vfs)
}

/// BSA 内パスを末尾一致で探す (区切り表記の揺れを避けるため)。
fn find_path(vfs: &VfsManager, suffix: &str) -> Option<String> {
    let suffix_l = suffix.to_ascii_lowercase();
    vfs.all_file_paths()
        .into_iter()
        .find(|p| p.to_ascii_lowercase().ends_with(&suffix_l))
}

fn load_nif(vfs: &mut VfsManager, suffix: &str) -> Option<(String, NifFile)> {
    let path = find_path(vfs, suffix)?;
    let bytes = vfs.read(&path).ok()?;
    let nif = NifFile::read(&mut Cursor::new(bytes)).ok()?;
    Some((path, nif))
}

fn load_tri_for(vfs: &mut VfsManager, nif_path: &str) -> Option<TriModel> {
    let tri_path = format!("{}tri", &nif_path[..nif_path.len() - 3]);
    let bytes = vfs.read(&tri_path).ok()?;
    parse_tri_model(&bytes).ok()
}

/// NIF 内の最初の NiTriShapeData の頂点位置と三角形を返す。
fn first_shape_geometry(nif: &NifFile) -> Option<(Vec<[f32; 3]>, Vec<[u32; 3]>)> {
    for block in &nif.blocks {
        if let NifBlock::NiTriShapeData(data) = block {
            let verts = data
                .common
                .vertices
                .iter()
                .map(|v| [v.x, v.y, v.z])
                .collect();
            let tris = data
                .triangles
                .iter()
                .map(|t| [t.v1 as u32, t.v2 as u32, t.v3 as u32])
                .collect();
            return Some((verts, tris));
        }
    }
    None
}

/// NIF 内の最初の NiTriStripsData の頂点位置を返す。
fn first_strips_vertices(nif: &NifFile) -> Option<Vec<[f32; 3]>> {
    for block in &nif.blocks {
        if let NifBlock::NiTriStripsData(data) = block {
            return Some(
                data.common
                    .vertices
                    .iter()
                    .map(|v| [v.x, v.y, v.z])
                    .collect(),
            );
        }
    }
    None
}

#[test]
fn census_head_nif_tri_identity_mapping() {
    let Some(mut vfs) = vfs_meshes() else {
        return; // 実データが無い環境ではスキップ
    };
    let Some((path, nif)) = load_nif(&mut vfs, "head\\headhuman.nif") else {
        panic!("headhuman.nif が BSA に無い");
    };
    let tri = load_tri_for(&mut vfs, &path).expect("headhuman.tri が読める");
    let (verts, tris) = first_shape_geometry(&nif).expect("頭部 NiTriShapeData がある");

    // 実測センサス (2026-12-15): NIF 1211 頂点 == TRI コア 1211。
    assert_eq!(verts.len(), 1211);
    assert_eq!(tri.core_count, verts.len());
    // 三角形リストは本数・並び順とも完全一致する。
    assert_eq!(tris.len(), tri.triangles.len());
    assert_eq!(tris, tri.triangles);
    // 全インデックスがコア範囲内 (代替頂点は NIF 側に現れない)。
    let max_idx = tris.iter().flatten().max().copied().unwrap_or(0) as usize;
    assert!(max_idx < tri.core_count);
}

#[test]
fn census_eye_and_mouth_counts_match() {
    let Some(mut vfs) = vfs_meshes() else {
        return;
    };
    // 目 (eyelefthuman): NiTriStrips 49 頂点 == TRI コア 49、格納位置も一致。
    let (eye_path, eye_nif) =
        load_nif(&mut vfs, "head\\eyelefthuman.nif").expect("eyelefthuman.nif");
    let eye_tri = load_tri_for(&mut vfs, &eye_path).expect("eyelefthuman.tri");
    let eye_verts = first_strips_vertices(&eye_nif).expect("目 NiTriStripsData");
    assert_eq!(eye_verts.len(), 49);
    assert_eq!(eye_tri.core_count, eye_verts.len());
    for (i, v) in eye_verts.iter().enumerate() {
        for axis in 0..3 {
            assert!(
                (v[axis] - eye_tri.vertices[i][axis]).abs() <= 1e-5,
                "目頂点 {i} 軸 {axis} が TRI コアとずれる"
            );
        }
    }

    // 口 (mouthhuman): 頂点数 == TRI コア数。
    let (mouth_path, mouth_nif) =
        load_nif(&mut vfs, "head\\mouthhuman.nif").expect("mouthhuman.nif");
    let mouth_tri = load_tri_for(&mut vfs, &mouth_path).expect("mouthhuman.tri");
    let mouth_verts = first_strips_vertices(&mouth_nif).expect("口 NiTriStripsData");
    assert_eq!(mouth_verts.len(), mouth_tri.core_count);
}

#[test]
fn blink_left_moves_exactly_group_core_vertices() {
    let Some(mut vfs) = vfs_meshes() else {
        return;
    };
    let (path, _nif) = load_nif(&mut vfs, "head\\headhuman.nif").expect("headhuman.nif");
    let tri = load_tri_for(&mut vfs, &path).expect("headhuman.tri");
    let base: Vec<[f32; 3]> = tri.vertices[..tri.core_count].to_vec();

    let gi = tri.modifier_index("BlinkLeft").expect("BlinkLeft グループがある");
    let group = &tri.modifiers[gi];
    assert!(!group.core_indices.is_empty());
    let in_group: std::collections::HashSet<usize> =
        group.core_indices.iter().map(|&c| c as usize).collect();

    // 重み 1.0: グループ頂点は格納オフセット分だけ移動し、それ以外は不動。
    let mut weights = FaceMorphWeights::default();
    weights.modifiers[0] = 1.0; // MODIFIER_CHANNEL_NAMES[0] == "BlinkLeft"
    let out = evaluate_face_core_positions(&tri, &base, &weights);
    assert_eq!(out.len(), tri.core_count);
    for (k, &c) in group.core_indices.iter().enumerate() {
        let (e, c) = (group.extra_offset + k, c as usize);
        for axis in 0..3 {
            let expect = base[c][axis] + (tri.vertices[e][axis] - tri.vertices[c][axis]);
            assert!(
                (out[c][axis] - expect).abs() <= 1e-6,
                "BlinkLeft 頂点 {c} 軸 {axis}: {} != {expect}",
                out[c][axis]
            );
        }
    }
    for v in 0..tri.core_count {
        if !in_group.contains(&v) {
            assert_eq!(out[v], base[v], "グループ外頂点 {v} が動いた");
        }
    }

    // evaluate_tri_positions の代替スロット値と一致する (同一評価意味論)。
    let full = evaluate_tri_positions(&tri, &tri.vertices, &weights);
    for (k, &c) in group.core_indices.iter().enumerate() {
        let (e, c) = (group.extra_offset + k, c as usize);
        assert_eq!(out[c], full[e], "代替スロット {e} と コア {c} が不一致");
    }

    // 重み 0.5: オフセットの半分だけ移動する。
    let mut half = FaceMorphWeights::default();
    half.modifiers[0] = 0.5;
    let out_half = evaluate_face_core_positions(&tri, &base, &half);
    for (k, &c) in group.core_indices.iter().enumerate() {
        let (e, c) = (group.extra_offset + k, c as usize);
        for axis in 0..3 {
            let expect = base[c][axis] + 0.5 * (tri.vertices[e][axis] - tri.vertices[c][axis]);
            assert!((out_half[c][axis] - expect).abs() <= 1e-6);
        }
    }
}

#[test]
fn zero_weights_keep_bind_pose_exactly() {
    let Some(mut vfs) = vfs_meshes() else {
        return;
    };
    let (path, _nif) = load_nif(&mut vfs, "head\\headhuman.nif").expect("headhuman.nif");
    let tri = load_tri_for(&mut vfs, &path).expect("headhuman.tri");
    let base: Vec<[f32; 3]> = tri.vertices[..tri.core_count].to_vec();
    let out = evaluate_face_core_positions(&tri, &base, &FaceMorphWeights::default());
    assert_eq!(out, base);
    assert!(!fo3_render::face_binding::FaceMeshBinding::weights_active(
        &FaceMorphWeights::default()
    ));
}

#[test]
fn phoneme_morph_adds_deltas_to_core() {
    let Some(mut vfs) = vfs_meshes() else {
        return;
    };
    let (path, _nif) = load_nif(&mut vfs, "head\\headhuman.nif").expect("headhuman.nif");
    let tri = load_tri_for(&mut vfs, &path).expect("headhuman.tri");
    let base: Vec<[f32; 3]> = tri.vertices[..tri.core_count].to_vec();
    let mi = tri.morph_index("Aah").expect("Aah モーフがある");
    let mut weights = FaceMorphWeights::default();
    weights.phonemes[0] = 1.0; // PHONEME_MORPH_NAMES[0] == "Aah"
    let out = evaluate_face_core_positions(&tri, &base, &weights);
    for v in 0..tri.core_count {
        for axis in 0..3 {
            let expect = base[v][axis] + tri.morphs[mi].deltas[v][axis];
            assert!((out[v][axis] - expect).abs() <= 1e-6);
        }
    }
}

#[test]
fn skinned_upload_replaces_positions_through_map_only() {
    let Some(mut vfs) = vfs_meshes() else {
        return;
    };
    let (path, _nif) = load_nif(&mut vfs, "head\\headhuman.nif").expect("headhuman.nif");
    let tri = load_tri_for(&mut vfs, &path).expect("headhuman.tri");
    let core = tri.core_count;
    let base: Vec<[f32; 3]> = tri.vertices[..core].to_vec();

    // テンプレート: コア位置 + 識別用に法線へ index を埋める。
    // 写像は逆順にして、恒等でない写像でも正しく引けることを確かめる。
    let template: Vec<SkinnedVertex> = (0..core)
        .map(|i| SkinnedVertex {
            position: base[i],
            normal: [i as f32, 0.0, 0.0],
            uv: [0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
            tangent: [1.0, 0.0, 0.0],
            bitangent: [0.0, 1.0, 0.0],
            bone_indices: [0, 0, 0, 0],
            bone_weights: [1.0, 0.0, 0.0, 0.0],
        })
        .collect();
    let map: Vec<u32> = (0..core as u32).rev().collect();

    let mut weights = FaceMorphWeights::default();
    weights.modifiers[0] = 1.0; // BlinkLeft
    let evaluated = evaluate_face_core_positions(&tri, &base, &weights);
    let out = skinned_with_positions(&template, &map, &evaluated);
    assert_eq!(out.len(), core);
    for (j, v) in out.iter().enumerate() {
        assert_eq!(v.position, evaluated[map[j] as usize]);
        // 位置以外の属性はテンプレートのまま保持される。
        assert_eq!(v.normal, template[j].normal);
        assert_eq!(v.bone_weights, template[j].bone_weights);
    }
}
