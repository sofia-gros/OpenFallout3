//! スクリプトからのテレポート移動要求 (MoveTo) 処理モジュール。
//!
//! 参照元: Gamebryo 2.6 セルグラフ移動, `references/openmw/`

use glam::Vec3;

use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// プレイヤーへのテレポート適用要求。
///
/// プレイヤーの配置先 (キャラクターコントローラとカメラ) は S8-4 の
/// Controller 解体まで殻側が所有するため、本モジュールは配置内容を
/// 返すだけにし、実際の適用は呼び出し側が行う (継ぎ目)。アクターの
/// 移動は描画シーンへ直接適用するため、この要求はプレイヤー分のみ。
pub struct PlayerTeleport {
    /// マーカーの足元位置。
    pub position: Vec3,
    /// マーカーの回転 (Euler XYZ)。
    pub rotation: Vec3,
    /// 要求元マーカー名 (ログ表示用)。
    pub marker: String,
}

/// スクリプトからのテレポート移動要求 (MoveTo) を消化し、アクターやプレイヤーを移動させる。
///
/// プレイヤー分の配置は `player_teleports` へ要求として積み、呼び出し側が
/// 順序どおりにコントローラへ適用する (アクター移動とプレイヤー移動は
/// 触る状態が互いに素なため、適用を呼び出し直後へ寄せても挙動は変わらない)。
pub fn process_teleport_requests(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    player_teleports: &mut Vec<PlayerTeleport>,
) {
    while !game.vm.teleport_requests.is_empty() {
        let (subject, marker) = game.vm.teleport_requests.remove(0);
        let marker_key = marker.to_ascii_lowercase();
        let marker_data = game.markers.get(&marker_key).copied();

        if let Some((pos, rot)) = marker_data {
            if let Some(fid) = subject {
                if let Some(actor) = scene.actors_mut().iter_mut().find(|a| a.form_id == fid.0) {
                    actor.world_transform.translation = pos;
                    actor.world_transform.rotation =
                        glam::Mat3::from_euler(glam::EulerRot::XYZ, rot.x, rot.y, rot.z);
                    println!(
                        "[MoveTo] アクター 0x{:08X} をマーカー \"{}\" (pos={:?}) へ配置完了",
                        fid.0, marker, pos
                    );
                }
            } else {
                player_teleports.push(PlayerTeleport {
                    position: pos,
                    rotation: rot,
                    marker: marker.clone(),
                });
            }
        } else {
            println!(
                "[MoveTo] 未知のマーカー \"{}\" への配置要求 (スキップ)",
                marker
            );
        }
    }
}
