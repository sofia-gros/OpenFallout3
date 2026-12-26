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
    // 既定 (成人男性) のパーツ群で組み立てる。頭部剛体パーツは
    // RACE (Caucasian 男) の部位リスト実測の実ファイル名。旧指定の
    // eyelright.nif 等は BSA 内に存在せず、目・歯・舌が無言で
    // 欠落していた (Step 18 目が真っ黒問題の原因)。
    let default_parts: Vec<String> = [
        "meshes\\armor\\vaultsuit\\m\\outfit.nif",
        "meshes\\characters\\head\\headhuman.nif",
        "meshes\\characters\\hair\\hairwastelandm.nif",
        "meshes\\characters\\head\\eyerighthuman.nif",
        "meshes\\characters\\head\\eyelefthuman.nif",
        "meshes\\characters\\head\\mouthhuman.nif",
        "meshes\\characters\\head\\teethupperhuman.nif",
        "meshes\\characters\\head\\teethlowerhuman.nif",
        "meshes\\characters\\head\\tonguehuman.nif",
        "meshes\\characters\\_male\\righthand.nif",
        "meshes\\characters\\_male\\lefthand.nif",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    build_player_actor_with_parts(
        device,
        queue,
        context,
        vfs,
        nif_cache,
        texture_cache,
        scene,
        spawn_pos,
        spawn_yaw,
        &default_parts,
    )
}

/// 三人称パーツ群を指定してプレイヤーアクターを組み立てる。
///
/// 一人称側は従来の成人候補列で組み立てる。なお候補列のうち
/// 1stpersonarms.nif と 1stpersonoutfit.nif は出荷 BSA に
/// 実在せず常時読み込まれない (Meshes.bsa 実測、
/// BABY-FORM-REPORT 項目 1)。実効の成人一人称は一人称
/// スケルトン + 成人の手 + outfit.nif (胴体/腕/Pip-Boy) になる。
/// 形態別の一人称解決が必要な消費側は
/// [`build_player_actor_with_form_parts`] を使う。
pub fn build_player_actor_with_parts(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &fo3_render::RenderContext,
    vfs: &mut VfsManager,
    nif_cache: &mut fo3_render::NifCache,
    texture_cache: &mut HashMap<String, fo3_render::GpuTexture>,
    scene: &mut dyn RendererBackend,
    spawn_pos: Vec3,
    spawn_yaw: f32,
    third_person_part_paths: &[String],
) -> Option<PlayerActor> {
    let default_first_parts: Vec<String> = [
        "meshes\\characters\\_1stperson\\1stpersonarms.nif",
        "meshes\\characters\\_male\\righthand.nif",
        "meshes\\characters\\_male\\lefthand.nif",
        "meshes\\armor\\vaultsuit\\m\\1stpersonoutfit.nif",
        "meshes\\armor\\vaultsuit\\m\\outfit.nif",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    build_player_actor_with_form_parts(
        device,
        queue,
        context,
        vfs,
        nif_cache,
        texture_cache,
        scene,
        spawn_pos,
        spawn_yaw,
        third_person_part_paths,
        &default_first_parts,
    )
}

/// 三人称・一人称の両パーツ群を指定してプレイヤーアクターを
/// 組み立てる。
///
/// 年齢状態の変更 (SetPCYoung / AgeRace) で種族が切り替わる際、
/// 消費側 (player_age) が種族レコードから解決したパーツ群を渡して
/// モデルを組み立て直す。一人称モデルは原典でも Biped の付属物
/// (種族の体部部位と装備の一人称モデル) で決まるため、形態に
/// 応じた一人称パーツを三人称と対で受け取る (BABY-FORM-REPORT
/// 項目 1)。スケルトンは出荷データに人型が
/// `characters\_male\skeleton.nif` のみであるため種族に依らない
/// (Fallout - Meshes.bsa 実測)。
#[allow(clippy::too_many_arguments)]
pub fn build_player_actor_with_form_parts(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &fo3_render::RenderContext,
    vfs: &mut VfsManager,
    nif_cache: &mut fo3_render::NifCache,
    texture_cache: &mut HashMap<String, fo3_render::GpuTexture>,
    scene: &mut dyn RendererBackend,
    spawn_pos: Vec3,
    spawn_yaw: f32,
    third_person_part_paths: &[String],
    first_person_part_paths: &[String],
) -> Option<PlayerActor> {
    let skel_path = "meshes\\characters\\_male\\skeleton.nif";
    let skeleton_nif = nif_cache.get_or_load(skel_path, vfs).ok()?;

    // 1. 三人称全身モデルのパーツ群 (読めたものだけを採用し、
    // 採用したパスを PlayerActor.model_part_paths に記録する)
    let mut third_person_parts = Vec::new();
    let mut loaded_part_paths = Vec::new();
    for part_path in third_person_part_paths {
        if let Ok(nif) = nif_cache.get_or_load(part_path, vfs) {
            third_person_parts.push(nif);
            loaded_part_paths.push(part_path.clone());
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

    // 待機・ロコモーションのクリップは組み立て側では渡さない。
    // 三人称体と一人称腕の両アクターとも、通常時は各状態機械が
    // Idle を含むロコモーションをサンプルする (S-PLR-1 / S-PLR-2)。
    // ここで待機クリップを渡すと anim_player が常時 Some になり、
    // 状態機械のサンプル経路が到達不能になる。パッケージ等の
    // 専用クリップは従来どおり set_animation で上書きされる。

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
        None,
        None,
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

    // 2. 一人称腕モデルの組み立て (パーツ群は呼び出し側が形態に
    // 応じて解決したもの。採用したパスは
    // PlayerActor.model_first_person_part_paths に記録する)
    let mut first_person_mesh_indices = Vec::new();
    let mut first_actor_idx = None;
    let mut fp_camera_height: Option<f32> = None;
    let mut loaded_first_part_paths = Vec::new();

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
        let mut first_parts = Vec::new();
        for p in first_person_part_paths {
            if let Ok(nif) = nif_cache.get_or_load(p, vfs) {
                first_parts.push(nif);
                loaded_first_part_paths.push(p.clone());
            }
        }

        if !first_parts.is_empty() {
            let first_mesh_start = scene.meshes().len();
            // 一人称腕の待機も状態機械 (腕用) が担うため、組み立て
            // 側の待機クリップは渡さない (三人称体と同じ規則)。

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
                None,
                None,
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

            // 原典の一人称アタッチ規則: 一人称 Biped へパーツを
            // 取り付ける際、名前が "UpperBody" で始まるジオメトリは
            // 取り除かれる (逆コンパイル BipedAnim アタッチ処理
            // FUN_00473360 が一人称時に接頭辞フィルタで弾く。
            // 接頭辞文字列 "UpperBody" は実 exe 内の char* を
            // 実測して照合済み: 0x00F4C388 → 0x00DBFB90)。
            // これにより一人称では胴体が一切描かれず、袖 (Arms)、
            // 手、Pip-Boy だけが残る。衣服 MODL のフォールバック
            // (outfit.nif 等) でも規則は同じ。本移植では原典の
            // 「シーンへ入れない」を、一覧から外して恒久的に
            // 不可視とすることで等価に実現する (可視性は
            // apply_mesh_visibility が一覧経由でのみ切り替える)。
            {
                let mut kept = Vec::with_capacity(first_person_mesh_indices.len());
                for mi in first_person_mesh_indices {
                    if scene.meshes()[mi]
                        .name
                        .to_ascii_lowercase()
                        .contains("upperbody")
                    {
                        scene.meshes_mut()[mi].is_visible = false;
                    } else {
                        kept.push(mi);
                    }
                }
                first_person_mesh_indices = kept;
            }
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
        // バインド Z を保持し、実効カメラ高は scale との積で導出する
        // (組立直後は scale = 1.0 のためバインド Z そのもの)。
        player.camera_bind_height = height;
        player.camera_height = height * player.scale;
    }
    player.model_part_paths = loaded_part_paths;
    player.model_first_person_part_paths = loaded_first_part_paths;

    // デフォルトの一人称可視性を適用
    player.apply_mesh_visibility(scene.meshes_mut());

    println!(
        "プレイヤーアクター生成完了: 三人称メッシュ {} 件, 一人称メッシュ {} 件",
        player.third_person_mesh_indices.len(),
        player.first_person_mesh_indices.len()
    );

    Some(player)
}

