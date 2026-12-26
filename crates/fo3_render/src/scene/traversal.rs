//! # シーングラフトラバースおよびカリング・ノード走査
//!
//! NIF シーングラフを DFS 走査し、各ノードのワールド変換合成、
//! マテリアル・アルファプロパティ継承、および描画メッシュ (`RenderMesh`) の生成を行う。
//! 参照元: Gamebryo 2.6 `NiAVObject::UpdateDownwardPass`, `NiNode::AttachChild`

use glam::Mat4;
use std::collections::HashMap;
use std::sync::Arc;

use fo3_gamebryo_core::NiTransform;
use fo3_nif::{NifBlock, NifFile};
use fo3_vfs::VfsManager;

use crate::mesh::GpuMesh;
use crate::pipeline::RenderContext;
use crate::skinning::apply_skinning_cpu_with_bones;
use crate::texture::GpuTexture;

use crate::scene::actor::{AnimatedRigidMesh, AnimatedSkinMesh};
use crate::scene::bones::{
    collect_shape_transforms, compute_rigid_part_local_transform, resolve_bone_world_transforms,
    resolve_bone_world_transforms_by_name,
};
use crate::scene::mesh::{
    create_render_mesh, create_render_mesh_with_override, find_alpha_property,
    find_material_property, has_vertex_colors_enabled, to_core_transform, BillboardInfo,
    RenderMesh,
};

/// アクターパーツのメッシュ走査時に、生成された RenderMesh と
/// スキン情報 (`AnimatedSkinMesh`) または剛体情報 (`AnimatedRigidMesh`) を 1:1 でダイレクト登録するコレクター。
///
/// 従来のメッシュ名逆引き (`position`) による同名・空文字列シェイプの未更新（Tポーズ腕残留・指先欠損）を完全に排除する。
/// 参照元: Gamebryo 2.6 `NiSkinInstance::Update`, `knowledge/actor_and_skin_mesh.md` (セクション 4.12)
pub struct ActorPartAnimCollector<'a> {
    pub part_index: usize,
    pub attach_bone: Option<&'a str>,
    pub is_hair: bool,
    pub has_hat: bool,
    pub tint_color: Option<[f32; 4]>,
    pub head_diffuse_override: Option<&'a GpuTexture>,
    /// 目パーツ専用のディフューズ差し替え (EYES レコード解決済み)。
    /// 原典 exe 0x00559110 の目テクスチャ差し替えに対応する。
    pub eye_diffuse_override: Option<&'a GpuTexture>,
    /// このパーツが目パーツか (形状名に "eye" を含むかで判定)
    pub is_eye_part: bool,
    pub head_geometry_morph: Option<&'a crate::facegen::GeometryMorph>,
    pub head_fg_sym: Option<&'a [f32]>,
    pub head_fg_asym: Option<&'a [f32]>,
    /// このパーツの顔モーフ用 TRI モデル (Step 18 / S18-LIP-GEOM)。
    /// `new` では None で、呼び出し側がパーツ毎に設定する。
    pub tri_model: Option<Arc<crate::tri::TriModel>>,
    pub shape_transforms: HashMap<usize, Mat4>,
    /// NIF 内に `NiVisController` が存在し、初期非表示ノードも生成保持すべきか
    pub vis_controlled: bool,
    /// 現在の走査パスで祖先ノードが `Hidden` (`flags & 0x0001`) かどうか
    pub parent_hidden: bool,
    /// 現在の走査パス上の祖先ノード名スタック (`NiVisController` 解決用)
    pub ancestors: Vec<String>,
    pub anim_skins: &'a mut Vec<AnimatedSkinMesh>,
    pub anim_rigids: &'a mut Vec<AnimatedRigidMesh>,
}

impl<'a> ActorPartAnimCollector<'a> {
    pub fn new(
        part_index: usize,
        attach_bone: Option<&'a str>,
        is_hair: bool,
        has_hat: bool,
        tint_color: Option<[f32; 4]>,
        head_diffuse_override: Option<&'a GpuTexture>,
        eye_diffuse_override: Option<&'a GpuTexture>,
        is_eye_part: bool,
        head_geometry_morph: Option<&'a crate::facegen::GeometryMorph>,
        head_fg_sym: Option<&'a [f32]>,
        head_fg_asym: Option<&'a [f32]>,
        part_nif: &NifFile,
        anim_skins: &'a mut Vec<AnimatedSkinMesh>,
        anim_rigids: &'a mut Vec<AnimatedRigidMesh>,
    ) -> Self {
        let mut shape_transforms = HashMap::new();
        if attach_bone.is_some() {
            collect_shape_transforms(0, &NiTransform::default(), part_nif, &mut shape_transforms);
        }
        let vis_controlled = part_nif
            .blocks
            .iter()
            .any(|b| matches!(b, NifBlock::NiVisController(_)));
        Self {
            part_index,
            attach_bone,
            is_hair,
            has_hat,
            tint_color,
            head_diffuse_override,
            eye_diffuse_override,
            is_eye_part,
            head_geometry_morph,
            head_fg_sym,
            head_fg_asym,
            tri_model: None,
            shape_transforms,
            vis_controlled,
            parent_hidden: false,
            ancestors: Vec::new(),
            anim_skins,
            anim_rigids,
        }
    }
}

/// NIF ブロック階層を再帰トラバースし、描画可能メッシュを `out_meshes` に収集する。
pub fn traverse_block(
    block_index: i32,
    parent_world: &NiTransform,
    parent_alpha: Option<&fo3_nif::NiAlphaProperty>,
    parent_material: Option<&fo3_nif::NiMaterialProperty>,
    parent_bone_name: Option<&str>,
    nif: &NifFile,
    vfs: &mut VfsManager,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    out_meshes: &mut Vec<RenderMesh>,
    texture_cache: &mut HashMap<String, GpuTexture>,
    bone_world_map: &mut HashMap<i32, Mat4>,
    skeleton_bone_name_map: Option<&HashMap<String, Mat4>>,
    default_texture: &GpuTexture,
    default_normal_texture: &GpuTexture,
    default_glow_texture: &GpuTexture,
    mut anim_collector: Option<&mut ActorPartAnimCollector>,
    billboard: Option<BillboardInfo>,
) {
    if block_index < 0 || block_index as usize >= nif.blocks.len() {
        return;
    }

    let mesh_start = out_meshes.len();
    let block = &nif.blocks[block_index as usize];

    // Phase 10c: 汎用ノード群 (BS 系ノード + ビルボード) と
    // BSSegmentedTriShape の前段処理。いずれも NiNode と同じ
    // プロパティ継承・ボーン名伝播規則で子を走査する。
    {
        let generic: Option<(&fo3_nif::NiAVObject, &[i32], Option<u16>)> = match block {
            NifBlock::BSMultiBoundNode(n) => Some((&n.node.av, &n.node.children, None)),
            NifBlock::BSOrderedNode(n) => Some((&n.node.av, &n.node.children, None)),
            NifBlock::BSValueNode(n) => Some((&n.node.av, &n.node.children, None)),
            NifBlock::BSBlastNode(n) => Some((&n.node.av, &n.node.children, None)),
            NifBlock::BSDebrisNode(n) => Some((&n.node.av, &n.node.children, None)),
            NifBlock::BSMasterParticleSystem(n) => {
                Some((&n.node.av, &n.node.children, None))
            }
            NifBlock::NiBillboardNode(n) => {
                Some((&n.node.av, &n.node.children, Some(n.billboard_mode)))
            }
            _ => None,
        };
        if let Some((av, children, bb_mode)) = generic {
            let keep_hidden = anim_collector.as_ref().is_some_and(|c| c.vis_controlled);
            if is_editor_marker(av, nif) || ((av.flags & 0x0001 != 0) && !keep_hidden) {
                return;
            }
            let local_transform = to_core_transform(av);
            let world_transform = parent_world.compose(&local_transform);
            bone_world_map.insert(block_index, world_transform.to_mat4());
            let current_alpha = find_alpha_property(&av.properties, nif).or(parent_alpha);
            let current_material =
                find_material_property(&av.properties, nif).or(parent_material);
            let node_name = nif.get_string(av.net.name_index as u32).unwrap_or("");
            let current_bone_name = if !node_name.is_empty() {
                Some(node_name)
            } else {
                parent_bone_name
            };
            let child_billboard = match bb_mode {
                Some(mode) => {
                    let m = world_transform.to_mat4();
                    Some(BillboardInfo {
                        mode,
                        pivot: glam::Vec3::new(m.w_axis.x, m.w_axis.y, m.w_axis.z),
                    })
                }
                None => billboard,
            };
            let prev_hidden = anim_collector.as_ref().is_some_and(|c| c.parent_hidden);
            let pushed_ancestor = if let Some(ref mut c) = anim_collector {
                c.parent_hidden = prev_hidden || (av.flags & 0x0001 != 0);
                if !node_name.is_empty() {
                    c.ancestors.push(node_name.to_string());
                    true
                } else {
                    false
                }
            } else {
                false
            };
            for &child in children {
                traverse_block(
                    child,
                    &world_transform,
                    current_alpha,
                    current_material,
                    current_bone_name,
                    nif,
                    vfs,
                    device,
                    queue,
                    context,
                    out_meshes,
                    texture_cache,
                    bone_world_map,
                    skeleton_bone_name_map,
                    default_texture,
                    default_normal_texture,
                    default_glow_texture,
                    anim_collector.as_deref_mut(),
                    child_billboard,
                );
            }
            if let Some(ref mut c) = anim_collector {
                if pushed_ancestor {
                    c.ancestors.pop();
                }
                c.parent_hidden = prev_hidden;
            }
            apply_billboard(out_meshes, mesh_start, billboard);
            return;
        }
        // BSSegmentedTriShape: セグメント分割は部位別マテリアル用で、
        // 形状全体をバインドポーズで描画する (スキン適用は名前付きシーム)。
        if let NifBlock::BSSegmentedTriShape(shape) = block {
            if is_node_hidden(&shape.geom.av, nif) {
                return;
            }
            let local_transform = to_core_transform(&shape.geom.av);
            let world_transform = parent_world.compose(&local_transform);
            let name = nif
                .get_string(shape.geom.av.net.name_index as u32)
                .unwrap_or("")
                .to_string();
            if shape.geom.data >= 0 && (shape.geom.data as usize) < nif.blocks.len() {
                if let NifBlock::NiTriShapeData(ref data) =
                    nif.blocks[shape.geom.data as usize]
                {
                    let use_vc = has_vertex_colors_enabled(&shape.geom.av.properties, nif);
                    if let Some(gpu_mesh) =
                        GpuMesh::from_tri_shape_with_vc(device, data, use_vc)
                    {
                        let tint = anim_collector.as_ref().and_then(|c| c.tint_color);
                        let render_mesh = create_render_mesh(
                            device,
                            context,
                            &name,
                            gpu_mesh,
                            &world_transform,
                            &shape.geom.av.properties,
                            parent_alpha,
                            parent_material,
                            nif,
                            vfs,
                            queue,
                            texture_cache,
                            default_texture,
                            default_normal_texture,
                            default_glow_texture,
                            tint,
                        );
                        out_meshes.push(render_mesh);
                    }
                }
            }
            apply_billboard(out_meshes, mesh_start, billboard);
            return;
        }
    }

    match block {
        NifBlock::NiNode(node) => {
            let keep_hidden = anim_collector.as_ref().is_some_and(|c| c.vis_controlled);
            if is_editor_marker(&node.av, nif) || ((node.av.flags & 0x0001 != 0) && !keep_hidden) {
                return;
            }
            let local_transform = to_core_transform(&node.av);
            let world_transform = parent_world.compose(&local_transform);
            // ボーン階層構築: 各 NiNode のワールド変換行列を block_index → Mat4 で蓄積
            // 参照元: Gamebryo 2.6 NiAVObject::UpdateDownwardPass
            bone_world_map.insert(block_index, world_transform.to_mat4());
            let current_alpha = find_alpha_property(&node.av.properties, nif).or(parent_alpha);
            let current_material =
                find_material_property(&node.av.properties, nif).or(parent_material);
            let node_name = nif.get_string(node.av.net.name_index as u32).unwrap_or("");
            let current_bone_name = if !node_name.is_empty() {
                Some(node_name)
            } else {
                parent_bone_name
            };
            let prev_hidden = anim_collector.as_ref().is_some_and(|c| c.parent_hidden);
            let pushed_ancestor = if let Some(ref mut c) = anim_collector {
                c.parent_hidden = prev_hidden || (node.av.flags & 0x0001 != 0);
                if !node_name.is_empty() {
                    c.ancestors.push(node_name.to_string());
                    true
                } else {
                    false
                }
            } else {
                false
            };

            for &child in &node.children {
                traverse_block(
                    child,
                    &world_transform,
                    current_alpha,
                    current_material,
                    current_bone_name,
                    nif,
                    vfs,
                    device,
                    queue,
                    context,
                    out_meshes,
                    texture_cache,
                    bone_world_map,
                    skeleton_bone_name_map,
                    default_texture,
                    default_normal_texture,
                    default_glow_texture,
                    anim_collector.as_deref_mut(),
                    billboard,
                );
            }
            if let Some(ref mut c) = anim_collector {
                if pushed_ancestor {
                    c.ancestors.pop();
                }
                c.parent_hidden = prev_hidden;
            }
        }
        NifBlock::BSFadeNode(fade) => {
            let keep_hidden = anim_collector.as_ref().is_some_and(|c| c.vis_controlled);
            if is_editor_marker(&fade.node.av, nif)
                || ((fade.node.av.flags & 0x0001 != 0) && !keep_hidden)
            {
                return;
            }
            // 原典 TESObjectREFR::Load3D / Gamebryo 2.6 配置仕様:
            // 配置済み NIF のルート BSFadeNode (block_index == 0) の
            // ローカル変換 (3ds Max エクスポート時のプレビュー回転等) は
            // REFR の DATA 配置変換 (`parent_world`) で上書きされる。
            // これを合成すると `VDnWallEndCorInR01.NIF` (root rot_z=π) や
            // animated static の `VRmWallScreen01.NIF` (root rot_x=-π) 等が
            // 反転し背面カリングや床下配置で消失する。
            // アタッチ先ボーンを持つ外部パーツ (髪・目等) は対象外。
            let is_attached_part = anim_collector
                .as_ref()
                .is_some_and(|c| c.attach_bone.is_some());
            let world_transform = if block_index == 0 && !is_attached_part {
                parent_world.clone()
            } else {
                let local_transform = to_core_transform(&fade.node.av);
                parent_world.compose(&local_transform)
            };
            // BSFadeNode もボーン階層に含まれる場合があるため蓄積
            bone_world_map.insert(block_index, world_transform.to_mat4());
            let current_alpha = find_alpha_property(&fade.node.av.properties, nif).or(parent_alpha);
            let current_material =
                find_material_property(&fade.node.av.properties, nif).or(parent_material);
            let node_name = nif
                .get_string(fade.node.av.net.name_index as u32)
                .unwrap_or("");
            let current_bone_name = if !node_name.is_empty() {
                Some(node_name)
            } else {
                parent_bone_name
            };
            let prev_hidden = anim_collector.as_ref().is_some_and(|c| c.parent_hidden);
            let pushed_ancestor = if let Some(ref mut c) = anim_collector {
                c.parent_hidden = prev_hidden || (fade.node.av.flags & 0x0001 != 0);
                if !node_name.is_empty() {
                    c.ancestors.push(node_name.to_string());
                    true
                } else {
                    false
                }
            } else {
                false
            };

            for &child in &fade.node.children {
                traverse_block(
                    child,
                    &world_transform,
                    current_alpha,
                    current_material,
                    current_bone_name,
                    nif,
                    vfs,
                    device,
                    queue,
                    context,
                    out_meshes,
                    texture_cache,
                    bone_world_map,
                    skeleton_bone_name_map,
                    default_texture,
                    default_normal_texture,
                    default_glow_texture,
                    anim_collector.as_deref_mut(),
                    billboard,
                );
            }
            if let Some(ref mut c) = anim_collector {
                if pushed_ancestor {
                    c.ancestors.pop();
                }
                c.parent_hidden = prev_hidden;
            }
        }
        NifBlock::NiTriShape(shape) => {
            let keep_hidden = anim_collector.as_ref().is_some_and(|c| c.vis_controlled);
            if is_editor_marker(&shape.geom.av, nif)
                || ((shape.geom.av.flags & 0x0001 != 0) && !keep_hidden)
            {
                return;
            }
            let shape_initially_hidden = anim_collector
                .as_ref()
                .is_some_and(|c| c.parent_hidden)
                || (shape.geom.av.flags & 0x0001 != 0);
            // 四肢切断ゴアメッシュ（全パーティションが editor_visible=false の切断キャップ）は初期状態で非表示
            // 参照元: references/nifskope/build/nif.xml:L2530, knowledge/actor_and_skin_mesh.md (セクション 4.5)
            if is_dismember_hidden(shape.geom.skin_instance, nif) {
                return;
            }
            let name = nif
                .get_string(shape.geom.av.net.name_index)
                .unwrap_or("")
                .to_string();

            // 髪の毛パーツにおける帽子 (Hat) / 通常頭髪 (NoHat) の選択的カリング
            // 参照元: Fallout 3 髪 NIF 仕様 (hairbun.nif 等), knowledge/actor_and_skin_mesh.md
            if let Some(ref collector) = anim_collector {
                if collector.is_hair {
                    let name_lower = name.to_ascii_lowercase();
                    if collector.has_hat {
                        // 帽子着用時: NIF 内に専用の hat シェイプが存在する場合のみ
                        // nohat を隠す（hat シェイプを持たない髪型で丸坊主になるのを防止）。
                        let nif_has_hat_shape = nif.blocks.iter().any(|b| {
                            let sname = match b {
                                NifBlock::NiTriShape(s) => nif
                                    .get_string(s.geom.av.net.name_index)
                                    .unwrap_or(""),
                                NifBlock::NiTriStrips(s) => nif
                                    .get_string(s.geom.av.net.name_index)
                                    .unwrap_or(""),
                                _ => return false,
                            };
                            let l = sname.to_ascii_lowercase();
                            l == "hat" || (l.contains("hat") && !l.contains("nohat"))
                        });
                        if nif_has_hat_shape && name_lower.contains("nohat") {
                            return;
                        }
                    } else {
                        // 帽子未着用時は hat を非表示にし、完全な nohat のみを表示
                        if name_lower == "hat"
                            || (name_lower.contains("hat") && !name_lower.contains("nohat"))
                        {
                            return;
                        }
                    }
                }
            }

            let local_transform = to_core_transform(&shape.geom.av);
            let world_transform = parent_world.compose(&local_transform);

            if shape.geom.data >= 0 && (shape.geom.data as usize) < nif.blocks.len() {
                if let NifBlock::NiTriShapeData(ref data) = nif.blocks[shape.geom.data as usize] {
                    // NiSkinInstance / BSDismemberSkinInstance が存在する場合は GPU / CPU スキニングを適用する
                    // 参照元: knowledge/actor_and_skin_mesh.md, Gamebryo 2.6 NiSkinInstance::Update
                    let mut processed_skin = false;

                    if shape.geom.skin_instance >= 0 {
                        let inst_idx = shape.geom.skin_instance as usize;
                        if inst_idx < nif.blocks.len() {
                            let skin_inst_ref = match &nif.blocks[inst_idx] {
                                NifBlock::NiSkinInstance(ref inst) => Some(inst),
                                NifBlock::BSDismemberSkinInstance(ref bdsi) => {
                                    Some(&bdsi.skin_instance)
                                }
                                _ => None,
                            };
                            if let Some(inst) = skin_inst_ref {
                                processed_skin = true;
                                // スケルトンボーン名マップが指定されていれば優先引き当て、なければローカル block_index で解決
                                let bone_transforms = if let Some(name_map) = skeleton_bone_name_map
                                {
                                    resolve_bone_world_transforms_by_name(
                                        inst,
                                        nif,
                                        name_map,
                                        Some(bone_world_map),
                                    )
                                } else {
                                    resolve_bone_world_transforms(inst, bone_world_map)
                                };
                                let bone_refs = if bone_transforms.is_empty() {
                                    None
                                } else {
                                    Some(bone_transforms.as_slice())
                                };
                                let is_head_shape = name.to_ascii_lowercase().contains("head");
                                let morphed_data = if is_head_shape {
                                    if let Some(ref collector) = anim_collector {
                                        if let (Some(morph), Some(sym), Some(asym)) = (
                                            collector.head_geometry_morph,
                                            collector.head_fg_sym,
                                            collector.head_fg_asym,
                                        ) {
                                            let mut cloned_data = data.clone();
                                            let mut pos_vec: Vec<[f32; 3]> = cloned_data
                                                .common
                                                .vertices
                                                .iter()
                                                .map(|v| [v.x, v.y, v.z])
                                                .collect();
                                            crate::facegen::apply_geometry_morph(
                                                &mut pos_vec,
                                                morph,
                                                sym,
                                                asym,
                                            );
                                            for (i, p) in pos_vec.iter().enumerate() {
                                                cloned_data.common.vertices[i].x = p[0];
                                                cloned_data.common.vertices[i].y = p[1];
                                                cloned_data.common.vertices[i].z = p[2];
                                            }
                                            Some(cloned_data)
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                };
                                let eval_data = morphed_data.as_ref().unwrap_or(data);

                                // 顔モーフ (Step 18 / S18-LIP-GEOM): TRI コア
                                // 頂点数とジオメトリ頂点数が一致する形状に
                                // だけバインディングを作る (Meshes BSA 実測で
                                // 恒等対応を確認済み、face_binding 参照)。
                                let face_tri = anim_collector
                                    .as_ref()
                                    .and_then(|c| c.tri_model.clone())
                                    .filter(|t| {
                                        t.core_count == eval_data.common.vertices.len()
                                    });
                                let face_bind_positions: Option<Vec<[f32; 3]>> =
                                    face_tri.as_ref().map(|_| {
                                        eval_data
                                            .common
                                            .vertices
                                            .iter()
                                            .map(|v| [v.x, v.y, v.z])
                                            .collect()
                                    });

                                // 参照元: Gamebryo 2.6 ハードウェアスキニング (NiSkinPartition)
                                // 1つの NiTriShape が複数のボーンセットパーティションを持つ場合、すべてのパーティションを描画メッシュとして生成する
                                let skin_part_block = inst.skin_partition;
                                let skin_data_block = inst.data;
                                let gpu_skin_list = if skin_part_block >= 0
                                    && (skin_part_block as usize) < nif.blocks.len()
                                    && skin_data_block >= 0
                                    && (skin_data_block as usize) < nif.blocks.len()
                                {
                                    if let (
                                        NifBlock::NiSkinPartition(ref sp),
                                        NifBlock::NiSkinData(ref sd),
                                    ) = (
                                        &nif.blocks[skin_part_block as usize],
                                        &nif.blocks[skin_data_block as usize],
                                    ) {
                                        let mut meshes = Vec::new();
                                        for partition in &sp.partitions {
                                            // 顔バインディング対象では頂点写像と
                                            // テンプレート付きで構築する。
                                            let built = if face_tri.is_some() {
                                                crate::gpu_skin::create_gpu_skin_mesh_from_partition_with_map(
                                                    device, eval_data, partition,
                                                )
                                                .map(|(m, map, tmpl)| (m, Some((map, tmpl))))
                                            } else {
                                                crate::gpu_skin::create_gpu_skin_mesh_from_partition(
                                                    device, eval_data, partition,
                                                )
                                                .map(|m| (m, None))
                                            };
                                            if let Some((mesh, skin_tpl)) = built {
                                                let bp = crate::gpu_skin::GpuBonePalette::new(
                                                    device, context, partition, inst, sd, nif,
                                                );
                                                if let Some(name_map) = skeleton_bone_name_map {
                                                    bp.update(queue, name_map);
                                                } else {
                                                    bp.update_with_blocks(queue, bone_world_map);
                                                }
                                                meshes.push((mesh, Some(bp), skin_tpl));
                                            }
                                        }
                                        if !meshes.is_empty() {
                                            Some(meshes)
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                };

                                let mesh_list: Vec<(
                                    Option<GpuMesh>,
                                    Option<crate::gpu_skin::GpuBonePalette>,
                                    Option<(Vec<u32>, Vec<crate::vertex::SkinnedVertex>)>,
                                )> = if let Some(gpu_skins) = gpu_skin_list {
                                    gpu_skins
                                        .into_iter()
                                        .map(|(m, bp, tpl)| (Some(m), bp, tpl))
                                        .collect()
                                } else if let Some((pos, nrm)) =
                                    apply_skinning_cpu_with_bones(eval_data, inst, nif, bone_refs)
                                {
                                    vec![(
                                        GpuMesh::from_tri_shape_skinned(
                                            device, eval_data, &pos, &nrm,
                                        ),
                                        None,
                                        None,
                                    )]
                                } else {
                                    let use_vc =
                                        has_vertex_colors_enabled(&shape.geom.av.properties, nif);
                                    vec![(
                                        GpuMesh::from_tri_shape_with_vc(device, eval_data, use_vc),
                                        None,
                                        None,
                                    )]
                                };

                                for (gpu_mesh, bone_palette, skin_tpl) in mesh_list {
                                    if let Some(gpu_mesh) = gpu_mesh {
                                        let tint =
                                            anim_collector.as_ref().and_then(|c| c.tint_color);
                                        let is_head_shape =
                                            name.to_ascii_lowercase().contains("head");
                                        // 目パーツは頭部より優先して目テクスチャで差し替える
                                        let override_tex = if anim_collector
                                            .as_ref()
                                            .map_or(false, |c| c.is_eye_part)
                                        {
                                            anim_collector
                                                .as_ref()
                                                .and_then(|c| c.eye_diffuse_override)
                                        } else if is_head_shape {
                                            anim_collector
                                                .as_ref()
                                                .and_then(|c| c.head_diffuse_override)
                                        } else {
                                            None
                                        };
                                        let mut render_mesh = create_render_mesh_with_override(
                                            device,
                                            context,
                                            &name,
                                            gpu_mesh,
                                            &world_transform,
                                            &shape.geom.av.properties,
                                            parent_alpha,
                                            parent_material,
                                            nif,
                                            vfs,
                                            queue,
                                            texture_cache,
                                            default_texture,
                                            default_normal_texture,
                                            default_glow_texture,
                                            tint,
                                            override_tex,
                                        );
                                        render_mesh.bone_palette = bone_palette;
                                        out_meshes.push(render_mesh);

                                        // アクターパーツ走査時: 生成されたメッシュとスキン/剛体情報を 1:1 でダイレクト登録
                                        if let Some(ref mut collector) = anim_collector {
                                            let mesh_index = out_meshes.len() - 1;
                                            if shape.geom.skin_instance >= 0 {
                                                let face = face_tri.as_ref().map(|tri| {
                                                    crate::face_binding::FaceMeshBinding {
                                                        model: tri.clone(),
                                                        bind_positions: face_bind_positions
                                                            .clone()
                                                            .unwrap_or_default(),
                                                        skinned_upload: skin_tpl,
                                                        plain_upload: None,
                                                        applied: false,
                                                    }
                                                });
                                                collector.anim_skins.push(AnimatedSkinMesh {
                                                    mesh_index,
                                                    part_index: collector.part_index,
                                                    geo_data_block: shape.geom.data,
                                                    skin_instance_block: shape.geom.skin_instance,
                                                    face,
                                                });
                                            } else if let Some(bone_name) = collector.attach_bone {
                                                let mut local_transform =
                                                    compute_rigid_part_local_transform(
                                                        block_index as usize,
                                                        bone_name,
                                                        &collector.shape_transforms,
                                                        &shape.geom.av,
                                                    );
                                                if name.to_ascii_lowercase().contains("eyebrow") {
                                                    local_transform = Mat4::from_translation(
                                                        glam::Vec3::new(0.0, 0.25, 0.0),
                                                    ) * local_transform;
                                                }
                                                let mut vis_nodes = collector.ancestors.clone();
                                                if !name.is_empty() {
                                                    vis_nodes.push(name.clone());
                                                }
                                                collector.anim_rigids.push(AnimatedRigidMesh {
                                                    mesh_index,
                                                    bone_name: bone_name.to_string(),
                                                    local_transform,
                                                    face: None,
                                                    vis_nodes,
                                                    morph_binding: None,
                                                    is_anim_object: false,
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !processed_skin {
                        let use_vc = has_vertex_colors_enabled(&shape.geom.av.properties, nif);
                        if let Some(gpu_mesh) =
                            GpuMesh::from_tri_shape_with_vc(device, data, use_vc)
                        {
                            let tint = anim_collector.as_ref().and_then(|c| c.tint_color);
                            // 剛体形状の目パーツも目テクスチャで差し替える
                            let eye_override = if anim_collector
                                .as_ref()
                                .map_or(false, |c| c.is_eye_part)
                            {
                                anim_collector
                                    .as_ref()
                                    .and_then(|c| c.eye_diffuse_override)
                            } else {
                                None
                            };
                            let mut render_mesh = create_render_mesh_with_override(
                                device,
                                context,
                                &name,
                                gpu_mesh,
                                &world_transform,
                                &shape.geom.av.properties,
                                parent_alpha,
                                parent_material,
                                nif,
                                vfs,
                                queue,
                                texture_cache,
                                default_texture,
                                default_normal_texture,
                                default_glow_texture,
                                tint,
                                eye_override,
                            );
                            if shape_initially_hidden {
                                render_mesh.is_visible = false;
                            }
                            out_meshes.push(render_mesh);

                            // 剛体パーツ (目・歯・舌・髪・眉) のダイレクト登録
                            if let Some(ref mut collector) = anim_collector {
                                let mesh_index = out_meshes.len() - 1;
                                if let Some(bone_name) = collector.attach_bone.or(parent_bone_name)
                                {
                                    let mut local_transform = compute_rigid_part_local_transform(
                                        block_index as usize,
                                        bone_name,
                                        &collector.shape_transforms,
                                        &shape.geom.av,
                                    );
                                    // EyebrowM:0 は Bip01 Head の +Y (顔正面) 方向へ 0.25u 押し出し、
                                    // スキニング済み額メッシュへのめり込み・Z ファイティングを防止する。
                                    if name.to_ascii_lowercase().contains("eyebrow") {
                                        local_transform =
                                            Mat4::from_translation(glam::Vec3::new(0.0, 0.25, 0.0))
                                                * local_transform;
                                    }
                                    // 顔モーフ (Step 18): TRI があれば剛体用
                                    // バインディング (頂点テンプレート保持)。
                                    let face = collector
                                        .tri_model
                                        .as_ref()
                                        .filter(|t| {
                                            t.core_count == data.common.vertices.len()
                                        })
                                        .map(|tri| crate::face_binding::FaceMeshBinding {
                                            model: tri.clone(),
                                            bind_positions: data
                                                .common
                                                .vertices
                                                .iter()
                                                .map(|v| [v.x, v.y, v.z])
                                                .collect(),
                                            skinned_upload: None,
                                            plain_upload: Some(
                                                crate::mesh::build_vertices_with_color_flag(
                                                    &data.common,
                                                    use_vc,
                                                ),
                                            ),
                                            applied: false,
                                        });
                                    let mut vis_nodes = collector.ancestors.clone();
                                    if !name.is_empty() {
                                        vis_nodes.push(name.clone());
                                    }
                                    let morph_binding = build_morph_binding(
                                        nif,
                                        block_index as usize,
                                        &data.common,
                                        use_vc,
                                    );
                                    collector.anim_rigids.push(AnimatedRigidMesh {
                                        mesh_index,
                                        bone_name: bone_name.to_string(),
                                        local_transform,
                                        face,
                                        vis_nodes,
                                        morph_binding,
                                        is_anim_object: false,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        NifBlock::NiTriStrips(strips) => {
            let keep_hidden = anim_collector.as_ref().is_some_and(|c| c.vis_controlled);
            if is_editor_marker(&strips.geom.av, nif)
                || ((strips.geom.av.flags & 0x0001 != 0) && !keep_hidden)
            {
                return;
            }
            let strips_initially_hidden = anim_collector
                .as_ref()
                .is_some_and(|c| c.parent_hidden)
                || (strips.geom.av.flags & 0x0001 != 0);
            let local_transform = to_core_transform(&strips.geom.av);
            let world_transform = parent_world.compose(&local_transform);
            let name = nif
                .get_string(strips.geom.av.net.name_index)
                .unwrap_or("")
                .to_string();

            if let Some(ref collector) = anim_collector {
                if collector.is_hair {
                    let name_lower = name.to_ascii_lowercase();
                    if collector.has_hat {
                        // 帽子着用時: NIF 内に専用の hat シェイプが存在する場合のみ
                        // nohat を隠す (NiTriStrips 髪 NIF で丸坊主になるのを防止)。
                        let nif_has_hat_shape = nif.blocks.iter().any(|b| {
                            let sname = match b {
                                NifBlock::NiTriShape(s) => nif
                                    .get_string(s.geom.av.net.name_index)
                                    .unwrap_or(""),
                                NifBlock::NiTriStrips(s) => nif
                                    .get_string(s.geom.av.net.name_index)
                                    .unwrap_or(""),
                                _ => "",
                            };
                            let l = sname.to_ascii_lowercase();
                            l == "hat" || (l.contains("hat") && !l.contains("nohat"))
                        });
                        if nif_has_hat_shape && name_lower.contains("nohat") {
                            return;
                        }
                    } else if name_lower == "hat"
                        || (name_lower.contains("hat") && !name_lower.contains("nohat"))
                    {
                        return;
                    }
                }
            }

            if strips.geom.data >= 0 && (strips.geom.data as usize) < nif.blocks.len() {
                if let NifBlock::NiTriStripsData(ref data) = nif.blocks[strips.geom.data as usize] {
                    let use_vc = has_vertex_colors_enabled(&strips.geom.av.properties, nif);
                    if let Some(gpu_mesh) = GpuMesh::from_tri_strips_with_vc(device, data, use_vc) {
                        let tint = anim_collector.as_ref().and_then(|c| c.tint_color);
                        // 目・歯・舌などの剛体頭部パーツはこの経路を通る。
                        // 目パーツには EYES 解決済みテクスチャを差し替える
                        // (原典 exe 0x00559110 の目テクスチャ差し替え)。
                        let eye_override = if anim_collector
                            .as_ref()
                            .map_or(false, |c| c.is_eye_part)
                        {
                            anim_collector
                                .as_ref()
                                .and_then(|c| c.eye_diffuse_override)
                        } else {
                            None
                        };
                        let mut render_mesh = create_render_mesh_with_override(
                            device,
                            context,
                            &name,
                            gpu_mesh,
                            &world_transform,
                            &strips.geom.av.properties,
                            parent_alpha,
                            parent_material,
                            nif,
                            vfs,
                            queue,
                            texture_cache,
                            default_texture,
                            default_normal_texture,
                            default_glow_texture,
                            tint,
                            eye_override,
                        );
                        if strips_initially_hidden {
                            render_mesh.is_visible = false;
                        }
                        out_meshes.push(render_mesh);

                        // 剛体パーツのダイレクト登録。NiTriShape 側
                        // (!processed_skin 経路) と同じ規則で、アタッチ
                        // ボーンが無い場合も最寄りの名前付き祖先ノードへ
                        // 従属させる。これを欠くと、アニメーション静的物
                        // (FO3 の静的物の形状はほぼ NiTriStrips) が
                        // アクター登録されても二度と行列更新されず、
                        // PlayGroup のシーケンスが再生されても静止する。
                        // 参照元: Gamebryo 2.6 `NiNode::UpdateDownwardPass`
                        // (子形状は親ノードのワールド変換に従属する)
                        if let Some(ref mut collector) = anim_collector {
                            let mesh_index = out_meshes.len() - 1;
                            if let Some(bone_name) = collector.attach_bone.or(parent_bone_name)
                            {
                                let local_transform = if collector.attach_bone.is_some() {
                                    compute_rigid_part_local_transform(
                                        block_index as usize,
                                        bone_name,
                                        &collector.shape_transforms,
                                        &strips.geom.av,
                                    )
                                } else {
                                    // 同一 NIF 内の親ノードへ従属する剛体形状は
                                    // `bone_world` が既に親変換を含むためローカルのみ返す
                                    // (`shape_transforms` はルートからの累積であり二重適用になる)。
                                    to_core_transform(&strips.geom.av).to_mat4()
                                };
                                // 顔モーフ (Step 18): NiTriShape 側と同じ
                                // 規則で剛体用バインディングを付ける。
                                let face = collector
                                    .tri_model
                                    .as_ref()
                                    .filter(|t| t.core_count == data.common.vertices.len())
                                    .map(|tri| crate::face_binding::FaceMeshBinding {
                                        model: tri.clone(),
                                        bind_positions: data
                                            .common
                                            .vertices
                                            .iter()
                                            .map(|v| [v.x, v.y, v.z])
                                            .collect(),
                                        skinned_upload: None,
                                        plain_upload: Some(
                                            crate::mesh::build_vertices_with_color_flag(
                                                &data.common,
                                                use_vc,
                                            ),
                                        ),
                                        applied: false,
                                    });
                                let mut vis_nodes = collector.ancestors.clone();
                                if !name.is_empty() {
                                    vis_nodes.push(name.clone());
                                }
                                let morph_binding = build_morph_binding(
                                    nif,
                                    block_index as usize,
                                    &data.common,
                                    use_vc,
                                );
                                collector.anim_rigids.push(AnimatedRigidMesh {
                                    mesh_index,
                                    bone_name: bone_name.to_string(),
                                    local_transform,
                                    face,
                                    vis_nodes,
                                    morph_binding,
                                    is_anim_object: false,
                                });
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    apply_billboard(out_meshes, mesh_start, billboard);
}

/// 指定シェイプブロックを対象とする `NiGeomMorpherController` + `NiMorphData` を解決し、
/// ランタイム頂点モーフ用 [`crate::scene::actor::MorphMeshBinding`] を構築する。
fn build_morph_binding(
    nif: &NifFile,
    shape_block_idx: usize,
    common: &fo3_nif::NiGeometryDataCommon,
    use_vc: bool,
) -> Option<crate::scene::actor::MorphMeshBinding> {
    let ctrl = nif.blocks.iter().find_map(|b| match b {
        NifBlock::NiGeomMorpherController(c) if c.ctlr.target == shape_block_idx as i32 => Some(c),
        _ => None,
    })?;
    if ctrl.data < 0 || ctrl.data as usize >= nif.blocks.len() {
        return None;
    }
    let NifBlock::NiMorphData(data) = &nif.blocks[ctrl.data as usize] else {
        return None;
    };
    if data.num_morphs < 2 || data.num_vertices as usize != common.vertices.len() {
        return None;
    }
    let mut morphs = Vec::with_capacity(data.morph_vectors.len());
    for (i, vecs) in data.morph_vectors.iter().enumerate() {
        let name = data
            .morph_names
            .get(i)
            .and_then(|&idx| nif.get_string(idx))
            .unwrap_or("")
            .to_string();
        let pts = vecs.iter().map(|v| [v.x, v.y, v.z]).collect();
        morphs.push((name, pts));
    }
    let last_weights = vec![0.0f32; morphs.len()];
    Some(crate::scene::actor::MorphMeshBinding {
        base_vertices: crate::mesh::build_vertices_with_color_flag(common, use_vc),
        relative_targets: data.relative_targets != 0,
        morphs,
        last_weights,
    })
}

/// この呼び出しで生成されたメッシュへビルボード情報を伝播する
/// (子側で設定済みのものは優先する)。
fn apply_billboard(
    out_meshes: &mut [RenderMesh],
    start: usize,
    billboard: Option<BillboardInfo>,
) {
    if billboard.is_none() {
        return;
    }
    for m in &mut out_meshes[start..] {
        if m.billboard.is_none() {
            m.billboard = billboard;
        }
    }
}

/// ノード名がエディタマーカー (Creation Kit マーカー) であるかを判定する。
/// 参照元: `references/nifskope/src/gl/glmesh.cpp:760`
pub fn is_editor_marker(av: &fo3_nif::NiAVObject, nif: &NifFile) -> bool {
    if let Some(name) = nif.get_string(av.net.name_index) {
        if name.starts_with("EditorMarker")
            || name.starts_with("Marker")
            || name.starts_with("Sound Marker")
            || name.starts_with("Light Marker")
            || name.starts_with("NorthMarker")
            || name.starts_with("HavokEdit")
        {
            return true;
        }
    }
    false
}

/// ノードが非表示（App Culled / エディタマーカー）であるかを判定する。
///
/// 判定基準:
/// 1. `NiAVObject::flags` のビット 0 (`flags & 0x0001 != 0`): `Hidden` / `App Culled`
///    参照元: `references/openmw/components/nif/node.hpp:77`, `references/nifskope/src/gl/glnode.cpp:456`
/// 2. ノード名が `"EditorMarker"` や `"Marker"` で始まる (Creation Kit マーカー)
///    参照元: `references/nifskope/src/gl/glmesh.cpp:760`
pub fn is_node_hidden(av: &fo3_nif::NiAVObject, nif: &NifFile) -> bool {
    (av.flags & 0x0001 != 0) || is_editor_marker(av, nif)
}

/// BSDismemberSkinInstance を持つメッシュが、初期状態（非切断・intact 状態）において非表示であるかを判定する。
///
/// Fallout 3 / Gamebryo 2.6 では、手足や首の切断面（ゴア・肉片キャップ）は
/// `BSDismemberSkinInstance` 内のパーティションフラグ `part_flag` で管理される。
/// `part_flag & 0x0001 != 0` (`PF_EDITOR_VISIBLE`) を持つパーティションのみが通常時に表示され、
/// すべてのパーティションで `editor_visible == false` であるメッシュノード（例: `bodycaps`, `limbcaps`, `meatneck01`）は
/// 肢体切断イベント発生まで非表示（Hidden）として扱われる。
///
/// 参照元:
/// - `references/nifskope/build/nif.xml:L2530-2541` (`BSPartFlag::PF_EDITOR_VISIBLE`, `BodyPartList`)
/// - `references/bevyout/src/vsa/assets/blender_script.py:L1760-1779` (`prune_hidden_actor_partitions`)
/// - `knowledge/actor_and_skin_mesh.md` (セクション 4.5)
pub fn is_dismember_hidden(skin_instance_block: i32, nif: &NifFile) -> bool {
    if skin_instance_block < 0 || (skin_instance_block as usize) >= nif.blocks.len() {
        return false;
    }
    if let NifBlock::BSDismemberSkinInstance(ref bdsi) = nif.blocks[skin_instance_block as usize] {
        if bdsi.partitions.is_empty() {
            return false;
        }
        let any_visible = bdsi.partitions.iter().any(|p| (p.part_flag & 0x0001) != 0);
        return !any_visible;
    }
    false
}
