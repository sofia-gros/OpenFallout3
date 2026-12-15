//! プレイヤーアクターの組み立て (シーン構築)。
//!
//! `PlayerActor` の型定義は S8-4 で `fo3_engine::player` へ移送した。
//! 本関数は wgpu デバイス／キューと描画シーンへの GPU メッシュ
//! 構築そのものであり、ローダー (`loader`) と同種のシーン構築処理
//! である。S8-4 の申し送りでは「構築関数は殻側に残す」と判断したが、
//! S8-5 で loader 群の帰属を再評価した結果、loader 自体が GPU 構築を
//! 含んだまま中核へ移送され、本関数だけを殻に残す根拠は無くなった。
//! そのため S8-5 で loader 群と一緒に本クレートへ移送した。
//! Step 10 でシーン操作は描画バックエンド
//! ([`crate::renderer_backend::RendererBackend`]) 越しに統一した
//! (GPU 構築の呼び出し自体は `add_actor` の転送先に残る)。
//!
//! 参照元:
//! - Fallout 3 `0x00000007` (PlayerRef), `0x00000014` (Player)
//! - Vault 101 ジャンプスーツ、標準男性スケルトン

use crate::player::{camera_node_pose, PlayerActor};
use crate::renderer_backend::RendererBackend;
use fo3_gamebryo_core::NiTransform;
use fo3_render::animation::{AnimationClip, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::{Quat, Vec3};
use std::collections::HashMap;
use std::sync::Arc;

/// 実機アセットからプレイヤーアクター（三人称全身モデル + 一人称腕モデル）を組み立て、
/// シーンに追加して `PlayerActor` を生成する。
///
/// 参照元:
/// - Fallout 3 `0x00000007` (PlayerRef), `0x00000014` (Player)
/// - Vault 101 ジャンプスーツ、標準男性スケルトン
pub fn build_player_actor(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &fo3_render::RenderContext,
    vfs: &mut VfsManager,
    nif_cache: &mut fo3_render::NifCache,
    texture_cache: &mut HashMap<String, fo3_render::GpuTexture>,
    scene: &mut dyn RendererBackend,
    spawn_pos: Vec3,
    spawn_yaw: f32,
) -> Option<PlayerActor> {
    let skel_path = "meshes\\characters\\_male\\skeleton.nif";
    let skeleton_nif = nif_cache.get_or_load(skel_path, vfs).ok()?;

    // 1. 三人称全身モデルのパーツ群 (Fallout 3 実機アセット)
    let candidate_parts = [
        "meshes\\armor\\vaultsuit\\m\\outfit.nif",
        "meshes\\characters\\head\\headhuman.nif",
        "meshes\\characters\\hair\\hairwastelandm.nif",
        // 頭部剛体パーツは RACE (Caucasian 男) の部位リスト実測の実ファイル名。
        // 旧指定の eyelright.nif 等は BSA 内に存在せず、目・歯・舌が
        // 無言で欠落していた (Step 18 目が真っ黒問題の原因)。
        "meshes\\characters\\head\\eyerighthuman.nif",
        "meshes\\characters\\head\\eyelefthuman.nif",
        "meshes\\characters\\head\\mouthhuman.nif",
        "meshes\\characters\\head\\teethupperhuman.nif",
        "meshes\\characters\\head\\teethlowerhuman.nif",
        "meshes\\characters\\head\\tonguehuman.nif",
        "meshes\\characters\\_male\\righthand.nif",
        "meshes\\characters\\_male\\lefthand.nif",
    ];
    let mut third_person_parts = Vec::new();
    for part_path in candidate_parts {
        if let Ok(nif) = nif_cache.get_or_load(part_path, vfs) {
            third_person_parts.push(nif);
        }
    }

    if third_person_parts.is_empty() {
        return None;
    }

    let third_mesh_start = scene.meshes().len();
    let initial_transform = NiTransform {
        rotation: glam::Mat3::from_quat(Quat::from_rotation_z(
            spawn_yaw - std::f32::consts::FRAC_PI_2,
        )),
        translation: spawn_pos,
        scale: 1.0,
    };

    // 初期待機アニメーション (mtidle.kf)
    let idle_kf = nif_cache
        .get_or_load("meshes\\characters\\_male\\locomotion\\mtidle.kf", vfs)
        .ok();
    let idle_clip = idle_kf
        .as_ref()
        .and_then(|kf| AnimationClip::from_kf(kf))
        .map(Arc::new);

    // プレイヤーの目テクスチャは原典既定 (EyeDefault.dds)。
    // キャラメイクでの目色選択の反映は未配線 (シーム S18-EYE-2)。
    let player_eye_texture = vfs
        .read(crate::loader::DEFAULT_EYE_TEXTURE_PATH)
        .ok()
        .and_then(|bytes| {
            fo3_render::GpuTexture::from_dds_bytes(
                device,
                queue,
                &bytes,
                Some("PlayerEyeDefault"),
            )
            .ok()
        });

    let third_actor_idx = scene.add_actor(
        device,
        queue,
        context,
        vfs,
        0x00000007,
        0x00000007,
        "Player",
        &initial_transform,
        skeleton_nif.clone(),
        third_person_parts,
        idle_kf,
        idle_clip,
        texture_cache,
        Some([70, 50, 35]), // プレイヤー標準髪色 (ダークブラウン)
        false,
        None,
        player_eye_texture.as_ref(),
        None,
        None,
        None,
        &[], // プレイヤーの顔は EGM/チャージェン駆動で TRI 対象外
        None, // プレイヤーはセルに所属しない
    );
    let third_mesh_end = scene.meshes().len();
    let third_person_mesh_indices: Vec<usize> = (third_mesh_start..third_mesh_end).collect();

    // 2. 一人称腕モデルの組み立て
    let mut first_person_mesh_indices = Vec::new();
    let mut first_actor_idx = None;
    let mut fp_camera_height: Option<f32> = None;

    let first_skel_path = "meshes\\characters\\_1stperson\\skeleton.nif";
    if let Ok(first_skel_nif) = nif_cache.get_or_load(first_skel_path, vfs) {
        // 一人称モデルの Camera1st ノードのバインドポーズ・ワールド Z を
        // カメラ高さとして確定する (原典はモデルロード時に Camera1st の
        // ワールド Z を cameraHeight として保持する: FUN_0076f560)。
        if let Some(bind) = camera_node_pose(
            &first_skel_nif,
            &SkeletonPose::default(),
            &NiTransform::default(),
            "Camera1st",
        ) {
            fp_camera_height = Some(bind.world_position.z);
        }
        let first_part_candidates = [
            "meshes\\characters\\_1stperson\\1stpersonarms.nif",
            "meshes\\characters\\_male\\righthand.nif",
            "meshes\\characters\\_male\\lefthand.nif",
            "meshes\\armor\\vaultsuit\\m\\1stpersonoutfit.nif",
            "meshes\\armor\\vaultsuit\\m\\outfit.nif",
        ];
        let mut first_parts = Vec::new();
        for p in first_part_candidates {
            if let Ok(nif) = nif_cache.get_or_load(p, vfs) {
                first_parts.push(nif);
            }
        }

        if !first_parts.is_empty() {
            let first_mesh_start = scene.meshes().len();
            // 実機 Fallout 3 一人称待機 KF (meshes\characters\_1stperson\mtidle.kf)
            let first_idle_kf = nif_cache
                .get_or_load("meshes\\characters\\_1stperson\\mtidle.kf", vfs)
                .ok();
            let first_idle_clip = first_idle_kf
                .as_ref()
                .and_then(|kf| AnimationClip::from_kf(kf))
                .map(Arc::new);

            let first_transform = NiTransform {
                rotation: glam::Mat3::from_quat(Quat::from_rotation_z(
                    spawn_yaw - std::f32::consts::FRAC_PI_2,
                )),
                translation: spawn_pos,
                scale: 1.0,
            };

            let arm_idx = scene.add_actor(
                device,
                queue,
                context,
                vfs,
                0x00000008,
                0x00000008,
                "PlayerFirstPersonArms",
                &first_transform,
                first_skel_nif,
                first_parts,
                first_idle_kf,
                first_idle_clip,
                texture_cache,
                None,
                false,
                None,
                None,
                None,
                None,
                None,
                &[], // プレイヤーの顔は EGM/チャージェン駆動で TRI 対象外
                None, // プレイヤーはセルに所属しない
            );
            let first_mesh_end = scene.meshes().len();
            first_person_mesh_indices = (first_mesh_start..first_mesh_end).collect();
            first_actor_idx = Some(arm_idx);
        }
    }

    let mut player = PlayerActor::new(
        spawn_pos,
        spawn_yaw,
        vfs,
        third_actor_idx,
        first_actor_idx,
        third_person_mesh_indices,
        first_person_mesh_indices,
    );
    if let Some(height) = fp_camera_height {
        player.camera_height = height;
    }

    // デフォルトの一人称可視性を適用
    player.apply_mesh_visibility(scene.meshes_mut());

    println!(
        "プレイヤーアクター生成完了: 三人称メッシュ {} 件, 一人称メッシュ {} 件",
        player.third_person_mesh_indices.len(),
        player.first_person_mesh_indices.len()
    );

    Some(player)
}

