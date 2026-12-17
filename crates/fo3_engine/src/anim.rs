//! アニメーションおよびスケルトン・ボーン姿勢管理モジュール。
//!
//! 参照元: Gamebryo 2.6 `NiControllerSequence::Update` → `NiSkinInstance::Update`
//! 参照元: `knowledge/actor_and_skin_mesh.md` (セクション 4.4: スケルトン分離とボーン名マッピング)

use crate::types::{get_actor_part_paths, GameTarget};
use fo3_esm::FormId;
use fo3_nif::NifFile;
use fo3_render::{AnimationClip, AnimationPlayer, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Mat4;
use std::collections::HashMap;
use std::io::Cursor;

/// アニメーション再生・スキニング更新用のステート。
pub struct AnimState {
    pub anim_player: Option<AnimationPlayer>,
    /// KF ファイルの NifFile（アニメーションデータ）
    pub anim_kf_nif: Option<NifFile>,
    /// パーツメッシュ NIF 群（スキニング変形対象）
    pub anim_parts: Vec<NifFile>,
    /// スケルトン NIF（真のボーン階層ツリー走査用）
    pub anim_skeleton_nif: Option<NifFile>,
    /// 現在の骨格姿勢（KF → SkeletonPose のオーバーライド）
    pub anim_pose: SkeletonPose,
    /// ボーンワールド行列マップ（block_index → Mat4）
    pub anim_bone_world_map: HashMap<i32, Mat4>,
    /// ボーン名ワールド行列マップ（bone_name → Mat4）
    pub anim_bone_name_world_map: HashMap<String, Mat4>,
}

impl AnimState {
    /// ターゲットに応じたアニメーション初期状態を構築する。
    pub fn new(target: &GameTarget, vfs: &mut VfsManager) -> Self {
        if let GameTarget::Actor {
            outfit_or_naked,
            kf_path,
        } = target
        {
            use fo3_render::recompute_bone_world_maps_with_pose;

            // 1. KF ファイル読み込み
            let kf_bytes = vfs
                .read(kf_path)
                .expect("KF ファイルの読み込みに失敗しました");
            let mut kf_cursor = Cursor::new(kf_bytes);
            let kf_nif = NifFile::read(&mut kf_cursor).expect("KF ファイルのパースに失敗しました");
            println!("KF パース成功 (ブロック数: {})", kf_nif.blocks.len());

            // 2. スケルトン NIF 読み込み
            let skel_path = "meshes\\characters\\_male\\skeleton.nif";
            let skel_bytes = vfs
                .read(skel_path)
                .expect("スケルトン NIF の読み込みに失敗しました");
            let mut skel_cursor = Cursor::new(skel_bytes);
            let skel_nif =
                NifFile::read(&mut skel_cursor).expect("スケルトン NIF のパースに失敗しました");

            // 3. 全パーツ NIF 群の読み込み
            let body_path = if outfit_or_naked.eq_ignore_ascii_case("naked") {
                "meshes\\characters\\_male\\upperbody.nif".to_string()
            } else {
                outfit_or_naked.clone()
            };
            let is_female = outfit_or_naked.to_ascii_lowercase().contains("female")
                || outfit_or_naked.to_ascii_lowercase().contains("outfitf");
            let part_paths = get_actor_part_paths(
                is_female,
                FormId(0),
                None,
                &body_path,
                None,
                None,
                None,
                None,
                None,
                false,
            );
            let mut anim_parts = Vec::new();
            for path in &part_paths {
                if let Ok(bytes) = vfs.read(path) {
                    let mut cursor = Cursor::new(bytes);
                    if let Ok(nif) = NifFile::read(&mut cursor) {
                        anim_parts.push(nif);
                    }
                }
            }

            // 4. 初期ポーズでボーンワールド行列およびボーン名マップを計算
            let mut bone_world_map = HashMap::new();
            let mut bone_name_world_map = HashMap::new();
            let initial_pose = SkeletonPose::default();
            recompute_bone_world_maps_with_pose(
                &skel_nif,
                &initial_pose,
                &mut bone_world_map,
                &mut bone_name_world_map,
            );

            // AnimationClip を構築して AnimationPlayer を作成
            let player = AnimationClip::from_kf(&kf_nif).map(|clip| {
                println!(
                    "アクターアニメーションクリップ \"{}\" ロード完了: {:.2}s〜{:.2}s, チャンネル数: {}",
                    clip.name, clip.start_time, clip.stop_time, clip.channels.len()
                );
                AnimationPlayer::new(clip)
            });

            Self {
                anim_player: player,
                anim_kf_nif: Some(kf_nif),
                anim_parts,
                anim_skeleton_nif: Some(skel_nif),
                anim_pose: initial_pose,
                anim_bone_world_map: bone_world_map,
                anim_bone_name_world_map: bone_name_world_map,
            }
        } else if let GameTarget::Anim { nif_path, kf_path } = target {
            use fo3_render::recompute_bone_world_maps_with_pose;

            // 1. KF ファイル読み込み
            let kf_bytes = vfs
                .read(kf_path)
                .expect("KF ファイルの読み込みに失敗しました");
            let mut kf_cursor = Cursor::new(kf_bytes);
            let kf_nif = NifFile::read(&mut kf_cursor).expect("KF ファイルのパースに失敗しました");
            println!("KF パース成功 (ブロック数: {})", kf_nif.blocks.len());

            // 2. スキンメッシュ NIF 読み込み
            let nif_bytes = vfs
                .read(nif_path)
                .expect("メッシュ NIF の読み込みに失敗しました");
            let mut nif_cursor = Cursor::new(nif_bytes);
            let skin_nif =
                NifFile::read(&mut nif_cursor).expect("メッシュ NIF のパースに失敗しました");

            // 3. 人型アクター等で外部スケルトン NIF が必要な場合の検出
            // 参照元: `knowledge/actor_and_skin_mesh.md` (スキンメッシュ NIF は Bip01 等のフラットなボーン参照のみを持つ)
            let skeleton_nif = if needs_external_skeleton(&skin_nif) {
                if let Some(skel_path) = find_external_skeleton_path(nif_path, vfs) {
                    println!(
                        "スキンメッシュに独立スケルトン階層がないため、外部スケルトン NIF をロード中: {}",
                        skel_path
                    );
                    if let Ok(skel_bytes) = vfs.read(&skel_path) {
                        let mut skel_cursor = Cursor::new(skel_bytes);
                        NifFile::read(&mut skel_cursor).ok()
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            let eval_nif = skeleton_nif.as_ref().unwrap_or(&skin_nif);

            // 4. 初期ポーズでボーンワールド行列およびボーン名マップを計算
            let mut bone_world_map = HashMap::new();
            let mut bone_name_world_map = HashMap::new();
            let initial_pose = SkeletonPose::default();
            recompute_bone_world_maps_with_pose(
                eval_nif,
                &initial_pose,
                &mut bone_world_map,
                &mut bone_name_world_map,
            );

            // AnimationClip を構築して AnimationPlayer を作成
            let player =
                AnimationClip::from_kf(&kf_nif).map(|clip| {
                    println!(
                    "アニメーションクリップ \"{}\" ロード完了: {:.2}s〜{:.2}s, チャンネル数: {}",
                    clip.name, clip.start_time, clip.stop_time, clip.channels.len()
                );
                    AnimationPlayer::new(clip)
                });

            Self {
                anim_player: player,
                anim_kf_nif: Some(kf_nif),
                anim_parts: vec![skin_nif],
                anim_skeleton_nif: skeleton_nif,
                anim_pose: initial_pose,
                anim_bone_world_map: bone_world_map,
                anim_bone_name_world_map: bone_name_world_map,
            }
        } else {
            Self {
                anim_player: None,
                anim_kf_nif: None,
                anim_parts: Vec::new(),
                anim_skeleton_nif: None,
                anim_pose: SkeletonPose::default(),
                anim_bone_world_map: HashMap::new(),
                anim_bone_name_world_map: HashMap::new(),
            }
        }
    }

    /// フレーム更新処理（単体 Anim / Actor モード用）。
    pub fn update(
        &mut self,
        dt: f32,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &mut dyn crate::renderer_backend::RendererBackend,
    ) {
        let eval_nif = self
            .anim_skeleton_nif
            .as_ref()
            .or_else(|| self.anim_parts.first());
        if let (Some(player), Some(kf_nif), Some(skel_nif)) = (
            self.anim_player.as_mut(),
            self.anim_kf_nif.as_ref(),
            eval_nif,
        ) {
            // 1. アニメーション時刻を進めてボーン姿勢を更新
            player.update(kf_nif, dt, &mut self.anim_pose);

            // 2. スケルトン NIF の FK を再計算（アニメーション姿勢適用後のボーンワールド行列 & ボーン名マップ）
            fo3_render::recompute_bone_world_maps_with_pose(
                skel_nif,
                &self.anim_pose,
                &mut self.anim_bone_world_map,
                &mut self.anim_bone_name_world_map,
            );

            // 3. 全パーツスキンメッシュの頂点バッファをスケルトンのボーン名ワールド行列で更新
            let part_refs: Vec<&NifFile> = self.anim_parts.iter().collect();
            scene.update_animated_skins_multi_parts(
                device,
                queue,
                &part_refs,
                &self.anim_bone_name_world_map,
            );

            // 4. 全剛体アタッチメントパーツ (目・歯・舌など) のモデル行列をボーン追従更新
            scene.update_animated_rigid_meshes(queue, &self.anim_bone_name_world_map);
        }
    }
}

/// スキンメッシュ NIF が外部の `skeleton.nif` を必要とするか判定する。
///
/// Fallout 3 の装備・人体パーツ NIF (`upperbody.nif` 等) は、`NiSkinInstance` /
/// `BSDismemberSkinInstance` の参照ボーンとして `"Bip01"` 等の `NiNode` を持つが、
/// 子ボーン階層を持たないフラットなスタブ配列として格納されている。
/// 参照元: `knowledge/actor_and_skin_mesh.md` (セクション 4.4)
pub fn needs_external_skeleton(nif: &NifFile) -> bool {
    let mut has_skin = false;
    let mut has_bone_hierarchy = false;

    for block in &nif.blocks {
        let skin_inst = match block {
            fo3_nif::NifBlock::NiSkinInstance(inst) => inst,
            fo3_nif::NifBlock::BSDismemberSkinInstance(bdsi) => &bdsi.skin_instance,
            _ => continue,
        };
        has_skin = true;
        for &bone_idx in &skin_inst.bones {
            if bone_idx < 0 {
                continue;
            }
            if let Some(fo3_nif::NifBlock::NiNode(node)) = nif.blocks.get(bone_idx as usize) {
                if !node.children.is_empty() {
                    has_bone_hierarchy = true;
                    break;
                }
            }
        }
        if has_bone_hierarchy {
            break;
        }
    }

    if !has_skin {
        return false;
    }

    if !has_bone_hierarchy {
        has_bone_hierarchy = nif.blocks.iter().any(|b| {
            if let fo3_nif::NifBlock::NiNode(node) = b {
                matches!(
                    nif.get_string(node.av.net.name_index),
                    Some("Bip01") | Some("Bip01 Pelvis")
                ) && !node.children.is_empty()
            } else {
                false
            }
        });
    }

    !has_bone_hierarchy
}

/// NIF パスと VFS から対応する外部 `skeleton.nif` の相対パスを探索する。
pub fn find_external_skeleton_path(nif_path: &str, vfs: &VfsManager) -> Option<String> {
    let normalized = nif_path.replace('/', "\\");
    if let Some((dir, _)) = normalized.rsplit_once('\\') {
        let local_skel = format!("{}\\skeleton.nif", dir);
        if vfs.exists(&local_skel) {
            return Some(local_skel);
        }
    }
    let lower = normalized.to_ascii_lowercase();
    if lower.contains("characters") || lower.contains("armor") {
        let fallback = "meshes\\characters\\_male\\skeleton.nif";
        if vfs.exists(fallback) {
            return Some(fallback.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_upperbody_requires_external_skeleton_and_animates() {
        let data_dir = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data";
        if !std::path::Path::new(data_dir).exists() {
            return;
        }
        let mut vfs = crate::init::initialize_vfs(data_dir);
        let upper_bytes = vfs
            .read(r"meshes\characters\_male\upperbody.nif")
            .expect("upperbody.nif");
        let upper_nif = NifFile::read(&mut Cursor::new(upper_bytes)).expect("parse upperbody");
        assert!(
            needs_external_skeleton(&upper_nif),
            "upperbody.nif はフラットボーン参照のみのため外部 skeleton.nif が必要"
        );
        let skel_path = find_external_skeleton_path(
            r"meshes\characters\_male\upperbody.nif",
            &vfs,
        )
        .expect("skeleton.nif path");
        let skel_bytes = vfs.read(&skel_path).expect("skeleton.nif");
        let skel_nif = NifFile::read(&mut Cursor::new(skel_bytes)).expect("parse skeleton");
        assert!(
            !needs_external_skeleton(&skel_nif),
            "skeleton.nif 自体は外部スケルトン不要"
        );

        let target = GameTarget::Anim {
            nif_path: r"meshes\characters\_male\upperbody.nif".to_string(),
            kf_path: r"meshes\characters\_male\idleanims\ttnpchappysubtlelistena.kf".to_string(),
        };
        let state = AnimState::new(&target, &mut vfs);
        assert!(state.anim_skeleton_nif.is_some());
        assert!(state.anim_player.is_some());
        assert!(!state.anim_bone_name_world_map.is_empty());
    }
}
