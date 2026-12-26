//! Data 面 (map_menu.xml) の供給と描画。
//!
//! 供給規則の根拠は親モジュールの doc 参照。面の構成:
//! - 見出し: 現在地名 (MM_Headline_LocationInfo) と日時
//!   (MM_Headline_TimeDateInfo) をコード供給する。
//! - Quests 面: MM_QuestsList にクエスト名、選択中クエストの
//!   objective は MM_DataRect (_ItemType 4) 内の
//!   MM_QuestObjectivesList へ供給する。objective の状態
//!   (表示中/完了/失敗) を分けるトレイトは出荷テンプレートに
//!   無いため、本文テキストのみで供給する。
//! - Notes 面: MM_NotesList にノート名、選択ノートの内容は
//!   種別で _ItemType を切り替える (1 = テキスト MM_DataText、
//!   2 = 画像 MM_DataImage、3 = 音声)。選択ハイライト
//!   (MM_Notes_SelectedNoteHighlight) の y は一覧のハイライト
//!   位置 + 17.5 (inventory_menu.xml の IM_EquipItemMarker が
//!   ハイライト箱へ使うのと同じオフセット)。
//! - Radio 面: MM_RadioStationList は MM_ListMarkerTemplate を
//!   使い、選局中の局に _selected を立ててマーカーを塗る。
//! - Local / World Map 面: マップ画像とマーカーは親 doc の
//!   シームにより供給しない (枠とタブラインのみ描く)。

use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pipboy::{DataTab, PipBoyState};
use crate::tile_assets::{eval_env, TileAssets};

use super::feed::{
    child_tile, ensure_instances, feed_list, feed_tabline, PipBoyFeed, SelectedNoteFeed,
};
use super::{empty_strings, PipBoyPresenter};

/// map_menu.xml が参照する文字列キー (S-GUI-8 で空解決)。
const STRING_KEYS: &[&str] = &[
    "sData",
    "sTravel",
    "sMakeActiveQuest",
    "sPlayAudio",
    "sStopAudio",
    "sPlaceMarker",
    "sShowLocation",
    "sShowAllNotes",
    "sShowActiveNotes",
    "sTune",
];

/// Data タブのラベル (モデルのタブ順。文字列は親 doc 参照)。
const TAB_LABELS: [&str; 5] = ["Local Map", "World Map", "Quests", "Notes", "Radio"];

impl PipBoyPresenter {
    pub(super) fn render_map(
        &mut self,
        state: &PipBoyState,
        feed: &PipBoyFeed,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if !self
            .map_slot
            .load(vfs, "menus/main/map_menu.xml", empty_strings(STRING_KEYS))
        {
            return false;
        }
        let tab = state.data_tab;

        // 面ごとの一覧データ。
        let quest_names: Vec<String> = state.quest_rows.iter().map(|q| q.name.clone()).collect();
        let objectives: Vec<String> = state
            .quest_rows
            .get(state.selection)
            .map(|q| q.objectives.iter().map(|(_, t, _)| t.clone()).collect())
            .unwrap_or_default();
        let radio_names: Vec<String> =
            state.radio_stations.iter().map(|s| s.name.clone()).collect();

        let slot = &mut self.map_slot;
        let assets = slot.loaded.as_mut().expect("loaded");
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

        // 実体の確保 (面ごとに必要な分だけ)。
        let ok = match tab {
            DataTab::Quests => {
                ensure_instances(
                    menu,
                    &mut slot.instances,
                    "MM_ListTemplate",
                    "MM_QuestsList",
                    quest_names.len(),
                ) && ensure_instances(
                    menu,
                    &mut slot.instances,
                    "MM_ListTemplate",
                    "MM_QuestObjectivesList",
                    objectives.len(),
                )
            }
            DataTab::Notes => ensure_instances(
                menu,
                &mut slot.instances,
                "MM_ListTemplate",
                "MM_NotesList",
                feed.note_names.len(),
            ),
            DataTab::Radio => ensure_instances(
                menu,
                &mut slot.instances,
                "MM_ListMarkerTemplate",
                "MM_RadioStationList",
                radio_names.len(),
            ),
            _ => true,
        };
        if !ok {
            return false;
        }
        while slot.tab_instances.len() < TAB_LABELS.len() {
            let roots = menu.instantiate("TabButtonTemplate", "MM_Tabline");
            if roots.is_empty() {
                return false;
            }
            slot.tab_instances.extend(roots);
        }

        menu.clear_dynamics();
        // 見出し。
        menu.set_dynamic(
            "MM_Headline_LocationInfo",
            "string",
            Value::Text(feed.location_name.clone()),
        );
        menu.set_dynamic(
            "MM_Headline_TimeDateInfo",
            "string",
            Value::Text(feed.time_text.clone()),
        );

        match tab {
            DataTab::Quests => {
                let instances = slot
                    .instances
                    .get("MM_QuestsList")
                    .cloned()
                    .unwrap_or_default();
                if feed_list(
                    menu,
                    &env,
                    fonts,
                    "MM_QuestsList",
                    "MM_ListItem",
                    &instances,
                    &quest_names,
                    Some(state.selection),
                    310.0,
                    0.0,
                    false,
                )
                .is_none()
                {
                    return false;
                }
                // 選択中クエストの objective 面。
                if state.quest_rows.get(state.selection).is_some() {
                    menu.set_dynamic("MM_DataRect", "visible", Value::Num(1.0));
                    menu.set_dynamic("MM_DataRect", "_ItemType", Value::Num(4.0));
                    let obj_instances = slot
                        .instances
                        .get("MM_QuestObjectivesList")
                        .cloned()
                        .unwrap_or_default();
                    if feed_list(
                        menu,
                        &env,
                        fonts,
                        "MM_QuestObjectivesList",
                        "MM_ListItem",
                        &obj_instances,
                        &objectives,
                        None,
                        310.0,
                        0.0,
                        false,
                    )
                    .is_none()
                    {
                        return false;
                    }
                }
            }
            DataTab::Notes => {
                let instances = slot
                    .instances
                    .get("MM_NotesList")
                    .cloned()
                    .unwrap_or_default();
                let layout = feed_list(
                    menu,
                    &env,
                    fonts,
                    "MM_NotesList",
                    "MM_ListItem",
                    &instances,
                    &feed.note_names,
                    Some(state.selection),
                    310.0,
                    0.0,
                    false,
                );
                let Some(layout) = layout else { return false };
                // 選択ノートのハイライト (モジュール doc 参照)。
                if state.selection < feed.note_names.len() {
                    if let Some(list_idx) = menu.tile_index("MM_NotesList") {
                        if let Some(hl) =
                            child_tile(menu, &env, list_idx, "MM_Notes_SelectedNoteHighlight")
                        {
                            let y = layout.row_y[state.selection]
                                - layout.row_y[layout.scroll_rows]
                                + 17.5;
                            menu.set_dynamic_at(hl, "y", Value::Num(y));
                            menu.set_dynamic_at(hl, "visible", Value::Num(1.0));
                        }
                    }
                }
                // 選択ノートの内容面。
                match &feed.selected_note {
                    Some(SelectedNoteFeed::Text(text)) => {
                        menu.set_dynamic("MM_DataRect", "visible", Value::Num(1.0));
                        menu.set_dynamic("MM_DataRect", "_ItemType", Value::Num(1.0));
                        menu.set_dynamic(
                            "MM_DataText",
                            "string",
                            Value::Text(text.clone()),
                        );
                    }
                    Some(SelectedNoteFeed::Image(path)) => {
                        menu.set_dynamic("MM_DataRect", "visible", Value::Num(1.0));
                        menu.set_dynamic("MM_DataRect", "_ItemType", Value::Num(2.0));
                        menu.set_dynamic(
                            "MM_DataImage",
                            "filename",
                            Value::Text(path.clone()),
                        );
                    }
                    Some(SelectedNoteFeed::Audio) => {
                        menu.set_dynamic("MM_DataRect", "visible", Value::Num(1.0));
                        menu.set_dynamic("MM_DataRect", "_ItemType", Value::Num(3.0));
                    }
                    None => {}
                }
            }
            DataTab::Radio => {
                let instances = slot
                    .instances
                    .get("MM_RadioStationList")
                    .cloned()
                    .unwrap_or_default();
                if feed_list(
                    menu,
                    &env,
                    fonts,
                    "MM_RadioStationList",
                    "MM_ListItem",
                    &instances,
                    &radio_names,
                    Some(state.selection),
                    310.0,
                    0.0,
                    false,
                )
                .is_none()
                {
                    return false;
                }
                // 選局マーカー: 全行に空マーカーを出し、選局行は
                // _selected で塗る (テンプレートの規則)。
                for (i, &root) in instances.iter().enumerate() {
                    if i >= radio_names.len() {
                        break;
                    }
                    menu.set_dynamic_at(root, "_ShowEmptyMarker", Value::Num(1.0));
                    let tuned = state.radio_active == Some(i);
                    menu.set_dynamic_at(
                        root,
                        "_selected",
                        Value::Num(if tuned { 1.0 } else { 0.0 }),
                    );
                }
            }
            _ => {}
        }

        // タブライン。
        let labels: Vec<String> = TAB_LABELS.iter().map(|s| s.to_string()).collect();
        let buttons = slot.tab_instances.clone();
        feed_tabline(menu, &env, "MM_Tabline", &buttons, &labels, tab as usize);

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        super::emit_pipboy_items(&items, batch, screen_w, screen_h);
        self.last_items = items;
        true
    }
}
