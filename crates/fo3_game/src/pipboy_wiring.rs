//! # Pip-Boy 提示層の配線 (Step 16 / S-GUI-6)
//!
//! データモデル [`crate::pipboy::PipBoyState`] と実ゲーム状態
//! (`fo3_engine::GameState`) を接続する配線層。開閉・実データの
//! 供給・キー操作・ラジオ選局の実エンジン同期を担う。描画は
//! [`crate::pipboy_render`]、ページ/行の意味論はデータモデル側が
//! 持つ (本モジュールは供給と遷移だけを行う)。
//!
//! ## 供給元 (全て実ゲーム状態。固定値は使わない)
//! - クエスト行: `vm.quest_manager` + `master_context.quest_map` の
//!   表示名 (`PipBoyState::refresh_quests` の規則に従う)。
//! - 所持品行: `game.inventory` + マスターコンテキストのレコード
//!   マップ (WEAP/ARMO/ALCH/AMMO)。ARMO の DATA (重量/価格) は
//!   S-MF-1 で `fo3_engine::combat::armor_data` が展開するようになり
//!   実値が入る。MISC/BOOK/KEYM/LIGH は専用マップが無いため種別のみ
//!   `model_map` から引き重量/価格は 0 とする (データ層の残件。
//!   レポート参照)。
//! - ステータス: VM のアクター値ストア (`actor_values_by_index`、
//!   プレイヤー = FormId 0x14)。未記録 AV の扱いは本コードベースの
//!   既存規約に従う: 体力は SCDA fn 431 と同じく「未記録 = 満タン
//!   (既定最大 100 に対する現在値 100)」、AP/所持重量上限は
//!   `fo3_esm::actor_values` の GMST 式 (fAVD*) で導出、その他は 0。
//!   レベルはレベル進行ストアが未接続のためセーブ層の既存シーム値
//!   (`fo3_engine::save::PLAYER_LEVEL`) を使う。パークは保持ストアが
//!   無い (AddPerk は現状ログのみ) ため空とする。SPECIAL の表示名と
//!   部位状態 (タイル提示の Status 面メーター用) もここで供給する
//!   (部位状態は `fo3_engine::hud_state::player_vitals` と同一の読み)。
//! - ラジオ: `game.radio_manager.stations`。表示名は所有クエストの
//!   FULL、無い局は EDID。受信可否は RadioManager 自体が全局を
//!   受け付ける現行エンジン挙動に合わせ全て圏内とする
//!   (原典の受信規則は S16-radio-tune シームのまま)。
//! - ノート: 所持品のうち NOTE レコードのもの。
//! - ワールドマップマーカー: VM のマーカー登録表
//!   (`ScriptVm::visible_map_markers`、S-TP-1 で新設) の表示行。
//!   表示名は当面 REFR の EDID (FULL 未抽出のシームは VM 側に明記)。

use std::collections::HashMap;

use fo3_engine::GameState;
use fo3_esm::actor_values::{
    av_index_of, AvFormulaConstants, SKILL_AV_INDICES, SPECIAL_AV_INDICES,
};
use fo3_esm::{EsmMasterContext, FormId};
use winit::keyboard::KeyCode;

pub mod equip;

use crate::pipboy::{
    DataTab, ItemCategory, PipBoyState, PipItemInfo, PipPage, PipRadioStation, PipStatsData,
    StatsTab,
};

/// プレイヤー参照 (AV ストア・インベントリのキー)。
const PLAYER: FormId = FormId(fo3_script::PLAYER_REF_ID);
/// ボトルキャップのベース FormID (Fallout3.esm 実測: EDID
/// `Caps001`、MISC)。所持数は PlayerInventory から数える。
const CAPS_FORM_ID: FormId = FormId(0x0000_000F);

/// プレイヤーの AV を VM ストアから読む (未記録なら None)。
fn player_av(game: &GameState, index: u32) -> Option<f32> {
    game.vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&(index as u16)))
        .map(|v| *v as f32)
}

/// AVIF の表示名 (FULL) を引く。無ければ AV インデックス表の名前。
fn av_display_name(ctx: &EsmMasterContext, index: u32) -> String {
    for rec in ctx.actor_value_map.values() {
        if av_index_of(&rec.edid) == Some(index) {
            if let Some(full) = &rec.full_name {
                if !full.is_empty() {
                    return full.clone();
                }
            }
        }
    }
    fo3_esm::actor_values::AV_INDEX_TABLE
        .iter()
        .find(|(_, i)| *i == index)
        .map(|(n, _)| n.to_string())
        .unwrap_or_default()
}

/// ステータスページのスナップショットを実ゲーム状態から組む。
/// `carried_weight` は所持品行から集計した総重量 (AV
/// InventoryWeight が未記録のときの供給値)。
fn stats_snapshot(game: &GameState, carried_weight: f32) -> PipStatsData {
    let ctx = &game.master_context;
    let k = AvFormulaConstants::from_gmst(&ctx.gmst_map);

    let mut special = [0.0f32; 7];
    let mut special_names: [String; 7] = Default::default();
    for (i, idx) in SPECIAL_AV_INDICES.iter().enumerate() {
        special[i] = player_av(game, *idx).unwrap_or(0.0);
        special_names[i] = av_display_name(ctx, *idx);
    }
    let mut skills = [0.0f32; 14];
    let mut skill_names: [String; 14] = Default::default();
    for (i, idx) in SKILL_AV_INDICES.iter().enumerate() {
        skills[i] = player_av(game, *idx).unwrap_or(0.0);
        skill_names[i] = av_display_name(ctx, *idx);
    }

    // 体力: SCDA fn 431 (GetHealthPercentage) の既存規約に合わせ、
    // 未記録は満タンとして扱う。最大値も同規約の既定最大 100。
    // エンジン戦闘体力との同期は S16-TUTORIAL-HEAL 残件のまま。
    let hp_current = player_av(game, 16).unwrap_or(100.0);
    // AP: 記録が無ければ GMST 式 (基礎 + 倍率 × 敏捷) で導出。
    let ap_max = k.action_points_base + k.action_points_mult * special[5];
    let ap_current = player_av(game, 12).unwrap_or(ap_max);
    // 所持重量上限: 記録が無ければ GMST 式 (基礎 + 倍率 × 筋力)。
    let carry_max = player_av(game, 13)
        .unwrap_or_else(|| k.carry_weight_base + k.carry_weight_mult * special[0]);
    let carry_current = player_av(game, 46).unwrap_or(carried_weight);

    // 派生行: 記録済みの抵抗系 AV だけを表示名つきで並べる。
    let mut derived_rows = Vec::new();
    for idx in [18u32, 19, 20, 52, 14] {
        if let Some(v) = player_av(game, idx) {
            derived_rows.push((av_display_name(ctx, idx), v));
        }
    }

    PipStatsData {
        level: fo3_engine::save::PLAYER_LEVEL,
        xp: player_av(game, 24).unwrap_or(0.0),
        xp_next_level: 0.0,
        hp_current,
        hp_max: 100.0,
        ap_current,
        ap_max,
        carry_current,
        carry_max,
        caps: game.inventory.get_count(CAPS_FORM_ID),
        karma: player_av(game, 23).unwrap_or(0.0),
        special,
        special_names,
        // 部位状態は HUD と同じ供給元 (player_vitals) から写す。
        limb_condition: fo3_engine::hud_state::player_vitals(game).limb_condition,
        skills,
        skill_names,
        // パークの保持ストアは未接続 (AddPerk は現状ログのみ)。
        perks: Vec::new(),
        derived_rows,
    }
}

/// 所持品 1 件のカタログ引き (カテゴリ・重量・価値)。
/// データ層に供給元が無い種別は重量/価格 0 で行だけは出す
/// (モジュール冒頭参照)。NOTE/INGR はモデルの規則で None。
fn item_catalog(ctx: &EsmMasterContext, form_id: FormId) -> Option<PipItemInfo> {
    if let Some(w) = ctx.weapon_map.get(&form_id) {
        return Some(PipItemInfo {
            category: ItemCategory::Weapons,
            weight: w.weight,
            value: w.value,
        });
    }
    if let Some(a) = ctx.alch_map.get(&form_id) {
        return Some(PipItemInfo {
            category: ItemCategory::Aid,
            weight: a.weight,
            value: a.value.max(0) as u32,
        });
    }
    if let Some(a) = ctx.ammo_map.get(&form_id) {
        return Some(PipItemInfo {
            category: ItemCategory::Ammo,
            weight: a.weight,
            value: a.value,
        });
    }
    if let Some(a) = ctx.armor_map.get(&form_id) {
        // ARMO の DATA (価値/耐久/重量) と DNAM は
        // `fo3_engine::combat::armor_data` が展開する (S-MF-1)。
        let data = fo3_engine::combat::armor_data::armor_data(a);
        return Some(PipItemInfo {
            category: ItemCategory::Apparel,
            weight: data.map(|d| d.weight).unwrap_or(0.0),
            value: data.map(|d| d.value.max(0) as u32).unwrap_or(0),
        });
    }
    let info = ctx.model_map.get(&form_id)?;
    let category = ItemCategory::from_record_type(&info.record_type.0)?;
    Some(PipItemInfo {
        category,
        weight: 0.0,
        value: 0,
    })
}

/// PipBoyState の全ページを実ゲーム状態で再構築する。
/// 開くたびと、開いている間の供給更新に使う。
pub fn refresh_pipboy(state: &mut PipBoyState, game: &GameState) {
    let ctx = &game.master_context;

    // クエスト: 表示名マップは quest_map の FULL 由来。
    let names: HashMap<FormId, String> = ctx
        .quest_map
        .iter()
        .map(|(id, q)| (*id, q.name.clone()))
        .collect();
    state.refresh_quests(&game.vm.quest_manager, &names);

    // 所持品 (総重量はステータスの所持重量供給に使う)。
    state.refresh_items(&game.inventory, |fid| item_catalog(ctx, fid));
    let carried = state.total_carried_weight();

    // ノート: 所持 NOTE の FormID を名前順で保持する。
    let mut notes: Vec<FormId> = game
        .inventory
        .iter()
        .map(|e| e.form_id)
        .filter(|fid| ctx.note_map.contains_key(fid))
        .collect();
    notes.sort_by_key(|fid| {
        ctx.note_map
            .get(fid)
            .and_then(|n| n.full_name.clone())
            .unwrap_or_default()
    });
    state.notes = notes;

    // ラジオ: RadioManager の発見局と選局状態を写す。
    state.radio_stations = game
        .radio_manager
        .stations
        .iter()
        .map(|st| {
            let name = ctx
                .quest_map
                .get(&st.quest)
                .map(|q| q.name.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| st.quest_edid.clone());
            PipRadioStation {
                name,
                in_range: true,
            }
        })
        .collect();
    state.radio_active = game.radio_manager.current_station_name().and_then(|edid| {
        game.radio_manager
            .stations
            .iter()
            .position(|s| s.quest_edid == edid)
    });

    // ワールドマップ: VM の表示中マーカー行をそのまま写す (S-TP-1)。
    state.world_markers = game
        .vm
        .visible_map_markers()
        .into_iter()
        .map(|row| crate::pipboy::PipMapMarker {
            name: row.name,
            position: row.position,
            discovered: row.discovered,
            can_fast_travel: row.can_fast_travel,
        })
        .collect();

    state.refresh_stats(stats_snapshot(game, carried));
}

/// Pip-Boy を開閉する。開くときは実ゲーム状態で全ページを
/// 再構築し、エンジン側の MenuMode フラグ (`vm.pipboy_open`) を
/// 同期する。プレイヤー操作の Pip-Boy 許可
/// (DisablePlayerControls の pipboy ビット) が無い間は開けない。
/// 戻り値は遷移後の開状態。
pub fn toggle_pipboy(state: &mut PipBoyState, game: &mut GameState) -> bool {
    if !state.open && !game.vm.player_controls.pipboy {
        return false;
    }
    // 提示層が実在する以上、原典モデルの前提 (メニュー実体の存在)
    // は真として開閉の副作用列を駆動する。
    state.menu_present = true;
    state.toggle();
    game.vm.pipboy_open = state.open;
    if state.open {
        game.sync_player_inventory_and_equipment_from_vm();
        refresh_pipboy(state, game);
        println!("[Pip-Boy] 開きました (page={:?})", state.page);
    } else {
        println!("[Pip-Boy] 閉じました");
    }
    state.open
}

/// 選択行の確定 (Enter) を現在のページに応じて処理する。
/// 実エンジンへ作用するのはラジオ選局と、所持品の使用/装備
/// (S-MF-1: `GameState::activate_inventory_item` が実状態を変更し、
/// 装備は次フレームのモデル再構築・DR・効果へ反映される)。
/// クエストのアクティブ化・ファストトラベルは対応する実ストア/
/// 移動処理が未接続のため、ここでは作用しない (レポートに残件)。
pub fn activate_selection(state: &mut PipBoyState, game: &mut GameState) {
    match state.page {
        PipPage::Data if state.data_tab == DataTab::Radio => {
            let index = state.selection;
            if state.tune_radio(index) {
                let target = state.radio_active;
                game.radio_manager.tune(target, &mut game.sound_engine);
                println!("[Pip-Boy] ラジオ選局: {:?}", target);
            }
        }
        PipPage::Data if state.data_tab == DataTab::Quests => {
            println!(
                "[Pip-Boy] クエストのアクティブ化は未接続 (アクティブクエストの保持ストア無し)"
            );
        }
        PipPage::Data if state.data_tab == DataTab::WorldMap => {
            println!("[Pip-Boy] ファストトラベルは未接続 (Step 16 監査で対象外)");
        }
        PipPage::Items => {
            if let Some(form_id) = equip::selected_item_form_id(state) {
                let result = game.activate_inventory_item(form_id);
                equip::log_activation(game, form_id, &result);
                // 消費・装備で所持数と行が変わるため供給を更新する。
                refresh_pipboy(state, game);
            }
        }
        _ => {}
    }
}

/// 選択中アイテムを修理する (PC `R` キー: `menus/main/inventory_menu.xml:30`)。
pub fn repair_selection(state: &mut PipBoyState, game: &mut GameState) {
    if state.page != PipPage::Items {
        return;
    }
    let Some(form_id) = equip::selected_item_form_id(state) else {
        return;
    };
    let name = equip::item_display_name(game, form_id);
    match game.repair_inventory_item(form_id) {
        fo3_engine::item_ops::ItemRepairOutcome::Repaired {
            old_condition,
            new_condition,
            ..
        } => {
            println!(
                "[Pip-Boy] 修理完了: {} ({:.0}% -> {:.0}%)",
                name,
                old_condition * 100.0,
                new_condition * 100.0
            );
            refresh_pipboy(state, game);
        }
        fo3_engine::item_ops::ItemRepairOutcome::NoDonor => {
            println!("[Pip-Boy] 修理用の同種素材がありません: {}", name);
        }
        fo3_engine::item_ops::ItemRepairOutcome::SkillCapOrFull => {
            println!("[Pip-Boy] Repair スキル上限または最大耐久度です: {}", name);
        }
        _ => {
            println!("[Pip-Boy] 修理できないアイテムです: {}", name);
        }
    }
}

/// 選択中アイテムを足元前方へドロップする (`X` キー: `IM_DropButton` id 7)。
pub fn drop_selection(state: &mut PipBoyState, game: &mut GameState) {
    if state.page != PipPage::Items {
        return;
    }
    let Some(form_id) = equip::selected_item_form_id(state) else {
        return;
    };
    let name = equip::item_display_name(game, form_id);
    match game.drop_inventory_item(form_id, 1) {
        fo3_engine::item_ops::ItemDropOutcome::Dropped {
            dropped_count,
            spawned_ref_id,
        } => {
            println!(
                "[Pip-Boy] ドロップ: {} x{} (ref 0x{:08X})",
                name, dropped_count, spawned_ref_id
            );
            refresh_pipboy(state, game);
        }
        fo3_engine::item_ops::ItemDropOutcome::QuestItemBlocked => {
            println!("[Pip-Boy] クエストアイテムはドロップできません: {}", name);
        }
        fo3_engine::item_ops::ItemDropOutcome::NotOwned => {
            println!("[Pip-Boy] 所持していないアイテムです: {}", name);
        }
    }
}

/// サブタブを 1 つ進める/戻す (ページごとに循環)。
fn cycle_tab(state: &mut PipBoyState, forward: bool) {
    let step = |cur: usize, n: usize| {
        if forward {
            (cur + 1) % n
        } else {
            (cur + n - 1) % n
        }
    };
    match state.page {
        PipPage::Stats => {
            const TABS: [StatsTab; 5] = [
                StatsTab::Status,
                StatsTab::Special,
                StatsTab::Skills,
                StatsTab::Perks,
                StatsTab::General,
            ];
            let cur = TABS.iter().position(|t| *t == state.stats_tab).unwrap_or(0);
            state.stats_tab = TABS[step(cur, TABS.len())];
        }
        PipPage::Items => {
            const TABS: [ItemCategory; 5] = [
                ItemCategory::Weapons,
                ItemCategory::Apparel,
                ItemCategory::Aid,
                ItemCategory::Misc,
                ItemCategory::Ammo,
            ];
            let cur = TABS.iter().position(|t| *t == state.items_tab).unwrap_or(0);
            state.items_tab = TABS[step(cur, TABS.len())];
        }
        PipPage::Data => {
            const TABS: [DataTab; 5] = [
                DataTab::LocalMap,
                DataTab::WorldMap,
                DataTab::Quests,
                DataTab::Notes,
                DataTab::Radio,
            ];
            let cur = TABS.iter().position(|t| *t == state.data_tab).unwrap_or(0);
            state.data_tab = TABS[step(cur, TABS.len())];
        }
    }
    state.selection = 0;
}

/// メインページを 1 つ進める/戻す (Stats → Items → Data の循環)。
pub fn cycle_page(state: &mut PipBoyState, forward: bool) {
    state.page = match (state.page, forward) {
        (PipPage::Stats, true) | (PipPage::Data, false) => PipPage::Items,
        (PipPage::Items, true) | (PipPage::Stats, false) => PipPage::Data,
        (PipPage::Data, true) | (PipPage::Items, false) => PipPage::Stats,
        (page, _) => page,
    };
    state.selection = 0;
}

/// 現在ページのサブタブをインデックス指定 (0..5) で直接切り替える (マウスクリック用)。
pub fn select_tab(state: &mut PipBoyState, idx: usize) {
    match state.page {
        PipPage::Stats => {
            const TABS: [StatsTab; 5] = [
                StatsTab::Status,
                StatsTab::Special,
                StatsTab::Skills,
                StatsTab::Perks,
                StatsTab::General,
            ];
            if let Some(&t) = TABS.get(idx) {
                state.stats_tab = t;
            }
        }
        PipPage::Items => {
            const TABS: [ItemCategory; 5] = [
                ItemCategory::Weapons,
                ItemCategory::Apparel,
                ItemCategory::Aid,
                ItemCategory::Misc,
                ItemCategory::Ammo,
            ];
            if let Some(&t) = TABS.get(idx) {
                state.items_tab = t;
            }
        }
        PipPage::Data => {
            const TABS: [DataTab; 5] = [
                DataTab::LocalMap,
                DataTab::WorldMap,
                DataTab::Quests,
                DataTab::Notes,
                DataTab::Radio,
            ];
            if let Some(&t) = TABS.get(idx) {
                state.data_tab = t;
            }
        }
    }
    state.selection = 0;
}

#[cfg(test)]
mod tests {
    //! 本番経路のヘッドレス検証 (実 ESM 使用、無ければスキップ)。
    //!
    //! 駆動は名前入力テストと同じ本番フレーム順序 (音声 →
    //! chargen poll → スクリプト) で、Tab に対応する配線入口
    //! (`toggle_pipboy`) を直接叩く。検証する契約:
    //! - 開くと MenuMode になり時計と GameMode が止まる。
    //! - ページが実ゲーム状態 (クエスト objective・所持品・
    //!   ラジオ局・AV) を写す。
    //! - ラジオの確定が実 RadioManager へ同期する。
    //! - 閉じるとワールドが再開する。
    //! - DisablePlayerControls の pipboy ビットが閉じている間は
    //!   開けない。

    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::Arc;

    use fo3_esm::{EsmMasterContext, EsmReader, FormId};
    use fo3_vfs::VfsManager;
    use glam::Vec3;

    use fo3_engine::sound::{SharedPlayback, SoundOutput};
    use fo3_engine::types::GameTarget;
    use fo3_engine::GameState;

    use super::*;
    use crate::pipboy::{DataTab, ObjectiveState, PipPage};

    const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
    const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

    struct NullOutput;

    impl SoundOutput for NullOutput {
        fn play_sound_file(
            &mut self,
            _rel_path: &str,
            _vfs: &mut VfsManager,
            _is_voice: bool,
        ) -> Option<(Option<f32>, SharedPlayback)> {
            None
        }
    }

    fn build_game() -> Option<GameState> {
        let path = Path::new(ESM_PATH);
        if !path.exists() {
            eprintln!("Fallout3.esm が無いためスキップ");
            return None;
        }
        let mut reader = EsmReader::open(path).expect("open esm");
        let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
        let mut vm = fo3_script::ScriptVm::new();
        vm.initialize_from_master(&master);
        let mut dispatcher = fo3_script::EventDispatcher::new();
        dispatcher.register_all_scripts(&master.script_map);
        let combat = fo3_engine::combat::CombatResolver::from_master(&master);
        let radio_manager = fo3_engine::radio::RadioManager::new(&master);
        let mut vfs = VfsManager::new();
        let anim =
            fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
        let player = fo3_engine::player::PlayerController::new(
            1.0,
            Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0),
            fo3_physics::RapierPhysicsWorld::new(),
        );
        Some(GameState {
            vm,
            dispatcher,
            master_context: Arc::new(master),
            vfs,
            data_dir: ESM_DIR.to_string(),
            nav_graph: fo3_navigation::NavGraph::new(),
            markers: HashMap::new(),
            markers_by_cell: HashMap::new(),
            refrs_by_cell: HashMap::new(),
            screen_fade_color: [0.0, 0.0, 0.0, 1.0],
            screen_fade_alpha: 0.0,
            frame_count: 0,
            ai: fo3_engine::ai::AiManager::new(),
            combat,
            inventory: fo3_engine::inventory::PlayerInventory::new(),
            interactables: Vec::new(),
            focused_interactable: None,
            refr_bindings: HashMap::new(),
            animators: HashMap::new(),
            player,
            anim,
            streamer: None,
            stream_loader: None,
            sound_engine: fo3_engine::sound::SoundEngine::new(),
            music_manager: fo3_engine::music::MusicManager::new(),
            radio_manager,
            chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
            current_cell: None,
        })
    }

    /// 本番フレーム順序で 1 フレーム進める。
    fn step_frame(game: &mut GameState, output: &mut NullOutput) {
        let master = game.master_context.clone();
        game.sound_engine
            .update(0.1, &mut game.vm, &master, &mut game.vfs, output);
        game.chargen_menu.poll_events(&mut game.vm);
        game.update_scripts(0.1);
    }

    fn game_hour(game: &GameState) -> f64 {
        game.vm.globals.get("GameHour").copied().unwrap_or(0.0) as f64
    }

    #[test]
    fn pipboy_open_pages_live_state_and_close() {
        let Some(mut game) = build_game() else { return };
        let master = game.master_context.clone();
        let mut output = NullOutput;

        // objective を表示するステージ結果スクリプトを持つクエストを
        // 実データから 1 件選ぶ (名前があり、ShowMessage を含まない
        // 決定的な最小 FormID)。
        let mut candidates: Vec<(FormId, u16)> = Vec::new();
        for (fid, q) in &master.quest_map {
            if q.name.is_empty() || q.objectives.is_empty() {
                continue;
            }
            for stage in &q.stages {
                // ステージ項目の全ログエントリを対象に走査する (F-15)。
                for src in &stage.script_sources {
                    let lower = src.to_ascii_lowercase();
                    if lower.contains("setobjectivedisplayed") && !lower.contains("showmessage") {
                        candidates.push((*fid, stage.index));
                    }
                }
            }
        }
        candidates.sort();
        let (quest_id, stage_index) = candidates
            .first()
            .copied()
            .expect("SetObjectiveDisplayed を持つクエストが実データにあること");
        let quest_record = master.quest_map[&quest_id].clone();

        // 本番のステージ設定経路で objective を表示状態にする。
        game.vm.set_stage(quest_id, stage_index as u32);
        for _ in 0..30 {
            step_frame(&mut game, &mut output);
        }
        let displayed: Vec<u32> = quest_record
            .objectives
            .iter()
            .filter(|o| {
                game.vm
                    .quest_manager
                    .is_objective_displayed(quest_id, o.index)
            })
            .map(|o| o.index)
            .collect();
        assert!(
            !displayed.is_empty(),
            "ステージ {stage_index} の結果スクリプトで objective が表示状態になること"
        );

        // 所持品: 実レコードの武器 1 件とキャップを本番インベントリへ。
        let (weapon_id, weapon_name, weapon_weight, weapon_value) = master
            .weapon_map
            .iter()
            .min_by_key(|(fid, _)| fid.0)
            .map(|(fid, w)| {
                (
                    *fid,
                    w.full_name.clone().unwrap_or_default(),
                    w.weight,
                    w.value,
                )
            })
            .expect("実データに武器があること");
        game.inventory.add_item(weapon_id, 1, &weapon_name);
        game.inventory.add_item(CAPS_FORM_ID, 25, "Caps");

        // 閉じている間はワールドが進む (時計が進む・メニュー無し)。
        assert_eq!(game.open_menu_type(), None);
        let h0 = game_hour(&game);
        for _ in 0..50 {
            step_frame(&mut game, &mut output);
        }
        assert!(game_hour(&game) > h0, "閉じている間は時計が進むこと");

        // Tab (配線入口) で開く。
        let mut pipboy = PipBoyState::new();
        assert!(toggle_pipboy(&mut pipboy, &mut game), "Tab で開けること");
        assert!(pipboy.open);
        assert!(game.vm.pipboy_open);
        assert_eq!(
            game.open_menu_type(),
            Some(fo3_engine::pipboy::PIPBOY_MENU_TYPE),
            "開いている間は MenuMode になること"
        );

        // 開いている間は時計もクエストステージも止まる。
        let stage_before = game.vm.get_stage(quest_id);
        let h1 = game_hour(&game);
        for _ in 0..50 {
            step_frame(&mut game, &mut output);
        }
        assert_eq!(game_hour(&game), h1, "Pip-Boy 表示中は時計が止まること");
        assert_eq!(
            game.vm.get_stage(quest_id),
            stage_before,
            "Pip-Boy 表示中は GameMode が進まないこと"
        );

        // クエストページ: 実クエストが表示中 objective つきで出る。
        let row = pipboy
            .quest_rows
            .iter()
            .find(|r| r.form_id == quest_id)
            .expect("表示中 objective を持つクエストが行に出ること");
        assert_eq!(row.name, quest_record.name);
        for idx in &displayed {
            let obj = row
                .objectives
                .iter()
                .find(|(i, _, _)| i == idx)
                .expect("表示中 objective が行に含まれること");
            assert_eq!(obj.2, ObjectiveState::Displayed);
            let expected_text = &quest_record
                .objectives
                .iter()
                .find(|o| o.index == *idx)
                .unwrap()
                .text;
            assert_eq!(&obj.1, expected_text);
        }

        // 所持品ページ: 実武器がレコードの重量/価値で出て、
        // キャップがステータスの caps に写る。
        let item = pipboy
            .item_rows
            .iter()
            .find(|r| r.form_id == weapon_id)
            .expect("所持武器が行に出ること");
        assert_eq!(item.weight_each, weapon_weight);
        assert_eq!(item.value_each, weapon_value);
        assert_eq!(pipboy.stats.caps, 25);

        // ステータス: レベルはセーブ層のシーム値、スキル名は AVIF FULL。
        assert_eq!(pipboy.stats.level, fo3_engine::save::PLAYER_LEVEL);
        assert_eq!(pipboy.stats.skill_names[0], "Barter");

        // ラジオ: 実発見局が並び、確定で実 RadioManager が選局する。
        assert!(
            pipboy
                .radio_stations
                .iter()
                .any(|s| s.name == "Galaxy News Radio"),
            "Galaxy News Radio が局一覧に出ること"
        );
        pipboy.page = PipPage::Data;
        pipboy.data_tab = DataTab::Radio;
        pipboy.selection = pipboy
            .radio_stations
            .iter()
            .position(|s| s.name == "Galaxy News Radio")
            .unwrap();
        activate_selection(&mut pipboy, &mut game);
        assert_eq!(pipboy.radio_active, Some(pipboy.selection));
        assert!(game.radio_manager.is_playing());
        assert_eq!(
            game.radio_manager.current_station_name(),
            Some("RadioGalaxyNewsQuest")
        );
        // 再確定で停止する。
        activate_selection(&mut pipboy, &mut game);
        assert_eq!(pipboy.radio_active, None);
        assert!(!game.radio_manager.is_playing());

        // Tab で閉じるとワールドが再開する。
        assert!(!toggle_pipboy(&mut pipboy, &mut game), "Tab で閉じること");
        assert!(!pipboy.open);
        assert!(!game.vm.pipboy_open);
        assert_eq!(game.open_menu_type(), None);
        let h2 = game_hour(&game);
        for _ in 0..50 {
            step_frame(&mut game, &mut output);
        }
        assert!(game_hour(&game) > h2, "閉じた後は時計が再び進むこと");

        // Pip-Boy 操作が無効化されている間は開けない。
        game.vm.player_controls.pipboy = false;
        assert!(!toggle_pipboy(&mut pipboy, &mut game));
        assert!(!pipboy.open);
        assert!(!game.vm.pipboy_open);
    }
}

/// Pip-Boy 表示中のキー操作。殻側の入力ディスパッチから呼ばれ、
/// 表示中は全ての押下をここで消費する前提。
///
/// キー割り当ては本シェルの既存メニュー (キャラメイク/メッセージ)
/// と同じキーボード駆動の流儀: W/S = 選択移動、A/D = サブタブ、
/// Q/E = ページ、Enter = 確定、Tab = 閉じる。原典 PC 版の
/// ページ切替はマウス (デバイスボタン/タブクリック) が主であり、
/// キーボード割り当ての提示面はタイルレンダラー移行時に
/// XML 側のヒント (`&-sPCMenuHint*;`) と合わせて確定する。
pub fn handle_pipboy_key(state: &mut PipBoyState, game: &mut GameState, key: KeyCode) {
    // 数字キー 1..8: 原典 PC 版と同じく、Items ページで選択中の
    // アイテムをそのホットキーへ割り当てる (S-MF-1)。
    if let Some(slot) = equip::hotkey_slot_of(key) {
        if state.page == PipPage::Items {
            if let Some(form_id) = equip::selected_item_form_id(state) {
                game.combat
                    .player_equipment_mut()
                    .assign_hotkey(slot, Some(form_id));
                println!(
                    "[Pip-Boy] ホットキー {} へ割り当て: {}",
                    slot + 1,
                    equip::item_display_name(game, form_id)
                );
            }
        }
        return;
    }
    match key {
        KeyCode::Tab | KeyCode::Escape => {
            toggle_pipboy(state, game);
        }
        KeyCode::F1 => {
            state.page = PipPage::Stats;
            state.selection = 0;
        }
        KeyCode::F2 => {
            state.page = PipPage::Items;
            state.selection = 0;
        }
        KeyCode::F3 => {
            state.page = PipPage::Data;
            state.selection = 0;
        }
        KeyCode::KeyW | KeyCode::ArrowUp => state.select_prev(),
        KeyCode::KeyS | KeyCode::ArrowDown => state.select_next(),
        KeyCode::KeyA | KeyCode::ArrowLeft => cycle_tab(state, false),
        KeyCode::KeyD | KeyCode::ArrowRight => cycle_tab(state, true),
        KeyCode::KeyQ => cycle_page(state, false),
        KeyCode::KeyE => cycle_page(state, true),
        KeyCode::KeyR => repair_selection(state, game),
        KeyCode::KeyX => drop_selection(state, game),
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
            activate_selection(state, game);
        }
        _ => {}
    }
}
