//! # 会話ダイアログ UI (殻側)
//!
//! 状態モデル (`DialogState`, `DialogChoice`, `DialogPhase`) は中核
//! (`fo3_engine::ui::dialog`) が担い、本モジュールは描画だけを持つ
//! (Phase 3 Step 8 S8-7 で分離)。
//!
//! 参照元:
//! - `menus/dialog/dialog_menu.xml`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`

mod render;

pub use fo3_engine::ui::dialog::DialogState;
pub use render::render_to_batch;
