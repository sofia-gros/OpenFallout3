//! スクリプトからのテレポート移動要求 (MoveTo) 処理モジュール。
//!
//! 参照元: Gamebryo 2.6 セルグラフ移動, `references/openmw/`
//! 原典の MoveTo ワーカーは f3_decomp `f3blk_00520000_o2.cpp` の
//! FUN_00528730 (コマンドハンドラ FUN_00528a60, ScriptFunction テーブル
//! idx 158)。移動先は対象 Ref の位置 (+ 任意オフセット) と回転であり、
//! 主体がプレイヤーの場合は専用の配置経路 (Player()->FUN_007882f0) を
//! 通る。本モジュールの解決と適用はこの意味論に従う。

use glam::Vec3;

use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// プレイヤー参照 (PlayerRef) の FormID。原典では固定の参照であり、
/// MoveTo の主体がこれならプレイヤー配置として扱う (FUN_00528730 の
/// `a == Player()` 分岐)。エンジン内の他モジュール (action/package.rs,
/// combat/npc_attack.rs) と同じ約束事。
pub const PLAYER_REF_ID: u32 = 0x0000_0014;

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

/// テレポート移動先の解決。`marker_key` はスクリプト側が渡した
/// 移動先指定であり、形式は経路によって異なる:
/// - テキスト経路 (fo3_script の functions/movement.rs, vm.rs):
///   マーカーの EDID 名
/// - SCDA 経路 (fo3_script の scda.rs idx 158): 移動先 Ref の FormID を
///   `"{:08X}"` 化した文字列
///
/// ローダーは両形式で引けるよう EDID キーと FormID 16進キーの両方で
/// マーカーを登録する (loader/cell.rs の `register_marker`)。
/// どちらのキーにも一致しない場合でも、移動先がプレイヤー参照
/// そのものならプレイヤーの現在位置・向きを返す。原典では対象 Ref の
/// 位置を読むため、プレイヤーも一般の Ref として解決される
/// (FUN_00528730: 移動先は対象 Ref の位置と回転)。
pub fn resolve_teleport_destination(
    game: &GameState,
    marker_key: &str,
) -> Option<(Vec3, Vec3)> {
    let key = marker_key.to_ascii_lowercase();
    if let Some(data) = game.markers.get(&key).copied() {
        return Some(data);
    }
    if u32::from_str_radix(&key, 16) == Ok(PLAYER_REF_ID) {
        let feet = game.player.character_controller.feet_position();
        // アクターの heading θ と移植カメラ yaw ψ の関係は ψ = π/2 − θ
        // (update.rs のプレイヤー配置と同じ約束事)。プレイヤーの現在の
        // heading を移動先の回転として返す。
        let theta = std::f32::consts::FRAC_PI_2 - game.player.player_camera.yaw;
        return Some((feet, Vec3::new(0.0, 0.0, theta)));
    }
    None
}

/// スクリプトからのテレポート移動要求 (MoveTo) を消化し、アクターやプレイヤーを移動させる。
///
/// プレイヤー分の配置は `player_teleports` へ要求として積み、呼び出し側が
/// 順序どおりにコントローラへ適用する (アクター移動とプレイヤー移動は
/// 触る状態が互いに素なため、適用を呼び出し直後へ寄せても挙動は変わらない)。
/// 主体が PlayerRef (0x00000014) の場合もプレイヤー配置として扱う
/// (FUN_00528730 の `a == Player()` 分岐)。プレイヤーアクターは
/// シーンのアクター一覧には居ないため、アクター探索へ回すと
/// 配置が無言で消えてしまう。
pub fn process_teleport_requests(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    player_teleports: &mut Vec<PlayerTeleport>,
) {
    let requests: Vec<_> = game.vm.teleport_requests.drain(..).collect();
    for (subject, marker) in requests {
        let marker_data = resolve_teleport_destination(game, &marker);

        if let Some((pos, rot)) = marker_data {
            // 主体なし (暗黙のプレイヤー) または PlayerRef そのものが
            // プレイヤー配置。
            let is_player = subject.map(|fid| fid.0 == PLAYER_REF_ID).unwrap_or(true);
            if is_player {
                player_teleports.push(PlayerTeleport {
                    position: pos,
                    rotation: rot,
                    marker: marker.clone(),
                });
            } else if let Some(fid) = subject {
                if let Some(actor) = scene.actors_mut().iter_mut().find(|a| a.form_id == fid.0) {
                    actor.world_transform.translation = pos;
                    actor.world_transform.rotation =
                        glam::Mat3::from_euler(glam::EulerRot::XYZ, rot.x, rot.y, rot.z);
                    println!(
                        "[MoveTo] アクター 0x{:08X} をマーカー \"{}\" (pos={:?}) へ配置完了",
                        fid.0, marker, pos
                    );
                }
            }
        } else {
            println!(
                "[MoveTo] 未知のマーカー \"{}\" への配置要求 (スキップ)",
                marker
            );
        }
    }
}
