//! # 死亡アクターのラグドール接続 (Step 18)
//!
//! 死亡したシーンアクターについて、姿勢の駆動をアニメーション
//! プレイヤーから物理ラグドールへ引き渡すエンジン側の接続。
//! 原典は `bhkRagdollController` が担う (セットアップ
//! FUN_008e7d40 / ブレンド FUN_008e6d70 / 更新 FUN_008e7b20。
//! 監査記録: `AUDIT-STATUS.md` の bhkRagdollController 境界行)。
//! 本モジュールはその代替層 (Rapier) への接続点であり、
//! 構築そのものは `fo3_physics::rapier::ragdoll` が担う。
//!
//! ## 引き渡しの規則
//!
//! - 起動は `update_actors` が、死亡済みで死亡アニメーションの
//!   再生が終わったアクターに対して行う (再生中の死体は従来
//!   どおり KF が駆動する。原典のブレンド FUN_008e6d70 による
//!   混成はシーム S18R-3)。
//! - 対象ボーンはアクターのパーツ群のスキンインスタンスが
//!   参照するボーン名の和集合とする (データ駆動。カメラ等の
//!   非スキンボーンは対象外)。スキンが無いアクターは起動しない。
//! - 起動時にアニメーションプレイヤーとシーケンスマネージャを
//!   切り離し、以後は毎フレーム剛体変換を姿勢オーバーライドへ
//!   書き戻す。以後の姿勢は物理だけが駆動する。
//! - プレイヤー所有アクターは対象外 (プレイヤー死亡は S14-3)。

use std::collections::{HashMap, HashSet};

use fo3_nif::{NifBlock, NifFile};
use fo3_physics::{RagdollBoneDef, RagdollBuildParams, RagdollInstance};
use fo3_render::animation::BoneTransformOverride;
use fo3_render::{recompute_bone_world_maps_with_pose, RenderActorInstance};
use glam::Mat4;

use crate::physics_backend::PhysicsBackend;

/// シーム S18R-1: カプセル半径 (ゲーム単位)。
///
/// 原典のラグドール構築が使うボーンごとの寸法は、VM で読める
/// 資料 (RGDL の RAPS 等) からは同定できていない。機構の検証を
/// 可能にするための明示プレースホルダであり、原典値ではない。
pub const SEAM_RAGDOLL_CAPSULE_RADIUS: f32 = 7.0;

/// シーム S18R-1: 質量導出用の密度。カプセル体積 × 本値が
/// 剛体質量になる。同上、原典値ではない。
pub const SEAM_RAGDOLL_DENSITY: f32 = 0.01;

/// シーム S18R-1: 線形減衰 (代替層の調整値)。
pub const SEAM_RAGDOLL_LINEAR_DAMPING: f32 = 0.1;

/// シーム S18R-1: 角減衰 (代替層の調整値)。
pub const SEAM_RAGDOLL_ANGULAR_DAMPING: f32 = 0.5;

/// ラグドール対象ボーンのレイアウト (スケルトン走査順)。
#[derive(Clone, Debug)]
pub struct RagdollBoneLayout {
    /// ボーン名
    pub name: String,
    /// 対象ボーン内での親インデックス (最も近い対象祖先)
    pub parent: Option<usize>,
}

/// 起動済みラグドールの保持状態。
pub struct ActiveRagdoll {
    /// 物理側のハンドル一式
    pub instance: RagdollInstance,
    /// ボーンレイアウト (`instance` と同じ順序)
    pub bones: Vec<RagdollBoneLayout>,
}

/// アクターのパーツ群がスキン参照するボーン名の和集合を返す。
fn skinned_bone_names(actor: &RenderActorInstance) -> HashSet<String> {
    let mut names = HashSet::new();
    for part in &actor.parts {
        for block in &part.blocks {
            let bones: &[i32] = match block {
                NifBlock::NiSkinInstance(inst) => &inst.bones,
                NifBlock::BSDismemberSkinInstance(bdsi) => &bdsi.skin_instance.bones,
                _ => continue,
            };
            for &bone_idx in bones {
                if bone_idx < 0 || bone_idx as usize >= part.blocks.len() {
                    continue;
                }
                let name = match &part.blocks[bone_idx as usize] {
                    NifBlock::NiNode(node) => part.get_string(node.av.net.name_index),
                    NifBlock::BSFadeNode(fade) => part.get_string(fade.node.av.net.name_index),
                    _ => None,
                };
                if let Some(name) = name {
                    names.insert(name.to_string());
                }
            }
        }
    }
    names
}

/// スケルトン階層を走査し、スキン対象ボーンだけを親子関係つきで
/// 収集する。対象外ノードは飛ばし、親は最も近い対象祖先とする。
fn collect_layout_walk(
    nif: &NifFile,
    block_index: i32,
    nearest_parent: Option<usize>,
    skinned: &HashSet<String>,
    out: &mut Vec<RagdollBoneLayout>,
) {
    if block_index < 0 || block_index as usize >= nif.blocks.len() {
        return;
    }
    let (name, children): (Option<String>, &[i32]) = match &nif.blocks[block_index as usize] {
        NifBlock::NiNode(node) => (
            nif.get_string(node.av.net.name_index).map(str::to_string),
            &node.children,
        ),
        NifBlock::BSFadeNode(fade) => (
            nif.get_string(fade.node.av.net.name_index).map(str::to_string),
            &fade.node.children,
        ),
        _ => return,
    };
    let mut parent_for_children = nearest_parent;
    if let Some(name) = name {
        if skinned.contains(&name) {
            out.push(RagdollBoneLayout {
                name,
                parent: nearest_parent,
            });
            parent_for_children = Some(out.len() - 1);
        }
    }
    for &child in children {
        collect_layout_walk(nif, child, parent_for_children, skinned, out);
    }
}

/// アクターのラグドール対象ボーンレイアウトを導出する。
/// スキン参照が無いアクターでは空になる (起動しない)。
pub fn collect_bone_layout(actor: &RenderActorInstance) -> Vec<RagdollBoneLayout> {
    let skinned = skinned_bone_names(actor);
    if skinned.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    collect_layout_walk(&actor.skeleton_nif, 0, None, &skinned, &mut out);
    out
}

/// スケルトン NIF 内の各ボーンに紐付く Havok コリジョン形状 (`bhkCapsuleShape` /
/// `bhkSphereShape` / `bhkBoxShape`) から実カプセル半径 (GU) を抽出する。
fn extract_bone_capsule_radii(nif: &NifFile) -> HashMap<String, f32> {
    let mut map = HashMap::new();
    for block in &nif.blocks {
        let (name_idx, col_idx) = match block {
            NifBlock::NiNode(node) => (node.av.net.name_index, node.av.collision_object),
            NifBlock::BSFadeNode(fade) => {
                (fade.node.av.net.name_index, fade.node.av.collision_object)
            }
            _ => continue,
        };
        if col_idx < 0 || col_idx as usize >= nif.blocks.len() {
            continue;
        }
        let Some(bone_name) = nif.get_string(name_idx) else {
            continue;
        };
        let body_idx = match &nif.blocks[col_idx as usize] {
            NifBlock::BhkCollisionObject(c) => c.body,
            NifBlock::BhkBlendCollisionObject(c) => c.col.body,
            _ => continue,
        };
        if body_idx < 0 || body_idx as usize >= nif.blocks.len() {
            continue;
        }
        let shape_idx = match &nif.blocks[body_idx as usize] {
            NifBlock::BhkRigidBody(rb) => rb.world_obj.shape,
            _ => continue,
        };
        if shape_idx < 0 || shape_idx as usize >= nif.blocks.len() {
            continue;
        }
        let radius_havok = match &nif.blocks[shape_idx as usize] {
            NifBlock::BhkCapsuleShape(cap) => Some(cap.radius),
            NifBlock::BhkSphereShape(sph) => Some(sph.radius),
            NifBlock::BhkBoxShape(b) => Some(b.dimensions.x.min(b.dimensions.y).min(b.dimensions.z)),
            _ => None,
        };
        if let Some(r) = radius_havok {
            let r_gu = (r * fo3_nif::HAVOK_SCALE).clamp(2.0, 24.0);
            map.insert(bone_name.to_string(), r_gu);
        }
    }
    map
}

/// 死亡アクターのラグドールを起動する。
///
/// 現在の姿勢 (`actor.anim_pose`) からボーンワールド変換を求め、
/// アクターのワールド変換でゲーム空間へ持ち上げて物理側に
/// 生成させる。成功時はアニメーション駆動を切り離す。
/// 対象ボーンが無い、または全ボーンのワールド変換が解決できない
/// 場合は `None` (起動しない)。
pub fn activate(
    actor: &mut RenderActorInstance,
    physics: &mut dyn PhysicsBackend,
) -> Option<ActiveRagdoll> {
    let layout = collect_bone_layout(actor);
    if layout.is_empty() {
        return None;
    }
    // 現在姿勢でのボーンワールド変換 (スケルトン空間)。
    let mut bone_world_idx = HashMap::new();
    let mut bone_world_name = HashMap::new();
    recompute_bone_world_maps_with_pose(
        &actor.skeleton_nif,
        &actor.anim_pose,
        &mut bone_world_idx,
        &mut bone_world_name,
    );
    let actor_world = actor.world_transform.to_mat4();

    // ワールド変換が解決できたボーンだけを残し、親を最も近い
    // 生存祖先へ付け替える。
    let nif_radii = extract_bone_capsule_radii(&actor.skeleton_nif);
    let mut bones: Vec<RagdollBoneLayout> = Vec::new();
    let mut defs: Vec<RagdollBoneDef> = Vec::new();
    let mut transforms: Vec<Mat4> = Vec::new();
    // 旧レイアウトのインデックス -> 新インデックス (生存時のみ)
    let mut remap: Vec<Option<usize>> = vec![None; layout.len()];
    for (old_idx, bone) in layout.iter().enumerate() {
        let Some(local_world) = bone_world_name.get(&bone.name) else {
            continue;
        };
        // 親付け替え: 旧親を辿り、最初に生存している祖先を採る。
        let new_parent = {
            let mut cursor = bone.parent;
            let mut found = None;
            while let Some(pi) = cursor {
                if let Some(mapped) = remap[pi] {
                    found = Some(mapped);
                    break;
                }
                cursor = layout[pi].parent;
            }
            found
        };
        remap[old_idx] = Some(bones.len());
        bones.push(RagdollBoneLayout {
            name: bone.name.clone(),
            parent: new_parent,
        });
        defs.push(RagdollBoneDef {
            name: bone.name.clone(),
            parent: new_parent,
            radius: nif_radii
                .get(&bone.name)
                .copied()
                .unwrap_or(SEAM_RAGDOLL_CAPSULE_RADIUS),
        });
        transforms.push(actor_world * *local_world);
    }
    if bones.is_empty() {
        return None;
    }

    let params = RagdollBuildParams {
        density: SEAM_RAGDOLL_DENSITY,
        linear_damping: SEAM_RAGDOLL_LINEAR_DAMPING,
        angular_damping: SEAM_RAGDOLL_ANGULAR_DAMPING,
    };
    let instance = physics.spawn_ragdoll(&defs, &transforms, params);

    // 姿勢の駆動をアニメーションから物理へ引き渡す。
    actor.anim_player = None;
    actor.sequence_manager = None;
    actor.blend_from = None;

    Some(ActiveRagdoll { instance, bones })
}

/// ラグドールの剛体変換をアクターの姿勢オーバーライドへ書き戻す。
///
/// 剛体のゲーム空間変換をアクター空間へ戻し、親から順に
/// ローカル変換 (親ワールドの逆 × 自ワールド) を求めて
/// オーバーライドとして設定する。スケールはバインド側を温存
/// する (オーバーライドのスケールチャンネルは使わない)。
pub fn drive_pose(
    actor: &mut RenderActorInstance,
    active: &ActiveRagdoll,
    physics: &dyn PhysicsBackend,
) {
    let body_world = physics.ragdoll_body_transforms(&active.instance);
    if body_world.len() != active.bones.len() {
        return;
    }
    let inv_actor = actor.world_transform.to_mat4().inverse();
    let mut computed_world: Vec<Mat4> = Vec::with_capacity(active.bones.len());
    let mut overrides: HashMap<String, BoneTransformOverride> = HashMap::new();
    for (i, bone) in active.bones.iter().enumerate() {
        let target_world = inv_actor * body_world[i];
        let parent_world = bone
            .parent
            .map(|p| computed_world[p])
            .unwrap_or(Mat4::IDENTITY);
        let local = parent_world.inverse() * target_world;
        computed_world.push(target_world);
        let (_, rotation, translation) = local.to_scale_rotation_translation();
        overrides.insert(
            bone.name.clone(),
            BoneTransformOverride {
                translation: Some(translation),
                rotation: Some(rotation),
                scale: None,
            },
        );
    }
    actor.anim_pose.overrides = overrides;
}
