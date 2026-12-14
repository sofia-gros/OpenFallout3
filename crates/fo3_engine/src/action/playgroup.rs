//! PlayGroup / PlayAnim アニメーション再生要求処理モジュール。
//!
//! 参照元: Gamebryo 2.6 アニメーションコントローラー, GECK PlayGroup スクリプトコマンド

use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// `PlayGroup` や `PlayAnim` によるアニメーション再生要求を処理する。
/// Actorだけでなく、ActivatorやStatic(例: gene_projector.nif)にも適用する。
/// 描画シーンは所有せず、呼び出し側から描画バックエンド
/// (`&mut dyn RendererBackend`) で受け取る (Step 10)。
pub fn process_playgroup_requests(game: &mut GameState, scene: &mut dyn RendererBackend) {
    let mut requests = Vec::new();
    std::mem::swap(&mut requests, &mut game.vm.playgroup_queue);

    for (target_fid, anim_name) in requests {
        if let Some(actor) = scene
            .actors_mut()
            .iter_mut()
            .find(|a| a.form_id == target_fid.0)
        {
            let mut kf_paths = vec![
                format!("meshes/characters/_male/{}", anim_name),
            ];

            // アクターのモデル名が .nif で終わる場合、同階層の KF パスも探索候補に追加
            if actor.name.to_lowercase().ends_with(".nif") {
                let path = std::path::Path::new(&actor.name);
                if let Some(parent) = path.parent() {
                    let parent_str = parent.to_string_lossy().replace('\\', "/");
                    kf_paths.push(format!("{}/{}", parent_str, anim_name));
                    kf_paths.push(format!("{}/{}", parent_str, anim_name.to_lowercase()));
                }
            }

            let mut kf_loaded = false;
            for kf_path in kf_paths {
                if let Ok(buf) = game.vfs.read(&kf_path) {
                    if let Ok(kf) = fo3_nif::NifFile::read(&mut std::io::Cursor::new(&buf)) {
                        let kf_arc = std::sync::Arc::new(kf);
                        if let Some(clip) = fo3_render::animation::AnimationClip::from_kf(&kf_arc) {
                            actor.set_animation(kf_arc, std::sync::Arc::new(clip));
                            println!(
                                "[Action] Actor {:08X} の PlayGroup: {} (KF: {}) を再生します",
                                target_fid.0, anim_name, kf_path
                            );
                            kf_loaded = true;
                            break;
                        }
                    }
                }
            }
            if !kf_loaded {
                // NIF 内蔵シーケンスへのフォールバック。
                // 配置オブジェクト (ACTI 等) に対する PlayGroup は KF ファイル
                // ではなく、そのオブジェクト自身の NiControllerManager が持つ
                // NiControllerSequence 名 (例: 遺伝子プロジェクター
                // VProjectorShow01 の "Forward" / "Backward") を指す。
                // 参照元: Gamebryo 2.6 `NiControllerManager::ActivateSequence`,
                //         GECK PlayGroup コマンド
                if let Some(clip) = fo3_render::animation::AnimationClip::from_nif_sequence(
                    &actor.skeleton_nif,
                    &anim_name,
                ) {
                    let kf = actor.skeleton_nif.clone();
                    actor.set_animation(kf, std::sync::Arc::new(clip));
                    println!(
                        "[Action] オブジェクト {:08X} の PlayGroup: {} (NIF 内蔵シーケンス) を再生します",
                        target_fid.0, anim_name
                    );
                    kf_loaded = true;
                }
            }
            if !kf_loaded {
                println!(
                    "[Action] [stub] 3Dオブジェクト {:08X} の PlayGroup: {} の KF が見つかりません (モデル: {})",
                    target_fid.0, anim_name, actor.name
                );
            }
        } else {
            println!(
                "[Action] [stub] 3Dオブジェクト {:08X} が存在しないため PlayGroup: {} は失敗しました",
                target_fid.0, anim_name
            );
        }
    }
}
