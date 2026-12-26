//! HUD 字幕 (Subtitles 分岐) のタイル駆動。
//!
//! template_justify_center_text の実体へ、アクティブな字幕文字列と
//! 絶対座標を供給する。Subtitles 分岐は locus でないため、分岐の
//! 画面位置 (下部中央) と行積みは提示器が合成する (配置のシーム
//! S-GUI-16 は hud_presenter 本体の doc 参照)。分岐が隠れる
//! フレーム (hud::hud_subtitles_visible が false) では呼び出し側が
//! 空列を渡し、実体は全て隠れる。字幕の状態自体は呼び出し側が
//! 保持する。

use fo3_render::menu_tile::{FontSet, TileMenu, Value};

/// 字幕実体を駆動する。`instances` は提示器が保持する実体 index 列、
/// `shown` はこのフレームに表示する字幕 (表示順)。
pub fn drive_subtitles(
    menu: &mut TileMenu,
    fonts: &FontSet,
    font7_size: f32,
    instances: &[usize],
    shown: &[String],
    sub_x: f32,
    sub_y: f32,
    sub_w: f32,
) {
    let mut y_acc = 0.0f32;
    for (i, &inst) in instances.iter().enumerate() {
        if let Some(text) = shown.get(i) {
            let h = fonts
                .get(7)
                .map(|f| f.layout(text, sub_w).height)
                .unwrap_or(font7_size);
            menu.set_dynamic_at(inst, "string", Value::Text(text.clone()));
            menu.set_dynamic_at(inst, "wrapwidth", Value::Num(sub_w));
            menu.set_dynamic_at(inst, "x", Value::Num(sub_x + sub_w / 2.0));
            menu.set_dynamic_at(inst, "y", Value::Num(sub_y + y_acc));
            menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
            y_acc += h;
        } else {
            menu.set_dynamic_at(inst, "visible", Value::Num(0.0));
        }
    }
}
