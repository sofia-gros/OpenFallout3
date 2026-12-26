//! ゲームの毎フレーム更新の提示側ラッパ (`GameSession::update`)。
//!
//! 更新本体は中核 (`fo3_engine::GameState::update`) が担う。本ファイルは
//! 提示側の仕事だけを行う: 入力マネージャのフレーム更新・ゲームパッド
//! 状態の統合・入力スナップショットの構築と、継ぎ目
//! ([`fo3_engine::frame::FrameSeams`]) の組み立てである (Phase 3
//! Step 8 S8-8 で分離)。ゲームパッドのポーリング自体はプラット
//! フォーム境界 (`crate::platform::PlatformBackend`) が担い、取得した
//! 生状態は呼び出し側 (イベントハンドラ) が引数で渡す (Step 11)。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & winit イベントループ

use fo3_engine::frame::{FrameInput, FrameSeams, MovieOutput};

use crate::types::CameraMode;
use super::GameSession;

/// Bink ムービー再生の提示側実装 (`MovieOutput` 継ぎ目)。
///
/// 再生資源 (プレイヤー・テクスチャ用バインドグループ) は提示側が所有し、
/// 中核からは開始要求とフレーム進行だけを受ける。
struct BinkMovieOutput<'a> {
    /// 再生中プレイヤーの置き場 (GameSession のフィールドへの借り)。
    player: &'a mut Option<crate::bink_player::BinkPlayer>,
    /// テクスチャ用バインドグループキャッシュの置き場。
    bind_group: &'a mut Option<wgpu::BindGroup>,
    /// ビデオフレーム用バインドグループの生成元。
    hud: &'a crate::hud::HudRenderer,
    /// GPU デバイス (プレイヤー生成用)。
    device: &'a wgpu::Device,
    /// GPU キュー (フレーム転送用)。
    queue: &'a wgpu::Queue,
    /// ウィンドウ幅 (再生テクスチャの目標サイズ)。
    width: u32,
    /// ウィンドウ高さ (同上)。
    height: u32,
    /// 音声出力ハンドル (Bink 音声用)。
    audio_handle: Option<rodio::OutputStreamHandle>,
}

impl MovieOutput for BinkMovieOutput<'_> {
    fn start_movie(&mut self, path: &str) {
        // 現在再生中のムービーを停止して新しいムービーを開始
        *self.bind_group = None;
        *self.player = crate::bink_player::BinkPlayer::open(
            path,
            self.width,
            self.height,
            self.device,
            self.audio_handle.clone(),
        );
        // バインドグループを生成してキャッシュ
        if let Some(ref player) = *self.player {
            let bg = self
                .hud
                .create_video_bind_group(self.device, &player.texture_view);
            *self.bind_group = Some(bg);
        }
    }

    fn advance_movie(&mut self) {
        if let Some(ref mut player) = *self.player {
            if !player.advance_frame(self.queue) {
                println!("[BinkPlayer] ムービー再生終了");
                *self.player = None;
                *self.bind_group = None;
            }
        }
    }

    fn movie_playing(&self) -> bool {
        self.player.is_some()
    }
}

impl GameSession {
    /// 毎フレームの更新。入力取得と継ぎ目の組み立てを行い、更新本体は
    /// 中核へ委譲する。`pad` はプラットフォーム境界がポーリングした
    /// ゲームパッドの生状態 (未接続時は None)。
    pub fn update(&mut self, pad: Option<&fo3_ui::gamepad::XInputStateRaw>) {
        self.input_manager.update_frame();
        // Phase 11c: XInput ゲームパッドの状態を統合する
        // (未接続時は None が渡り、何も起きない)。
        if let Some(pad) = pad {
            self.input_manager.apply_pad_state(pad);
        }
        // 移動操作が無効化されている間は自動移動を維持しない
        // (スクリプトによる無効化はキーイベントを経由しないため毎フレーム落とす。
        // PlayerController::update は auto_move をキー状態と独立に消費する)。
        if !self.game.vm.player_controls.movement {
            self.input.auto_move = false;
        }

        // 入力は提示側の保持状態からスナップショットで中核へ渡す (S8-4)。
        let mut player_snapshot = self.input.snapshot();
        // 戦闘入力は探索画面でのみ有効 (S-PLR-4/5/6)。UI 操作中・
        // ムービー再生中・フリーオービット中は攻撃駆動へ渡さない。
        if self.mode.is_ui_active()
            || self.camera_mode != CameraMode::Standard
            || self.bink_player.is_some()
        {
            player_snapshot.attack_down = false;
            player_snapshot.block_down = false;
            player_snapshot.ready_weapon_down = false;
        }
        let input = FrameInput {
            player: player_snapshot,
            simulate_player: self.camera_mode == CameraMode::Standard,
        };

        let mut movie = BinkMovieOutput {
            player: &mut self.bink_player,
            bind_group: &mut self.bink_video_bind_group,
            hud: &self.hud,
            device: &self.device,
            queue: &self.queue,
            width: self.size.width,
            height: self.size.height,
            audio_handle: self.audio_output.output_handle(),
        };
        let bindings = &mut self.active_rtt_bindings;
        let mut unbind = |scene: &mut dyn fo3_engine::renderer_backend::RendererBackend| {
            super::state::unbind_ui_bindings(scene, bindings);
        };
        let mut seams = FrameSeams {
            scene: &mut self.scene,
            device: &self.device,
            queue: &self.queue,
            render_context: &self.context,
            nif_cache: &mut self.nif_cache,
            texture_cache: &mut self.texture_cache,
            sound_output: &mut self.audio_output,
            movie: &mut movie,
            placed_lights: &mut self.placed_lights,
            image_space: &mut self.image_space,
            camera: &mut self.camera,
            unbind_ui: &mut unbind,
            materialization: &mut self.materialization,
            hud_notifications: &mut self.hud_notifications,
            vats: &mut self.vats,
        };
        self.game.update(&input, &mut seams);

        // Dialogue パッケージの強制挨拶 (S-NPC-12): 既に会話 UI が開いている間は
        // 上書きしない（例: CG02 ステージ 10 で Dad の会話終了・EnablePlayerControls の
        // 実行前に Amata の強制挨拶が割り込んで上書きし、移動不能になるのを防止）。
        if !matches!(self.mode, crate::ui::PlayMode::Dialog(_)) {
            if let Some(dialog) = self.game.take_pending_dialog() {
                self.apply_interact_request(
                    fo3_engine::action::InteractRequest::OpenDialog(dialog),
                );
            }
        }
        // スクリプトの Activate 要求から生じた遷移要求 (例: Vault101ExitDoor
        // 脱出遷移 `DoorTransition`) を適用する。
        if let Some(req) = self.game.take_pending_interact_request() {
            self.apply_interact_request(req);
        }

        // ボタン無しメッセージの TNAM 自動消去 (S16-TUTORIAL-HEAL
        // 残存 (2))。中核がこのフレームで使った dt (update_scripts が
        // vm.delta_time へ残す) で表示時間を進める。消去はボタン
        // 押下として数えない (エンジン側の規約)。
        let dt = self.game.vm.delta_time;
        self.game
            .update_message_timer(&mut self.message_timer, dt);
    }
}
