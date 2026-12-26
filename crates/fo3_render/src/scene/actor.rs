//! # アクターインスタンスおよびアニメーション更新
//!
//! キャラクタ（人型アクター）のアセンブリ、スケルトンボーン姿勢更新、
//! スキン変形（CPU スキニング）、剛体パーツ（目・歯・舌）追従更新を統括する。
//! 参照元: Gamebryo 2.6 `NiActorManager`, `NiSkinInstance::Update`, `NiNode::AttachChild`

use glam::Mat4;
use std::collections::HashMap;
use std::sync::Arc;
use wgpu;

use fo3_gamebryo_core::NiTransform;
use fo3_nif::{NifBlock, NifFile};

use crate::animation::{AnimationPlayer, SkeletonPose};
use crate::scene::bones::{
    collect_bone_world_transforms, collect_shape_transforms, find_attach_bone_name,
    recompute_bone_world_maps_with_pose, resolve_bone_world_transforms,
    resolve_bone_world_transforms_by_name,
};
use crate::scene::mesh::{to_core_transform, RenderMesh};
use crate::scene::traversal::{
    is_dismember_hidden, is_node_hidden, traverse_block, ActorPartAnimCollector,
};
use crate::sequence::{SequenceManager, SequenceTrack};
use crate::skinning::{apply_skinning_cpu_with_bones, apply_skinning_cpu_with_bones_base};
use crate::texture::GpuTexture;
use fo3_vfs::VfsManager;

use super::RenderScene;

/// アニメーション対応スキンメッシュの更新用情報。
///
/// スキニング計算に必要な NIF データへの参照（ブロックインデックス）を保持し、
/// 毎フレームの姿勢更新時に参照される。
///
/// 参照元: Gamebryo 2.6 `NiSkinInstance::Update`（毎フレームの変形計算）
#[derive(Clone, Debug)]
pub struct AnimatedSkinMesh {
    /// `RenderScene::meshes` 中の対象 `RenderMesh` インデックス
    pub mesh_index: usize,
    /// パーツ NIF のインデックス（単一 NIF 構築時は 0）
    pub part_index: usize,
    /// NiTriShapeData ブロックインデックス（該当 NIF 内）
    pub geo_data_block: i32,
    /// NiSkinInstance ブロックインデックス（該当 NIF 内）
    pub skin_instance_block: i32,
    /// 顔モーフ適用バインディング (Step 18 / S18-LIP-GEOM)。
    /// TRI を持つ頭部パーツ形状でのみ構築時に設定される。
    pub face: Option<crate::face_binding::FaceMeshBinding>,
}

/// `NiGeomMorpherController` + `NiMorphData` による剛体メッシュの頂点モーフ状態。
/// 実例: `BirthdayCake01FX.NIF` の `Morph_UnExplode:0` / `BirthdayCake02:0`。
#[derive(Clone, Debug)]
pub struct MorphMeshBinding {
    /// 基底頂点バッファテンプレート (UV / 法線 / 色を保持)
    pub base_vertices: Vec<crate::vertex::Vertex>,
    /// `morph[0]` に対する相対デルタか (`NiMorphData::relative_targets != 0`)
    pub relative_targets: bool,
    /// `(モーフ名, 頂点オフセット配列)`。先頭 (0) が基底 `Base`。
    pub morphs: Vec<(String, Vec<[f32; 3]>)>,
    /// 直近アップロード時の重みキャッシュ (変化が無いフレームは GPU 書込を省略)
    pub last_weights: Vec<f32>,
}

impl MorphMeshBinding {
    /// 指定時刻のモーフ重みをサンプリングし、変化があれば頂点バッファを更新する。
    pub fn evaluate_and_upload(
        &mut self,
        queue: &wgpu::Queue,
        mesh: &crate::mesh::GpuMesh,
        node_name: &str,
        clip: &crate::animation::AnimationClip,
        time: f32,
    ) {
        if self.morphs.len() < 2 {
            return;
        }
        let mut changed = false;
        let mut weights = vec![0.0f32; self.morphs.len()];
        for (i, (mname, _)) in self.morphs.iter().enumerate().skip(1) {
            let w = clip.sample_morph_weight(node_name, mname, time).unwrap_or(0.0);
            weights[i] = w;
            if (w - self.last_weights.get(i).copied().unwrap_or(0.0)).abs() > 1e-3 {
                changed = true;
            }
        }
        if !changed {
            return;
        }
        let mut verts = self.base_vertices.clone();
        if self.relative_targets {
            let base_pos = &self.morphs[0].1;
            for (v, bp) in verts.iter_mut().zip(base_pos.iter()) {
                v.position = *bp;
            }
            for (i, (_, deltas)) in self.morphs.iter().enumerate().skip(1) {
                let w = weights[i];
                if w.abs() < 1e-5 {
                    continue;
                }
                for (v, d) in verts.iter_mut().zip(deltas.iter()) {
                    v.position[0] += d[0] * w;
                    v.position[1] += d[1] * w;
                    v.position[2] += d[2] * w;
                }
            }
        } else {
            for (i, (_, targets)) in self.morphs.iter().enumerate().skip(1) {
                let w = weights[i];
                if w.abs() < 1e-5 {
                    continue;
                }
                for (v, tp) in verts.iter_mut().zip(targets.iter()) {
                    v.position[0] += (tp[0] - v.position[0]) * w;
                    v.position[1] += (tp[1] - v.position[1]) * w;
                    v.position[2] += (tp[2] - v.position[2]) * w;
                }
            }
        }
        queue.write_buffer(&mesh.vertex_buffer, 0, bytemuck::cast_slice(&verts));
        self.last_weights = weights;
    }
}

/// アニメーションによるボーン追従を行う剛体アタッチメントメッシュ情報。
///
/// スキンメッシュを持たず、スケルトンの特定ボーンノード (例: "Bip01 Head") にアタッチされる
/// 剛体パーツ (目、歯、舌など) のモデル変換行列を毎フレーム追従更新するために使用する。
///
/// 参照元: Gamebryo 2.6 `NiNode::AttachChild`, `knowledge/actor_and_skin_mesh.md` (セクション 4.7)
#[derive(Clone, Debug)]
pub struct AnimatedRigidMesh {
    /// `RenderScene::meshes` 中の対象 `RenderMesh` インデックス
    pub mesh_index: usize,
    /// アタッチ先のスケルトンボーン名 (例: "Bip01 Head")
    pub bone_name: String,
    /// パーツルート基準のローカル変換行列
    pub local_transform: Mat4,
    /// 顔モーフ適用バインディング (Step 18 / S18-LIP-GEOM)。
    /// 目・口・歯・舌など TRI を持つ剛体頭部パーツでのみ設定される。
    pub face: Option<crate::face_binding::FaceMeshBinding>,
    /// `NiVisController` の可視性判定に用いる祖先ノード名＋シェイプ名の列。
    pub vis_nodes: Vec<String>,
    /// `NiGeomMorpherController` + `NiMorphData` による頂点モーフバインディング。
    pub morph_binding: Option<MorphMeshBinding>,
    /// 一時装着した ANIO (AnimObject) メッシュか。
    /// 単発アイドル完了時に `Prn` 先ボーン (`Bip01 L Hand` 等) に関係なく安全に取り外すため保持する。
    pub is_anim_object: bool,
}

/// セルまたはワールド内に配置された独立アクターインスタンス。
///
/// 各アクターは自身のワールド配置変換、スケルトン、パーツ群、アニメーションプレイヤー、
/// スキンメッシュおよび剛体パーツ（目・歯・舌）情報を保持し、独立してアニメーション更新される。
///
/// 参照元: Gamebryo 2.6 `NiNode` シーングラフ階層, Fallout 3 `ACHR` 配置アクター仕様
#[derive(Clone, Debug)]
pub struct RenderActorInstance {
    /// アクターの FormID または一意の識別番号 (ACHR FormID)
    pub form_id: u32,
    /// ベースオブジェクトの FormID (NPC FormID)
    pub base_id: u32,
    /// このアクターが所属するセルの FormID (Worldstreaming 用)
    pub cell_id: Option<u32>,
    /// アクター名 (エディタ ID または表示名)
    pub name: String,
    /// ワールド空間変換（セル内の配置位置・回転・スケール）
    pub world_transform: NiTransform,
    /// スケルトン NIF ファイル
    pub skeleton_nif: Arc<NifFile>,
    /// アクターを構成する全パーツ NIF ファイル群
    pub parts: Vec<Arc<NifFile>>,
    /// 単一アニメーション再生用プレイヤー (レガシー/簡易用)
    pub anim_player: Option<AnimationPlayer>,
    /// アニメーションキーフレーム NIF ファイル (KF)
    pub kf_nif: Option<Arc<NifFile>>,
    /// 複数シーケンス合成マネージャー (Gamebryo 2.6 NiControllerManager: ボディ+フェイシャル+リップシンク)
    pub sequence_manager: Option<SequenceManager>,
    /// クロスフェード遷移用の旧アニメーション (旧プレイヤー, 旧KF, 残りブレンド時間[秒])
    /// Gamebryo 2.6 `NiControllerManager::ActivateSequence(blend_time=0.3)` の実装。
    pub blend_from: Option<(AnimationPlayer, Arc<NifFile>, f32)>,
    /// クロスフェードの総ブレンド時間 (秒)。既定は 0.3 秒。
    pub blend_total: f32,
    /// 現在のボーンアニメーション姿勢
    pub anim_pose: SkeletonPose,
    /// アニメーション評価後に合成する頭部視線追従回転 (`Bip01 Head`、原典 S-NPC-1)。
    /// KF クリップが `Bip01 Head` を上書きしても視線追従が消えないように保持する。
    pub post_head_override: Option<glam::Quat>,
    /// このアクターに属するスキンメッシュ更新情報リスト
    pub anim_skin_meshes: Vec<AnimatedSkinMesh>,
    /// このアクターに属する剛体アタッチメントメッシュ更新情報リスト (目・歯・舌など)
    pub anim_rigid_meshes: Vec<AnimatedRigidMesh>,
    /// 現在の顔アニメーション重み (リップシンク/表情、Step 18)。
    /// エンジン側が毎フレーム `fo3_engine::lipsync` 経由で設定する。
    /// ジオメトリへの適用は `AnimatedSkinMesh::face` /
    /// `AnimatedRigidMesh::face` のバインディング経由で `update` 内で
    /// 行う (S18-LIP-GEOM は接続済み)。
    pub face_weights: crate::tri::FaceMorphWeights,
}

impl RenderActorInstance {
    /// アニメーション時間を進め、ボーン FK、スキンメッシュ頂点、および剛体パーツ Uniform を更新する。
    ///
    /// 参照元:
    /// - Gamebryo 2.6 `NiControllerManager::Update` → `NiControllerSequence::Update` → `NiSkinInstance::Update`
    /// - `knowledge/actor_and_skin_mesh.md` (セクション 4.4, 4.7)
    /// - `knowledge/animation_sequence_blending.md`
    pub fn update(
        &mut self,
        dt: f32,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        meshes: &mut [RenderMesh],
    ) {
        // 複数シーケンスマネージャーが設定されている場合はマルチトラック優先度合成（ボディ＋フェイシャル＋リップシンク）
        if let Some(ref mut seq_mgr) = self.sequence_manager {
            self.anim_pose = seq_mgr.update(dt);
            self.blend_from = None;
        } else if let Some(ref mut player) = self.anim_player {
            let target_kf = self.kf_nif.as_ref().unwrap_or(&self.skeleton_nif);
            if let Some((ref mut old_player, ref old_kf_opt, ref mut blend_remaining)) =
                self.blend_from
            {
                let total = if self.blend_total > 0.0 {
                    self.blend_total
                } else {
                    0.3
                };
                let alpha = 1.0 - (*blend_remaining / total).clamp(0.0, 1.0);
                let mut old_pose = SkeletonPose::default();
                let old_kf = old_kf_opt;
                old_player.update(old_kf, dt, &mut old_pose);
                let mut new_pose = SkeletonPose::default();
                player.update(target_kf, dt, &mut new_pose);
                self.anim_pose = crate::blend_poses(&old_pose, 1.0 - alpha, &new_pose, alpha);
                *blend_remaining -= dt;
                if *blend_remaining <= 0.0 {
                    self.blend_from = None;
                }
            } else {
                player.update(target_kf, dt, &mut self.anim_pose);
            }
        }

        // 原典どおりアニメーション更新の後に頭部視線追従 (Bip01 Head) を合成する。
        if let Some(rot) = self.post_head_override {
            self.anim_pose.overrides.insert(
                "Bip01 Head".to_string(),
                crate::animation::BoneTransformOverride {
                    translation: None,
                    rotation: Some(rot),
                    scale: None,
                },
            );
        }

        let mut skel_bone_world_map = HashMap::new();
        let mut skel_bone_name_world_map = HashMap::new();
        recompute_bone_world_maps_with_pose(
            &self.skeleton_nif,
            &self.anim_pose,
            &mut skel_bone_world_map,
            &mut skel_bone_name_world_map,
        );

        let actor_world_mat = self.world_transform.to_mat4();

        // 1. スキンメッシュ更新 (GPU/CPU スキニングおよびアクター移動のワールド行列反映)
        let face_active =
            crate::face_binding::FaceMeshBinding::weights_active(&self.face_weights);
        // 顔モーフ評価結果は同一形状のパーティション間で共有する。
        let mut face_eval_cache: HashMap<(usize, i32), Vec<[f32; 3]>> = HashMap::new();
        let part_refs: Vec<&NifFile> = self.parts.iter().map(|p| p.as_ref()).collect();
        for anim in &mut self.anim_skin_meshes {
            let mesh_index = anim.mesh_index;
            if mesh_index >= meshes.len() {
                continue;
            }
            // アクターの位置・回転変化を GPU モデル Uniform バッファへ書き込み追従させる
            queue.write_buffer(
                &meshes[mesh_index].model_uniform_buffer,
                0,
                bytemuck::cast_slice(&[actor_world_mat.to_cols_array_2d()]),
            );
            if anim.part_index >= part_refs.len() {
                continue;
            }
            let mesh_nif = part_refs[anim.part_index];

            let geo_data_block = anim.geo_data_block as usize;
            if geo_data_block >= mesh_nif.blocks.len() {
                continue;
            }
            let NifBlock::NiTriShapeData(geo_data) = &mesh_nif.blocks[geo_data_block] else {
                continue;
            };

            let skin_inst_block = anim.skin_instance_block as usize;
            if skin_inst_block >= mesh_nif.blocks.len() {
                continue;
            }
            let skin_inst = match &mesh_nif.blocks[skin_inst_block] {
                NifBlock::NiSkinInstance(inst) => inst,
                NifBlock::BSDismemberSkinInstance(bdsi) => &bdsi.skin_instance,
                _ => continue,
            };

            let bone_transforms = resolve_bone_world_transforms_by_name(
                skin_inst,
                mesh_nif,
                &skel_bone_name_world_map,
                None,
            );
            if let Some(ref bp) = meshes[mesh_index].bone_palette {
                bp.update(queue, &skel_bone_name_world_map);
                // 顔モーフ (GPU スキニング): バインド頂点を評価結果で
                // 再アップロードする。重み 0 への復帰時は書き戻す。
                if let Some(face) = &mut anim.face {
                    let weights = self.face_weights;
                    face.upload_skinned(queue, &meshes[mesh_index].mesh, &weights);
                }
            } else {
                let bone_refs = if bone_transforms.is_empty() {
                    None
                } else {
                    Some(bone_transforms.as_slice())
                };
                // 顔バインディングがある形状は、構築時バインド位置
                // (頭部では EGM 適用後) をスキニング基底にする。
                // 重みが有効な間は TRI 評価結果を基底へ差し替える。
                let base_positions: Option<Vec<[f32; 3]>> = anim.face.as_ref().map(|face| {
                    if face_active {
                        face_eval_cache
                            .entry((anim.part_index, anim.geo_data_block))
                            .or_insert_with(|| face.evaluate(&self.face_weights))
                            .clone()
                    } else {
                        face.bind_positions.clone()
                    }
                });
                if let Some((positions, normals)) = apply_skinning_cpu_with_bones_base(
                    geo_data,
                    skin_inst,
                    mesh_nif,
                    bone_refs,
                    base_positions.as_deref(),
                ) {
                    let m = &mut meshes[mesh_index];
                    m.mesh
                        .update_skinned_vertices(queue, geo_data, &positions, &normals);
                    // CPU スキニング済みメッシュ (headhuman.nif 等) は bone_palette が None のため、
                    // 移動後の実頂点から world_bound / world_center を毎フレーム更新して誤カリングを防ぐ。
                    if !positions.is_empty() {
                        let mut min_p = glam::Vec3::splat(f32::INFINITY);
                        let mut max_p = glam::Vec3::splat(f32::NEG_INFINITY);
                        for p in &positions {
                            let wp = actor_world_mat.transform_point3(glam::Vec3::from_array(*p));
                            min_p = min_p.min(wp);
                            max_p = max_p.max(wp);
                        }
                        let center = (min_p + max_p) * 0.5;
                        let radius = ((max_p - min_p).length() * 0.5).max(16.0);
                        m.world_bound = fo3_gamebryo_core::NiBound { center, radius };
                        m.world_center = center;
                    }
                }
            }
        }

        // 2. 剛体アタッチメントパーツ (目・歯・舌・ケーキ破片・光コーン等) のモデル Uniform / 可視性 / 透明度更新
        let active_vis = self
            .anim_player
            .as_ref()
            .filter(|p| !p.clip.vis_channels.is_empty())
            .map(|p| (&p.clip, p.current_time));
        let active_alpha = self
            .anim_player
            .as_ref()
            .filter(|p| !p.clip.alpha_channels.is_empty())
            .map(|p| (&p.clip, p.current_time));
        let active_morph = self
            .anim_player
            .as_ref()
            .filter(|p| !p.clip.morph_channels.is_empty())
            .map(|p| (&p.clip, p.current_time));
        for rigid in &mut self.anim_rigid_meshes {
            if rigid.mesh_index >= meshes.len() {
                continue;
            }
            if let Some((clip, time)) = active_vis {
                let mut has_vis = false;
                let mut visible = true;
                for name in rigid
                    .vis_nodes
                    .iter()
                    .map(|s| s.as_str())
                    .chain(std::iter::once(rigid.bone_name.as_str()))
                {
                    if let Some(v) = clip.sample_visibility(name, time) {
                        has_vis = true;
                        if !v {
                            visible = false;
                            break;
                        }
                    }
                }
                if has_vis {
                    meshes[rigid.mesh_index].is_visible = visible;
                }
            }
            if let Some((clip, time)) = active_alpha {
                for name in rigid
                    .vis_nodes
                    .iter()
                    .map(|s| s.as_str())
                    .chain(std::iter::once(rigid.bone_name.as_str()))
                {
                    if let Some(a) = clip.sample_alpha(name, time) {
                        let mesh = &mut meshes[rigid.mesh_index];
                        if (mesh.fade_alpha - a).abs() > 0.005 {
                            mesh.fade_alpha = a;
                            queue.write_buffer(
                                &mesh.model_uniform_buffer,
                                std::mem::offset_of!(crate::pipeline::ModelUniform, fade_alpha)
                                    as u64,
                                bytemuck::bytes_of(&a),
                            );
                        }
                        break;
                    }
                }
            }
            // 顔モーフ (剛体): 目・口・歯・舌の頂点を評価結果で差し替える。
            if let Some(face) = &mut rigid.face {
                let weights = self.face_weights;
                face.upload_plain(queue, &meshes[rigid.mesh_index].mesh, &weights);
            }
            // ジオメトリモーフ (`NiGeomMorpherController`): ケーキ膨張・爆発等。
            if let (Some(morph), Some((clip, time))) = (&mut rigid.morph_binding, active_morph) {
                let shape_name = meshes[rigid.mesh_index].name.as_str();
                morph.evaluate_and_upload(
                    queue,
                    &meshes[rigid.mesh_index].mesh,
                    shape_name,
                    clip,
                    time,
                );
            }
            if let Some(bone_world) = skel_bone_name_world_map.get(&rigid.bone_name) {
                let current_world = actor_world_mat * (*bone_world * rigid.local_transform);
                queue.write_buffer(
                    &meshes[rigid.mesh_index].model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[current_world.to_cols_array_2d()]),
                );
                let m = &mut meshes[rigid.mesh_index];
                let local_bound = m.mesh.bound;
                m.world_bound =
                    local_bound.transform(&NiTransform::from_mat4(current_world));
                m.world_center = m.world_bound.center;
            }
        }
    }

    /// フェイシャルまたはリップシンクのシーケンストラックを追加する。
    ///
    /// 既存の単一 `anim_player` がある場合は自動的に基底トラック (Priority: 0) として統合し、
    /// マルチトラック合成マネージャーに切り替える。
    ///
    /// 参照元: Gamebryo 2.6 `NiControllerManager::AddSequence`
    pub fn add_sequence_track(&mut self, track: SequenceTrack) {
        if self.sequence_manager.is_none() {
            let mut mgr = SequenceManager::new();
            if let (Some(player), Some(ref kf)) = (self.anim_player.take(), &self.kf_nif) {
                mgr.add_track(SequenceTrack::new("Base", player, Arc::clone(kf), 1.0, 0));
            }
            self.sequence_manager = Some(mgr);
        }
        if let Some(ref mut mgr) = self.sequence_manager {
            mgr.add_track(track);
        }
    }

    /// 新しい KF アニメーションをアクターに適用し、即座に再生を開始する。
    ///
    /// 参照元: Gamebryo 2.6 `NiControllerManager::ActivateSequence`
    pub fn set_animation(&mut self, kf: Arc<NifFile>, clip: Arc<crate::animation::AnimationClip>) {
        // 現在再生中のプレイヤーをクロスフェード遷移元として退避する
        // (Gamebryo 2.6 `ActivateSequence` の blend_time 遷移に相当)
        if let (Some(old_player), Some(old_kf)) = (self.anim_player.take(), self.kf_nif.clone()) {
            self.blend_from = Some((old_player, old_kf, self.blend_total));
        }
        self.kf_nif = Some(kf);
        let mut player = crate::animation::AnimationPlayer::new((*clip).clone());
        // 確実にクリップ先頭から再生を開始する (1フレーム遅延・ポーズズレ防止)
        player.seek(0.0);
        self.anim_player = Some(player);
        self.sequence_manager = None;
        // 遷移元が存在しない初回適用時は T-ポーズにリセットしてポップを防ぐ
        if self.blend_from.is_none() {
            self.anim_pose = crate::animation::SkeletonPose::default();
        }
    }

    /// 開閉対シーケンス (Open/Close) の反転切替を行う。
    ///
    /// `openness` は切替時点の開度合い (0.0 = 全閉, 1.0 = 全開)。
    /// 開く場合は Open を `openness` の位置から、閉じる場合は Close を
    /// `1.0 - openness` の位置から開始し、姿勢が切替前後で連続する。
    ///
    /// 参照元: 原典の開閉駆動 `FUN_0044dc70` (f3blk_00440000_o2.cpp)。
    /// 目標シーケンスを先頭から再開始する呼び出しは存在せず
    /// (Activate は全て startOver=false)、出荷データの Open/Close 対は
    /// 鏡像に作られている (実測: vdoor01.nif の VDoorHinge01 は
    /// Open(f) と Close(1-f) の回転が全サンプルで一致)。
    /// 原典の開閉経路にクロスフェードは無い (easeInTime = 0.0) ため、
    /// `blend_from` は張らない。
    pub fn set_animation_mirrored(
        &mut self,
        kf: Arc<NifFile>,
        clip: Arc<crate::animation::AnimationClip>,
        openness: f32,
        opening: bool,
    ) {
        let start_fraction = if opening {
            openness
        } else {
            1.0 - openness
        };
        self.blend_from = None;
        self.kf_nif = Some(kf);
        let mut player = crate::animation::AnimationPlayer::new((*clip).clone());
        player.seek_fraction(start_fraction.clamp(0.0, 1.0));
        self.anim_player = Some(player);
        self.sequence_manager = None;
    }
}

/// メッシュ名リストから、該当 NIF に対応するスキンメッシュ情報を収集する。
pub fn collect_anim_skin_meshes_for_names(
    part_index: usize,
    mesh_offset: usize,
    nif: &NifFile,
    mesh_names: &[&str],
) -> Vec<AnimatedSkinMesh> {
    let mut result = Vec::new();
    let relevant_names = if mesh_offset < mesh_names.len() {
        &mesh_names[mesh_offset..]
    } else {
        &[]
    };

    for (block_idx, block) in nif.blocks.iter().enumerate() {
        let NifBlock::NiTriShape(shape) = block else {
            continue;
        };
        let skin_inst_block = shape.geom.skin_instance;
        if skin_inst_block < 0 {
            continue;
        }
        if is_dismember_hidden(skin_inst_block, nif) {
            continue;
        }
        let geo_data_block = shape.geom.data;
        if geo_data_block < 0 {
            continue;
        }
        // NIF ブロック名でメッシュを検索
        let mesh_name = nif.get_string(shape.geom.av.net.name_index).unwrap_or("");
        let block_hint = block_idx.to_string();
        // relevant_names 内で対応する RenderMesh 名を探す（名前一致 or ブロックインデックス含む）
        if let Some(pos) = relevant_names
            .iter()
            .position(|name| *name == mesh_name || name.contains(&block_hint))
        {
            result.push(AnimatedSkinMesh {
                mesh_index: mesh_offset + pos,
                part_index,
                geo_data_block,
                skin_instance_block: skin_inst_block,
                face: None,
            });
        }
    }
    result
}

/// 各メッシュの NIF 内ローカルトランスフォームを保持した `AnimatedRigidMesh` を収集する。
///
/// `Bip01 Head` などの剛体アタッチメントボーンに対して、NIF 内部のノード階層変換を正しく合成し、
/// 3ds Max Biped ボーン座標系（長手方向=X, 前面=Y, 左右=-Z）から正立頭部空間（上=Z, 前=Y, 右=X）への
/// アライメント補正を適用して頭部追従姿勢を構築する。
///
/// 参照元: Gamebryo 2.6 `NiAVObject::m_kLocal`, `NiNode::AttachChild`, `knowledge/actor_and_skin_mesh.md` (セクション 4.7, 4.9)
pub fn collect_anim_rigid_meshes_for_part(
    mesh_offset: usize,
    bone_name: &str,
    nif: &NifFile,
    mesh_names: &[&str],
) -> Vec<AnimatedRigidMesh> {
    let mut result = Vec::new();
    let relevant_names = if mesh_offset < mesh_names.len() {
        &mesh_names[mesh_offset..]
    } else {
        &[]
    };

    let mut shape_transforms = HashMap::new();
    collect_shape_transforms(0, &NiTransform::default(), nif, &mut shape_transforms);

    // Bip01 Head ボーン座標系 (長手方向=X, 前面=Y, 左右=-Z) から
    // 頭部正立空間 (上=Z, 前=Y, 右=X) への直交基底変換行列
    // head_mat * head_align = IDENTITY となる基底。
    // 参照元: eyelefthuman.nif Block 0, knowledge/actor_and_skin_mesh.md (セクション 4.9)
    let head_align = Mat4::from_cols_array_2d(&[
        [0.0, 0.0, -1.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);

    for (block_idx, block) in nif.blocks.iter().enumerate() {
        let (name_index, av_obj) = match block {
            NifBlock::NiTriShape(shape) => (shape.geom.av.net.name_index, &shape.geom.av),
            NifBlock::NiTriStrips(strips) => (strips.geom.av.net.name_index, &strips.geom.av),
            _ => continue,
        };

        if is_node_hidden(av_obj, nif) {
            continue;
        }

        let mesh_name = nif.get_string(name_index).unwrap_or("");
        let block_hint = block_idx.to_string();
        if let Some(pos) = relevant_names
            .iter()
            .position(|name| *name == mesh_name || name.contains(&block_hint))
        {
            let mut local_transform = shape_transforms
                .get(&block_idx)
                .copied()
                .unwrap_or_else(|| to_core_transform(av_obj).to_mat4());

            if bone_name == "Bip01 Head" {
                // NIF ルートノード等に既に head_align (Z-up 軸整合) が含まれているか判定
                // 第0列 (X軸) の Z 成分が -1.0 に近ければ既に整合済み
                let x_col = local_transform.col(0);
                let already_aligned = x_col.z < -0.8;
                if !already_aligned {
                    local_transform = head_align * local_transform;
                }
            }

            result.push(AnimatedRigidMesh {
                mesh_index: mesh_offset + pos,
                bone_name: bone_name.to_string(),
                local_transform,
                face: None,
                vis_nodes: Vec::new(),
                morph_binding: None,
                is_anim_object: false,
            });
        }
    }

    // もしブロック名でマッチしなかった場合のフォールバック: mesh_offset 以降の全メッシュを登録
    if result.is_empty() && !relevant_names.is_empty() {
        for pos in 0..relevant_names.len() {
            let fallback_transform = if bone_name == "Bip01 Head" {
                head_align
            } else {
                Mat4::IDENTITY
            };
            result.push(AnimatedRigidMesh {
                mesh_index: mesh_offset + pos,
                bone_name: bone_name.to_string(),
                local_transform: fallback_transform,
                face: None,
                vis_nodes: Vec::new(),
                morph_binding: None,
                is_anim_object: false,
            });
        }
    }

    result
}

/// 単一 NIF のアニメーション対応スキンメッシュ情報を収集する。
pub fn collect_anim_skin_meshes(nif: &NifFile, meshes: &[RenderMesh]) -> Vec<AnimatedSkinMesh> {
    let mesh_names: Vec<&str> = meshes.iter().map(|m| m.name.as_str()).collect();
    collect_anim_skin_meshes_for_names(0, 0, nif, &mesh_names)
}

impl RenderScene {
    /// 最新の姿勢が反映されたスキン変形結果をGPUバッファに書き込む。
    ///
    /// 参照元:
    /// - Gamebryo 2.6 `NiSkinInstance::Update`（毎フレームの変形計算）
    /// - `knowledge/actor_and_skin_mesh.md`（スキニング計算式）
    pub fn update_animated_skins(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nif: &NifFile,
        bone_world_map: &HashMap<i32, Mat4>,
    ) {
        for anim in &self.anim_skin_meshes {
            let mesh_index = anim.mesh_index;
            if mesh_index >= self.meshes.len() {
                continue;
            }

            // NiTriShapeData を解決
            let geo_data_block = anim.geo_data_block as usize;
            if geo_data_block >= nif.blocks.len() {
                continue;
            }
            let NifBlock::NiTriShapeData(geo_data) = &nif.blocks[geo_data_block] else {
                continue;
            };

            // NiSkinInstance を解決
            let skin_inst_block = anim.skin_instance_block as usize;
            if skin_inst_block >= nif.blocks.len() {
                continue;
            }
            let skin_inst = match &nif.blocks[skin_inst_block] {
                NifBlock::NiSkinInstance(inst) => inst,
                NifBlock::BSDismemberSkinInstance(bdsi) => &bdsi.skin_instance,
                _ => continue,
            };

            // 現在のボーン行列を解決してスキニング計算
            let bone_transforms = resolve_bone_world_transforms(skin_inst, bone_world_map);
            let bone_refs = if bone_transforms.is_empty() {
                None
            } else {
                Some(bone_transforms.as_slice())
            };
            if let Some((positions, normals)) =
                apply_skinning_cpu_with_bones(geo_data, skin_inst, nif, bone_refs)
            {
                self.meshes[mesh_index]
                    .mesh
                    .update_skinned_vertices(queue, geo_data, &positions, &normals);
            }
        }
    }

    /// マルチパーツ構成のアクターに対し、スケルトンのボーン名ワールド行列を用いて全スキンメッシュの頂点バッファを更新する。
    ///
    /// キャラクタ（NPC）を構成する各パーツ（頭部、胴体、防具、手など）のスキンメッシュは、
    /// スケルトン NIF（`skeleton.nif`）で計算された各ボーンノードのワールド変換をボーン名で引き当てて変形する。
    ///
    /// 参照元:
    /// - Gamebryo 2.6 `NiSkinInstance::Update`（毎フレームの変形計算）
    /// - `knowledge/actor_and_skin_mesh.md` (セクション 4.4: スケルトン分離とボーン名マッピング)
    pub fn update_animated_skins_multi_parts(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        parts: &[&NifFile],
        bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        for anim in &self.anim_skin_meshes {
            let mesh_index = anim.mesh_index;
            if mesh_index >= self.meshes.len() {
                continue;
            }

            // GPU スキニング (Phase 6-D): ボーンパレットが存在すればパレット Uniform を更新して完了
            if let Some(ref bp) = self.meshes[mesh_index].bone_palette {
                bp.update(queue, bone_name_world_map);
                continue;
            }

            if anim.part_index >= parts.len() {
                continue;
            }
            let mesh_nif = parts[anim.part_index];

            // NiTriShapeData を解決
            let geo_data_block = anim.geo_data_block as usize;
            if geo_data_block >= mesh_nif.blocks.len() {
                continue;
            }
            let NifBlock::NiTriShapeData(geo_data) = &mesh_nif.blocks[geo_data_block] else {
                continue;
            };

            // NiSkinInstance を解決
            let skin_inst_block = anim.skin_instance_block as usize;
            if skin_inst_block >= mesh_nif.blocks.len() {
                continue;
            }
            let skin_inst = match &mesh_nif.blocks[skin_inst_block] {
                NifBlock::NiSkinInstance(inst) => inst,
                NifBlock::BSDismemberSkinInstance(bdsi) => &bdsi.skin_instance,
                _ => continue,
            };

            // スケルトンのボーン名から現在のボーン行列を解決してスキニング計算 (CPU フォールバック)
            let bone_transforms = resolve_bone_world_transforms_by_name(
                skin_inst,
                mesh_nif,
                bone_name_world_map,
                None,
            );
            let bone_refs = if bone_transforms.is_empty() {
                None
            } else {
                Some(bone_transforms.as_slice())
            };
            if let Some((positions, normals)) =
                apply_skinning_cpu_with_bones(geo_data, skin_inst, mesh_nif, bone_refs)
            {
                self.meshes[mesh_index]
                    .mesh
                    .update_skinned_vertices(queue, geo_data, &positions, &normals);
            }
        }
    }

    /// スケルトン側のボーン名ワールド行列を用いて、単一パーツメッシュ NIF の全スキンメッシュの頂点バッファを更新する。
    ///
    /// 参照元:
    /// - Gamebryo 2.6 `NiSkinInstance::Update`
    /// - `knowledge/actor_and_skin_mesh.md` (セクション 4.4: スケルトン分離とボーン名マッピング)
    pub fn update_animated_skins_with_skeleton(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh_nif: &NifFile,
        bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        self.update_animated_skins_multi_parts(device, queue, &[mesh_nif], bone_name_world_map);
    }

    /// アニメーション更新後のボーン行列で、全剛体アタッチメントメッシュ (目、歯、舌など) のモデル変換行列バッファを更新する。
    ///
    /// 参照元: Gamebryo 2.6 `NiNode::UpdateDownwardPass`, `knowledge/actor_and_skin_mesh.md` (セクション 4.7)
    pub fn update_animated_rigid_meshes(
        &mut self,
        queue: &wgpu::Queue,
        bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        for rigid in &self.anim_rigid_meshes {
            if rigid.mesh_index >= self.meshes.len() {
                continue;
            }
            if let Some(bone_world) = bone_name_world_map.get(&rigid.bone_name) {
                let current_world = *bone_world * rigid.local_transform;
                queue.write_buffer(
                    &self.meshes[rigid.mesh_index].model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[current_world.to_cols_array_2d()]),
                );
            }
        }
    }

    /// セルまたはワールド内の全アクターのアニメーション・スキニング・剛体アタッチメントを更新する。
    ///
    /// 参照元: Gamebryo 2.6 `NiControllerSequence::Update` → `NiSkinInstance::Update`
    pub fn update_actors(&mut self, dt: f32, device: &wgpu::Device, queue: &wgpu::Queue) {
        for actor in &mut self.actors {
            actor.update(dt, device, queue, &mut self.meshes);
        }
    }

    /// セルまたはワールド描画シーンに独立したアクター（NPC）を追加インスタンス化する。
    ///
    /// 参照元: Gamebryo 2.6 `NiNode::AttachChild`, Fallout 3 `ACHR` 配置アクター仕様

    /// 静的メッシュ (NIF) に NiTransformController 等のアニメーションが含まれる場合、
    /// それをアクターとして登録してアニメーション可能にする

    pub fn add_animated_static(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &crate::RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        nif: Arc<NifFile>,
        anim_clip: Option<Arc<crate::animation::AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        cell_id: Option<u32>,
    ) -> usize {
        let parts = vec![nif.clone()];
        let part_refs: Vec<&NifFile> = parts.iter().map(|p| p.as_ref()).collect();
        let mut sub_scene = RenderScene::from_actor_parts_with_cache(
            device,
            queue,
            context,
            &nif,
            &part_refs,
            vfs,
            texture_cache,
        );

        let start_idx = self.meshes.len();
        self.meshes.append(&mut sub_scene.meshes);
        // 所属セルを刻み、セルアンロードで一緒に除去できるようにする。
        for m in &mut self.meshes[start_idx..] {
            m.cell_id = cell_id;
        }

        for anim_skin in &mut sub_scene.anim_skin_meshes {
            anim_skin.mesh_index += start_idx;
        }
        for anim_rigid in &mut sub_scene.anim_rigid_meshes {
            anim_rigid.mesh_index += start_idx;
        }

        let anim_player =
            anim_clip.map(|clip| crate::animation::AnimationPlayer::new((*clip).clone()));
        // 内蔵 NiControllerSequence を持つ配置物 (例: BirthdayCake01FX.NIF) は
        // 再生開始前に先頭シーケンスの t=0 可視性 (NiVisController) を反映し、
        // 破損後パーツ (Icing1/2, Morph_UnExplode 等) がフレーム 0 で露出するのを防ぐ。
        if anim_player.is_none() {
            if let Some(init_clip) = nif.blocks.iter().find_map(|b| match b {
                NifBlock::NiControllerSequence(seq) => {
                    crate::animation::AnimationClip::from_controller_sequence(&nif, seq)
                }
                _ => None,
            }) {
                if !init_clip.vis_channels.is_empty() {
                    let t0 = init_clip.start_time;
                    for rigid in &sub_scene.anim_rigid_meshes {
                        if rigid.mesh_index >= self.meshes.len() {
                            continue;
                        }
                        let mut has_vis = false;
                        let mut visible = true;
                        for n in rigid
                            .vis_nodes
                            .iter()
                            .map(|s| s.as_str())
                            .chain(std::iter::once(rigid.bone_name.as_str()))
                        {
                            if let Some(v) = init_clip.sample_visibility(n, t0) {
                                has_vis = true;
                                if !v {
                                    visible = false;
                                    break;
                                }
                            }
                        }
                        if has_vis {
                            self.meshes[rigid.mesh_index].is_visible = visible;
                        }
                    }
                }
            }
        }

        let actor = RenderActorInstance {
            form_id,
            base_id,
            cell_id,
            name: name.to_string(),
            world_transform: world_transform.clone(),
            skeleton_nif: nif,
            parts,
            anim_player,
            kf_nif: None,
            sequence_manager: None,
            anim_skin_meshes: sub_scene.anim_skin_meshes,
            anim_rigid_meshes: sub_scene.anim_rigid_meshes,
            face_weights: crate::tri::FaceMorphWeights::default(),
            blend_from: None,
            blend_total: 0.0,
            anim_pose: crate::animation::SkeletonPose::default(),
            post_head_override: None,
        };

        let actor_idx = self.actors.len();
        self.actors.push(actor);
        actor_idx
    }
    pub fn add_actor(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &crate::RenderContext,
        vfs: &mut VfsManager,
        form_id: u32,
        base_id: u32,
        name: &str,
        world_transform: &NiTransform,
        skeleton_nif: Arc<NifFile>,
        parts: Vec<Arc<NifFile>>,
        kf_nif: Option<Arc<NifFile>>,
        anim_clip: Option<Arc<crate::animation::AnimationClip>>,
        texture_cache: &mut HashMap<String, GpuTexture>,
        hair_color: Option<[u8; 3]>,
        has_hat: bool,
        head_texture_override: Option<&GpuTexture>,
        eye_texture_override: Option<&GpuTexture>,
        head_geometry_morph: Option<&crate::facegen::GeometryMorph>,
        head_fg_sym: Option<&[f32]>,
        head_fg_asym: Option<&[f32]>,
        part_tris: &[Option<Arc<crate::tri::TriModel>>],
        cell_id: Option<u32>,
    ) -> usize {
        // このアクターが生成するメッシュ範囲の開始位置 (セル帰属の刻印用)。
        let mesh_start = self.meshes.len();
        let default_texture = GpuTexture::create_default_white(device, queue);
        let default_normal_texture = GpuTexture::create_default_normal(device, queue);
        let default_glow_texture = GpuTexture::create_default_black(device, queue);

        // 原典 Fallout3.esm の HCLR (髪色バイト列) は sRGB 格納値。
        // 本レンダラはリニア空間でライティングし最終 Bgra8UnormSrgb へガンマ符号化するため、
        // sRGB -> リニア変換 (pow 2.2) を行わないと暗褐色の髪が約 3.5 倍の白飛び銀髪になる。
        let hair_tint = hair_color.map(|c| {
            let srgb_to_lin = |b: u8| -> f32 { (b as f32 / 255.0).powf(2.2) };
            [srgb_to_lin(c[0]), srgb_to_lin(c[1]), srgb_to_lin(c[2]), 1.0]
        });

        // 1. スケルトンの初期姿勢（T-Pose）におけるボーン名ワールド変換マップを構築
        let mut skel_bone_world_map = HashMap::new();
        let mut skel_bone_name_world_map = HashMap::new();
        let initial_pose = crate::animation::SkeletonPose::default();
        recompute_bone_world_maps_with_pose(
            &skeleton_nif,
            &initial_pose,
            &mut skel_bone_world_map,
            &mut skel_bone_name_world_map,
        );

        let actor_world_mat = world_transform.to_mat4();
        let mut actor_anim_skins = Vec::new();
        let mut actor_anim_rigids = Vec::new();

        // 2. 各パーツ NIF のメッシュを走査・生成
        for (part_idx, part_nif) in parts.iter().enumerate() {
            if part_nif.blocks.is_empty() {
                continue;
            }
            let mut part_bone_world_map = HashMap::new();

            // パーツが剛体アタッチメントボーン (例: "Bip01 Head", "Weapon") を指定しているか判定
            let is_weapon_part = part_nif.blocks.iter().any(|b| match b {
                NifBlock::NiNode(n) => {
                    let name = part_nif
                        .get_string(n.av.net.name_index)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    name.contains("weap")
                        || name.contains("pistol")
                        || name.contains("rifle")
                        || name.contains("gun")
                }
                NifBlock::BSFadeNode(n) => {
                    let name = part_nif
                        .get_string(n.node.av.net.name_index)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    name.contains("weap")
                        || name.contains("pistol")
                        || name.contains("rifle")
                        || name.contains("gun")
                }
                _ => false,
            });
            let has_skin = part_nif.blocks.iter().any(|b| {
                matches!(
                    b,
                    NifBlock::NiSkinInstance(_) | NifBlock::BSDismemberSkinInstance(_)
                )
            });
            let mut attach_bone_opt = find_attach_bone_name(part_nif);
            if attach_bone_opt.is_none() && is_weapon_part && !has_skin {
                attach_bone_opt = Some("Weapon".to_string());
            }

            let root_transform = if let Some(ref bone_name) = attach_bone_opt {
                if let Some(skel_world) = skel_bone_name_world_map.get(bone_name) {
                    NiTransform::from_mat4(actor_world_mat * (*skel_world))
                } else {
                    world_transform.clone()
                }
            } else {
                world_transform.clone()
            };

            collect_bone_world_transforms(0, &root_transform, part_nif, &mut part_bone_world_map);

            // 髪の毛・髭・眉パーツの判定:
            // 原典 BSShaderPPLightingProperty (SF_Hair) / characters\hair\ テクスチャパス、
            // またはシェイプ名 (hair / nohat / hat / eyebrow / beard 等) で判定し、
            // NPC の HCLR 髪色ティントが漏れなく適用されるようにする。
            let is_hair = part_nif.blocks.iter().any(|b| match b {
                NifBlock::NiTriShape(s) => {
                    let lower = part_nif
                        .get_string(s.geom.av.net.name_index)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    // 帽子防具 NIF (PartyHat:0 等) や眉 (EyebrowM:0、頭部透過メッシュ) を
                    // 誤って髪と判定しないよう限定する。
                    lower.contains("hair")
                        || lower.contains("nohat")
                        || lower == "hat"
                        || lower.starts_with("hat:")
                        || lower.contains("beard")
                        || lower.contains("mustache")
                        || lower.contains("goatee")
                        || lower.contains("sideburn")
                        || lower.contains("stubble")
                }
                NifBlock::NiTriStrips(s) => {
                    let lower = part_nif
                        .get_string(s.geom.av.net.name_index)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    lower.contains("hair")
                        || lower.contains("nohat")
                        || lower == "hat"
                        || lower.starts_with("hat:")
                        || lower.contains("beard")
                        || lower.contains("mustache")
                        || lower.contains("goatee")
                        || lower.contains("sideburn")
                        || lower.contains("stubble")
                }
                NifBlock::BSShaderTextureSet(ts) => ts.textures.iter().any(|t| {
                    let tl = t.replace('/', "\\").to_ascii_lowercase();
                    tl.contains("characters\\hair\\")
                }),
                _ => false,
            });
            let tint_to_apply = if is_hair { hair_tint } else { None };

            // 目パーツの判定: 原典 TESNPC::FUN_00559110 は顔ノードの
            // 子を完全名 "FaceGenEyeLeft" / "FaceGenEyeRight" で照合して
            // 目テクスチャ差し替えの対象にする (decomp
            // f3blk_00540000_o2.cpp)。出荷パーツ NIF 内の実名は
            // "EyeLeftHuman:0" 等で、"eye" の部分文字列照合では
            // "EyebrowM:0" (眉) まで目と誤判定し、眉に目テクスチャが
            // 貼られる実害があった (FACE-RENDER 実測)。接頭辞 "eye"
            // から始まり "eyebrow" / "eyelash" でない形状名と、
            // 原典の完全名だけを目ジオメトリとする。
            // TriShape / TriStrips 両方を見る。
            let is_eye_part = part_nif.blocks.iter().any(|b| {
                let name = match b {
                    NifBlock::NiTriShape(s) => {
                        part_nif.get_string(s.geom.av.net.name_index).unwrap_or("")
                    }
                    NifBlock::NiTriStrips(s) => {
                        part_nif.get_string(s.geom.av.net.name_index).unwrap_or("")
                    }
                    _ => return false,
                };
                let lower = name.to_ascii_lowercase();
                lower == "facegeneyeleft"
                    || lower == "facegeneyeright"
                    || (lower.starts_with("eye")
                        && !lower.starts_with("eyebrow")
                        && !lower.starts_with("eyelash"))
            });

            let mut collector = ActorPartAnimCollector::new(
                part_idx,
                attach_bone_opt.as_deref(),
                is_hair,
                has_hat,
                tint_to_apply,
                head_texture_override,
                eye_texture_override,
                is_eye_part,
                head_geometry_morph,
                head_fg_sym,
                head_fg_asym,
                part_nif,
                &mut actor_anim_skins,
                &mut actor_anim_rigids,
            );
            // 顔モーフ用 TRI (パーツ NIF と同名の .tri、エンジン側で解決済み)
            collector.tri_model = part_tris.get(part_idx).cloned().flatten();

            traverse_block(
                0,
                &root_transform,
                None,
                None,
                None,
                part_nif,
                vfs,
                device,
                queue,
                context,
                &mut self.meshes,
                texture_cache,
                &mut part_bone_world_map,
                Some(&skel_bone_name_world_map),
                &default_texture,
                &default_normal_texture,
                &default_glow_texture,
                Some(&mut collector),
                None,
            );
        }

        // 3. アニメーションプレイヤーの初期化
        let anim_player = anim_clip
            .as_ref()
            .map(|c| AnimationPlayer::new((**c).clone()));

        // 4. 初期剛体パーツのワールド位置を行列バッファに即座に反映
        for rigid in &actor_anim_rigids {
            if rigid.mesh_index < self.meshes.len() {
                if let Some(bone_world) = skel_bone_name_world_map.get(&rigid.bone_name) {
                    let current_world = actor_world_mat * (*bone_world) * rigid.local_transform;
                    queue.write_buffer(
                        &self.meshes[rigid.mesh_index].model_uniform_buffer,
                        0,
                        bytemuck::cast_slice(&[current_world.to_cols_array_2d()]),
                    );
                    // バウンドも是正後の変換で再計算する。従来は走査時
                    // 変換のまま残り、頭部剛体パーツ (眉・髪) では
                    // head_align 分だけ描画位置とずれた球になっていた
                    // (実測: 眉の中心が実描画から約 (-8.4, 0, -7.1)
                    // ずれ、顔の構図合わせとバウンド依存処理を
                    // 誤らせた。FACE-RENDER レーン)。
                    let m = &mut self.meshes[rigid.mesh_index];
                    let local_bound = m.mesh.bound;
                    m.world_bound =
                        local_bound.transform(&NiTransform::from_mat4(current_world));
                    m.world_center = m.world_bound.center;
                }
            }
        }

        // 5. スキニング済みメッシュのモデル行列是正 (静的構築
        // from_actor_parts_with_cache の是正と同旨の add_actor
        // 版): 走査時の base_world にはアタッチボーン込みの
        // ルート変換が残り、パーツ内部のボーン鎖と二重変換に
        // なる (実測: HeadMale のバウンド中心 z=229.6 = 頭部
        // ボーン高さの約 2 倍)。スキニングはスケルトン空間の
        // ボーンワールドで完結し、モデル行列の契約は
        // 「アクター配置のみ」 (毎フレームの update() が
        // actor_world_mat を書き込むのと同じ)。バウンドは
        // 走査変換の逆変換でスケルトン空間へ戻し、アクター
        // 配置を掛け直す (剛体変換のため半径は不変)。
        for anim in &actor_anim_skins {
            if anim.mesh_index < self.meshes.len() {
                let m = &mut self.meshes[anim.mesh_index];
                let inv = m.base_world.inverse();
                m.world_center =
                    actor_world_mat.transform_point3(inv.transform_point3(m.world_center));
                m.world_bound.center =
                    actor_world_mat.transform_point3(inv.transform_point3(m.world_bound.center));
                m.base_world = actor_world_mat;
                queue.write_buffer(
                    &m.model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[actor_world_mat.to_cols_array_2d()]),
                );
            }
        }

        // 所属セルを刻み、セルアンロードで一緒に除去できるようにする。
        for m in &mut self.meshes[mesh_start..] {
            m.cell_id = cell_id;
        }

        let actor_idx = self.actors.len();
        self.actors.push(RenderActorInstance {
            form_id,
            base_id,
            cell_id,
            name: name.to_string(),
            world_transform: world_transform.clone(),
            skeleton_nif,
            parts,
            anim_player,
            kf_nif,
            sequence_manager: None,
            blend_from: None,
            blend_total: 0.3,
            anim_pose: initial_pose,
            post_head_override: None,
            anim_skin_meshes: actor_anim_skins,
            anim_rigid_meshes: actor_anim_rigids,
            face_weights: crate::tri::FaceMorphWeights::default(),
        });

        actor_idx
    }
}
