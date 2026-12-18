//! ゲームのメインアプリケーションループおよび GPU レンダリング状態。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & winit イベントループ

mod handler;
mod init;
mod loading_frame;
mod render;
mod state;
mod update;

pub use crate::ui::PlayMode;

use fo3_esm::{CellLighting, EsmMasterContext};
use fo3_render::{
    GpuTexture, NifCache, OrbitCamera, PlacedPointLight, RenderContext, RenderScene,
};
use fo3_vfs::VfsManager;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Instant;
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::hud::HudRenderer;
use crate::input_state::InputState;
use crate::types::CameraMode;
use fo3_engine::types::GameTarget;

/// GPU を必要としない起動データのバックグラウンド読込結果。
pub struct PreloadedGameData {
    /// BSA / loose file の探索インデックス。
    pub vfs: VfsManager,
    /// Fallout3.esm から解析した静的レコード群。
    pub master_context: Arc<EsmMasterContext>,
    /// ロード画面素材 (LSCR レコード収集結果)。
    pub load_screens: Vec<crate::load_screen_data::LoadScreen>,
}

/// メインメニュー起動時の段階読込メッセージ。VFS (+ LSCR) が
/// 先に届き、起動 UI (スプラッシュ) を始められる。マスター解析は
/// 後から届き、セッション構築の引き渡しで合流する。
pub enum BootPreload {
    /// VFS とロード画面素材の準備完了。
    Vfs(VfsManager, Vec<crate::load_screen_data::LoadScreen>),
    /// マスター解析の完了。
    Masters(Arc<EsmMasterContext>),
}

/// 起動前のウィンドウとバックグラウンド読込を保持するアプリケーション状態。
pub struct GameApp {
    pub data_dir: String,
    pub target: GameTarget,
    pub state: Option<GameSession>,
    pub loading_window: Option<Arc<Window>>,
    pub preload_receiver: Option<Receiver<PreloadedGameData>>,
    /// マウスルック用ポインタキャプチャの現在状態 (変化時のみ OS へ反映する)。
    pub cursor_captured: bool,
    /// メインメニューから起動するか (`menu` サブコマンド)。
    /// false の場合は従来どおり CLI ターゲットへ直行する。
    pub show_main_menu: bool,
    /// 起動 UI (スプラッシュ + メインメニュー)。メニュー起動時のみ。
    pub boot: Option<crate::boot::BootUi>,
    /// 起動 UI 用の段階読込チャネル (メニュー起動時のみ)。
    pub boot_receiver: Option<Receiver<BootPreload>>,
    /// 先に届いたマスター解析結果 (セッション引き渡し待ち)。
    pub boot_masters: Option<Arc<EsmMasterContext>>,
}

/// ゲームのメイン実行状態のうち提示側が保持する部分と GPU リソース。
///
/// ゲーム実行状態の中核は `fo3_engine::GameState` (`game` フィールド) が
/// 担う (Phase 3 Step 8 で分離)。本構造体に残るのはウィンドウ・GPU・
/// 入力取得・描画提示の状態だけである。旧 `Controller` の解体 (S8-4) で
/// プレイヤー・物理は `game.player` へ、入力状態は `input` へ、
/// オービットカメラとカメラモードは提示側の本構造体へ分けた。
/// フレーム更新は中核の `GameState::update` が担い、本構造体は
/// 入力スナップショットと [`fo3_engine::frame::FrameSeams`] を渡す。
pub struct GameSession {
    pub window: Arc<Window>,
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub size: PhysicalSize<u32>,
    pub context: Arc<RenderContext>,
    pub camera_buffer: wgpu::Buffer,
    pub mode: PlayMode,
    pub camera_bind_group: wgpu::BindGroup,
    pub lighting_buffer: wgpu::Buffer,
    pub cell_lighting: Option<CellLighting>,
    pub placed_lights: Vec<PlacedPointLight>,
    pub clear_color: wgpu::Color,
    pub depth_view: wgpu::TextureView,
    pub scene: RenderScene,
    /// ゲーム実行状態の中核 (fo3_engine へ分離済み)。
    pub game: fo3_engine::GameState,
    /// 実行時 Enable / Disable の実体化状態 (S19-9)。ローダーの
    /// 保持データの受け皿であり、毎フレーム継ぎ目経由で中核の
    /// 実体化同期が消費する。世界の置換点 (初期ロード／ドア
    /// 遷移／ロード再構築) で中身を入れ替える。
    pub materialization: fo3_engine::materialize::MaterializationState,
    /// ボタン無しメッセージの TNAM 自動消去タイマー保持状態
    /// (S16-TUTORIAL-HEAL 残存 (2))。毎フレーム更新後に
    /// `GameState::update_message_timer` へ渡す。
    pub message_timer: fo3_engine::message_timer::MessageTimer,
    /// HUD コーナー通知の受け渡しキュー (S-HUD-1 (a))。所有は
    /// 提示側にあり、中核が毎フレーム継ぎ目経由でクエスト通知を
    /// 投入し、描画時に取り出して HUD 提示器へ渡す。
    pub hud_notifications: fo3_engine::hud_state::HudNotificationQueue,
    /// V.A.T.S. 状態機械の保持状態。所有は提示側にあり、中核が
    /// 毎フレーム継ぎ目経由で駆動する (fo3_engine::vats)。
    pub vats: fo3_engine::vats::VatsState,
    /// Pip-Boy 提示状態 (データモデル + 開閉/ページ状態)。
    /// 実データの供給と開閉の配線は `crate::pipboy_wiring`、
    /// 描画は `crate::pipboy_render` が担う。
    pub pipboy: crate::pipboy::PipBoyState,
    pub show_collision: bool,
    pub enable_fog: bool,
    pub headlight: bool,
    /// カメラの動作モード (実機標準／デバッグ用フリーオービット)。
    /// S8-4 で旧 `Controller` から提示側へ分離。
    pub camera_mode: CameraMode,
    /// デバッグ用フリーオービットカメラ (描画 Uniform の生成元)。
    /// Standard モードでは毎フレーム中核のプレイヤーカメラから
    /// 視点同期を受ける。S8-4 で旧 `Controller` から提示側へ分離。
    pub camera: OrbitCamera,
    /// キー・マウス入力の保持状態 (殻側)。中核へは毎フレーム
    /// スナップショットで渡す。S8-4 で旧 `Controller` から分離。
    pub input: InputState,
    pub hud: HudRenderer,
    pub start_time: Instant,
    pub ui_rtt: fo3_render::GpuTexture,
    pub active_rtt_bindings: Vec<(usize, wgpu::BindGroup)>,
    pub nif_cache: NifCache,
    pub texture_cache: HashMap<String, GpuTexture>,
    pub ui_renderer: fo3_render::UiRenderer,
    /// TextEditMenu (名前入力) のタイル提示器。初回表示時に遅延初期化する。
    pub textedit_presenter: Option<crate::menu_presenter::TextEditPresenter>,
    /// MessageMenu のタイル提示器。初回表示時に遅延初期化する。
    pub message_presenter: Option<crate::message_presenter::MessagePresenter>,
    /// HUD のタイル提示器。初回表示時に遅延初期化する。
    pub hud_presenter: Option<crate::hud_presenter::HudPresenter>,
    /// CharGenMenu (SPECIAL / タグページ) のタイル提示器。
    /// 初回表示時に遅延初期化する。
    pub chargen_presenter: Option<crate::chargen_presenter::CharGenPresenter>,
    /// SPECIAL ブック (種別 1060) のレンダリング済み提示器。
    /// 初回表示時に遅延初期化する。
    pub book_presenter: Option<crate::book_presenter::BookPresenter>,
    /// RaceSexMenu の顔領域 (レンダリング済みメニュー) 提示器。
    /// 初回表示時に遅延初期化する。
    pub face_presenter: Option<crate::face_presenter::FacePresenter>,
    /// Gene Projector 装置提示器 (RaceSexMenu の原典提示)。
    /// 初回表示時に遅延初期化する。
    pub projector_presenter: Option<crate::face_presenter::ProjectorPresenter>,
    /// RaceSexMenu のコントロール (選択行・ボタン) タイル提示器。
    /// 初回表示時に遅延初期化する。
    pub racesex_presenter: Option<crate::racesex_presenter::RaceSexPresenter>,
    /// Pip-Boy 3 面のタイル提示器。初回表示時に遅延初期化する。
    pub pipboy_presenter: Option<crate::pipboy_presenter::PipBoyPresenter>,
    /// DialogMenu (会話) のタイル提示器。初回表示時に遅延初期化する。
    pub dialog_presenter: Option<crate::dialog_presenter::DialogPresenter>,
    /// V.A.T.S. メニュー (VATSMenu) のタイル提示器。
    /// 初回表示時に遅延初期化する。
    pub vats_presenter: Option<crate::vats_presenter::VatsPresenter>,
    /// LoadingMenu (ロード画面) のタイル提示器。セル遷移と
    /// ロード再構築の直前に 1 フレーム提示する。
    /// 初回表示時に遅延初期化する。
    pub loading_presenter: Option<crate::loading_presenter::LoadingPresenter>,
    /// ロード画面素材 (LSCR レコード収集結果)。起動時に
    /// `PreloadedGameData` から受け取る。
    pub load_screens: Vec<crate::load_screen_data::LoadScreen>,
    /// コンテナメニュー (ContainerMenu) のタイル提示器 (S-GUI-22)。
    /// 初回表示時に遅延初期化する。
    pub container_presenter: Option<crate::container_presenter::ContainerPresenter>,
    /// ターミナル画面 (ComputersMenu) のタイル提示器 (S-GUI-27)。
    /// 初回表示時に遅延初期化する。
    pub terminal_presenter: Option<crate::terminal_presenter::TerminalPresenter>,
    /// ロックピック画面 (LockPickMenu) のタイル提示器 (VDD-1)。
    /// 初回表示時に遅延初期化する。
    pub lockpick_presenter: Option<crate::lockpick_presenter::LockpickPresenter>,
    /// ポーズメニュー (PauseMenu) の表示状態 (S-GUI-24)。
    /// 表示状態の正本はここで、エンジン側は `vm.pause_open` を
    /// 写しとして読む。
    pub pause_menu: crate::pause_menu::PauseMenuState,
    /// ポーズメニューのタイル提示器。初回表示時に遅延初期化する。
    pub pause_presenter: Option<crate::pause_presenter::PausePresenter>,
    /// 閉じたコンテナの中身の保持 (REFR -> スタック列)。
    /// 配置参照ごとの所持品ストアが未実装の間の継ぎ目として、
    /// 再表示時に開いた時点の状態へ戻すために殻が保持する。
    pub container_stash: std::collections::HashMap<
        u32,
        Vec<fo3_engine::ui::container::ContainerStack>,
    >,
    /// キーバインド・入力管理マネージャー (Fallout 3 実機標準 + F1-F12 デバッグ)
    pub input_manager: crate::input::InputManager,
    /// HDR ポストチェーン (Phase 10c: IMGS/IMAD 駆動)
    pub post_chain: Option<fo3_render::PostChain>,
    /// イメージスペース評価状態 (Phase 10c)
    pub image_space: fo3_render::ImageSpaceState,
    /// 現在の指向性光方向 (Phase 10c: シャドウマップ用)
    pub dir_light_dir: glam::Vec3,
    /// 前フレームの描画時刻 (パーティクル更新用)
    pub last_frame: Instant,
    /// オーディオ出力 (デバイス・デコード)。再生の進行管理は
    /// 中核 (`game.sound_engine` / `game.music_manager` /
    /// `game.radio_manager`) が担い、本フィールドは
    /// `fo3_engine::sound::SoundOutput` の実装として開始要求を
    /// 受ける (S8-7 で分離)。
    pub audio_output: crate::audio::AudioOutput,
    /// ゲームウィンドウ内 Bink ムービープレイヤー (再生中のみ Some)
    pub bink_player: Option<crate::bink_player::BinkPlayer>,
    /// Bink テクスチャ用バインドグループキャッシュ (bink_player が Some の間保持)
    pub bink_video_bind_group: Option<wgpu::BindGroup>,
}
