//! # 顔モーフ適用バインディング (Step 18 / S18-LIP-GEOM)
//!
//! TRI モデル (FaceGen) をシーン側ジオメトリへ接続するための保持データと
//! 純粋評価関数群。供給側 (.lip → `FaceMorphWeights`) は
//! `fo3_engine::lipsync` が担い、本モジュールは「構築時に TRI とバインド
//! 位置を保持し、毎フレーム評価して頂点バッファへ再アップロードする」
//! 側を担う。
//!
//! ## NIF ↔ TRI 頂点対応 (Meshes BSA 実データセンサス、2026-12-15 実測)
//!
//! - 頭部 (NiTriShape、スキンあり): NIF 頂点数 == TRI コア頂点数
//!   (headhuman: 1211)、三角形リストは本数・並び順とも完全一致、
//!   インデックス最大値 < コア頂点数。すなわち NIF ジオメトリ頂点 i
//!   ↔ TRI コア頂点 i の恒等対応で、TRI 代替頂点は NIF 側に対応頂点を
//!   持たない (モディファイアのオフセット源としてのみ存在する)。
//! - 目・口・歯・舌 (NiTriStrips、剛体): NIF 頂点数 == TRI コア頂点数
//!   (目: 49、口: 27、歯: 14、舌: 27)。成人バリアントでは格納位置も
//!   TRI コアと ≤1e-5 で一致する。
//! - TRI の導出は NIF パスの拡張子差し替え ('%s.tri'、exe 文字列
//!   プール @0xDFBE4C.. にある導出規則のうち形状毎に確定した形)。
//!   頭部パーツ全バリアントと髭・眉の TRI が Meshes BSA に実在する
//!   (計 49 ファイル)。
//!
//! ## コア頂点への評価意味論
//!
//! `evaluate_tri_positions` (tri.rs) は代替頂点スロットへ
//! 「評価後コア + w·(格納代替 − 格納コア)」を書く。これは代替スロットが
//! 対応コア頂点の変位先そのものであることを意味する。レンダーメッシュは
//! コア頂点しか持たないため、本モジュールではコア頂点へ
//! `コア評価 + Σ_グループ w·(格納代替 − 格納コア)` と加算合成する。
//! 単一グループでは evaluate_tri_positions の代替スロット値と一致する。

use std::sync::Arc;

use crate::tri::{FaceMorphWeights, TriModel, MODIFIER_CHANNEL_NAMES, PHONEME_MORPH_NAMES, EXPRESSION_MORPH_NAMES};
use crate::vertex::{SkinnedVertex, Vertex};

/// 1 形状分の顔モーフ適用バインディング。
///
/// 構築時 (traversal) に生成され、`AnimatedSkinMesh` / `AnimatedRigidMesh`
/// に付随する。再アップロード用テンプレートは構築時の頂点配列そのもので、
/// 重みが 0 へ戻ったフレームではテンプレートを書き戻してバインドポーズへ
/// 復帰させる (`applied` がその状態を持つ)。
#[derive(Clone, Debug)]
pub struct FaceMeshBinding {
    /// 対応する TRI モデル (パーツ間で共有)。
    pub model: Arc<TriModel>,
    /// 構築時のバインド位置 (ジオメトリ頂点順 = TRI コア頂点順)。
    /// 頭部形状では EGM 適用後の位置であり、構築時メッシュと一致する。
    pub bind_positions: Vec<[f32; 3]>,
    /// GPU スキニング用: (バッファ頂点→ジオメトリ頂点の写像,
    /// SkinnedVertex テンプレート)。CPU スキニング/剛体では None。
    pub skinned_upload: Option<(Vec<u32>, Vec<SkinnedVertex>)>,
    /// 剛体用: interleaved Vertex テンプレート (バッファ頂点順 =
    /// ジオメトリ頂点順)。スキニング形状では None。
    pub plain_upload: Option<Vec<Vertex>>,
    /// 前フレームまでにモーフ適用済みか (0 復帰時の書き戻し判定)。
    pub applied: bool,
}

impl FaceMeshBinding {
    /// 重みが全チャンネル 0 か (適用不要/復帰判定用)。
    pub fn weights_active(weights: &FaceMorphWeights) -> bool {
        weights.phonemes.iter().any(|w| *w != 0.0)
            || weights.modifiers.iter().any(|w| *w != 0.0)
            || weights.expressions.iter().any(|w| *w != 0.0)
    }

    /// 現在の重みで評価したコア頂点位置を返す。
    /// `bind_positions` を基底とし、長さがコア頂点数と合わない場合は
    /// 基底の複製を返す (構築時検査で通常は起きない)。
    pub fn evaluate(&self, weights: &FaceMorphWeights) -> Vec<[f32; 3]> {
        evaluate_face_core_positions(&self.model, &self.bind_positions, weights)
    }

    /// GPU スキニングメッシュへ評価済み位置を再アップロードする。
    /// 重みが全て 0 で適用済みの場合はテンプレート (バインドポーズ) を
    /// 書き戻す。法線はバインドのものを保持する (TRI は位置デルタのみ)。
    pub fn upload_skinned(
        &mut self,
        queue: &wgpu::Queue,
        mesh: &crate::mesh::GpuMesh,
        weights: &FaceMorphWeights,
    ) {
        let active = Self::weights_active(weights);
        let evaluated = if active { Some(self.evaluate(weights)) } else { None };
        let Some((map, template)) = &self.skinned_upload else {
            return;
        };
        if let Some(evaluated) = evaluated {
            let verts = skinned_with_positions(template, map, &evaluated);
            queue.write_buffer(&mesh.vertex_buffer, 0, bytemuck::cast_slice(&verts));
            self.applied = true;
        } else if self.applied {
            queue.write_buffer(&mesh.vertex_buffer, 0, bytemuck::cast_slice(template));
            self.applied = false;
        }
    }

    /// 剛体メッシュへ評価済み位置を再アップロードする。
    /// 書き戻し規則は `upload_skinned` と同じ。
    pub fn upload_plain(
        &mut self,
        queue: &wgpu::Queue,
        mesh: &crate::mesh::GpuMesh,
        weights: &FaceMorphWeights,
    ) {
        let active = Self::weights_active(weights);
        let evaluated = if active { Some(self.evaluate(weights)) } else { None };
        let Some(template) = &self.plain_upload else {
            return;
        };
        if let Some(evaluated) = evaluated {
            let verts = plain_with_positions(template, &evaluated);
            queue.write_buffer(&mesh.vertex_buffer, 0, bytemuck::cast_slice(&verts));
            self.applied = true;
        } else if self.applied {
            queue.write_buffer(&mesh.vertex_buffer, 0, bytemuck::cast_slice(template));
            self.applied = false;
        }
    }
}

/// TRI モデルをレンダーメッシュのコア頂点へ評価する。
///
/// `base` はレンダーメッシュのバインド位置 (コア頂点順、長さ ==
/// `model.core_count`)。モーフデルタ加算の後、モディファイアグループの
/// オフセットを加算合成する。チャンネル→モーフ/グループの解決規則は
/// `evaluate_tri_positions` と同一 (モディファイア名は同名モーフを優先)。
pub fn evaluate_face_core_positions(
    model: &TriModel,
    base: &[[f32; 3]],
    weights: &FaceMorphWeights,
) -> Vec<[f32; 3]> {
    let core = model.core_count;
    if base.len() != core {
        return base.to_vec();
    }
    let mut out = base.to_vec();

    // モーフ項 (音素・表情 + モーフとして存在するモディファイア名)。
    let mut morph_terms: Vec<(usize, f32)> = Vec::new();
    for (i, w) in weights.phonemes.iter().enumerate() {
        if *w != 0.0 {
            if let Some(mi) = model.morph_index(PHONEME_MORPH_NAMES[i]) {
                morph_terms.push((mi, *w));
            }
        }
    }
    for (i, w) in weights.expressions.iter().enumerate() {
        if *w != 0.0 {
            if let Some(mi) = model.morph_index(EXPRESSION_MORPH_NAMES[i]) {
                morph_terms.push((mi, *w));
            }
        }
    }
    let mut group_terms: Vec<(usize, f32)> = Vec::new();
    for (i, w) in weights.modifiers.iter().enumerate() {
        if *w == 0.0 {
            continue;
        }
        let name = MODIFIER_CHANNEL_NAMES[i];
        if let Some(mi) = model.morph_index(name) {
            morph_terms.push((mi, *w));
        } else if let Some(gi) = model.modifier_index(name) {
            group_terms.push((gi, *w));
        }
    }

    for (mi, w) in &morph_terms {
        let deltas = &model.morphs[*mi].deltas;
        for v in 0..core {
            for axis in 0..3 {
                out[v][axis] += deltas[v][axis] * w;
            }
        }
    }
    // モディファイア: 対応コア頂点へ格納オフセット × 重みを加算する。
    for (gi, w) in &group_terms {
        let group = &model.modifiers[*gi];
        for (k, &c) in group.core_indices.iter().enumerate() {
            let (e, c) = (group.extra_offset + k, c as usize);
            if e < model.vertices.len() && c < core {
                for axis in 0..3 {
                    out[c][axis] += (model.vertices[e][axis] - model.vertices[c][axis]) * w;
                }
            }
        }
    }
    out
}

/// GPU スキニング用: テンプレートの位置だけを評価済み位置で差し替える。
/// `vertex_map` はバッファ頂点→ジオメトリ頂点 (= コア頂点) の写像で、
/// テンプレートと同順・同長。
pub fn skinned_with_positions(
    template: &[SkinnedVertex],
    vertex_map: &[u32],
    positions: &[[f32; 3]],
) -> Vec<SkinnedVertex> {
    let mut out = template.to_vec();
    for (j, v) in out.iter_mut().enumerate() {
        if let Some(&geo) = vertex_map.get(j) {
            if let Some(p) = positions.get(geo as usize) {
                v.position = *p;
            }
        }
    }
    out
}

/// 剛体用: テンプレートの位置だけを評価済み位置で差し替える。
/// バッファ頂点順 = ジオメトリ頂点順のため写像は恒等。
pub fn plain_with_positions(template: &[Vertex], positions: &[[f32; 3]]) -> Vec<Vertex> {
    let mut out = template.to_vec();
    for (j, v) in out.iter_mut().enumerate() {
        if let Some(p) = positions.get(j) {
            v.position = *p;
        }
    }
    out
}
