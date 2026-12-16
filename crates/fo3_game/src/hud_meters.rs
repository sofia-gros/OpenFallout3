//! HUD の体力 / AP メーター実体 (HitPoints / ActionPoints 分岐)。
//!
//! 出荷 hudtemplates.xml の template_meter (タイル画像。幅が
//! 割合を表す) / template_meter_background / template_left_bracket
//! / template_right_bracket を分岐へ実体化し、VM の AV ストアから
//! 読んだ実値の割合でメーター幅を駆動する。供給値の出所は
//! `fo3_engine::hud_state::player_vitals`。
//!
//! 配置のシーム (S-GUI-16): 分岐の画面位置と帯の分岐内配置は
//! 原典ではコードが決める (XML の分岐 rect に x/y が無い)。
//! 本モジュールの定数として分離する。帯の幅の規則だけは
//! テンプレート自身のトレイト (_TotalWidth) が根拠になる。

use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

/// HitPoints / ActionPoints 分岐の画面端マージン (S-GUI-16)。
pub const METER_MARGIN_X: f32 = 24.0;
pub const METER_MARGIN_Y: f32 = 24.0;
/// メーター帯の分岐内下端余白 (S-GUI-16)。
const METER_BOTTOM_PAD: f32 = 12.0;

/// メーター 1 分岐分の実体 index 群。
pub struct MeterInstances {
    bracket: usize,
    background: usize,
    meter: usize,
}

/// メーター 1 分岐分の実体 (ブラケット / 背景帯 / メーター帯) を
/// テンプレートから生成する。分岐は locus でないため、実体の
/// 座標は提示器が絶対座標で供給する。
pub fn instantiate_meter(menu: &mut TileMenu, branch: &str, left: bool) -> Option<MeterInstances> {
    let bracket_tpl = if left {
        "template_left_bracket"
    } else {
        "template_right_bracket"
    };
    let bracket = menu.instantiate(bracket_tpl, branch).first().copied()?;
    let background = menu
        .instantiate("template_meter_background", branch)
        .first()
        .copied()?;
    let meter = menu.instantiate("template_meter", branch).first().copied()?;
    Some(MeterInstances {
        bracket,
        background,
        meter,
    })
}

/// メーター実体へ分岐原点と割合を供給する。
///
/// 帯の配置: 背景帯の x はテンプレート自身の trait (x=90) を
/// 分岐原点へ加えた位置、y は分岐の下端から帯高さと余白を
/// 引いた位置 (S-GUI-16 の合成)。メーター帯の幅は
/// template_meter の _TotalWidth x 割合。ブラケット画像
/// (512x256) は画面の下隅へアンカーする (分岐 rect は
/// グループ化のためのもので、原典でもアートは分岐をはみ出す)。
pub fn drive_meter(
    menu: &mut TileMenu,
    env: &EvalEnv,
    m: &MeterInstances,
    origin: (f32, f32),
    branch_w: f32,
    branch_h: f32,
    fraction: f32,
) {
    let (bg_x, bg_h, total_w, bracket_w, bracket_h) = {
        let mut ev = menu.evaluator(env);
        (
            ev.trait_num(m.background, "x"),
            ev.trait_num(m.background, "height"),
            ev.trait_num(m.meter, "_TotalWidth"),
            ev.trait_num(m.bracket, "width"),
            ev.trait_num(m.bracket, "height"),
        )
    };
    // テンプレートは visible 既定値を持たない (出れば描かれる定義)
    // ため、表示は提示器が毎フレーム明示する。隠す側は hide_meter。
    menu.set_dynamic_at(m.bracket, "visible", Value::Num(1.0));
    menu.set_dynamic_at(m.background, "visible", Value::Num(1.0));
    menu.set_dynamic_at(m.meter, "visible", Value::Num(1.0));
    let band_y = origin.1 + branch_h - bg_h - METER_BOTTOM_PAD;
    // ブラケット: HP は左下隅、AP は右下隅へ (分岐原点の x で判別)。
    let bracket_x = if origin.0 < branch_w {
        origin.0 - METER_MARGIN_X
    } else {
        origin.0 + branch_w + METER_MARGIN_X - bracket_w
    };
    let bracket_y = origin.1 + branch_h + METER_MARGIN_Y - bracket_h;
    menu.set_dynamic_at(m.bracket, "x", Value::Num(bracket_x));
    menu.set_dynamic_at(m.bracket, "y", Value::Num(bracket_y));
    menu.set_dynamic_at(m.background, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(m.background, "y", Value::Num(band_y));
    menu.set_dynamic_at(m.background, "width", Value::Num(total_w));
    menu.set_dynamic_at(m.meter, "x", Value::Num(origin.0 + bg_x));
    menu.set_dynamic_at(m.meter, "y", Value::Num(band_y));
    menu.set_dynamic_at(m.meter, "width", Value::Num(total_w * fraction));
}

/// メーター 1 分岐分を隠す。表示可否の規則は
/// `crate::hud::hud_chrome_visible` が決め、本関数は機構のみ。
/// テンプレートに visible 既定が無いため、駆動を止めるだけでは
/// 既定位置に描かれてしまう —— 明示的に visible=0 を供給する。
pub fn hide_meter(menu: &mut TileMenu, m: &MeterInstances) {
    menu.set_dynamic_at(m.bracket, "visible", Value::Num(0.0));
    menu.set_dynamic_at(m.background, "visible", Value::Num(0.0));
    menu.set_dynamic_at(m.meter, "visible", Value::Num(0.0));
}
