//! セル内オブジェクト・地形の物理コライダー登録およびアニメーションパーツバインディング。
//!
//! 参照元: Gamebryo 2.6 `bhkRigidBody` (MO_SYS_KEYFRAMED) & Rapier 物理統合

use std::collections::HashMap;
use std::sync::Arc;
use fo3_esm::LandRecord;
use fo3_gamebryo_core::NiTransform;
use fo3_nif::collision::extract_collision_data;
use fo3_nif::NifFile;

use crate::interactive_anim::{MovingPartBinding, RefrBinding};
use crate::physics_backend::PhysicsBackend;
use crate::renderer_backend::RendererBackend;

/// 光学エフェクト / ボリュメトリックライトビーム / 煙・霧等の非固体メッシュか判定する。
/// これらに物理コライダーを生成すると、室内に透明な壁ができたり BB 弾・V.A.T.S. 視線を遮る。
fn is_fx_non_solid(model_path: &str) -> bool {
    let mp = model_path.to_ascii_lowercase();
    mp.contains("lightbeam")
        || mp.contains("dustbeam")
        || mp.contains("effects\\ambient\\")
        || mp.contains("fxglow")
        || mp.contains("fxsmoke")
        || mp.contains("fxfog")
        || mp.contains("fxmist")
        || mp.contains("fxsteam")
        || mp.contains("fxspark")
}

/// 地形 (LAND) コライダーおよび配置オブジェクト (REFR) の物理剛体を登録し、
/// 可動パーツ（ドア・蓋など）の `RefrBinding` を構築する。
///
/// 登録した剛体・コライダーは全てセル単位で `register_cell_objects` に記録され、
/// セルアンロード時に `unload_cell_physics` で一括除去できる。
///
/// 注意: `all_cell_items` は `scene.refr_mesh_ranges` と同じ順序・同じ対象
/// (アニメーション静的オブジェクトを除く配置物) でなければならない。
/// 範囲はフラットインデックスで引くため、対象がずれると別オブジェクトの
/// メッシュ範囲を掴んでしまう。
pub fn build_cell_physics(
    physics_world: &mut dyn PhysicsBackend,
    land_inputs: &[(u32, Option<(&LandRecord, i32, i32)>)],
    scene: &dyn RendererBackend,
    cells_form_ids: &[u32],
    all_cell_items: &[Vec<(u32, u32, Arc<NifFile>, NiTransform, fo3_esm::types::FourCC, String, bool)>],
) -> (HashMap<u32, RefrBinding>, usize) {
    let mut total_colliders = 0;

    // 1. 地形 (LAND) コライダーの登録
    for (cell_id, land_info) in land_inputs {
        if let Some((land, gx, gy)) = land_info {
            let heights = land.compute_heights();
            if let Some((rb_handle, col_handle)) =
                physics_world.add_land_collision(&heights, *gx, *gy)
            {
                total_colliders += 1;
                physics_world.register_cell_objects(*cell_id, &[rb_handle], &[col_handle]);
            }
        }
    }

    // 2. 配置オブジェクト (REFR) コライダーの登録および RefrBinding 構築
    let mut refr_bindings = HashMap::new();
    let mut flat_idx = 0;
    for (cell_id, cell_items) in cells_form_ids.iter().zip(all_cell_items.iter()) {
        for (form_id, _base_id, nif, world_transform, _record_type, model_path, _has_lod) in cell_items {
            let col_data = if is_fx_non_solid(model_path) {
                fo3_nif::collision::NifCollisionData::default()
            } else {
                extract_collision_data(nif).scaled(world_transform.scale)
            };
            let mut rigid_bodies = Vec::new();
            if !col_data.bodies.is_empty() {
                total_colliders += col_data.bodies.len();
                let quat = glam::Quat::from_mat3(&world_transform.rotation);
                let handles = physics_world.add_nif_collision_with_user_data(
                    &col_data,
                    world_transform.translation,
                    quat,
                    *form_id as u128,
                );
                let rb_handles: Vec<_> = handles.iter().map(|(rb, _)| *rb).collect();
                let col_handles: Vec<_> = handles.iter().map(|(_, c)| *c).collect();
                physics_world.register_cell_objects(*cell_id, &rb_handles, &col_handles);
                rigid_bodies = rb_handles;
            }
            let mesh_range = scene
                .refr_mesh_ranges()
                .get(flat_idx)
                .cloned()
                .unwrap_or(0..0);
            flat_idx += 1;

            let binding = build_refr_binding(
                *form_id,
                nif,
                world_transform,
                mesh_range,
                rigid_bodies,
            );
            refr_bindings.insert(*form_id, binding);
        }
    }

    (refr_bindings, total_colliders)
}

/// 1 配置分の `RefrBinding` を構築する。メッシュ範囲と剛体の対応付けは
/// 呼び出し側 (通常配置は `scene.refr_mesh_ranges`、アニメーション
/// 静的物は `add_animated_static` の追加範囲) が決める。
fn build_refr_binding(
    form_id: u32,
    nif: &Arc<NifFile>,
    world_transform: &NiTransform,
    mesh_range: std::ops::Range<usize>,
    rigid_bodies: Vec<fo3_physics::RigidBodyHandle>,
) -> RefrBinding {
    let all_meshes: Vec<usize> = (mesh_range.start..mesh_range.end).collect();

    let open_clip = fo3_render::animation::AnimationClip::from_nif_sequence(nif, "Open");
    let close_clip = fo3_render::animation::AnimationClip::from_nif_sequence(nif, "Close");

    let mut static_mesh_indices = Vec::new();
    let mut static_rigid_bodies = Vec::new();
    let mut moving_parts = Vec::new();

    if let Some(ref clip) = open_clip {
        // NIF にシーケンスがある場合 (Vault ドア、スライディングドア、Shack ドア等)
        for (channel_name, _) in &clip.channels {
            moving_parts.push(MovingPartBinding {
                mesh_indices: all_meshes.clone(),
                rigid_bodies: rigid_bodies.clone(),
                node_name: channel_name.clone(),
                local_bind_matrix: glam::Mat4::IDENTITY,
                pivot_offset: glam::Vec3::ZERO,
                rotation_axis: glam::Vec3::Z,
                max_angle: -std::f32::consts::PI * 0.5,
            });
        }
    } else if all_meshes.len() > 1 {
        // シーケンスがなく複数メッシュが存在する場合 (例: 金属箱 MetalBox01)
        static_mesh_indices.push(all_meshes[0]);
        if !rigid_bodies.is_empty() {
            static_rigid_bodies.push(rigid_bodies[0]);
        }
        let moving_meshes = all_meshes[1..].to_vec();
        let moving_rb = if rigid_bodies.len() > 1 {
            rigid_bodies[1..].to_vec()
        } else {
            Vec::new()
        };
        moving_parts.push(MovingPartBinding {
            mesh_indices: moving_meshes,
            rigid_bodies: moving_rb,
            node_name: "Lid".to_string(),
            local_bind_matrix: glam::Mat4::IDENTITY,
            pivot_offset: glam::Vec3::new(0.0, -15.0, 10.0),
            rotation_axis: glam::Vec3::X,
            max_angle: std::f32::consts::PI * 0.45,
        });
    } else {
        // 単一メッシュのドア等: 全体をヒンジ回転パーツとする
        moving_parts.push(MovingPartBinding {
            mesh_indices: all_meshes,
            rigid_bodies,
            node_name: "Door".to_string(),
            local_bind_matrix: glam::Mat4::IDENTITY,
            pivot_offset: glam::Vec3::ZERO,
            rotation_axis: glam::Vec3::Z,
            max_angle: -std::f32::consts::PI * 0.5,
        });
    }

    RefrBinding {
        form_id,
        static_mesh_indices,
        static_rigid_bodies,
        moving_parts,
        base_translation: world_transform.translation,
        base_rotation: glam::Quat::from_mat3(&world_transform.rotation),
        open_clip,
        close_clip,
        nif: Some(nif.clone()),
    }
}

/// アニメーション静的物 (NiTransformController を持つ配置物) のコライダー
/// と `RefrBinding` を構築する。
///
/// 描画は `RenderScene::add_animated_static` が担うが、原典ではこれらの
/// 配置物も NIF の bhk コリジョンを持ち、固体としてアクティベート対象に
/// なる (TransformController を持つドア等)。ここでは物理専用コライダーと
/// 同じ登録手順に加えて、animated statics がシーンへ追加したメッシュ
/// 範囲 (`animated_mesh_ranges`) を使うバインディングを構築する。
pub fn build_animated_static_physics(
    physics_world: &mut dyn PhysicsBackend,
    cells_form_ids: &[u32],
    animated_items: &[Vec<super::CellItem>],
    animated_mesh_ranges: &HashMap<u32, std::ops::Range<usize>>,
) -> (HashMap<u32, RefrBinding>, usize) {
    let mut refr_bindings = HashMap::new();
    let mut total_colliders = 0;
    for (cell_id, cell_items) in cells_form_ids.iter().zip(animated_items.iter()) {
        for (form_id, _base_id, nif, world_transform, _record_type, model_path, _has_lod) in
            cell_items
        {
            let col_data = if is_fx_non_solid(model_path) {
                fo3_nif::collision::NifCollisionData::default()
            } else {
                extract_collision_data(nif).scaled(world_transform.scale)
            };
            let mut rigid_bodies = Vec::new();
            if !col_data.bodies.is_empty() {
                total_colliders += col_data.bodies.len();
                let quat = glam::Quat::from_mat3(&world_transform.rotation);
                let handles = physics_world.add_nif_collision_with_user_data(
                    &col_data,
                    world_transform.translation,
                    quat,
                    *form_id as u128,
                );
                let rb_handles: Vec<_> = handles.iter().map(|(rb, _)| *rb).collect();
                let col_handles: Vec<_> = handles.iter().map(|(_, c)| *c).collect();
                physics_world.register_cell_objects(*cell_id, &rb_handles, &col_handles);
                rigid_bodies = rb_handles;
            }
            let mesh_range = animated_mesh_ranges
                .get(form_id)
                .cloned()
                .unwrap_or(0..0);
            let binding =
                build_refr_binding(*form_id, nif, world_transform, mesh_range, rigid_bodies);
            refr_bindings.insert(*form_id, binding);
        }
    }
    (refr_bindings, total_colliders)
}

/// 描画フィルタで除外された REFR の物理専用コライダーを登録する。
///
/// 原典は NIF の bhk データから名前の例外なくコリジョンを構築するため、
/// 描画から外れた REFR (マーカー名・グロー・エフェクト系) でも物理は構築する。
/// これらのアイテムはメッシュを持たないので `RefrBinding` は作らない
/// (バインディングは `scene.refr_mesh_ranges` と位置で対応付く通常アイテム専用)。
/// 登録はセル単位で記録され、アンロード時は通常アイテムと一緒に除去される。
pub fn build_physics_only_colliders(
    physics_world: &mut dyn PhysicsBackend,
    cells_form_ids: &[u32],
    physics_only_items: &[Vec<(
        u32,
        u32,
        Arc<NifFile>,
        NiTransform,
        fo3_esm::types::FourCC,
        String,
        bool,
    )>],
) -> usize {
    let mut total_colliders = 0;
    for (cell_id, cell_items) in cells_form_ids.iter().zip(physics_only_items.iter()) {
        for (form_id, _base_id, nif, world_transform, _record_type, model_path, _has_lod) in
            cell_items
        {
            if is_fx_non_solid(model_path) {
                continue;
            }
            let col_data = extract_collision_data(nif).scaled(world_transform.scale);
            if col_data.bodies.is_empty() {
                continue;
            }
            total_colliders += col_data.bodies.len();
            let quat = glam::Quat::from_mat3(&world_transform.rotation);
            let handles = physics_world.add_nif_collision_with_user_data(
                &col_data,
                world_transform.translation,
                quat,
                *form_id as u128,
            );
            let rb_handles: Vec<_> = handles.iter().map(|(rb, _)| *rb).collect();
            let col_handles: Vec<_> = handles.iter().map(|(_, c)| *c).collect();
            physics_world.register_cell_objects(*cell_id, &rb_handles, &col_handles);
        }
    }
    total_colliders
}
