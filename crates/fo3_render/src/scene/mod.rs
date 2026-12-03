//! # シーングラフ描画ノード構築
//!
//! NIF ファイル内の階層ノードを再帰的にトラバースし、
//! Gamebryo 2.6 準拠のワールドトランスフォーム合成を行い、
//! GPU 描画コマンドリスト (`RenderScene`) を構築する。
//! 参照元: Gamebryo 2.6 `NiAVObject::UpdateDownwardPass`
//!
//! ## ボーン階層構築
//!
//! スキンメッシュのスキニング変形に必要なボーンのワールド変換行列は、
//! トラバース中に `bone_world_map` (block_index → Mat4) に蓄積される。
//! `NiSkinInstance.bones` の各ブロックインデックスからこのマップを参照し、
//! `apply_skinning_cpu_with_bones` に渡すことで、バインドポーズからの
//! 変形を正しく計算する。
//!
//! 参照元: `knowledge/actor_and_skin_mesh.md`, Gamebryo 2.6 `NiSkinInstance::Update`

pub mod actor;
pub mod bones;
pub mod bounds;
pub mod cell;
pub mod mesh;
pub mod traversal;


use glam::{Mat4, Vec3};
use std::collections::HashMap;

use fo3_gamebryo_core::NiTransform;
pub use fo3_nif::{NifBlock, NifFile};
use fo3_vfs::VfsManager;

use crate::collision::{extract_collision_lines, GpuCollisionMesh};
use crate::pipeline::RenderContext;
use crate::texture::GpuTexture;

pub use actor::*;
pub use bones::*;
pub use bounds::*;
pub use mesh::*;
pub use traversal::*;

/// NIF から構築された完全な描画シーン。
pub struct RenderScene {
    pub meshes: Vec<RenderMesh>,
    /// Havok コリジョンワイヤーフレームメッシュ群
    pub collision_meshes: Vec<GpuCollisionMesh>,
    /// シーン全体のバウンディング中心
    pub bounds_center: Vec3,
    /// シーン全体のバウンディング半径
    pub bounds_radius: f32,
    /// アニメーション対応スキンメッシュの更新情報リスト
    pub anim_skin_meshes: Vec<AnimatedSkinMesh>,
    /// アニメーション対応剛体アタッチメントメッシュの更新情報リスト (目・歯・舌など)
    pub anim_rigid_meshes: Vec<AnimatedRigidMesh>,
    /// セルまたはワールド内に配置された独立アクター群
    pub actors: Vec<RenderActorInstance>,
    /// 配置オブジェクト (REFR) ごとの生成メッシュインデックス範囲リスト
    pub refr_mesh_ranges: Vec<std::ops::Range<usize>>,
}

impl RenderScene {
    /// NIF ファイルと VFS から RenderScene を構築。
    pub fn from_nif(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        nif: &NifFile,
        vfs: &mut VfsManager,
    ) -> Self {
        let mut meshes = Vec::new();
        let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
        let mut bone_world_map: HashMap<i32, Mat4> = HashMap::new();
        let default_texture = GpuTexture::create_default_white(device, queue);
        let default_normal_texture = GpuTexture::create_default_normal(device, queue);
        let default_glow_texture = GpuTexture::create_default_black(device, queue);

        // ルートブロック（通常 0 番）からトラバース開始
        let root_transform = NiTransform::default();

        // プレパス: スケルトン階層全体のワールド変換を先に蓄積する。
        // NiTriShape がボーン NiNode より先のブロック順 / 子ノード配列順で
        // 現れる NIF ファイルでも、スキニング時に全ボーン行列が解決済みであることを保証する。
        // 参照元: knowledge/actor_and_skin_mesh.md, Gamebryo 2.6 NiAVObject::UpdateDownwardPass
        if !nif.blocks.is_empty() {
            collect_bone_world_transforms(0, &root_transform, nif, &mut bone_world_map);
            traverse_block(
                0,
                &root_transform,
                None,
                None,
                None,
                nif,
                vfs,
                device,
                queue,
                context,
                &mut meshes,
                &mut texture_cache,
                &mut bone_world_map,
                None,
                &default_texture,
                &default_normal_texture,
                &default_glow_texture,
                None,
            );
        }

        // コリジョンワイヤーフレームの抽出
        let mut collision_meshes = Vec::new();
        let col_lines = extract_collision_lines(nif);
        if let Some(gpu_col) = GpuCollisionMesh::new(
            device,
            &context.model_bind_group_layout,
            &col_lines,
            &root_transform,
        ) {
            collision_meshes.push(gpu_col);
        }

        // バウンディング計算 (簡易 AABB から包含球を概算)
        let (bounds_center, bounds_radius) = calculate_scene_bounds(nif);

        // アニメーション対応スキンメッシュ情報を収集
        let anim_skin_meshes = collect_anim_skin_meshes(nif, &meshes);

        RenderScene {
            meshes,
            collision_meshes,
            bounds_center,
            bounds_radius,
            anim_skin_meshes,
            anim_rigid_meshes: Vec::new(),
            actors: Vec::new(),
            refr_mesh_ranges: Vec::new(),
        }
    }

    /// 複数パーツ NIF とスケルトン NIF からキャラクタ（人型アクター）用 RenderScene を構築する。
    ///
    /// Fallout 3 の人型キャラクタは、スケルトン (`skeleton.nif`) に
    /// 複数のパーツ NIF（頭部 `headhuman.nif`、胴体 `upperbody.nif` / 衣装、右手 `righthand.nif`、左手 `lefthand.nif` 等）を
    /// 結合（アセンブリ）して構成される。
    /// 各パーツのスキンメッシュは、スケルトン側の同一ボーン名ノードのワールド変換によって変形される。
    ///
    /// 参照元:
    /// - Gamebryo 2.6 キャラクタパーツ合成 (`NiActorManager` / シーングラフ結合)
    /// - `knowledge/actor_and_skin_mesh.md` (セクション 4.4, 4.5)
    pub fn from_actor_parts(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        skeleton_nif: &NifFile,
        parts: &[&NifFile],
        vfs: &mut VfsManager,
    ) -> Self {
        let mut texture_cache = HashMap::new();
        Self::from_actor_parts_with_cache(
            device,
            queue,
            context,
            skeleton_nif,
            parts,
            vfs,
            &mut texture_cache,
        )
    }

    /// テクスチャキャッシュを外部から共有してアクターパーツシーンを構築する。
    pub fn from_actor_parts_with_cache(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        skeleton_nif: &NifFile,
        parts: &[&NifFile],
        vfs: &mut VfsManager,
        texture_cache: &mut HashMap<String, GpuTexture>,
    ) -> Self {
        let mut meshes = Vec::new();
        let default_texture = GpuTexture::create_default_white(device, queue);
        let default_normal_texture = GpuTexture::create_default_normal(device, queue);
        let default_glow_texture = GpuTexture::create_default_black(device, queue);

        // 1. スケルトンの初期姿勢（T-Pose）におけるボーン名ワールド変換マップを構築
        let mut skel_bone_world_map = HashMap::new();
        let mut skel_bone_name_world_map = HashMap::new();
        let initial_pose = crate::animation::SkeletonPose::default();
        crate::recompute_bone_world_maps_with_pose(
            skeleton_nif,
            &initial_pose,
            &mut skel_bone_world_map,
            &mut skel_bone_name_world_map,
        );

        let mut anim_skin_meshes = Vec::new();
        let mut anim_rigid_meshes = Vec::new();

        // 2. 各パーツ NIF のメッシュを走査・生成
        for (part_idx, part_nif) in parts.iter().enumerate() {
            if part_nif.blocks.is_empty() {
                continue;
            }
            let mut part_bone_world_map = HashMap::new();

            // パーツが剛体アタッチメントボーン (例: "Bip01 Head") を指定しているか判定
            let attach_bone_opt = find_attach_bone_name(part_nif);
            let root_transform = if let Some(ref bone_name) = attach_bone_opt {
                if let Some(skel_world) = skel_bone_name_world_map.get(bone_name) {
                    NiTransform::from_mat4(*skel_world)
                } else {
                    NiTransform::default()
                }
            } else {
                NiTransform::default()
            };

            // パーツ自身のローカルボーンマップも収集（フォールバック用）
            collect_bone_world_transforms(0, &root_transform, part_nif, &mut part_bone_world_map);

            let mut collector = ActorPartAnimCollector::new(
                part_idx,
                attach_bone_opt.as_deref(),
                false,
                false,
                None,
                None,
                None,
                None,
                None,
                part_nif,
                &mut anim_skin_meshes,
                &mut anim_rigid_meshes,
            );

            // スケルトンのボーン名マップを優先して初期スキニング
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
                &mut meshes,
                &mut *texture_cache,
                &mut part_bone_world_map,
                Some(&skel_bone_name_world_map),
                &default_texture,
                &default_normal_texture,
                &default_glow_texture,
                Some(&mut collector),
            );
        }

        // コリジョンワイヤーフレームの抽出（スケルトンから）
        let mut collision_meshes = Vec::new();
        let col_lines = extract_collision_lines(skeleton_nif);
        let root_transform = NiTransform::default();
        if let Some(gpu_col) = GpuCollisionMesh::new(
            device,
            &context.model_bind_group_layout,
            &col_lines,
            &root_transform,
        ) {
            collision_meshes.push(gpu_col);
        }

        // バウンディング計算（全パーツの AABB 包含）
        let (bounds_center, bounds_radius) = calculate_scene_bounds_from_parts(parts);

        RenderScene {
            meshes,
            collision_meshes,
            bounds_center,
            bounds_radius,
            anim_skin_meshes,
            anim_rigid_meshes,
            actors: Vec::new(),
            refr_mesh_ranges: Vec::new(),
        }
    }

    /// セルをアンロードし、削除されたメッシュの旧インデックス一覧 (昇順) を返す。
    ///
    /// 描画メッシュ・コリジョンメッシュ・アクターをセル単位で除去し、
    /// メッシュインデックスを保持する全リスト (アニメーション対応メッシュ、
    /// REFR メッシュ範囲、アクターのアニメーションリスト) を再マップする。
    /// 再マップしないと残存セルのエントリが別セルのメッシュを指す
    /// (ダングリング参照) ため、除去と再マップは不可分に行う。
    /// 呼び出し側は戻り値の削除インデックスで RefrBinding 等の外部インデックスも直せる。
    pub fn unload_cell(&mut self, cell_id: u32) -> Vec<usize> {
        let removed: Vec<usize> = self
            .meshes
            .iter()
            .enumerate()
            .filter(|(_, m)| m.cell_id == Some(cell_id))
            .map(|(i, _)| i)
            .collect();

        self.actors.retain(|a| a.cell_id != Some(cell_id));
        if removed.is_empty() {
            return removed;
        }

        self.meshes.retain(|m| m.cell_id != Some(cell_id));
        self.collision_meshes.retain(|c| c.cell_id != Some(cell_id));
        retain_remap_skin(&mut self.anim_skin_meshes, &removed);
        retain_remap_rigid(&mut self.anim_rigid_meshes, &removed);
        self.refr_mesh_ranges
            .retain_mut(|range| remap_mesh_range(range, &removed));
        for actor in &mut self.actors {
            retain_remap_skin(&mut actor.anim_skin_meshes, &removed);
            retain_remap_rigid(&mut actor.anim_rigid_meshes, &removed);
        }
        removed
    }

    /// Worldstreaming用: 差分ロードしたシーンを現在のシーンにマージする
    ///
    /// `other` 側のメッシュインデックス (アニメーションリスト・REFR 範囲・
    /// アクターのアニメーションリスト) はマージ先の末尾へオフセットしてから
    /// 連結する。オフセットしないと追加分が既存メッシュを指してしまう。
    pub fn append(&mut self, mut other: RenderScene) {
        let offset = self.meshes.len();
        if offset != 0 {
            for anim in &mut other.anim_skin_meshes {
                anim.mesh_index += offset;
            }
            for anim in &mut other.anim_rigid_meshes {
                anim.mesh_index += offset;
            }
            for range in &mut other.refr_mesh_ranges {
                range.start += offset;
                range.end += offset;
            }
            for actor in &mut other.actors {
                for anim in &mut actor.anim_skin_meshes {
                    anim.mesh_index += offset;
                }
                for anim in &mut actor.anim_rigid_meshes {
                    anim.mesh_index += offset;
                }
            }
        }
        self.meshes.append(&mut other.meshes);
        self.collision_meshes.append(&mut other.collision_meshes);
        self.anim_skin_meshes.append(&mut other.anim_skin_meshes);
        self.anim_rigid_meshes.append(&mut other.anim_rigid_meshes);
        self.actors.append(&mut other.actors);
        self.refr_mesh_ranges.append(&mut other.refr_mesh_ranges);
        // bounds_center / bounds_radius は全体の巨大な球になるため、ストリーミング時は再計算不要。
    }

    /// シーン内のすべてのメッシュを描画する（不透明パス → 半透明パス）。
    /// 参照元: Gamebryo 2.6 レンダリング順序（不透明オブジェクトを先に深度書き込みありで描画し、その後半透明オブジェクトを合成）
    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        context: &'a RenderContext,
    ) {
        self.render_with_camera_pos(render_pass, context, None);
    }

    /// カメラ位置を考慮してシーンを描画（半透明メッシュをカメラから遠い順にソートして合成）。
    /// 参照元: Gamebryo 2.6 `NiAccumulator::RecordObject` (奥から手前へのソート描画)
    pub fn render_with_camera_pos<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        context: &'a RenderContext,
        camera_pos: Option<Vec3>,
    ) {
        // 1. 不透明メッシュ群の描画 (深度書き込み有効)
        let mut current_skinned: Option<bool> = None;
        for mesh_node in self
            .meshes
            .iter()
            .filter(|m| m.is_visible && !m.is_transparent)
        {
            let is_skinned = mesh_node.bone_palette.is_some();
            if current_skinned != Some(is_skinned) {
                render_pass.set_pipeline(if is_skinned {
                    &context.skinned_pipeline
                } else {
                    &context.pipeline
                });
                current_skinned = Some(is_skinned);
            }

            render_pass.set_bind_group(1, &mesh_node.model_bind_group, &[]);
            render_pass.set_bind_group(2, &mesh_node.texture_bind_group, &[]);
            if let Some(ref bp) = mesh_node.bone_palette {
                render_pass.set_bind_group(3, &bp.bind_group, &[]);
            }
            render_pass.set_vertex_buffer(0, mesh_node.mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(
                mesh_node.mesh.index_buffer.slice(..),
                wgpu::IndexFormat::Uint16,
            );
            render_pass.draw_indexed(0..mesh_node.mesh.num_elements, 0, 0..1);
        }

        // 2. 半透明メッシュ群の描画 (深度書き込み無効、アルファブレンド)
        let mut transparent_meshes: Vec<&RenderMesh> = self
            .meshes
            .iter()
            .filter(|m| m.is_visible && m.is_transparent)
            .collect();

        // ソートが要求されている（!is_no_sorter()）かつカメラ座標が与えられている場合、カメラから遠い順（降順）にソート
        // 参照元: references/nifskope/src/gl/glproperty.cpp:L230, Gamebryo 2.6 NiAlphaProperty
        if let Some(cam) = camera_pos {
            transparent_meshes.sort_by(|a, b| {
                if a.alpha_sort && b.alpha_sort {
                    let dist_a = a.world_center.distance_squared(cam);
                    let dist_b = b.world_center.distance_squared(cam);
                    dist_b
                        .partial_cmp(&dist_a)
                        .unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    std::cmp::Ordering::Equal
                }
            });
        }

        let mut current_trans_skinned: Option<bool> = None;
        for mesh_node in transparent_meshes {
            let is_skinned = mesh_node.bone_palette.is_some();
            if current_trans_skinned != Some(is_skinned) {
                render_pass.set_pipeline(if is_skinned {
                    &context.transparent_skinned_pipeline
                } else {
                    &context.transparent_pipeline
                });
                current_trans_skinned = Some(is_skinned);
            }

            render_pass.set_bind_group(1, &mesh_node.model_bind_group, &[]);
            render_pass.set_bind_group(2, &mesh_node.texture_bind_group, &[]);
            if let Some(ref bp) = mesh_node.bone_palette {
                render_pass.set_bind_group(3, &bp.bind_group, &[]);
            }
            render_pass.set_vertex_buffer(0, mesh_node.mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(
                mesh_node.mesh.index_buffer.slice(..),
                wgpu::IndexFormat::Uint16,
            );
            render_pass.draw_indexed(0..mesh_node.mesh.num_elements, 0, 0..1);
        }
    }

    /// シーン内のすべての Havok コリジョンワイヤーフレームを描画する。
    pub fn render_collision<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        context: &'a RenderContext,
    ) {
        render_pass.set_pipeline(&context.collision_pipeline);
        for col_mesh in &self.collision_meshes {
            render_pass.set_bind_group(1, &col_mesh.model_bind_group, &[]);
            render_pass.set_vertex_buffer(0, col_mesh.vertex_buffer.slice(..));
            render_pass.draw(0..col_mesh.num_vertices, 0..1);
        }
    }
}

/// 削除されたメッシュインデックス集合 (昇順) に対して旧インデックスを
/// 新インデックスへ写像する。削除されたインデックス自体は `None`。
pub fn remap_mesh_index(removed: &[usize], old: usize) -> Option<usize> {
    match removed.binary_search(&old) {
        Ok(_) => None,
        Err(pos) => Some(old - pos),
    }
}

/// アニメーション対応スキンメッシュ一覧から削除分を取り除き、残りを再マップする。
fn retain_remap_skin(list: &mut Vec<AnimatedSkinMesh>, removed: &[usize]) {
    list.retain_mut(|anim| match remap_mesh_index(removed, anim.mesh_index) {
        Some(new_index) => {
            anim.mesh_index = new_index;
            true
        }
        None => false,
    });
}

/// アニメーション対応剛体メッシュ一覧から削除分を取り除き、残りを再マップする。
fn retain_remap_rigid(list: &mut Vec<AnimatedRigidMesh>, removed: &[usize]) {
    list.retain_mut(|anim| match remap_mesh_index(removed, anim.mesh_index) {
        Some(new_index) => {
            anim.mesh_index = new_index;
            true
        }
        None => false,
    });
}

/// REFR メッシュ範囲を再マップする。範囲は 1 REFR = 1 セルに属する連続領域の
/// ため、開始点が削除されていれば範囲ごと破棄し、そうでなければ長さを保ってずらす。
fn remap_mesh_range(range: &mut std::ops::Range<usize>, removed: &[usize]) -> bool {
    if range.start >= range.end {
        // 空範囲は削除点への挿入位置としてずらすだけ (破棄しない)。
        let shift = removed.partition_point(|&r| r < range.start);
        range.start -= shift;
        range.end -= shift;
        return true;
    }
    match remap_mesh_index(removed, range.start) {
        Some(new_start) => {
            let len = range.end - range.start;
            *range = new_start..(new_start + len);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod streaming_index_tests {
    use super::*;

    fn skin(index: usize) -> AnimatedSkinMesh {
        AnimatedSkinMesh {
            mesh_index: index,
            part_index: 0,
            geo_data_block: 0,
            skin_instance_block: 0,
        }
    }

    #[test]
    fn remap_mesh_index_basics() {
        let removed = [1usize, 3, 4];
        assert_eq!(remap_mesh_index(&removed, 0), Some(0));
        assert_eq!(remap_mesh_index(&removed, 1), None);
        assert_eq!(remap_mesh_index(&removed, 2), Some(1));
        assert_eq!(remap_mesh_index(&removed, 3), None);
        assert_eq!(remap_mesh_index(&removed, 5), Some(2));
        assert_eq!(remap_mesh_index(&[], 7), Some(7));
    }

    #[test]
    fn retain_remap_drops_removed_and_shifts_survivors() {
        let removed = [1usize, 3, 4];
        let mut list = vec![skin(0), skin(1), skin(2), skin(4), skin(5)];
        retain_remap_skin(&mut list, &removed);
        let indices: Vec<usize> = list.iter().map(|a| a.mesh_index).collect();
        assert_eq!(indices, vec![0, 1, 2]);
    }

    #[test]
    fn remap_range_shifts_kept_and_drops_removed() {
        let removed = [1usize, 3, 4];
        let mut kept = 5..8;
        assert!(remap_mesh_range(&mut kept, &removed));
        assert_eq!(kept, 2..5);
        let mut dropped = 3..5;
        assert!(!remap_mesh_range(&mut dropped, &removed));
        let mut empty = 5..5;
        assert!(remap_mesh_range(&mut empty, &removed));
        assert_eq!(empty, 2..2);
    }
}
