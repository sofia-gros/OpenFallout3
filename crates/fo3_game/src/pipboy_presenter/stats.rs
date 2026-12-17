//! Stats 面 (stats_menu.xml) の供給と描画。
//!
//! 供給規則の根拠は親モジュールの doc 参照。面の構成:
//! - 見出しカード (LVL / HP / AP / XP) は io() の user5..user8。
//! - Status 面: プレイヤー名と部位メーター 6 本 (割合供給)。
//!   サブモードは XML 既定の CND のまま (親 doc のシーム参照)。
//! - SPECIAL / Skills / Perks / General 面: stats_list_template の
//!   実体を各コンテナへ複製し、行の `string` (名前) と `user1`
//!   (数値。負数で非表示になるのがテンプレートの規則) を供給する。
//!   Perks は数値を持たないため user1 を供給せず既定の −1 で隠す。
//! - 説明面 (stats_display_rect) は SPECIAL / Skills の選択行に
//!   ついて AVIF の DESC / ICON を供給する。

use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pipboy::{PipBoyState, StatsTab};
use crate::tile_assets::{eval_env, TileAssets};

use super::feed::{ensure_instances, feed_list, PipBoyFeed};
use super::{empty_strings, PipBoyPresenter};

/// stats_menu.xml が参照する文字列キー (S-GUI-8 で空解決)。
const STRING_KEYS: &[&str] = &[
    "sStats",
    "sStatsLVLAbbrev",
    "sStatsHP",
    "sStatsAP",
    "sStatsXP",
    "sStatsCrippled",
    "sStatsEFFAbbrev",
    "sStatsCNDAbbrev",
    "sStatsRADAbbrev",
    "sStatsRadResist",
    "sStatsNoEffects",
    "sStatsStatus",
    "sStatsSpecial",
    "sStatsSkills",
    "sStatsPerks",
    "sStatsGeneral",
    "sPCMenuHintS",
    "sPCMenuHintA",
    "sPCMenuHintX",
];

/// 部位メーターのタイル名 (頭/胴/左腕/右腕/左脚/右脚の順。
/// limb_condition の AV 25..30 と同順)。
const LIMB_METERS: [&str; 6] = [
    "stats_player_head_pct_meter",
    "stats_player_torso_pct_meter",
    "stats_player_leftarm_pct_meter",
    "stats_player_rightarm_pct_meter",
    "stats_player_leftleg_pct_meter",
    "stats_player_rightleg_pct_meter",
];

impl PipBoyPresenter {
    pub(super) fn render_stats(
        &mut self,
        state: &PipBoyState,
        feed: &PipBoyFeed,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if !self
            .stats_slot
            .load(vfs, "menus/main/stats_menu.xml", empty_strings(STRING_KEYS))
        {
            return false;
        }
        let st = &state.stats;
        let tab = state.stats_tab;
        let tab_idx = tab as usize;

        // 面ごとの行データ (名前, 数値)。Perks / General の扱いは
        // モジュール doc 参照。
        let (container, names, numbers): (&str, Vec<String>, Option<Vec<f32>>) = match tab {
            StatsTab::Special => (
                "stats_special_container",
                st.special_names.to_vec(),
                Some(st.special.to_vec()),
            ),
            StatsTab::Skills => (
                "stats_skills_container",
                st.skill_names.to_vec(),
                Some(st.skills.to_vec()),
            ),
            StatsTab::Perks => ("stats_perks_container", st.perks.clone(), None),
            StatsTab::General => (
                "stats_general_container",
                st.derived_rows.iter().map(|(n, _)| n.clone()).collect(),
                Some(st.derived_rows.iter().map(|(_, v)| *v).collect()),
            ),
            StatsTab::Status => ("", Vec::new(), None),
        };
        let has_list = !container.is_empty();
        let selection = match tab {
            StatsTab::Special | StatsTab::Skills | StatsTab::Perks => Some(state.selection),
            _ => None,
        };

        let slot = &mut self.stats_slot;
        let assets = slot.loaded.as_mut().expect("loaded");
        // io(): 見出しカードの _Value 源 (user5..user8) と、
        // 部位の「crippled」文言 (user9) / EFF ボタン文言 (user10)。
        // user9 / user10 の実値は文字列テーブル側 (S-GUI-8)。
        assets.io.insert("user0".into(), Value::Num(tab_idx as f32));
        assets.io.insert(
            "user5".into(),
            Value::Text(format!("{:.0}/{:.0}", st.hp_current, st.hp_max)),
        );
        assets.io.insert(
            "user6".into(),
            Value::Text(format!("{:.0}/{:.0}", st.ap_current, st.ap_max)),
        );
        let xp_text = if st.xp_next_level > st.xp {
            format!("{:.0}/{:.0}", st.xp, st.xp_next_level)
        } else {
            format!("{:.0}", st.xp)
        };
        assets.io.insert("user7".into(), Value::Text(xp_text));
        assets
            .io
            .insert("user8".into(), Value::Text(format!("{}", st.level)));
        assets.io.insert("user9".into(), Value::Text(String::new()));
        assets.io.insert("user10".into(), Value::Text(String::new()));

        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);

        if has_list
            && !ensure_instances(
                menu,
                &mut slot.instances,
                "stats_list_template",
                container,
                names.len(),
            )
        {
            return false;
        }

        menu.clear_dynamics();
        // 現在タブ (コンテナの _enabled と末尾タブの選択が読む)。
        menu.set_dynamic("StatsMenu", "user0", Value::Num(tab_idx as f32));

        if tab == StatsTab::Status {
            menu.set_dynamic(
                "stats_player_name",
                "string",
                Value::Text(feed.player_name.clone()),
            );
            for (i, meter) in LIMB_METERS.iter().enumerate() {
                let frac = (st.limb_condition[i] / 100.0).clamp(0.0, 1.0);
                menu.set_dynamic(meter, "_Value", Value::Num(frac));
            }
        }

        if has_list {
            let instances = slot.instances.get(container).cloned().unwrap_or_default();
            let visible = menu
                .tile_trait_num(&env, container, "_number_of_visible_items")
                .unwrap_or(9.0);
            let layout = feed_list(
                menu,
                &env,
                fonts,
                container,
                "stats_list_template_item",
                &instances,
                &names,
                selection,
                0.0,
                visible,
                true,
            );
            if layout.is_none() {
                return false;
            }
            // 行の数値 (user1)。Perks は供給せず既定 −1 で隠す。
            if let Some(numbers) = &numbers {
                for (i, &root) in instances.iter().enumerate() {
                    if let Some(v) = numbers.get(i) {
                        menu.set_dynamic_at(root, "user1", Value::Num(*v));
                    }
                }
            }
            // 説明面: SPECIAL / Skills の選択行の AVIF DESC / ICON。
            if matches!(tab, StatsTab::Special | StatsTab::Skills) {
                if let Some(av) = &feed.selected_av {
                    menu.set_dynamic(
                        "stats_description",
                        "string",
                        Value::Text(av.description.clone()),
                    );
                    match &av.icon {
                        Some(path) => {
                            menu.set_dynamic(
                                "stats_icon",
                                "filename",
                                Value::Text(path.clone()),
                            );
                            menu.set_dynamic("stats_icon", "visible", Value::Num(1.0));
                        }
                        None => {
                            menu.set_dynamic("stats_icon", "visible", Value::Num(0.0));
                        }
                    }
                }
            }
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }
}
