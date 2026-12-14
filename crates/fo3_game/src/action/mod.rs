//! # インタラクション & オブジェクト操作アクション (殻側に残る分)
//!
//! ゲーム側のアクション (攻撃・パッケージ適用・PlayGroup・テレポート・
//! フォーカス作動) は Phase 3 Step 8 S8-3〜S8-7 で `fo3_engine::action`
//! へ移送した。本モジュールに残るのは 1 件のみ:
//!
//! - `door`: シーン再構築 (`load_scene` と GPU 資源・プレイヤー再構築・
//!   ストリーマー再初期化) に結合する。中核の `perform_interact` からは
//!   `InteractRequest::DoorTransition` として戻り、殻側の
//!   `apply_interact_request` が本関数を呼ぶ。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`
//! - `menus/dialog/dialog_menu.xml`, `menus/terminal/terminal_menu.xml`

mod door;

pub use door::handle_door_transition;
