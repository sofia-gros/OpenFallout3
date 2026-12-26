//! # Pip-Boy メニューのエンジン側契約 (Step 16 提示層配線)
//!
//! Pip-Boy 3000 の表示状態そのものは殻側 (`fo3_game::pipboy`) が
//! 保持する。本モジュールはエンジン側が知るべき契約だけを置く:
//! 開いている間、スクリプト評価は MenuMode になりゲーム時計が
//! 止まる (原典では Pip-Boy 表示中はゲーム世界が停止する)。
//! 開閉の入口は殻側の Tab 入力で、`ScriptVm::pipboy_open` を
//! 切り替え、`GameState::open_menu_type` がそれを読む。
//!
//! ## シーム: MenuMode 種別番号
//!
//! `Begin MenuMode <種別>` の種別照合に使う Pip-Boy の種別番号は
//! ローカル正典 (出荷 XML・実 ESM・本リポジトリの MenuMode 対応表)
//! からは確定できない。原典の種別 0 は「特定メニューなし」を
//! 意味し、種別パラメータ付きブロックはどのメニューでも 0 では
//! 発火しないため、未確定の間はメッセージボックスと同じく 0 を
//! 返す (パラメータなし MenuMode ブロックは原典どおり入る)。
//! Pip-Boy 固有の種別を待つ出荷スクリプトが存在すれば、その
//! ブロックは現状では発火しない。種別の確定はフォローアップ
//! (SEAMS.md の S-GUI-6 残件)。

/// Pip-Boy 表示中に `open_menu_type` が返す MenuMode 種別。
/// 原典 `Interface::eStatsMenu = 1003` (`fallout/interface/interface.cpp:43`)。
pub const PIPBOY_MENU_TYPE: u32 = 1003;
