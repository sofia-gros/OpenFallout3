//! # インタラクション & オブジェクト操作アクション (殻側に残る分)
//!
//! ゲーム側のアクション (攻撃・パッケージ適用・PlayGroup・テレポート) は
//! Phase 3 Step 8 S8-3 で `fo3_engine::action` へ移送した。本モジュールに
//! 残るのは、殻側の都合でまだ移送できない 2 件のみ:
//!
//! - `interact`: UI モード状態 (会話・ターミナル・ロックピック・
//!   ハッキング) の構築とモード遷移に結合する。UI 状態モデルの移送
//!   (S8-7) と合わせて中核へ移す。
//! - `door`: シーン再構築 (`load_scene` と GPU 資源・プレイヤー再構築・
//!   ストリーマー再初期化) に結合する。loader 移送 (S8-5) と合わせて
//!   中核へ移す。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`
//! - `menus/dialog/dialog_menu.xml`, `menus/terminal/terminal_menu.xml`

mod door;
mod interact;

pub use interact::perform_interact;
