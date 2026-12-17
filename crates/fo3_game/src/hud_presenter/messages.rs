//! HUD コーナー通知 (Messages 分岐) の駆動。
//!
//! 親モジュール (`hud_presenter`) のファイル行数上限に伴う分割。
//! 通知の状態管理は [`crate::hud_message_state`]、表示可否の規則は
//! `crate::hud::hud_chrome_visible` が持ち、本モジュールは分岐への
//! 実体供給 (機構) のみを担う。提示器の `render` はアセット
//! (`self.loaded`) を借用し続けるため、メソッドではなく、必要な
//! フィールドだけを受け取る自由関数として置く。

use fo3_render::menu_tile::{EvalEnv, FontSet, TileMenu, Value};

use crate::hud_message_state::HudMessageDisplay;

use super::{MESSAGES_MARGIN_X, MESSAGES_MARGIN_Y};

/// Messages 分岐 (locus) へ分岐原点を供給し、通知実体を相対座標で
/// 積む。表示上限は分岐高さ / 行高から決める。
///
/// 分岐が隠れるフレーム (`notifications_visible` が false) では
/// 実体を全て隠す。取り込みと経過は render 冒頭で済んでおり、
/// 隠れている間も通知の寿命は進む (表示だけの問題として扱う)。
#[allow(clippy::too_many_arguments)]
pub(super) fn drive_messages(
    display: &mut HudMessageDisplay,
    text_instances: &[usize],
    bracket_instance: Option<usize>,
    icon_instance: Option<usize>,
    menu: &mut TileMenu,
    env: &EvalEnv,
    fonts: &FontSet,
    font7_size: f32,
    notifications_visible: bool,
) {
    let msg_branch_h = menu.tile_trait_num(env, "Messages", "height").unwrap_or(0.0);
    let line_pitch = if font7_size > 0.0 { font7_size } else { 1.0 };
    let capacity = ((msg_branch_h / line_pitch).floor() as usize).max(1);
    display.trim_to_newest(capacity);
    let shown_messages: &[crate::hud_message_state::ActiveHudMessage] =
        if notifications_visible {
            display.active()
        } else {
            &[]
        };
    menu.set_dynamic("Messages", "x", Value::Num(MESSAGES_MARGIN_X));
    menu.set_dynamic("Messages", "y", Value::Num(MESSAGES_MARGIN_Y));
    let fade = display.fade_secs;
    let mut max_alpha = 0.0f32;
    let mut y_acc = 0.0f32;
    for (i, &inst) in text_instances.iter().enumerate() {
        if let Some(msg) = shown_messages.get(i) {
            let alpha = msg.alpha(fade);
            max_alpha = max_alpha.max(alpha);
            let h = fonts
                .get(7)
                .map(|f| f.layout(&msg.text, 0.0).height)
                .unwrap_or(font7_size);
            menu.set_dynamic_at(inst, "string", Value::Text(msg.text.clone()));
            menu.set_dynamic_at(inst, "y", Value::Num(y_acc));
            menu.set_dynamic_at(inst, "alpha", Value::Num(alpha * 255.0));
            menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
            y_acc += h;
        } else {
            menu.set_dynamic_at(inst, "visible", Value::Num(0.0));
        }
    }
    if let Some(bracket) = bracket_instance {
        menu.set_dynamic_at(bracket, "alpha", Value::Num(max_alpha * 255.0));
        let bvis = if max_alpha > 0.0 { 1.0 } else { 0.0 };
        menu.set_dynamic_at(bracket, "visible", Value::Num(bvis));
    }
    if let Some(icon) = icon_instance {
        // アイコンは供給元のある最新の通知に追随する
        // (現行の生産者はアイコンを持たないため通常は出ない)。
        // 分岐が隠れるフレームでは shown_messages が空のため
        // アイコンも隠れる。
        let icon_msg = shown_messages.iter().rev().find(|m| m.icon.is_some());
        match icon_msg {
            Some(msg) => {
                let path = msg.icon.clone().expect("icon");
                menu.set_dynamic_at(icon, "filename", Value::Text(path));
                let ialpha = msg.alpha(fade) * 255.0;
                menu.set_dynamic_at(icon, "alpha", Value::Num(ialpha));
                menu.set_dynamic_at(icon, "visible", Value::Num(1.0));
            }
            None => {
                menu.set_dynamic_at(icon, "visible", Value::Num(0.0));
            }
        }
    }
}
