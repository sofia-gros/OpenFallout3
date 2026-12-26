//! HUD 実体の確保 (テンプレート実体化)。
//!
//! 親モジュール (`hud_presenter`) のファイル行数上限に伴う分割。
//! 各分岐の実体は不足分だけ複製する (既存方針)。提示器の
//! `render` はアセット (`self.loaded`) を借用し続けるため、
//! メソッドではなく、必要なフィールドだけを受け取る自由関数
//! として置く (messages サブモジュールと同じ方針)。
//! レティクルと字幕の実体化に失敗した場合は false を返し、
//! 呼び出し側はそのフレームの描画を諦める (従来の失敗時挙動)。

use fo3_render::menu_tile::TileMenu;

use super::branches::BranchInstances;
use crate::hud_meters::{instantiate_meter, MeterInstances};

/// 不足分の実体を生成する。`subtitle_count` / `message_count` は
/// 今フレーム必要な字幕数 / 通知数。
#[allow(clippy::too_many_arguments)]
pub(super) fn ensure_instances(
    menu: &mut TileMenu,
    reticle_instance: &mut Option<usize>,
    subtitle_instances: &mut Vec<usize>,
    message_bracket_instance: &mut Option<usize>,
    message_icon_instance: &mut Option<usize>,
    message_text_instances: &mut Vec<usize>,
    hp_instances: &mut Option<MeterInstances>,
    ap_instances: &mut Option<MeterInstances>,
    weapon_hud: &mut Option<super::weapon::WeaponHudInstances>,
    branches_inst: &mut BranchInstances,
    subtitle_count: usize,
    message_count: usize,
) -> bool {
    if reticle_instance.is_none() {
        let roots = menu.instantiate("template_reticle_center", "ReticleCenter");
        let Some(&root) = roots.first() else {
            return false;
        };
        *reticle_instance = Some(root);
    }
    while subtitle_instances.len() < subtitle_count {
        let roots = menu.instantiate("template_justify_center_text", "Subtitles");
        if roots.is_empty() {
            return false;
        }
        subtitle_instances.extend(roots);
    }
    if message_bracket_instance.is_none() {
        let roots = menu.instantiate("template_message_bracket", "Messages");
        *message_bracket_instance = roots.first().copied();
    }
    if message_icon_instance.is_none() {
        let roots = menu.instantiate("template_message_icon", "Messages");
        *message_icon_instance = roots.first().copied();
    }
    while message_text_instances.len() < message_count {
        let roots = menu.instantiate("template_justify_left_text", "Messages");
        if roots.is_empty() {
            break;
        }
        message_text_instances.extend(roots);
    }
    if hp_instances.is_none() {
        *hp_instances = instantiate_meter(menu, "HitPoints", true);
    }
    if ap_instances.is_none() {
        *ap_instances = instantiate_meter(menu, "ActionPoints", false);
    }
    if weapon_hud.is_none() {
        *weapon_hud = super::weapon::instantiate(menu);
    }
    super::branches::ensure_instances(menu, branches_inst);
    true
}
