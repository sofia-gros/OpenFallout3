//! フレーム更新の入力と継ぎ目 (Phase 3 Step 8 S8-8)。
//!
//! 毎フレームの更新本体は [`crate::GameState::update`] が担う。本モジュールは
//! その呼び出しに必要な入力 ([`FrameInput`]) と、提示側 (ゲーム exe) が
//! 所有する資源への明示引数の束 ([`FrameSeams`]) を定義する。
//!
//! 継ぎ目の方針:
//! - winit 型は含めない (入力は [`crate::player::PlayerInput`] の
//!   スナップショットで渡す)。
//! - 描画シーンは [`crate::renderer_backend::RendererBackend`]
//!   トレイト越しに渡す (Step 10)。シーンの所有と GPU 構築は
//!   提示側に残る (継ぎ目の詳細は `renderer_backend` の冒頭参照)。
//! - その他の wgpu 型は `fo3_render` 経由の列挙されたものに限る
//!   ([`OrbitCamera`] と、アクター更新へ素通しする
//!   デバイス／キュー。S8-4 の `PlayerActor::update` と同じ扱い)。
//! - 音声出力は [`crate::sound::SoundOutput`]、ムービー再生は
//!   [`MovieOutput`] の trait 継ぎ目とする。両者はプラット
//!   フォーム境界の出力側であり、ウィンドウ／イベント／入力側は
//!   Step 11 で `fo3_game::platform` に形式化した。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_render::{GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight, RenderContext};

use crate::hud_state::HudNotificationQueue;
use crate::materialize::MaterializationState;
use crate::player::PlayerInput;
use crate::renderer_backend::RendererBackend;
use crate::sound::SoundOutput;
use crate::GameState;

/// 1 フレーム分の中核入力。提示側がイベント取得・ポーリングを終えた後に
/// 構築して渡す。
pub struct FrameInput {
    /// プレイヤー入力のスナップショット。
    pub player: PlayerInput,
    /// プレイヤーシミュレーションを進めるか。実機標準カメラモードでは
    /// true、デバッグ用フリーオービット中は false (フレーム時刻だけ進める)。
    pub simulate_player: bool,
}

/// ムービー (Bink) 再生の継ぎ目。再生資源 (テクスチャ・バインドグループ・
/// 音声ハンドル) は提示側が所有し、中核はスクリプトからの再生要求
/// (`playBink`) の消化と「再生中はワールドを止める」制御だけを担う。
pub trait MovieOutput {
    /// 指定パスのムービー再生を開始する。再生中のムービーがあれば
    /// 停止して差し替える。
    fn start_movie(&mut self, path: &str);
    /// 再生中のムービーを 1 フレーム進める。終了したら提示側で
    /// プレイヤーを破棄する。再生中でない場合は何もしない。
    fn advance_movie(&mut self);
    /// ムービー再生中か。
    fn movie_playing(&self) -> bool;
}

/// フレーム更新の継ぎ目: 提示側が所有するシーン・GPU 資源・提示状態への
/// 明示引数の束。所有権は提示側に残り、中核は借りて使うだけである
/// (シーンの所有と GPU 構築は提示側に残し、操作だけを
/// [`RendererBackend`] 境界へ寄せた。Step 10)。
pub struct FrameSeams<'a> {
    /// 描画シーン (アクター登録簿を兼ねる)。操作は
    /// [`RendererBackend`] トレイト越しに行う。
    pub scene: &'a mut (dyn RendererBackend + 'a),
    /// GPU デバイス (アクター更新・同期ロードへ素通しする列挙済み継ぎ目)。
    pub device: &'a wgpu::Device,
    /// GPU キュー (同上)。
    pub queue: &'a wgpu::Queue,
    /// 描画コンテキスト (同期ロード／ストリーミングローダー起動用)。
    pub render_context: &'a Arc<RenderContext>,
    /// NIF キャッシュ (同期ロード用)。
    pub nif_cache: &'a mut NifCache,
    /// テクスチャキャッシュ (同期ロード用)。
    pub texture_cache: &'a mut HashMap<String, GpuTexture>,
    /// 音声出力 (デバイス・デコード)。
    pub sound_output: &'a mut (dyn SoundOutput + 'a),
    /// ムービー再生出力。
    pub movie: &'a mut (dyn MovieOutput + 'a),
    /// 配置済み点光源 (セル単位で出し入れする提示側の保持物)。
    pub placed_lights: &'a mut Vec<PlacedPointLight>,
    /// イメージスペース評価状態 (提示パラメータ。駆動源は中核の
    /// スクリプト VM の `active_imods`)。
    pub image_space: &'a mut ImageSpaceState,
    /// 描画用オービットカメラ (Uniform 生成元)。実機標準モードでは
    /// 毎フレーム中核のプレイヤーカメラから視点同期を受ける。
    pub camera: &'a mut OrbitCamera,
    /// シーン除去前に UI の RTT バインドを解除する提示側コールバック
    /// (バインドは生のメッシュインデックスを持つため)。
    pub unbind_ui: &'a mut (dyn FnMut(&mut dyn RendererBackend) + 'a),
    /// 実行時 Enable / Disable の実体化状態 (S19-9)。所有は提示側
    /// (`GameSession`) にあり、中核はフレーム更新の中で保持データの
    /// 取り込み・除去と実体化の照合に使う。
    pub materialization: &'a mut MaterializationState,
    /// HUD コーナー通知の受け渡しキュー (S-HUD-1 (a))。所有は
    /// 提示側 (`GameSession`) にあり、中核はフレーム更新の中で
    /// クエスト通知を投入する。提示側は描画時に取り出して
    /// Messages 分岐へ供給する。
    pub hud_notifications: &'a mut HudNotificationQueue,
    /// V.A.T.S. 状態機械の保持状態。所有は提示側 (`GameSession`)
    /// にあり、中核はフレーム更新の中で選択中のワールド静止と
    /// 再生の発火を駆動する (`crate::vats` 参照)。
    pub vats: &'a mut crate::vats::VatsState,
}

/// 中核のプレイヤーカメラからオービットカメラ (レンダリング Uniform
/// 生成用) へ視点を同期する。射影パラメータ (FOV・ニアクリップ) も
/// PlayerCamera 側の実機値に合わせる — 同期しないと描画は OrbitCamera
/// 既定の FOV 60° のままになる。旧 `Controller::update` の提示側処理
/// (S8-4 で分離し、S8-8 で中核のフレーム更新へ寄せた)。
pub fn sync_orbit_camera_from_player(game: &GameState, camera: &mut OrbitCamera) {
    let player_camera = &game.player.player_camera;
    let feet_pos = game.player.character_controller.feet_position();
    let eye = player_camera.current_eye;
    let target = player_camera.focal_point(feet_pos);
    let yaw = player_camera.effective_yaw();
    let pitch = player_camera.effective_pitch();
    let fov_y = player_camera.fov_y;
    let z_near = player_camera.z_near;
    let z_far = player_camera.z_far;
    camera.override_eye = Some(eye);
    camera.target = target;
    camera.yaw = yaw;
    camera.pitch = pitch;
    camera.fov_y = fov_y;
    camera.z_near = z_near;
    camera.z_far = z_far;
}
