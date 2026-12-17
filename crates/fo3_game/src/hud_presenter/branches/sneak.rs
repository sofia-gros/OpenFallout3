//! HUD SneakMeter 分岐のタイル駆動。
//!
//! hudtemplates.xml の template_sneak_bracket を SneakMeter 分岐へ
//! 実体化し、分岐の静的子タイル sneak_nif へ状態を供給する。
//! ルートトレイト _SneakVisible / _SneakLevel は原典の駆動面
//! どおり毎フレーム供給する。分岐の画面位置は S-GUI-16 族の
//! シーム定数。
//!
//! sneak_nif の表示内容: 出荷 Meshes BSA に実在する
//! `meshes\interface\hud\stealthindicator01.nif` (検知レベルで
//! 変化する目のインジケータ) が正典の供給先で、タイル名
//! (sneak_nif) と 128x128 の箱、隣接分岐 BreathMeter の
//! AirTimer01.NIF と同型の機構であることから確定する。
//! 現行のタイル描画器はテキストタイルへの NIF 描画を持たない
//! (BreathMeter の nif タイルと同じ欠落) ため、本モジュールは
//! 分岐の実体化・配置・表示制御とルートトレイト駆動までを
//! 担い、sneak_nif の中身 (文字列供給 + NIF 描画) は
//! SEAMS.md S-HUD-1 (e) 残件として分離する (文字列ラベルで
//! 代用するモックは置かない)。

use fo3_engine::hud_state::HudSneak;
use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

/// SneakMeter 分岐の画面中央からの下方オフセット (S-GUI-16 族)。
const SNEAK_BELOW_CENTER: f32 = 36.0;

/// template_sneak_bracket の実体を生成する。
pub fn instantiate(menu: &mut TileMenu) -> Option<usize> {
    menu.instantiate("template_sneak_bracket", "SneakMeter")
        .first()
        .copied()
}

/// SneakMeter 分岐を 1 フレーム分駆動する。
pub fn drive_sneak(
    menu: &mut TileMenu,
    env: &EvalEnv,
    bracket: Option<usize>,
    sneak: &HudSneak,
    chrome_visible: bool,
    screen_w: f32,
    screen_h: f32,
) {
    // 原典の駆動面: ルートトレイトは毎フレーム供給される。
    menu.set_dynamic(
        "HUDMainMenu",
        "_SneakVisible",
        Value::Num(if sneak.sneaking { 1.0 } else { 0.0 }),
    );
    menu.set_dynamic("HUDMainMenu", "_SneakLevel", Value::Num(sneak.level));
    let show = chrome_visible && sneak.sneaking;
    let vis = if show { 1.0 } else { 0.0 };
    let branch_w = menu
        .tile_trait_num(env, "SneakMeter", "width")
        .unwrap_or(0.0);
    let branch_h = menu
        .tile_trait_num(env, "SneakMeter", "height")
        .unwrap_or(0.0);
    let origin = (
        (screen_w - branch_w) / 2.0,
        screen_h / 2.0 + SNEAK_BELOW_CENTER,
    );
    if let Some(b) = bracket {
        menu.set_dynamic_at(b, "x", Value::Num(origin.0));
        menu.set_dynamic_at(b, "y", Value::Num(origin.1));
        menu.set_dynamic_at(b, "visible", Value::Num(vis));
    }
    // sneak_nif は分岐の静的子タイル (非 locus のため絶対座標)。
    // 128x128 の箱を分岐の中央へ置く。中身の描画は残件 (冒頭参照)
    // のため、表示制御と配置だけを供給する。
    let nif_w = menu
        .tile_trait_num(env, "sneak_nif", "width")
        .unwrap_or(0.0);
    let nif_h = menu
        .tile_trait_num(env, "sneak_nif", "height")
        .unwrap_or(0.0);
    menu.set_dynamic(
        "sneak_nif",
        "x",
        Value::Num(origin.0 + (branch_w - nif_w) / 2.0),
    );
    menu.set_dynamic(
        "sneak_nif",
        "y",
        Value::Num(origin.1 + (branch_h - nif_h) / 2.0),
    );
    menu.set_dynamic("sneak_nif", "visible", Value::Num(vis));
}
