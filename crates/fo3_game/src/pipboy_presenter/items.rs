//! Items 面 (inventory_menu.xml) の供給と描画。
//!
//! 供給規則の根拠は親モジュールの doc 参照。面の構成:
//! - 見出しカード (WG / HP / DR / Caps) は各カードの `_Value` を
//!   コード供給する (card_info.xml の規則)。DR は装備中防具の
//!   レーティング合計 (feed 側で算出)。
//! - 一覧は IM_InventoryListTemplate の実体へ表示名 (個数つき) を
//!   供給し、装備中行は IM_Template_ItemMarker を点灯させる。
//!   装備可否マーカー (IM_EquipItemMarker) は io() の
//!   _EquippableItem が駆動する (選択行が使用/装備できる種別
//!   = 武器 / 防具 / 消耗品のとき真)。
//! - 選択アイテムの情報面 (item_stats_display.xml) は種別ごとに
//!   カードを開く: 重量と価値は全種別、DAM は武器、DR は防具、
//!   弾薬名は弾薬を使う武器。CND と効果文は親 doc のシーム参照。
//! - タブラインはカテゴリ 5 件 (モデルのタブ順)。

use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pipboy::{ItemCategory, PipBoyState};
use crate::tile_assets::{eval_env, TileAssets};

use super::feed::{
    child_tile, ensure_instances, feed_list, feed_tabline, fmt_value, item_display_name,
    PipBoyFeed,
};
use super::{empty_strings, PipBoyPresenter};

/// inventory_menu.xml と item_stats_display.xml が参照する
/// 文字列キー (S-GUI-8 で空解決)。
const STRING_KEYS: &[&str] = &[
    "sInventoryItems",
    "sInventoryWeight",
    "sHitPointsShort",
    "sInventoryDamageResistance",
    "sInventoryCaps",
    "sInventoryEquip",
    "sInventoryDrop",
    "sInventoryRepair",
    "sInventoryHotKey",
    "sCancel",
    "sInventoryDamage",
    "sInventoryWeightUpper",
    "sInventoryValue",
    "sInventoryCondition",
    "sInventoryEffects",
    "sPCMenuHintR",
    "sPCMenuHintE",
];

/// カテゴリタブのラベル (モデルのタブ順。文字列は親 doc 参照)。
const TAB_LABELS: [&str; 5] = ["Weapons", "Apparel", "Aid", "Misc", "Ammo"];

impl PipBoyPresenter {
    pub(super) fn render_items(
        &mut self,
        state: &PipBoyState,
        feed: &PipBoyFeed,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if !self.items_slot.load(
            vfs,
            "menus/main/inventory_menu.xml",
            empty_strings(STRING_KEYS),
        ) {
            return false;
        }
        let st = &state.stats;
        // 現在カテゴリの行と選択行。
        let rows: Vec<&crate::pipboy::PipItemRow> = state
            .item_rows
            .iter()
            .filter(|r| r.category == state.items_tab)
            .collect();
        let names: Vec<String> = rows
            .iter()
            .map(|r| item_display_name(&r.name, r.count))
            .collect();
        let selected = rows.get(state.selection);
        let equippable = matches!(
            selected.map(|r| r.category),
            Some(ItemCategory::Weapons | ItemCategory::Apparel | ItemCategory::Aid)
        );

        let slot = &mut self.items_slot;
        let assets = slot.loaded.as_mut().expect("loaded");
        assets.io.insert(
            "_EquippableItem".into(),
            Value::Num(if equippable { 1.0 } else { 0.0 }),
        );
        assets.io.insert("_KeyringOpen".into(), Value::Num(0.0));
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(
            fonts,
            strings,
            palette,
            io,
            super::PIPBOY_LOGICAL_W,
            super::PIPBOY_LOGICAL_H,
        );

        if !ensure_instances(
            menu,
            &mut slot.instances,
            "IM_InventoryListTemplate",
            "IM_InventoryList",
            names.len(),
        ) {
            return false;
        }
        while slot.tab_instances.len() < TAB_LABELS.len() {
            let roots = menu.instantiate("TabButtonTemplate", "IM_Tabline");
            if roots.is_empty() {
                return false;
            }
            slot.tab_instances.extend(roots);
        }

        menu.clear_dynamics();
        // 見出しカード。
        menu.set_dynamic(
            "IM_Headline_PlayerWGInfo",
            "_Value",
            Value::Text(format!(
                "{}/{}",
                fmt_value(st.carry_current),
                fmt_value(st.carry_max)
            )),
        );
        menu.set_dynamic(
            "IM_Headline_PlayerHPInfo",
            "_Value",
            Value::Text(format!("{:.0}/{:.0}", st.hp_current, st.hp_max)),
        );
        menu.set_dynamic(
            "IM_Headline_PlayerDRInfo",
            "_Value",
            Value::Text(fmt_value(feed.dr)),
        );
        menu.set_dynamic(
            "IM_Headline_PlayerCapsInfo",
            "_Value",
            Value::Text(format!("{}", st.caps)),
        );

        // 一覧。
        let instances = slot
            .instances
            .get("IM_InventoryList")
            .cloned()
            .unwrap_or_default();
        let layout = feed_list(
            menu,
            &env,
            fonts,
            "IM_InventoryList",
            "IM_InventoryListTemplateRect",
            &instances,
            &names,
            Some(state.selection),
            300.0,
            0.0,
            false,
        );
        if layout.is_none() {
            return false;
        }
        // 装備中マーカー (行実体の子タイルを個別に供給)。
        for (i, &root) in instances.iter().enumerate() {
            let Some(row) = rows.get(i) else { break };
            if feed.equipped.contains(&row.form_id) {
                if let Some(marker) =
                    child_tile(menu, &env, root, "IM_Template_ItemMarker")
                {
                    menu.set_dynamic_at(marker, "visible", Value::Num(1.0));
                }
            }
        }

        // 選択アイテムのアイコンと情報面。
        if let Some(row) = selected {
            if let Some(icon) = &feed.selected_item.icon {
                menu.set_dynamic("IM_ItemIcon", "filename", Value::Text(icon.clone()));
                menu.set_dynamic("IM_ItemIcon", "visible", Value::Num(1.0));
            }
            menu.set_dynamic("WeightInfo", "visible", Value::Num(1.0));
            menu.set_dynamic(
                "WeightInfo",
                "_Value",
                Value::Text(fmt_value(row.weight_each)),
            );
            menu.set_dynamic("ValueInfo", "visible", Value::Num(1.0));
            menu.set_dynamic(
                "ValueInfo",
                "_Value",
                Value::Text(format!("{}", row.value_each)),
            );
            if let Some(dmg) = feed.selected_item.damage {
                menu.set_dynamic("DPSInfo", "visible", Value::Num(1.0));
                menu.set_dynamic("DPSInfo", "_Value", Value::Text(format!("{dmg}")));
            }
            if let Some(dr) = feed.selected_item.armor_dr {
                menu.set_dynamic("DamageResistInfo", "visible", Value::Num(1.0));
                menu.set_dynamic(
                    "DamageResistInfo",
                    "_Value",
                    Value::Text(fmt_value(dr)),
                );
            }
            if let Some(ammo) = &feed.selected_item.ammo_name {
                menu.set_dynamic("AmmoInfo", "visible", Value::Num(1.0));
                menu.set_dynamic("AmmoInfo", "_Title", Value::Text(ammo.clone()));
            }
            if let Some(cond) = feed.selected_item.condition {
                menu.set_dynamic("ConditionInfo", "visible", Value::Num(1.0));
                menu.set_dynamic("ConditionInfo", "user5", Value::Num(cond.clamp(0.0, 1.0)));
            }
        }
        menu.set_dynamic(
            "IM_RepairButton",
            "target",
            Value::Num(if feed.selected_item.can_repair {
                1.0
            } else {
                0.0
            }),
        );

        // タブライン。
        let labels: Vec<String> = TAB_LABELS.iter().map(|s| s.to_string()).collect();
        let buttons = slot.tab_instances.clone();
        feed_tabline(
            menu,
            &env,
            "IM_Tabline",
            &buttons,
            &labels,
            state.items_tab as usize,
        );

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        super::emit_pipboy_items(&items, batch, screen_w, screen_h);
        self.last_items = items;
        true
    }
}
