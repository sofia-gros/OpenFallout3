//! # UI 状態モデル (中核側)
//!
//! 会話・ターミナル・ロックピック・ハッキングの実行状態と遷移。
//! 挙動モデル本体は `fo3_ui` が担い、本モジュールはセッション状態と
//! その駆動 (意味操作) を保持する。物理キーから意味操作への変換と
//! 描画 (テキストバッチ生成) は提示側 (`fo3_game` の `ui`) に残る
//! (Phase 3 Step 8 S8-7 で `fo3_viewer` から移送)。

pub mod dialog;
pub mod hacking;
pub mod lockpick;
pub mod terminal;
pub mod container;

pub use dialog::{DialogChoice, DialogPhase, DialogState};
pub use hacking::HackingUiState;
pub use lockpick::LockpickUiState;
pub use terminal::{TerminalScreen, TerminalState};
pub use container::ContainerUiState;
