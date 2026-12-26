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
pub mod features;
pub mod bounds;
pub mod cell;
pub mod mesh;
pub mod traversal;


use glam::{Mat3, Mat4, Vec3};
use std::collections::HashMap;

use fo3_gamebryo_core::NiTransform;
pub use fo3_nif::{NifBlock, NifFile};
use fo3_vfs::VfsManager;

use crate::collision::{extract_collision_lines, GpuCollisionMesh};
use crate::lighting::PlacedPointLight;
use crate::particle_gpu::ParticleGpu;
use crate::particles::ParticleSim;
use crate::pipeline::RenderContext;
use crate::texture::GpuTexture;

pub use actor::*;
pub use bones::*;
pub use bounds::*;
pub use mesh::*;
pub use traversal::*;

/// パーティクルシステムの実行時状態 (Phase 10c)。
pub struct ParticleRuntime {
    pub sim: ParticleSim,
    pub gpu: ParticleGpu,
    pub cell_id: Option<u32>,
}

impl ParticleRuntime {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        texture_cache: &mut HashMap<String, GpuTexture>,
        default_texture: &GpuTexture,
        def: crate::particles::ParticleSystemDef,
        cell_id: Option<u32>,
        seed: u32,
    ) -> Self {
        let gpu = ParticleGpu::new(device, queue, context, vfs, texture_cache, default_texture, &def);
        ParticleRuntime {
            sim: ParticleSim::new(def, seed),
            gpu,
            cell_id,
        }
    }
}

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
    /// パーティクルシステム群 (Phase 10c)
    pub particle_systems: Vec<ParticleRuntime>,
    /// NIF 内蔵の点光源 (セル単位で出し入れする, Phase 10c)
    pub nif_lights: Vec<PlacedPointLight>,
    /// NIF 内デカール配置データ (セル ID 付き, Phase 10c)
    pub decals: Vec<(Option<u32>, features::DecalDef)>,
    /// NIF 内環境光の色 (統合は名前付きシーム, Phase 10c)
    pub nif_ambient: Vec<[f32; 3]>,
}

/// WebGPU NDC (`z ∈ [0, 1]`) 向けの視錐 6 平面 (Gribb-Hartmann 抽出)。
/// 07節 U5 是正: Gamebryo `NiCullingProcess` / `NiFrustumPlanes` 相当の境界球カリング。
struct FrustumPlanes {
    planes: [glam::Vec4; 6],
}

impl FrustumPlanes {
    fn from_view_proj(vp: Mat4) -> Self {
        let r0 = vp.row(0);
        let r1 = vp.row(1);
        let r2 = vp.row(2);
        let r3 = vp.row(3);
        let raw = [
            r3 + r0, // Left
            r3 - r0, // Right
            r3 + r1, // Bottom
            r3 - r1, // Top
            r2,      // Near (WebGPU z >= 0)
            r3 - r2, // Far  (WebGPU z <= w)
        ];
        let mut planes = [glam::Vec4::ZERO; 6];
        for (i, p) in raw.iter().enumerate() {
            let len = p.truncate().length();
            planes[i] = if len > 1e-6 { *p / len } else { *p };
        }
        Self { planes }
    }

    fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        for p in &self.planes {
            let dist = p.x * center.x + p.y * center.y + p.z * center.z + p.w;
            if dist < -radius {
                return false;
            }
        }
        true
    }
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

        // Phase 10c: パーティクル / NIF 内ライト / デカールを収集する
        let feats = features::collect_nif_features(nif, Mat4::IDENTITY);
        let mut particle_systems = Vec::new();
        for (i, def) in feats.particle_systems.into_iter().enumerate() {
            particle_systems.push(ParticleRuntime::new(
                device,
                queue,
                context,
                vfs,
                &mut texture_cache,
                &default_texture,
                def,
                None,
                0x9E3779B9u32.wrapping_mul(i as u32 + 1),
            ));
        }

        RenderScene {
            meshes,
            collision_meshes,
            bounds_center,
            bounds_radius,
            anim_skin_meshes,
            anim_rigid_meshes: Vec::new(),
            actors: Vec::new(),
            refr_mesh_ranges: Vec::new(),
            particle_systems,
            nif_lights: feats.point_lights,
            decals: feats.decals.into_iter().map(|d| (None, d)).collect(),
            nif_ambient: feats.ambient_colors,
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
                false,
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
                None,
            );
        }

        // スキニング済みメッシュのモデル行列是正: スキニング
        // (GPU パレット / CPU 焼き込み) はスケルトン空間の
        // ボーンワールド変換で完結しており、モデル行列の契約は
        // 「アクター配置のみ」 (世界側の毎フレーム更新が
        // actor_world_mat を書き込むのと同じ)。静的構築では
        // 配置 = 恒等行列。走査時の world_transform (アタッチ
        // ボーンのルート変換を含む) が残ると二重変換になる
        // (実測: HeadMale のバウンド中心 z=229.5 = 頭部ボーン
        // 高さの約 2 倍に描画され、目・口等の剛体パーツと
        // 分離した)。バウンドは走査変換の逆変換で戻す
        // (当該変換は剛体変換のため半径は不変)。
        {
            let skinned: std::collections::HashSet<usize> = anim_skin_meshes
                .iter()
                .map(|a| a.mesh_index)
                .collect();
            for (i, m) in meshes.iter_mut().enumerate() {
                if !skinned.contains(&i) {
                    continue;
                }
                let inv = m.base_world.inverse();
                m.world_center = inv.transform_point3(m.world_center);
                m.world_bound.center = inv.transform_point3(m.world_bound.center);
                m.base_world = Mat4::IDENTITY;
                queue.write_buffer(
                    &m.model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[Mat4::IDENTITY.to_cols_array_2d()]),
                );
            }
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
            particle_systems: Vec::new(),
            nif_lights: Vec::new(),
            decals: Vec::new(),
            nif_ambient: Vec::new(),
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
        self.particle_systems.retain(|p| p.cell_id != Some(cell_id));
        self.nif_lights.retain(|l| l.cell_id != Some(cell_id));
        self.decals.retain(|(c, _)| *c != Some(cell_id));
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
        self.particle_systems.append(&mut other.particle_systems);
        self.nif_lights.append(&mut other.nif_lights);
        self.decals.append(&mut other.decals);
        self.nif_ambient.append(&mut other.nif_ambient);
        // bounds_center / bounds_radius は全体の巨大な球になるため、ストリーミング時は再計算不要。
    }

    /// シーン内のすべてのメッシュを描画する（不透明パス → 半透明パス）。
    /// 参照元: Gamebryo 2.6 レンダリング順序（不透明オブジェクトを先に深度書き込みありで描画し、その後半透明オブジェクトを合成）
    pub fn render(
        &self,
        render_pass: &mut wgpu::RenderPass,
        context: &RenderContext,
    ) {
        self.render_with_camera_pos(render_pass, context, None);
    }

    /// カメラ位置を考慮してシーンを描画（半透明メッシュをカメラから遠い順にソートして合成）。
    /// 参照元: Gamebryo 2.6 `NiAccumulator::RecordObject` (奥から手前へのソート描画)
    pub fn render_with_camera_pos(
        &self,
        render_pass: &mut wgpu::RenderPass,
        context: &RenderContext,
        camera_pos: Option<Vec3>,
    ) {
        self.render_with_camera_and_frustum(render_pass, context, camera_pos, None);
    }

    /// カメラ位置と視錐台 (View-Projection 行列) を用いてシーンを描画する。
    /// 静的メッシュは `world_bound` の境界球で視錐 6 平面カリングを行う (07節 U5 是正)。
    pub fn render_with_camera_and_frustum(
        &self,
        render_pass: &mut wgpu::RenderPass,
        context: &RenderContext,
        camera_pos: Option<Vec3>,
        view_proj: Option<Mat4>,
    ) {
        let frustum = view_proj.map(FrustumPlanes::from_view_proj);
        let in_frustum = |m: &RenderMesh| -> bool {
            if let Some(ref f) = frustum {
                if m.bone_palette.is_none() && m.world_bound.radius > 0.0 {
                    // 近距離メッシュ (ドア・フェンス・アクター剛体パーツ等) は安全側でカリングしない
                    if let Some(cam) = camera_pos {
                        if cam.distance(m.world_bound.center) <= m.world_bound.radius * 1.5 + 384.0 {
                            return true;
                        }
                    }
                    return f.intersects_sphere(
                        m.world_bound.center,
                        m.world_bound.radius * 1.5 + 128.0,
                    );
                }
            }
            true
        };

        // 1. 不透明メッシュ群の描画 (深度書き込み有効)
        let mut current_opaque_key: Option<(bool, bool)> = None;
        for mesh_node in self
            .meshes
            .iter()
            .filter(|m| m.is_visible && !m.is_transparent && in_frustum(m))
        {
            let is_skinned = mesh_node.bone_palette.is_some();
            let cull_back = !mesh_node.double_sided;
            let key = (is_skinned, cull_back);
            if current_opaque_key != Some(key) {
                render_pass.set_pipeline(match (is_skinned, cull_back) {
                    (true, true) => &context.skinned_pipeline_cull_back,
                    (true, false) => &context.skinned_pipeline,
                    (false, true) => &context.pipeline_cull_back,
                    (false, false) => &context.pipeline,
                });
                // Phase 10c FINISHER: シャドウサンプリングは group 0
                // (カメラ&ライティング, binding 2-4) に畳み込み済み。
                // group 0 は呼び出し側がセットするため、ここでの個別セットは不要。
                current_opaque_key = Some(key);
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
            .filter(|m| m.is_visible && m.is_transparent && in_frustum(m))
            .collect();

        // ソートが要求されている（!is_no_sorter()）かつカメラ座標が与えられている場合、カメラから遠い順（降順）にソート
        // 参照元: references/nifskope/src/gl/glproperty.cpp:L230, Gamebryo 2.6 NiAlphaProperty
        if let Some(cam) = camera_pos {
            // Sort ONLY the alpha_sort meshes, among the slots they
            // occupy, far-to-near (stable); non-alpha_sort meshes keep
            // their original positions. The previous form (compare by
            // distance only when BOTH meshes are alpha_sort, Equal
            // otherwise) is a non-transitive comparator: sort_by may
            // panic on it, and the transparent draw order can flip
            // discontinuously as the eye moves.
            let mut sorted_subset: Vec<&RenderMesh> = transparent_meshes
                .iter()
                .copied()
                .filter(|m| m.alpha_sort)
                .collect();
            sorted_subset.sort_by(|a, b| {
                let dist_a = a.world_center.distance_squared(cam);
                let dist_b = b.world_center.distance_squared(cam);
                dist_b
                    .partial_cmp(&dist_a)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let mut subset_iter = sorted_subset.into_iter();
            for mesh in transparent_meshes.iter_mut() {
                if mesh.alpha_sort {
                    *mesh = subset_iter
                        .next()
                        .expect("alpha_sort subset size must match");
                }
            }
        }

        // パイプライン選択は (スキニング有無, ブレンド係数組) の組で
        // 行う (S-RND-2)。バリアントはメッシュ構築時に生成済みで、
        // ここではキャッシュ参照のみ。未生成 (手組みメッシュ等) の
        // 場合は既定の透明パイプラインへフォールバックする。
        let mut current_trans_key: Option<(bool, Option<(u8, u8)>, bool)> = None;
        let mut current_variant: Option<std::sync::Arc<wgpu::RenderPipeline>> = None;
        for mesh_node in transparent_meshes {
            let is_skinned = mesh_node.bone_palette.is_some();
            let cull_back = !mesh_node.double_sided;
            let key = (is_skinned, mesh_node.blend_funcs, cull_back);
            if current_trans_key != Some(key) {
                current_variant = mesh_node.blend_funcs.and_then(|(src_func, dst_func)| {
                    context.blend_variant_cached(crate::blend::BlendVariantKey {
                        skinned: is_skinned,
                        depth_write: false,
                        src_func,
                        dst_func,
                        cull_back,
                    })
                });
                match &current_variant {
                    Some(p) => render_pass.set_pipeline(p),
                    None => render_pass.set_pipeline(if is_skinned {
                        &context.transparent_skinned_pipeline
                    } else {
                        &context.transparent_pipeline
                    }),
                }
                // Phase 10c FINISHER: シャドウは group 0 に畳み込み済み (上記参照)。
                current_trans_key = Some(key);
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

    /// 名前でメッシュの可視性を切り替える。切り替えた件数を返す。
    ///
    /// レンダリング済みメニューのクラスがページ状態に応じてモデル
    /// ノードの出し分けを行う提示 (例: SPECIAL ブックのページ別
    /// コントロール群) のための操作口。
    pub fn set_mesh_visible(&mut self, name: &str, visible: bool) -> usize {
        let mut count = 0;
        for m in &mut self.meshes {
            if m.name == name {
                m.is_visible = visible;
                count += 1;
            }
        }
        count
    }

    /// 名前でメッシュのディフューズテクスチャを差し替える。
    /// 差し替えた件数を返す。
    ///
    /// レンダリング済みメニューのクラスが行うテクスチャ差し替え
    /// (例: babybook02.nif の `Pk_PointVal:0` へ `BBNumber{値}.dds`
    /// を割り当てる) のための操作口。法線/グローマップは対象
    /// ジオメトリのプロパティから再導出し、構築時と同じ構成の
    /// バインドグループを再生成する。
    /// 参照元: 出荷データ `meshes\terminals\babybook02.nif` の
    /// メッシュ命名とテクスチャセット (実測センサス)。
    pub fn set_mesh_diffuse(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        nif: &NifFile,
        vfs: &mut VfsManager,
        name: &str,
        diffuse_path: &str,
    ) -> usize {
        // 対象ジオメトリの法線/グローを NIF プロパティから再導出する。
        let mut normal_path = None;
        let mut glow_path = None;
        for block in &nif.blocks {
            let (geom_name, props) = match block {
                NifBlock::NiTriStrips(s) => (
                    nif.get_string(s.geom.av.net.name_index as u32),
                    &s.geom.av.properties,
                ),
                NifBlock::NiTriShape(s) => (
                    nif.get_string(s.geom.av.net.name_index as u32),
                    &s.geom.av.properties,
                ),
                _ => continue,
            };
            if geom_name == Some(name) {
                let (_, n, g) = find_texture_paths(props, nif);
                normal_path = n;
                glow_path = g;
                break;
            }
        }
        let diffuse_norm = crate::resource::normalize_texture_path(diffuse_path);
        let mut cache: HashMap<String, GpuTexture> = HashMap::new();
        ensure_texture_cached(&Some(diffuse_norm.clone()), vfs, device, queue, &mut cache);
        ensure_texture_cached(&normal_path, vfs, device, queue, &mut cache);
        ensure_texture_cached(&glow_path, vfs, device, queue, &mut cache);
        let default_texture = GpuTexture::create_default_white(device, queue);
        let default_normal = GpuTexture::create_default_normal(device, queue);
        let default_glow = GpuTexture::create_default_black(device, queue);
        let diffuse_tex = cache.get(&diffuse_norm).unwrap_or(&default_texture);
        let normal_tex = normal_path
            .as_ref()
            .and_then(|p| cache.get(p))
            .unwrap_or(&default_normal);
        let glow_tex = glow_path
            .as_ref()
            .and_then(|p| cache.get(p))
            .unwrap_or(&default_glow);

        let mut count = 0;
        for m in self.meshes.iter_mut().filter(|m| m.name == name) {
            m.texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("Texture Bind Group (swapped): {}", name)),
                layout: &context.texture_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&diffuse_tex.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&diffuse_tex.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&normal_tex.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&glow_tex.view),
                    },
                ],
            });
            count += 1;
        }
        count
    }

    /// 名前でメッシュのディフューズを「外部テクスチャビュー」へ
    /// 差し替える。差し替えた件数を返す。
    ///
    /// レンダリング済みメニュー (`FORenderedMenu`) が、モデル内の
    /// 画面ジオメトリへ実メニューテクスチャを載せるための口。
    /// 原典では画面ジオメトリが既定テクスチャ
    /// (`Textures\Pipboy3000\screen.dds`) を使い、クラス側が
    /// `SetDefaultTexture` でその実体をメニューテクスチャへ
    /// 差し替える (逆コンパイル `FUN_0069a4b0` / `FUN_00697660`、
    /// Pip-Boy の `pipboyscreen` と RaceSex の `Screen` が同じ
    /// 経路)。`set_mesh_diffuse` は VFS パス由来の差し替えのみ
    /// 対応するため、オフスクリーン描画済みテクスチャ (タイル
    /// 描画結果) を直接割り当てる本口を別に用意する。法線 /
    /// グローは `set_mesh_diffuse` と同じく対象ジオメトリの
    /// プロパティから再導出する。
    pub fn set_mesh_diffuse_external(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        nif: &NifFile,
        vfs: &mut VfsManager,
        name: &str,
        diffuse_view: &wgpu::TextureView,
        diffuse_sampler: &wgpu::Sampler,
    ) -> usize {
        // 対象ジオメトリの法線/グローを NIF プロパティから再導出する
        // (set_mesh_diffuse と同じ手順)。
        let mut normal_path = None;
        let mut glow_path = None;
        for block in &nif.blocks {
            let (geom_name, props) = match block {
                NifBlock::NiTriStrips(s) => (
                    nif.get_string(s.geom.av.net.name_index as u32),
                    &s.geom.av.properties,
                ),
                NifBlock::NiTriShape(s) => (
                    nif.get_string(s.geom.av.net.name_index as u32),
                    &s.geom.av.properties,
                ),
                _ => continue,
            };
            if geom_name == Some(name) {
                let (_, n, g) = find_texture_paths(props, nif);
                normal_path = n;
                glow_path = g;
                break;
            }
        }
        let mut cache: HashMap<String, GpuTexture> = HashMap::new();
        ensure_texture_cached(&normal_path, vfs, device, queue, &mut cache);
        ensure_texture_cached(&glow_path, vfs, device, queue, &mut cache);
        let default_normal = GpuTexture::create_default_normal(device, queue);
        let default_glow = GpuTexture::create_default_black(device, queue);
        let normal_tex = normal_path
            .as_ref()
            .and_then(|p| cache.get(p))
            .unwrap_or(&default_normal);
        let glow_tex = glow_path
            .as_ref()
            .and_then(|p| cache.get(p))
            .unwrap_or(&default_glow);

        let mut count = 0;
        for m in self.meshes.iter_mut().filter(|m| m.name == name) {
            m.texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("Texture Bind Group (external): {}", name)),
                layout: &context.texture_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(diffuse_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(diffuse_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&normal_tex.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&glow_tex.view),
                    },
                ],
            });
            count += 1;
        }
        count
    }

    /// Phase 10c: 指向性光シャドウマップを描く (光源視点の深度パス)。
    /// キャスターは不透明な静的メッシュのみ。スキンメッシュ (アクター) は
    /// 頂点フォーマットが異なるため対象外 (名前付きシーム)。
    /// `light_dir` は光源方向 (面から光源へ向かう単位ベクトル相当、
    /// LightingUniform.dir_light_dir と同じ規約)。
    pub fn render_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        context: &RenderContext,
        queue: &wgpu::Queue,
        light_dir: Vec3,
        center: Vec3,
        extent: f32,
    ) {
        let Some(vp) = shadow_view_proj(light_dir, center, extent, context.shadow_map_size)
        else {
            return;
        };
        queue.write_buffer(
            &context.shadow_light_buffer,
            0,
            bytemuck::cast_slice(&[vp.to_cols_array_2d()]),
        );
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Shadow Map Pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &context.shadow_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&context.shadow_pipeline);
        pass.set_bind_group(0, &context.shadow_camera_bind_group, &[]);
        for mesh_node in self
            .meshes
            .iter()
            .filter(|m| m.is_visible && !m.is_transparent && m.bone_palette.is_none())
        {
            pass.set_bind_group(1, &mesh_node.model_bind_group, &[]);
            pass.set_vertex_buffer(0, mesh_node.mesh.vertex_buffer.slice(..));
            pass.set_index_buffer(
                mesh_node.mesh.index_buffer.slice(..),
                wgpu::IndexFormat::Uint16,
            );
            pass.draw_indexed(0..mesh_node.mesh.num_elements, 0, 0..1);
        }
    }

    /// パーティクルシミュレーションを進める (Phase 10c)。
    pub fn update_particles(&mut self, dt: f32) {
        for rt in &mut self.particle_systems {
            rt.sim.update(dt);
        }
    }

    /// パーティクルを描画する (半透明メッシュの後に呼ぶ, Phase 10c)。
    pub fn draw_particles(
        &mut self,
        render_pass: &mut wgpu::RenderPass,
        queue: &wgpu::Queue,
        view_proj: Mat4,
        camera_pos: Vec3,
    ) {
        if self.particle_systems.is_empty() {
            return;
        }
        let inv = view_proj.inverse();
        let cam_right = inv.x_axis.truncate().normalize_or_zero();
        let cam_up = inv.y_axis.truncate().normalize_or_zero();
        let _ = camera_pos;
        for rt in &mut self.particle_systems {
            rt.gpu.draw(render_pass, queue, &rt.sim, view_proj, cam_right, cam_up);
        }
    }

    /// ビルボード再計算と LOD フェードのモデル Uniform 更新 (Phase 10c)。
    /// 毎フレーム、描画前に呼ぶ。
    pub fn update_dynamic_uniforms(&mut self, queue: &wgpu::Queue, camera_pos: Vec3) {
        for mesh in &mut self.meshes {
            if let Some(bb) = mesh.billboard {
                let new_world = billboard_world(&bb, mesh.base_world, camera_pos);
                queue.write_buffer(
                    &mesh.model_uniform_buffer,
                    0,
                    bytemuck::cast_slice(&[new_world.to_cols_array_2d()]),
                );
            }
            if let Some((near, far)) = mesh.lod_fade {
                let d = camera_pos.distance(mesh.world_center);
                let a = crate::lod::lod_fade_alpha(d, near, far);
                if (a - mesh.fade_alpha).abs() > 0.005 {
                    mesh.fade_alpha = a;
                    // fade_alpha は ModelUniform のオフセット 128 バイト
                    queue.write_buffer(&mesh.model_uniform_buffer, 128, &a.to_le_bytes());
                    if a < 0.999 {
                        mesh.is_transparent = true;
                    }
                }
            }
        }
    }

    /// シーン内のすべての Havok コリジョンワイヤーフレームを描画する。
    pub fn render_collision(
        &self,
        render_pass: &mut wgpu::RenderPass,
        context: &RenderContext,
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
            face: None,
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

/// ビルボードのワールド行列を計算する (Phase 10c)。
/// base の回転を、ピボット周りでカメラ向きへ回した行列を返す。
fn billboard_world(bb: &BillboardInfo, base: Mat4, camera_pos: Vec3) -> Mat4 {
    let pivot = bb.pivot;
    let to_cam = camera_pos - pivot;
    if to_cam.length_squared() < 1e-6 {
        return base;
    }
    // base の回転 (正規化した列) とスケールを取り出す
    let bx = base.x_axis.truncate();
    let by = base.y_axis.truncate();
    let bz = base.z_axis.truncate();
    let scale = Vec3::new(bx.length(), by.length(), bz.length());
    let r_base = Mat3::from_cols(bx / scale.x.max(1e-6), by / scale.y.max(1e-6), bz / scale.z.max(1e-6));
    let r_target = match bb.mode {
        // ROTATE_ABOUT_UP 系: ワールド Z 軸周りのヨーのみカメラへ追従
        1 | 5 => {
            let yaw = (to_cam.y).atan2(to_cam.x);
            let base_yaw = r_base.y_axis.y.atan2(r_base.y_axis.x);
            let delta = Mat3::from_axis_angle(Vec3::Z, yaw - base_yaw);
            delta * r_base
        }
        // RIGID_FACE 系: アップ軸 (base の Z) を保ったままカメラを向く
        2 | 4 => {
            let fwd = to_cam.normalize();
            let up = r_base.z_axis;
            let right = up.cross(fwd).normalize_or_zero();
            if right == Vec3::ZERO {
                r_base
            } else {
                let up2 = fwd.cross(right);
                Mat3::from_cols(right, up2, fwd)
            }
        }
        // ALWAYS_FACE_CAMERA / FACE_CENTER / SCREEN_ALIGNED:
        // ローカル Z がカメラを向き、アップはワールド Z に寄せる
        _ => {
            let fwd = to_cam.normalize();
            let world_up = Vec3::Z;
            let right = world_up.cross(fwd).normalize_or_zero();
            if right == Vec3::ZERO {
                r_base
            } else {
                let up2 = fwd.cross(right);
                Mat3::from_cols(right, up2, fwd)
            }
        }
    };
    let r_delta = r_target * r_base.transpose();
    let rot4 = Mat4::from_mat3(r_delta);
    Mat4::from_translation(pivot) * rot4 * Mat4::from_translation(-pivot) * base
}

/// 方向性光シャドウ用の view-projection 行列。シャドウカメラ中心を
/// ライト空間のテクセル格子へスナップする (shadow swimming 修正)。
///
/// スナップしない場合、中心のサブテクセル移動でシャドウマップ全体の
/// ラスタライズ位相が変わり、影境界とセルフシャドウのアクネが全表面で
/// 再配置される (所有者の実機報告 2026-12-04: カメラを僅かに動かすだけで
/// テクスチャが変わって見える)。中心をテクセル単位で量子化すれば、任意の
/// ワールド点のシャドウ UV は中心によらず整数テクセル分しかずれず、
/// 被覆範囲内では shadow factor が中心不変になる。
pub(crate) fn shadow_view_proj(
    light_dir: Vec3,
    center: Vec3,
    extent: f32,
    map_size: u32,
) -> Option<Mat4> {
    let dir = light_dir.normalize_or_zero();
    if dir == Vec3::ZERO || extent <= 0.0 || map_size == 0 {
        return None;
    }
    let up = if dir.z.abs() > 0.99 { Vec3::Y } else { Vec3::Z };
    let eye = center + dir * extent * 1.6;
    let view = Mat4::look_at_rh(eye, center, up);
    // ライト空間の軸 (view 回転行列の行) をワールド座標で取り出す。
    let right = Vec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
    let up_axis = Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
    // 1 テクセルのワールド換算サイズ。
    let texel = 2.0 * extent / map_size as f32;
    // ワールド原点のライト空間座標がテクセル倍数になるよう、中心 (と目) を
    // ライト軸方向へサブテクセル残差分だけずらす。
    let origin_ls = view.transform_point3(Vec3::ZERO);
    let shift = right * (origin_ls.x - (origin_ls.x / texel).round() * texel)
        + up_axis * (origin_ls.y - (origin_ls.y / texel).round() * texel);
    let view = Mat4::look_at_rh(eye + shift, center + shift, up);
    let proj = Mat4::orthographic_rh(-extent, extent, -extent, extent, 1.0, extent * 3.4);
    Some(proj * view)
}

#[cfg(test)]
mod shadow_snap_tests {
    use super::shadow_view_proj;
    use glam::{Mat4, Vec3};

    fn shadow_uv(vp: Mat4, p: Vec3) -> (f32, f32) {
        let clip = vp * p.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        (ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5)
    }

    /// スナップ後の VP では、中心をどう動かしても任意のワールド点の
    /// シャドウ UV は整数テクセル分しかずれない (= シャドウが泳がない)。
    #[test]
    fn snapped_shadow_uv_moves_by_whole_texels_only() {
        let dir = Vec3::new(-0.45, -0.35, 0.82).normalize();
        let extent = 2800.0;
        let map = 2048.0f32;
        // DCWorld08 スポーン付近の実座標 (大きな絶対値での f32 精度も含めて検証)
        let base = Vec3::new(71959.0, -30776.0, 12720.0);
        let deltas = [
            Vec3::new(0.001, 0.0, 0.0),
            Vec3::new(0.37, 0.21, 0.0),
            Vec3::new(1.9, -1.3, 0.0),
            Vec3::new(37.5, -12.25, 3.0),
            Vec3::new(-123.4, 56.7, 0.0),
        ];
        let vp0 = shadow_view_proj(dir, base, extent, 2048).expect("vp");
        for d in deltas {
            let vp1 = shadow_view_proj(dir, base + d, extent, 2048).expect("vp");
            for gx in -8..=8 {
                for gy in -8..=8 {
                    let p = base + Vec3::new(gx as f32 * 137.0, gy as f32 * 149.0, 40.0);
                    let (u0, v0) = shadow_uv(vp0, p);
                    let (u1, v1) = shadow_uv(vp1, p);
                    let du = (u1 - u0) * map;
                    let dv = (v1 - v0) * map;
                    assert!(
                        (du - du.round()).abs() < 0.05,
                        "du={du} is not a whole number of texels (delta {d:?})"
                    );
                    assert!(
                        (dv - dv.round()).abs() < 0.05,
                        "dv={dv} is not a whole number of texels (delta {d:?})"
                    );
                }
            }
        }
    }

    /// 対照: 修正前の式 (スナップなし) では同じ移動で UV が非整数テクセル
    /// ずれる。バグ機構そのものの記録。
    #[test]
    fn unsnapped_formula_would_swim() {
        let dir = Vec3::new(-0.45, -0.35, 0.82).normalize();
        let extent = 2800.0f32;
        let old_vp = |center: Vec3| {
            let up = if dir.z.abs() > 0.99 { Vec3::Y } else { Vec3::Z };
            let eye = center + dir * extent * 1.6;
            Mat4::orthographic_rh(-extent, extent, -extent, extent, 1.0, extent * 3.4)
                * Mat4::look_at_rh(eye, center, up)
        };
        let base = Vec3::new(71959.0, -30776.0, 12720.0);
        let p = base + Vec3::new(120.0, -80.0, 40.0);
        let (u0, _) = shadow_uv(old_vp(base), p);
        let (u1, _) = shadow_uv(old_vp(base + Vec3::new(1.9, -1.3, 0.0)), p);
        let du = (u1 - u0) * 2048.0;
        assert!(
            (du - du.round()).abs() > 0.05,
            "old formula unexpectedly stable: du={du}"
        );
    }
}
