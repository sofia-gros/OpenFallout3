//! HUD 分岐 (Compass / Info / EnemyHealth / SneakMeter) のタイル駆動。
//!
//! S-HUD-1 (b)(d)(e)(m) の提示側。状態の出所は中核の
//! `fo3_engine::hud_state` (branches サブモジュール) で、本モジュール
//! 群は出荷テンプレートの実体化とトレイト供給だけを持つ:
//!
//! - Compass (本ファイル): hudtemplates.xml の
//!   template_compass_window / template_compass_icon_group /
//!   template_compass_npc_icon_group / template_compass_icon_marker /
//!   compass_npc_icon を HitPoints 分岐へ実体化する。アイコンの
//!   `_Heading` は CompassIcon.xml の契約どおりコンパスピクセル
//!   (帯テクスチャ実測 1024px = 360°、北が左端・時計回りに増加)
//!   で供給し、可視窓 (345px) の外は原典の clips と等価に提示側で
//!   隠す。帯そのもののスクロールはタイル描画器にテクスチャ
//!   オフセットが無く、原典ではインターフェースのシーン側機構が
//!   担う — SEAMS.md S-HUD-1 (m) 残件として分離する。
//! - Info (本ファイル): hud_main_menu.xml の静的タイル
//!   justify_center_hotrect (prefabs/text_box.xml の実体) へ
//!   `string` / `_PCButtonText` / `_x` / `_y` を供給する。本文は
//!   中核が GMST 動詞で合成し、キー名は殻の入力管理の逆引きが
//!   供給する。
//! - EnemyHealth: `enemy` サブモジュール。
//! - SneakMeter: `sneak` サブモジュール。
//!
//! 配置のシーム (S-GUI-16 と同族): 分岐の画面位置は原典では
//! コードが決める (XML の分岐 rect に x/y が無い)。各駆動関数の
//! 定数として分離する。Compass だけは HitPoints 分岐の原点
//! (メーターと同一) + テンプレート自身の (x=20, y=65) で合成する。

mod enemy;
mod sneak;

use fo3_engine::hud_state::{CompassMark, CompassMarkKind, HudCompass, HudEnemyHealth, HudInfoPrompt, HudSneak};
use fo3_render::menu_tile::{EvalEnv, TileMenu, Value};

use crate::hud_meters::{METER_MARGIN_X, METER_MARGIN_Y};

/// Info プロンプトのアンカー (_y) の画面下端からの距離 (S-GUI-16 族)。
const INFO_ANCHOR_FROM_BOTTOM: f32 = 150.0;

/// 分岐実体の index 群 (提示器が保持する)。
#[derive(Default)]
pub struct BranchInstances {
    /// template_compass_window の実体 (image)。
    compass_window: Option<usize>,
    /// template_compass_icon_group の実体 (rect、視覚なし)。
    compass_icon_group: Option<usize>,
    /// template_compass_npc_icon_group の実体 (rect、視覚なし)。
    compass_npc_group: Option<usize>,
    /// template_compass_icon_marker の実体プール。
    marker_icons: Vec<usize>,
    /// compass_npc_icon の実体プール。
    npc_icons: Vec<usize>,
    /// EnemyHealth の実体群。
    enemy: Option<enemy::EnemyInstances>,
    /// template_sneak_bracket の実体 (image)。
    sneak_bracket: Option<usize>,
}

/// 1 タイルのトレイトを読む (実体のテンプレート値の取得用)。
/// 子モジュール (enemy) と共用する。
fn trait_num(menu: &mut TileMenu, env: &EvalEnv, idx: usize, name: &str) -> f32 {
    let mut ev = menu.evaluator(env);
    ev.trait_num(idx, name)
}

/// 不足分の実体を生成する (不足分だけ複製する既存方針)。
pub fn ensure_instances(menu: &mut TileMenu, inst: &mut BranchInstances) {
    if inst.compass_window.is_none() {
        inst.compass_window = menu
            .instantiate("template_compass_window", "HitPoints")
            .first()
            .copied();
    }
    if inst.compass_icon_group.is_none() {
        inst.compass_icon_group = menu
            .instantiate("template_compass_icon_group", "HitPoints")
            .first()
            .copied();
    }
    if inst.compass_npc_group.is_none() {
        inst.compass_npc_group = menu
            .instantiate("template_compass_npc_icon_group", "HitPoints")
            .first()
            .copied();
    }
    if inst.enemy.is_none() {
        inst.enemy = enemy::instantiate(menu);
    }
    if inst.sneak_bracket.is_none() {
        inst.sneak_bracket = sneak::instantiate(menu);
    }
}

/// アイコンプールを必要数まで伸ばす。
fn grow_pool(menu: &mut TileMenu, pool: &mut Vec<usize>, template: &str, want: usize) {
    while pool.len() < want {
        let roots = menu.instantiate(template, "HitPoints");
        if roots.is_empty() {
            break;
        }
        pool.extend(roots);
    }
}

/// 全分岐を 1 フレーム分駆動する。表示可否は呼び出し側が正典
/// ルール (hud::hud_chrome_visible) で決めて渡す。
#[allow(clippy::too_many_arguments)]
pub fn drive_branches(
    menu: &mut TileMenu,
    env: &EvalEnv,
    inst: &mut BranchInstances,
    compass: &HudCompass,
    info: Option<&HudInfoPrompt>,
    enemy_health: Option<&HudEnemyHealth>,
    sneak_state: &HudSneak,
    activate_key_label: &str,
    chrome_visible: bool,
    screen_w: f32,
    screen_h: f32,
) {
    drive_compass(menu, env, inst, compass, chrome_visible, screen_h);
    drive_info(menu, info, activate_key_label, chrome_visible, screen_w, screen_h);
    if let Some(e) = &inst.enemy {
        enemy::drive_enemy(menu, env, e, enemy_health, chrome_visible, screen_w, screen_h);
    }
    sneak::drive_sneak(
        menu,
        env,
        inst.sneak_bracket,
        sneak_state,
        chrome_visible,
        screen_w,
        screen_h,
    );
}

/// Compass 分岐: 帯窓とアイコン群。
///
/// HitPoints 分岐は locus でないため、実体の座標は提示器が絶対
/// 座標で供給する (hud_meters と同じ)。窓の位置は分岐原点
/// (メーターと同一の左下原点) + テンプレート自身の (x, y)。
/// アイコンは原典では locus なアイコングループの子として
/// グループ原点 + _Heading で置かれるが、現行の TileMenu は
/// 実体への実体化 (名前解決がテンプレート側を指す) ができない
/// ため、アイコンの x は「窓の絶対 x + _Heading」を合成して
/// 供給する (_Heading 自体は正典値のまま保持する。SEAMS.md
/// S-HUD-1 (m) 残件)。
fn drive_compass(
    menu: &mut TileMenu,
    env: &EvalEnv,
    inst: &mut BranchInstances,
    compass: &HudCompass,
    chrome_visible: bool,
    screen_h: f32,
) {
    let markers: Vec<&CompassMark> = compass
        .marks
        .iter()
        .filter(|m| m.kind == CompassMarkKind::MapMarker)
        .collect();
    let npcs: Vec<&CompassMark> = compass
        .marks
        .iter()
        .filter(|m| m.kind == CompassMarkKind::Npc)
        .collect();
    grow_pool(menu, &mut inst.marker_icons, "template_compass_icon_marker", markers.len());
    grow_pool(menu, &mut inst.npc_icons, "compass_npc_icon", npcs.len());

    let branch_h = menu
        .tile_trait_num(env, "HitPoints", "height")
        .unwrap_or(0.0);
    let origin = (METER_MARGIN_X, screen_h - branch_h - METER_MARGIN_Y);

    // 窓: テンプレート自身の (x, y) を分岐原点へ合成する。
    let (win_x, win_y, win_w) = match inst.compass_window {
        Some(w) => {
            let tx = trait_num(menu, env, w, "x");
            let ty = trait_num(menu, env, w, "y");
            let tw = trait_num(menu, env, w, "width");
            let ax = origin.0 + tx;
            let ay = origin.1 + ty;
            menu.set_dynamic_at(w, "x", Value::Num(ax));
            menu.set_dynamic_at(w, "y", Value::Num(ay));
            menu.set_dynamic_at(
                w,
                "visible",
                Value::Num(if chrome_visible { 1.0 } else { 0.0 }),
            );
            (ax, ay, tw)
        }
        None => (0.0, 0.0, 0.0),
    };
    // アイコングループ (視覚なし、原典の構造どおり実体化する)。
    for group in [inst.compass_icon_group, inst.compass_npc_group] {
        if let Some(g) = group {
            let gy = trait_num(menu, env, g, "y");
            menu.set_dynamic_at(g, "x", Value::Num(win_x));
            menu.set_dynamic_at(g, "y", Value::Num(win_y + gy));
            menu.set_dynamic_at(
                g,
                "visible",
                Value::Num(if chrome_visible { 1.0 } else { 0.0 }),
            );
        }
    }
    // アイコンの y 合成: グループ y + アイコン自身のテンプレート y
    // (マーカー系 5 + 5、NPC ティック 5 + -10)。
    let group_y = |menu: &mut TileMenu, g: Option<usize>| {
        g.map(|g| trait_num(menu, env, g, "y")).unwrap_or(0.0)
    };
    let marker_y = group_y(menu, inst.compass_icon_group)
        + inst
            .marker_icons
            .first()
            .map(|&i| trait_num(menu, env, i, "y"))
            .unwrap_or(0.0);
    let npc_y = group_y(menu, inst.compass_npc_group)
        + inst
            .npc_icons
            .first()
            .map(|&i| trait_num(menu, env, i, "y"))
            .unwrap_or(0.0);
    // 窓の可視範囲 (アイコン幅の一部が見える範囲) の外は原典の
    // clips と等価に隠す。
    let mut drive_icons = |menu: &mut TileMenu, pool: &[usize], marks: &[&CompassMark], ty: f32| {
        for (i, &icon) in pool.iter().enumerate() {
            match marks.get(i) {
                Some(mark) if chrome_visible => {
                    let rel = mark.heading_px;
                    let icon_w = trait_num(menu, env, icon, "width");
                    let in_window = rel > -icon_w && rel < win_w;
                    menu.set_dynamic_at(icon, "_Heading", Value::Num(rel));
                    menu.set_dynamic_at(icon, "_Distance", Value::Num(mark.distance));
                    menu.set_dynamic_at(icon, "x", Value::Num(win_x + rel));
                    menu.set_dynamic_at(icon, "y", Value::Num(win_y + ty));
                    menu.set_dynamic_at(
                        icon,
                        "visible",
                        Value::Num(if in_window { 1.0 } else { 0.0 }),
                    );
                }
                _ => {
                    menu.set_dynamic_at(icon, "visible", Value::Num(0.0));
                }
            }
        }
    };
    let marker_icons = std::mem::take(&mut inst.marker_icons);
    drive_icons(menu, &marker_icons, &markers, marker_y);
    inst.marker_icons = marker_icons;
    let npc_icons = std::mem::take(&mut inst.npc_icons);
    drive_icons(menu, &npc_icons, &npcs, npc_y);
    inst.npc_icons = npc_icons;
}

/// Info 分岐: 静的 hotrect への供給。
fn drive_info(
    menu: &mut TileMenu,
    info: Option<&HudInfoPrompt>,
    activate_key_label: &str,
    chrome_visible: bool,
    screen_w: f32,
    screen_h: f32,
) {
    let show = chrome_visible && info.is_some();
    if let Some(info) = info {
        menu.set_dynamic(
            "justify_center_hotrect",
            "string",
            Value::Text(info.label.clone()),
        );
        menu.set_dynamic(
            "justify_center_hotrect",
            "_PCButtonText",
            Value::Text(activate_key_label.to_string()),
        );
        menu.set_dynamic(
            "justify_center_hotrect",
            "systemcolor",
            Value::Text(
                if info.is_locked {
                    "hudalt"
                } else {
                    "hudmain"
                }
                .to_string(),
            ),
        );
    }
    // text_box のアンカー契約: _x は中心 (justify=center で幅の
    // 半分だけ左へ寄る)、_y は上端。
    menu.set_dynamic("justify_center_hotrect", "_x", Value::Num(screen_w / 2.0));
    menu.set_dynamic(
        "justify_center_hotrect",
        "_y",
        Value::Num(screen_h - INFO_ANCHOR_FROM_BOTTOM),
    );
    menu.set_dynamic(
        "justify_center_hotrect",
        "visible",
        Value::Num(if show { 1.0 } else { 0.0 }),
    );
}
