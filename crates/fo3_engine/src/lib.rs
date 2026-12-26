//! ゲーム実行状態の中核クレート (Phase 3 Step 8 で新設)。
//!
//! 従来はビューアー (`fo3_viewer`) の `ViewerState` に、ウィンドウや GPU
//! 資源などの提示状態とゲーム実行状態が混在していた。本クレートはその
//! うちゲーム実行状態を [`GameState`] として切り出した。分離の目的は
//! ビューアーを残すことではなく、ゲームに必要なものを全部エンジン側へ
//! 取り出し、新しいゲーム exe (`fo3_game`) を入り口にすることで、
//! S8-8 で `fo3_viewer` は削除した (2026-12-14 オーナー決定)。
//! 分離の段取りは `~/workspace/openfallout3/STEP8-PLAN.md` を参照。
//!
//! 毎フレームの更新は [`GameState::update`] が担い、提示側の資源は
//! [`frame::FrameSeams`] の列挙された継ぎ目で渡る。
//!
//! 本クレートは winit に依存しない。wgpu 型は `fo3_render` 経由の
//! 列挙された継ぎ目に限る (Step 8 の完了条件)。

pub mod action;
pub mod actor_state;
pub mod ai;
pub mod anim;
pub mod camera;
pub mod chargen;
pub mod chargen_menu;
pub mod detection;
pub mod dialogue_start;
pub mod chargen_points;
pub mod combat;
pub mod frame;
pub mod furniture;
pub mod furniture_idles;
pub mod hud_state;
pub mod image_space;
pub mod init;
pub mod interact;
pub mod interactive_anim;
pub mod inventory;
pub mod inventory_sync;
pub mod item_ops;
pub mod item_use;
pub mod lipsync;
pub mod loader;
pub mod look_at;
pub mod map_markers;
pub mod materialize;
pub mod menu_strings;
pub mod message_timer;
pub mod music;
pub mod npc_locomotion;
pub mod physics_backend;
pub mod pipboy;
pub mod player;
pub mod player_age;
pub mod player_attack;
pub mod player_build;
pub mod radio;
pub mod ragdoll;
pub mod renderer_backend;
pub mod save;
pub mod save_state;
pub mod script_pos_sync;
pub mod script_setup;
pub mod persistent_seed;
pub mod sound;
pub mod stream_loader;
pub mod streamer;
pub mod triggers;
pub mod streaming;
pub mod types;
pub mod ui;
pub mod update;
pub mod vats;
pub mod vats_control;
pub mod vats_playback;
pub mod vats_targeting;
pub mod update_scripts;
mod update_actors;
#[cfg(test)]
mod ai_tests;

use fo3_esm::EsmMasterContext;
use fo3_vfs::VfsManager;
use std::collections::HashMap;
use std::sync::Arc;

/// 一人称時のプレイヤー目線高さ (Camera1st ノード実測)。
/// 定義の正本は S8-4 で `camera` モジュールへ寄せ直した
/// (`combat::npc_attack` が発射原点・照準点の高さに使うため、
/// ここでは従来パス互換の再公開として残す)。
pub use camera::F_1ST_PERSON_CAMERA_HEIGHT;

/// ゲーム実行状態の中核。スクリプト VM・マスターデータ・ワールド登録簿
/// など、描画やウィンドウに依存しない実行時状態を保持する。
///
/// Step 8 の S8-1 では、型が本クレートから参照できるフィールドのみを
/// `ViewerState` から移した。S8-2 で `AiManager` (とその依存である
/// `actor_state`) の型定義を本クレートへ移送し、`ai` フィールドとして
/// 編入した。S8-3 で `combat` / `inventory` / `interact` /
/// `interactive_anim` の型定義を移送し、対応するフィールド群
/// (`combat` / `inventory` / `interactables` / `focused_interactable` /
/// `refr_bindings` / `animators`) を編入した。S8-4 で `camera` /
/// `player` の型定義を移送し、旧 `Controller` を解体して
/// プレイヤー・プレイヤーカメラ・物理ワールドを `player` フィールド
/// (`PlayerController`) へ編入した (入力状態とオービットカメラは
/// 殻側に残る)。残りの旧 `fo3_viewer` 内定義型のフィールドは、
/// 型定義そのものの移送段 (S8-5 以降) で順次ここへ編入した
/// (循環依存を避けるため)。
///
/// S8-5 では `loader` 群と `streamer` / `stream_loader` / `init` /
/// `anim` / `player_build` / `types` (データ側) の型定義を本クレート
/// へ移送し、`anim` / `streamer` / `stream_loader` フィールドを
/// ここへ編入した。
///
/// S8-6 では新規フィールドの編入はなく、`save` (セーブ形式接続) と
/// `save_state` (セーブ／ロードのランタイム適用)、`script_setup`
/// (セルスクリプト登録) を本クレートへ移送した。いずれも対象状態は
/// 既存の `GameState` フィールドに揃っており、殻側からはプレイヤー名・
/// 現在セル・セッション経過と、シーンのアクター列だけを引数で渡す。
///
/// S8-7 では `ui` (会話・ターミナル・ロックピック・ハッキングの
/// 状態モデル)、`chargen` / `chargen_menu` (キャラメイクの状態遷移)、
/// `sound` / `music` / `radio` (音声の進行管理) の型定義を本クレート
/// へ移送し、対応するフィールド群を編入した。プレイヤー名は
/// `chargen_menu` の確定名を、現在セルは `current_cell` フィールドを
/// 正本とするようになったため、S8-6 で殻から引数で受けていた
/// プレイヤー名・現在セルの供給は廃止した (セッション経過だけが
/// 殻側の引数として残る)。音声の出力 (デバイス・デコード) は
/// 提示側に残り、`sound::SoundOutput` が継ぎ目になる。
///
/// S8-8 (最終段) ではフレーム更新を [`GameState::update`] へ集約し
/// (署名は [`frame::FrameInput`] と [`frame::FrameSeams`] のみ)、
/// ストリーミングのマージ／アンロード手順も中核のメソッド
/// (`merge_streamed_grid` / `unload_streamed_cells`) にした。
/// ゲーム実行状態は全て本構造体に揃い、提示側 (`fo3_game`) に残るのは
/// ウィンドウ・GPU・提示の状態だけである。
pub struct GameState {
    /// スクリプト仮想マシン (クエスト・オブジェクトスクリプトの実行状態)。
    pub vm: fo3_script::ScriptVm,
    /// スクリプトイベント配信器。
    pub dispatcher: fo3_script::EventDispatcher,
    /// 解析済みマスターレコード群 (Fallout3.esm 等)。
    pub master_context: Arc<EsmMasterContext>,
    /// BSA / loose file の探索インデックス。
    pub vfs: VfsManager,
    /// ゲームデータディレクトリ (Data フォルダ) のパス。
    pub data_dir: String,
    /// ナビメッシュグラフ (経路探索用)。
    pub nav_graph: fo3_navigation::NavGraph,
    /// マーカー名 → (位置, 回転) の登録簿。
    pub markers: HashMap<String, (glam::Vec3, glam::Vec3)>,
    /// セル FormID → そのセルが登録したマーカーキー一覧。
    /// セルアンロード時にマーカーを一緒に除去するために使う。
    pub markers_by_cell: HashMap<u32, Vec<String>>,
    /// セル FormID → そのセルに属する全 REFR の FormID 一覧。
    /// セルアンロード時に RefrBinding を漏れなく除去するために使う。
    pub refrs_by_cell: HashMap<u32, Vec<u32>>,
    /// 全画面フェードエフェクト色 (暗転・ホワイトアウト用)
    pub screen_fade_color: [f32; 4],
    /// 全画面フェードエフェクトの不透明度 (0.0=透明, 1.0=完全不透明)
    pub screen_fade_alpha: f32,
    /// レンダリングフレーム総数
    pub frame_count: u64,
    /// AI パッケージ評価の管理状態 (S8-2 で `ViewerState` から編入)。
    pub ai: ai::AiManager,
    /// 戦闘解決器 (fo3_combat 接続。GMST 設定・RNG・部位蓄積を保持。
    /// S8-3 で `ViewerState` から編入)。
    pub combat: combat::CombatResolver,
    /// プレイヤーの所持品 (S8-3 で `ViewerState` から編入)。
    pub inventory: inventory::PlayerInventory,
    /// 現在セル内のインタラクト可能オブジェクト一覧 (S8-3 で編入)。
    pub interactables: Vec<interact::InteractableObject>,
    /// クロスヘアが捉えているインタラクト対象 (S8-3 で編入)。
    pub focused_interactable: Option<interact::InteractableObject>,
    /// REFR FormID → 配置バインディング (物理・メッシュの対応表。
    /// S8-3 で編入)。
    pub refr_bindings: HashMap<u32, interactive_anim::RefrBinding>,
    /// REFR FormID → 開閉アニメーション状態 (S8-3 で編入)。
    pub animators: HashMap<u32, interactive_anim::InteractiveAnimator>,
    /// プレイヤーの移動シミュレーション (プレイヤー／プレイヤー
    /// カメラ／物理ワールド／キャラクタコントローラ。S8-4 で旧
    /// `Controller` を解体して編入)。
    pub player: player::PlayerController,
    /// アニメーション再生・スキニング更新の状態 (S8-5 で `ViewerState`
    /// から編入)。
    pub anim: anim::AnimState,
    /// ワールド空間のセルストリーミング所有権レジストリ (S8-5 で編入)。
    pub streamer: Option<streamer::WorldStreamer>,
    /// バックグラウンドストリーミングローダー (Phase 12-H)。
    /// ワールド表示中のみ Some。準備フェーズをワーカースレッドで
    /// 実行する (S8-5 で `ViewerState` から編入)。
    pub stream_loader: Option<stream_loader::StreamLoader>,
    /// オーディオ再生及びダイアログ・字幕進行管理 (S8-7 で編入)。
    /// 出力 (デバイス・デコード) は殻側が `sound::SoundOutput` の
    /// 実装として担う。
    pub sound_engine: sound::SoundEngine,
    /// 音楽状態マネージャ (Phase 11b: MUSC 駆動。S8-7 で編入)。
    pub music_manager: music::MusicManager,
    /// ラジオ放送マネージャ (Phase 11b: DIAL type 7 駆動。S8-7 で編入)。
    pub radio_manager: radio::RadioManager,
    /// キャラクター作成画面の状態遷移 (RaceSexMenu / NameMenu。
    /// S8-7 で編入)。確定済みプレイヤー名の保持者でもある。
    pub chargen_menu: chargen_menu::ChargenMenu,
    /// プレイヤーの現在セル (Phase 11b: 音楽/音響の文脈入力。
    /// S8-7 で `ViewerState` から編入し、セーブ／ロードのセル供給も
    /// 本フィールドを正本とする)。
    pub current_cell: Option<fo3_esm::CellRecord>,
}
