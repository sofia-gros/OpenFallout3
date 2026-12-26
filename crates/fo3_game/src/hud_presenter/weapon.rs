//! HUD の装備武器・残弾・耐久度 (CND) タイル駆動 (`ActionPoints` 分岐)。
//!
//! 参照元: `menus/main/hud_main_menu.xml` (`ActionPoints` 分岐),
//! `menus/prefabs/hudtemplates.xml` (`template_justify_right_text`,
//! `template_justify_left_text`, `template_meter_background`, `template_meter`)。

use fo3_engine::hud_state::HudWeaponStatus;
use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

/// CND バーの横幅 (右寄せ残弾表示と並べるため `ActionPoints` 内に収める)。
const CND_BAR_WIDTH: f32 = 140.0;
/// CND 行の分岐下端からのオフセット (AP バーの上側)。
const CND_BOTTOM_OFFSET: f32 = 46.0;
/// CND ラベルとバーの水平間隔。
const CND_LABEL_OFFSET_X: f32 = 42.0;
/// 残弾テキストの分岐右端からの余白。
const AMMO_RIGHT_PAD: f32 = 12.0;

/// 武器 HUD 用の実体 index 群。
pub struct WeaponHudInstances {
    ammo_text: usize,
    cnd_label: usize,
    cnd_bg: usize,
    cnd_meter: usize,
}

/// 出荷テンプレートから武器 HUD 実体を `ActionPoints` 分岐へ生成する。
pub fn instantiate(menu: &mut TileMenu) -> Option<WeaponHudInstances> {
    let ammo_text = menu
        .instantiate("template_justify_right_text", "ActionPoints")
        .first()
        .copied()?;
    let cnd_label = menu
        .instantiate("template_justify_left_text", "ActionPoints")
        .first()
        .copied()?;
    let cnd_bg = menu
        .instantiate("template_meter_background", "ActionPoints")
        .first()
        .copied()?;
    let cnd_meter = menu
        .instantiate("template_meter", "ActionPoints")
        .first()
        .copied()?;
    Some(WeaponHudInstances {
        ammo_text,
        cnd_label,
        cnd_bg,
        cnd_meter,
    })
}

/// 武器 HUD 実体群を 1 フレーム分駆動する。
/// 抜刀中かつ `visible == true` のときのみ表示し、非表示時は全実体を `visible = 0` にする。
#[allow(clippy::too_many_arguments)]
pub fn drive_weapon_hud(
    menu: &mut TileMenu,
    env: &EvalEnv,
    inst: &WeaponHudInstances,
    origin: (f32, f32),
    branch_w: f32,
    branch_h: f32,
    status: Option<&HudWeaponStatus>,
    visible: bool,
) {
    let Some(status) = status.filter(|s| visible && s.weapon_drawn) else {
        for idx in [inst.ammo_text, inst.cnd_label, inst.cnd_bg, inst.cnd_meter] {
            menu.set_dynamic_at(idx, "visible", Value::Num(0.0));
        }
        return;
    };

    let (bg_x, bg_h) = {
        let mut ev = menu.evaluator(env);
        (
            ev.trait_num(inst.cnd_bg, "x"),
            ev.trait_num(inst.cnd_bg, "height"),
        )
    };
    let cnd_y = origin.1 + branch_h - bg_h - CND_BOTTOM_OFFSET;
    let cond = status.condition.clamp(0.0, 1.0);

    menu.set_dynamic_at(inst.cnd_label, "visible", Value::Num(1.0));
    menu.set_dynamic_at(inst.cnd_label, "alpha", Value::Num(255.0));
    menu.set_dynamic_at(inst.cnd_label, "string", Value::Text("CND".to_string()));
    menu.set_dynamic_at(inst.cnd_label, "x", Value::Num(origin.0 + bg_x - CND_LABEL_OFFSET_X));
    menu.set_dynamic_at(inst.cnd_label, "y", Value::Num(cnd_y));

    menu.set_dynamic_at(inst.cnd_bg, "visible", Value::Num(1.0));
    menu.set_dynamic_at(inst.cnd_bg, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(inst.cnd_bg, "y", Value::Num(cnd_y));
    menu.set_dynamic_at(inst.cnd_bg, "width", Value::Num(CND_BAR_WIDTH));

    menu.set_dynamic_at(inst.cnd_meter, "visible", Value::Num(1.0));
    menu.set_dynamic_at(inst.cnd_meter, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(inst.cnd_meter, "y", Value::Num(cnd_y));
    menu.set_dynamic_at(inst.cnd_meter, "width", Value::Num(CND_BAR_WIDTH * cond));

    if let Some((loaded, reserve)) = status.ammo {
        menu.set_dynamic_at(inst.ammo_text, "visible", Value::Num(1.0));
        menu.set_dynamic_at(inst.ammo_text, "alpha", Value::Num(255.0));
        menu.set_dynamic_at(inst.ammo_text, "string", Value::Text(format!("{loaded}/{reserve}")));
        menu.set_dynamic_at(inst.ammo_text, "x", Value::Num(origin.0 + branch_w - AMMO_RIGHT_PAD));
        menu.set_dynamic_at(inst.ammo_text, "y", Value::Num(cnd_y - 4.0));
    } else {
        menu.set_dynamic_at(inst.ammo_text, "visible", Value::Num(0.0));
    }
}
