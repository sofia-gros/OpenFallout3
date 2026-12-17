//! HUD クロスヘア (ReticleCenter 分岐) のタイル駆動。
//!
//! template_reticle_center の実体を画面中央へ置き、表示可否と
//! filled 画像切替を供給する。表示可否の規則は
//! `crate::hud::crosshair_visible` が決め、本モジュールは機構のみ。
//! 配置 (画面中央 + テンプレート内オフセット) のシームは
//! S-GUI-16 (hud_presenter 本体の doc 参照)。
//! filled 切替先はテンプレート自身の user0 (通常) / user1
//! (対象あり) トレイトから読む (パスを埋め込まない)。

use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

/// クロスヘア実体を駆動し、今回供給した filename を返す
/// (提示器の診断用保持のため)。
#[allow(clippy::too_many_arguments)]
pub fn drive_reticle(
    menu: &mut TileMenu,
    env: &EvalEnv,
    reticle: usize,
    branch_w: f32,
    branch_h: f32,
    off: (f32, f32),
    crosshair_visible: bool,
    interact_focused: bool,
    screen_w: f32,
    screen_h: f32,
) -> Option<String> {
    let img_x = (screen_w - branch_w) / 2.0 + off.0;
    let img_y = (screen_h - branch_h) / 2.0 + off.1;
    menu.set_dynamic_at(reticle, "x", Value::Num(img_x));
    menu.set_dynamic_at(reticle, "y", Value::Num(img_y));
    let cross = if crosshair_visible { 1.0 } else { 0.0 };
    menu.set_dynamic_at(reticle, "visible", Value::Num(cross));
    let (user0, user1) = {
        let mut ev = menu.evaluator(env);
        (
            ev.trait_string(reticle, "user0"),
            ev.trait_string(reticle, "user1"),
        )
    };
    let chosen = if interact_focused && !user1.is_empty() {
        user1
    } else {
        user0
    };
    if chosen.is_empty() {
        return None;
    }
    menu.set_dynamic_at(reticle, "filename", Value::Text(chosen.clone()));
    Some(chosen)
}
