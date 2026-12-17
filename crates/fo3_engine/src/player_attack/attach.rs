//! 一人称腕への武器メッシュ装着と、両視点の武器表示制御。
//!
//! 武器モデルの解決規則は NPC ローダ／装備モデル再構築と同じ
//! `model_map` 規則を使う (WEAP レコード、またはパスに weapon(s)
//! を含むモデル)。一人称側は三人称の装備再構築
//! (`item_use::refresh_player_equipment_model`) が腕アクターへ武器を
//! 含めないため、本モジュールが腕スケルトンに対して同じ武器 NIF を
//! 別途構築し、剛体アタッチメントとして追加する。
//!
//! アタッチ先ボーンは出荷武器 NIF の実測に基づく。BB ガン
//! (`weapons\2handrifle\bbgun01.nif`、ルート名 BBGun) と
//! 10mm ピストル (`weapons\1handpistol\10mmpistol.nif`、ルート名
//! 10MMPistol) のルート追加データは ColGroupInfo のみで、
//! `find_attach_bone_name` が返す名前は無い。fo3_render の
//! アクター部品コレクタはこの場合、ルート名に gun / pistol 等を
//! 含む非スキン部品を `Weapon` ボーンへ付ける。`Weapon` ノードは
//! 一人称・三人称どちらの出荷スケルトンにも実在する (実測)。

use std::sync::Arc;

use fo3_esm::{EsmMasterContext, FormId};
use fo3_nif::{NifBlock, NifFile};
use fo3_render::scene::actor::{AnimatedRigidMesh, AnimatedSkinMesh};
use fo3_render::{find_attach_bone_name, RenderScene};

use crate::frame::FrameSeams;
use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// 武器モデルパスを `model_map` の NPC ローダ規則で解決する。
pub fn weapon_model_path(master: &EsmMasterContext, weapon: FormId) -> Option<String> {
    let info = master.model_map.get(&weapon)?;
    let lower = info.model.to_ascii_lowercase();
    if !info.model.is_empty()
        && (info.record_type == fo3_esm::types::REC_WEAP
            || lower.contains("weapons")
            || lower.contains("weapon"))
    {
        Some(info.model.clone())
    } else {
        None
    }
}

/// NIF ルートの表示名を読む (NiNode / BSFadeNode)。
fn root_name(nif: &NifFile) -> Option<String> {
    let name_index = match nif.blocks.first()? {
        NifBlock::NiNode(node) => node.av.net.name_index,
        NifBlock::BSFadeNode(node) => node.node.av.net.name_index,
        _ => return None,
    };
    nif.get_string(name_index as u32).map(str::to_string)
}

/// 武器 NIF のアタッチ先ボーンを決める。
///
/// 明示の NiStringExtraData があればそれを使い、無ければ
/// fo3_render の部品コレクタと同じ武器名フォールバックで
/// `Weapon` を返す。
pub fn attach_bone_for_weapon(nif: &NifFile) -> String {
    if let Some(name) = find_attach_bone_name(nif) {
        return name;
    }
    let root = root_name(nif).unwrap_or_default().to_ascii_lowercase();
    if ["weapon", "pistol", "rifle", "gun"]
        .iter()
        .any(|word| root.contains(word))
    {
        "Weapon".to_string()
    } else {
        "Weapon".to_string()
    }
}

/// 一人称腕へ現在の武器が装着済みかを確認し、無ければ構築する。
///
/// 戻り値は、現在の腕アクターにこの武器の剛体／スキン登録が
/// 存在するかどうか。登録の同一性は保存済みインデックスではなく
/// (ボーン名, メッシュ名) で判定するため、セルアンロードや
/// アクター再構築でインデックスがずれても追随できる。
pub fn ensure_arms_weapon(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    weapon: FormId,
) -> bool {
    let Some(player) = game.player.player_actor.as_ref() else {
        return false;
    };
    let Some(arms_idx) = player.first_person_arms_actor_idx else {
        return false;
    };
    if let Some(record) = &game.player.attack.attach_1p {
        if record.weapon == weapon {
            if let Some(actor) = seams.scene.actors().get(arms_idx) {
                let meshes = seams.scene.meshes();
                let found = record.rigid_entries.iter().any(|(bone, name)| {
                    actor.anim_rigid_meshes.iter().any(|entry| {
                        entry.bone_name == *bone
                            && meshes
                                .get(entry.mesh_index)
                                .map(|mesh| mesh.name == *name)
                                .unwrap_or(false)
                    })
                });
                if found {
                    return true;
                }
            }
        }
    }

    let Some(model_path) = weapon_model_path(&game.master_context, weapon) else {
        return false;
    };
    let Ok(weapon_nif) = seams.nif_cache.get_or_load(&model_path, &mut game.vfs) else {
        return false;
    };
    let bone = attach_bone_for_weapon(&weapon_nif);
    let Some(arms_actor) = seams.scene.actors().get(arms_idx) else {
        return false;
    };
    let skeleton: Arc<NifFile> = Arc::clone(&arms_actor.skeleton_nif);
    let mut sub = RenderScene::from_actor_parts_with_cache(
        seams.device,
        seams.queue,
        seams.render_context,
        &skeleton,
        &[weapon_nif.as_ref()],
        &mut game.vfs,
        seams.texture_cache,
    );
    if sub.meshes.is_empty() {
        return false;
    }

    let mesh_names: Vec<String> = sub.meshes.iter().map(|mesh| mesh.name.clone()).collect();
    let rigid_entries: Vec<(String, String)> = sub
        .anim_rigid_meshes
        .iter()
        .filter_map(|entry| {
            sub.meshes
                .get(entry.mesh_index)
                .map(|mesh| (entry.bone_name.clone(), mesh.name.clone()))
        })
        .collect();

    let (actors, meshes) = seams.scene.actors_and_meshes_mut();
    let Some(actor) = actors.get_mut(arms_idx) else {
        return false;
    };
    let skin_part_index = if sub.anim_skin_meshes.is_empty() {
        None
    } else {
        actor.parts.push(Arc::clone(&weapon_nif));
        Some(actor.parts.len() - 1)
    };
    let offset = meshes.len();
    meshes.extend(sub.meshes);
    for entry in sub.anim_rigid_meshes.drain(..) {
        let mut entry: AnimatedRigidMesh = entry;
        entry.mesh_index += offset;
        actor.anim_rigid_meshes.push(entry);
    }
    if let Some(part_index) = skin_part_index {
        for entry in sub.anim_skin_meshes.drain(..) {
            let mut entry: AnimatedSkinMesh = entry;
            entry.mesh_index += offset;
            entry.part_index = part_index;
            actor.anim_skin_meshes.push(entry);
        }
    }

    game.player.attack.attach_1p = Some(crate::player_attack::ArmsWeaponAttach {
        weapon,
        bone,
        mesh_names,
        rigid_entries,
    });
    true
}

/// 現在のプレイヤー武器の表示状態を両視点へ適用する。
///
/// 三人称は装備再構築が組み立てた `Weapon` ボーン剛体を対象にし、
/// 一人称は本モジュールが追加した (ボーン名, メッシュ名) の組を
/// 対象にする。再構築で残った旧一人称腕アクターについては、
/// 現在の腕でないものを常に隠す。
pub fn set_weapon_visible(game: &GameState, seams: &mut FrameSeams<'_>, visible: bool) {
    let Some(player) = game.player.player_actor.as_ref() else {
        return;
    };
    let third_idx = player.third_person_actor_idx;
    let arms_idx = player.first_person_arms_actor_idx;
    let record = game.player.attack.attach_1p.clone();
    let bone = record
        .as_ref()
        .map(|r| r.bone.clone())
        .unwrap_or_else(|| "Weapon".to_string());
    let (actors, meshes) = seams.scene.actors_and_meshes_mut();

    for (idx, actor) in actors.iter().enumerate() {
        let is_current_arms = arms_idx == Some(idx);
        if actor.form_id == 0x0000_0008 && !is_current_arms {
            if let Some(record) = &record {
                for (entry_bone, entry_name) in &record.rigid_entries {
                    for entry in &actor.anim_rigid_meshes {
                        if entry.bone_name == *entry_bone {
                            if let Some(mesh) = meshes.get_mut(entry.mesh_index) {
                                if mesh.name == *entry_name {
                                    mesh.is_visible = false;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(actor) = actors.get(third_idx) {
        let indices: Vec<usize> = actor
            .anim_rigid_meshes
            .iter()
            .filter(|entry| entry.bone_name == bone)
            .map(|entry| entry.mesh_index)
            .collect();
        for idx in indices {
            if let Some(mesh) = meshes.get_mut(idx) {
                mesh.is_visible = visible;
            }
        }
    }

    if let (Some(idx), Some(record)) = (arms_idx, &record) {
        if let Some(actor) = actors.get(idx) {
            let mut indices = Vec::new();
            for (entry_bone, entry_name) in &record.rigid_entries {
                for entry in &actor.anim_rigid_meshes {
                    if entry.bone_name == *entry_bone {
                        if let Some(mesh) = meshes.get(entry.mesh_index) {
                            if mesh.name == *entry_name {
                                indices.push(entry.mesh_index);
                            }
                        }
                    }
                }
            }
            // 武器 NIF がスキン登録になった場合も、記録した全メッシュ名を対象にする。
            if indices.is_empty() {
                for entry in &actor.anim_skin_meshes {
                    if let Some(mesh) = meshes.get(entry.mesh_index) {
                        if record.mesh_names.contains(&mesh.name) {
                            indices.push(entry.mesh_index);
                        }
                    }
                }
            }
            for mesh_idx in indices {
                if let Some(mesh) = meshes.get_mut(mesh_idx) {
                    mesh.is_visible = visible;
                }
            }
        }
    }
}
