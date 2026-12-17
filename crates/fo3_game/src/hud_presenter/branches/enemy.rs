//! HUD EnemyHealth 分岐のタイル駆動。
//!
//! hudtemplates.xml の template_enemy_health_bracket /
//! template_meter_background / template_meter と
//! template_justify_center_text (対象名) を EnemyHealth 分岐へ
//! 実体化し、中核の体力割合 (`fo3_engine::hud_state::HudEnemyHealth`)
//! で帯幅を駆動する。帯の合成は hud_meters と同じ (背景 x は
//! テンプレートの trait、幅は template_meter の _TotalWidth ×
//! 割合)。分岐の画面位置は S-GUI-16 族のシーム定数。

use fo3_engine::hud_state::HudEnemyHealth;
use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

use super::trait_num;

/// EnemyHealth 分岐の下端マージン (S-GUI-16 族)。
const ENEMY_BOTTOM_MARGIN: f32 = 64.0;
/// メーター帯の分岐内下端余白 (hud_meters と同じ合成)。
const BAND_BOTTOM_PAD: f32 = 12.0;

/// EnemyHealth 分岐の実体群。
pub struct EnemyInstances {
    bracket: usize,
    background: usize,
    meter: usize,
    name_text: usize,
}

/// 実体群を生成する (全て揃った場合のみ Some)。
pub fn instantiate(menu: &mut TileMenu) -> Option<EnemyInstances> {
    let bracket = menu
        .instantiate("template_enemy_health_bracket", "EnemyHealth")
        .first()
        .copied()?;
    let background = menu
        .instantiate("template_meter_background", "EnemyHealth")
        .first()
        .copied()?;
    let meter = menu
        .instantiate("template_meter", "EnemyHealth")
        .first()
        .copied()?;
    let name_text = menu
        .instantiate("template_justify_center_text", "EnemyHealth")
        .first()
        .copied()?;
    Some(EnemyInstances {
        bracket,
        background,
        meter,
        name_text,
    })
}

/// EnemyHealth 分岐を 1 フレーム分駆動する。
pub fn drive_enemy(
    menu: &mut TileMenu,
    env: &EvalEnv,
    e: &EnemyInstances,
    enemy: Option<&HudEnemyHealth>,
    chrome_visible: bool,
    screen_w: f32,
    screen_h: f32,
) {
    let show = chrome_visible && enemy.is_some();
    let vis = if show { 1.0 } else { 0.0 };
    for idx in [e.bracket, e.background, e.meter, e.name_text] {
        menu.set_dynamic_at(idx, "visible", Value::Num(vis));
    }
    if !show {
        return;
    }
    let enemy = enemy.expect("shown");
    let branch_w = menu
        .tile_trait_num(env, "EnemyHealth", "width")
        .unwrap_or(0.0);
    let branch_h = menu
        .tile_trait_num(env, "EnemyHealth", "height")
        .unwrap_or(0.0);
    let origin = (
        (screen_w - branch_w) / 2.0,
        screen_h - branch_h - ENEMY_BOTTOM_MARGIN,
    );
    // ブラケット: テンプレート自身の (x, y) を分岐原点へ合成。
    let bx = trait_num(menu, env, e.bracket, "x");
    let by = trait_num(menu, env, e.bracket, "y");
    menu.set_dynamic_at(e.bracket, "x", Value::Num(origin.0 + bx));
    menu.set_dynamic_at(e.bracket, "y", Value::Num(origin.1 + by));
    // 帯: 背景 x はテンプレートの trait、y は分岐下端基準、
    // 幅は _TotalWidth × 割合。
    let bg_x = trait_num(menu, env, e.background, "x");
    let bg_h = trait_num(menu, env, e.background, "height");
    let total_w = trait_num(menu, env, e.meter, "_TotalWidth");
    let band_y = origin.1 + branch_h - bg_h - BAND_BOTTOM_PAD;
    menu.set_dynamic_at(e.background, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(e.background, "y", Value::Num(band_y));
    menu.set_dynamic_at(e.background, "width", Value::Num(total_w));
    menu.set_dynamic_at(e.meter, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(e.meter, "y", Value::Num(band_y));
    menu.set_dynamic_at(e.meter, "width", Value::Num(total_w * enemy.fraction));
    // 名前: 分岐中央・上端 (justify=center のテキスト実体)。
    menu.set_dynamic_at(e.name_text, "string", Value::Text(enemy.name.clone()));
    menu.set_dynamic_at(e.name_text, "x", Value::Num(origin.0 + branch_w / 2.0));
    menu.set_dynamic_at(e.name_text, "y", Value::Num(origin.1));
}
