//! # Pip-Boy データ/ロジックモデル (Phase 9)
//!
//! 原典 Pip-Boy 3000 の画面構成をデータと遷移規則のレベルでモデル化する。
//! 描画は本フェーズの対象外 (データ + インタラクションロジックのみ)。
//!
//! ページ構成 (原典準拠):
//! - Stats: Status / S.P.E.C.I.A.L. / Skills / Perks / General のサブ画面。
//!   数値はアクター値システム (fo3_esm::actor_values) から供給される。
//! - Items: Weapons / Apparel / Aid / Misc / Ammo のカテゴリ別一覧。
//!   重量・価値はアイテムレコード由来、所持数は PlayerInventory 由来。
//! - Data: Local Map / World Map / Quests / Notes / Radio のサブ画面。
//!   クエストは QuestManager の表示中/完了/失敗 objective 状態を写す。
//!   FO3 にはラジオ局レコード型が存在しないため、局一覧と信号状態は
//!   ゲーム状態側 (クエスト/スクリプト) から供給される前提のモデルとする。

use std::collections::HashMap;

use fo3_esm::FormId;
use fo3_script::QuestManager;

use fo3_engine::inventory::PlayerInventory;

/// Pip-Boy のトップレベルページ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipPage {
    Stats,
    Items,
    Data,
}

/// Stats ページのサブ画面。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatsTab {
    Status,
    Special,
    Skills,
    Perks,
    General,
}

/// Items ページのカテゴリ。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemCategory {
    Weapons,
    Apparel,
    Aid,
    Misc,
    Ammo,
}

impl ItemCategory {
    /// レコード型シグネチャからカテゴリを決める。
    pub fn from_record_type(sig: &[u8; 4]) -> Option<Self> {
        match sig {
            b"WEAP" => Some(ItemCategory::Weapons),
            b"ARMO" => Some(ItemCategory::Apparel),
            b"ALCH" => Some(ItemCategory::Aid),
            b"AMMO" => Some(ItemCategory::Ammo),
            b"MISC" | b"BOOK" | b"KEYM" | b"NOTE" | b"LIGH" => Some(ItemCategory::Misc),
            _ => None,
        }
    }
}

/// Data ページのサブ画面。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataTab {
    LocalMap,
    WorldMap,
    Quests,
    Notes,
    Radio,
}

/// アイテム 1 種の表示行。
#[derive(Clone, Debug, PartialEq)]
pub struct PipItemRow {
    pub form_id: FormId,
    pub name: String,
    pub count: u32,
    /// 1 個あたりの重量
    pub weight_each: f32,
    /// 1 個あたりの価値 (キャップ)
    pub value_each: u32,
    pub category: ItemCategory,
}

impl PipItemRow {
    /// 行の総重量。
    pub fn total_weight(&self) -> f32 {
        self.weight_each * self.count as f32
    }
    /// 行の総価値。
    pub fn total_value(&self) -> u64 {
        self.value_each as u64 * self.count as u64
    }
}

/// カタログ引きの結果 (レコード由来の静的情報)。
#[derive(Clone, Debug)]
pub struct PipItemInfo {
    pub category: ItemCategory,
    pub weight: f32,
    pub value: u32,
}

/// Stats ページへ供給するプレイヤー状態のスナップショット。
#[derive(Clone, Debug, Default)]
pub struct PipStatsData {
    pub level: u32,
    pub xp: f32,
    pub xp_next_level: f32,
    pub hp_current: f32,
    pub hp_max: f32,
    pub ap_current: f32,
    pub ap_max: f32,
    pub carry_current: f32,
    pub carry_max: f32,
    pub caps: u32,
    pub karma: f32,
    /// S.P.E.C.I.A.L. 現在値 (AV 順: Str..Luc)
    pub special: [f32; 7],
    /// スキル現在値 14 種 (AV 32..45 順)
    pub skills: [f32; 14],
    /// スキル名 14 種 (AVIF FULL 由来)
    pub skill_names: [String; 14],
    /// 取得済みパークの表示名
    pub perks: Vec<String>,
    /// 派生値の表示行 (ラベル, 値)。例: ("Damage Resistance", 12.0)
    pub derived_rows: Vec<(String, f32)>,
}

/// クエスト 1 件の表示行。
#[derive(Clone, Debug, PartialEq)]
pub struct PipQuestRow {
    pub form_id: FormId,
    pub name: String,
    pub completed: bool,
    /// 表示中 objective (index, テキスト, 状態)
    pub objectives: Vec<(u32, String, ObjectiveState)>,
}

/// objective の状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectiveState {
    Displayed,
    Completed,
    Failed,
}

/// マップマーカー 1 件。
#[derive(Clone, Debug, PartialEq)]
pub struct PipMapMarker {
    pub name: String,
    /// ワールド座標 (x, y)
    pub position: [f32; 2],
    /// 発見済みか (未発見マーカーは原典では原則表示されない)
    pub discovered: bool,
    /// ファストトラベル可能か (発見済み屋外マーカー)
    pub can_fast_travel: bool,
}

/// ラジオ局 1 局の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct PipRadioStation {
    pub name: String,
    /// 信号圏内か (圏外の局は選局しても雑音になる)
    pub in_range: bool,
}

/// Pip-Boy 全体の状態機械。
#[derive(Clone, Debug)]
pub struct PipBoyState {
    pub open: bool,
    pub page: PipPage,
    pub stats_tab: StatsTab,
    pub items_tab: ItemCategory,
    pub data_tab: DataTab,
    /// 現在ページでの選択行
    pub selection: usize,
    /// Items ページの行 (カテゴリで絞って保持)
    pub item_rows: Vec<PipItemRow>,
    /// Data ページのクエスト行
    pub quest_rows: Vec<PipQuestRow>,
    /// ワールドマップのマーカー
    pub world_markers: Vec<PipMapMarker>,
    /// ラジオ局一覧
    pub radio_stations: Vec<PipRadioStation>,
    /// 選局中のラジオ (None = 停止)
    pub radio_active: Option<usize>,
    /// 所持ノート (NOTE) の FormID
    pub notes: Vec<FormId>,
    /// メニュー実体が存在するか (開閉の副作用の前提条件)
    pub menu_present: bool,
    /// 両ノードが存在するか (ノードフラグ操作の前提条件)
    pub nodes_present: bool,
    /// プレイヤーが Pip-Boy を掲げているか (開側の分岐入力)
    pub player_raised: bool,
    /// アニメーション実体が存在するか (開側の分岐入力)
    pub anim_present: bool,
    /// アニメーションが再生中か (開側の分岐入力)
    pub anim_playing: bool,
    /// 三人称視点か (開側の分岐入力)
    pub third_person: bool,
    /// イメージ空間モディファイアが有効か (閉側の分岐入力)
    pub image_space_flag: bool,
    /// 保持済みモディファイアがあるか (閉側の分岐入力)
    pub image_space_held: bool,
    /// 開閉で発生した副作用の記録 (順序どおり)
    pub fx_events: Vec<String>,
    /// ノードAのフラグ値
    pub node_a_flags: u32,
    /// ノードBのフラグ値
    pub node_b_flags: u32,
    /// 追加ノード3件のフラグ値 (開側で立てる)
    pub extra_node_flags: [u32; 3],
    /// 開閉に伴う大域フラグ1 (開で1、閉で0)
    pub access_flag: bool,
    /// 開閉に伴う大域フラグ2 (閉で1)
    pub closed_flag: bool,
    /// イメージ空間係数 (閉で 0.0 に戻す)
    pub image_space_factor: f32,
}

impl Default for PipBoyState {
    fn default() -> Self {
        Self {
            open: false,
            page: PipPage::Stats,
            stats_tab: StatsTab::Status,
            items_tab: ItemCategory::Weapons,
            data_tab: DataTab::WorldMap,
            selection: 0,
            item_rows: Vec::new(),
            quest_rows: Vec::new(),
            world_markers: Vec::new(),
            radio_stations: Vec::new(),
            radio_active: None,
            notes: Vec::new(),
            menu_present: false,
            nodes_present: false,
            player_raised: false,
            anim_present: false,
            anim_playing: false,
            third_person: false,
            image_space_flag: false,
            image_space_held: false,
            fx_events: Vec::new(),
            node_a_flags: 0,
            node_b_flags: 0,
            extra_node_flags: [0; 3],
            access_flag: false,
            closed_flag: false,
            image_space_factor: 0.0,
        }
    }
}

impl PipBoyState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pip-Boy を開く/閉じる。開くときは前回のページを保持する (原典挙動)。
    /// 開閉の副作用は正典の開側/閉側の要素列どおりに実行し、順序を記録する。
    pub fn toggle(&mut self) {
        if self.open {
            self.close_side_effects();
        } else {
            self.open_side_effects();
        }
        self.open = !self.open;
    }

    /// 閉側の要素列: メニューが無ければ何もしない。両ノードがあれば
    /// 両フラグの bit0 を落とし、後片付け、2つの大域フラグ立て、入力受付の
    /// 通知、効果音の停止と差し替え・再生、ランダム効果の開始、タイル有効化、
    /// イメージ空間モディファイアの解決と適用、係数の初期化、係数フラグの解除。
    fn close_side_effects(&mut self) {
        if !self.menu_present {
            return;
        }
        if self.nodes_present {
            self.node_a_flags &= !1;
            self.node_b_flags &= !1;
            self.fx_events.push("clear_node_flags".into());
        }
        self.fx_events.push("cleanup".into());
        self.closed_flag = true;
        self.fx_events.push("set_closed_flag".into());
        self.access_flag = true;
        self.fx_events.push("set_access_flag".into());
        self.fx_events.push("notify_input(1,1)".into());
        self.fx_events.push("sound_stop".into());
        self.fx_events.push("sound_reset".into());
        self.fx_events.push("sound_load_close".into());
        self.fx_events.push("sound_play".into());
        self.fx_events.push("start_random_effect".into());
        self.fx_events.push("activate_tile".into());
        let modifier = if !self.image_space_flag {
            self.fx_events.push("modifier_none".into());
            false
        } else if self.image_space_held {
            self.fx_events.push("modifier_held".into());
            true
        } else {
            self.fx_events.push("modifier_create".into());
            true
        };
        self.fx_events
            .push(if modifier { "apply_modifier_some".into() } else { "apply_modifier_none".into() });
        self.image_space_factor = 0.0;
        self.image_space_flag = false;
    }

    /// 開側の要素列: プレイヤーの掲げ状態で両ノードの bit0 を立て/落とし、
    /// アニメーションがあれば再生状態に応じた準備とグループ再生 (第1・第2)、
    /// 三人称なら追加再生。メニューがある場合は効果音の取得・再生と保持音の
    /// 停止・リセット、追加ノード3件の bit0 立て、後処理2件、大域フラグの
    /// 解除と係数フラグ立てを行う。
    fn open_side_effects(&mut self) {
        let on = self.player_raised;
        if self.nodes_present {
            if on {
                self.node_a_flags |= 1;
                self.node_b_flags |= 1;
            } else {
                self.node_a_flags &= !1;
                self.node_b_flags &= !1;
            }
            self.fx_events.push("set_node_flags".into());
        }
        if self.anim_present {
            if !self.anim_playing {
                self.fx_events.push("anim_prepare".into());
            }
            self.fx_events.push("anim_play_first".into());
            self.fx_events.push("anim_play_second".into());
            if self.third_person {
                self.fx_events.push("anim_play_third_person".into());
            }
        }
        if self.menu_present {
            self.fx_events.push("sound_load_access_down".into());
            self.fx_events.push("sound_play".into());
            self.fx_events.push("sound_stop".into());
            self.fx_events.push("sound_reset".into());
            for f in self.extra_node_flags.iter_mut() {
                *f |= 1;
            }
            self.fx_events.push("set_extra_node_flags".into());
            self.fx_events.push("post_access_a".into());
            self.fx_events.push("post_access_b".into());
            self.access_flag = false;
            self.image_space_flag = true;
        }
    }

    /// ページを切り替える。選択行はリセットされる。
    pub fn switch_page(&mut self, page: PipPage) {
        self.page = page;
        self.selection = 0;
    }

    /// 現在ページの行数。
    pub fn row_count(&self) -> usize {
        match self.page {
            PipPage::Stats => match self.stats_tab {
                StatsTab::Special => 7,
                StatsTab::Skills => 14,
                _ => 0,
            },
            PipPage::Items => self
                .item_rows
                .iter()
                .filter(|r| r.category == self.items_tab)
                .count(),
            PipPage::Data => match self.data_tab {
                DataTab::Quests => self.quest_rows.len(),
                DataTab::Radio => self.radio_stations.len(),
                DataTab::WorldMap => self
                    .world_markers
                    .iter()
                    .filter(|m| m.discovered)
                    .count(),
                DataTab::Notes => self.notes.len(),
                DataTab::LocalMap => 0,
            },
        }
    }

    /// 選択を 1 つ進める (末尾でクランプ)。
    pub fn select_next(&mut self) {
        let n = self.row_count();
        if n > 0 && self.selection + 1 < n {
            self.selection += 1;
        }
    }

    /// 選択を 1 つ戻す。
    pub fn select_prev(&mut self) {
        self.selection = self.selection.saturating_sub(1);
    }

    /// Items ページの行をインベントリ + カタログから再構築する。
    /// `catalog` はレコード由来の静的情報 (カテゴリ/重量/価値) を引く。
    pub fn refresh_items<F: Fn(FormId) -> Option<PipItemInfo>>(
        &mut self,
        inventory: &PlayerInventory,
        catalog: F,
    ) {
        let mut rows = Vec::new();
        for entry in inventory.iter() {
            if let Some(info) = catalog(entry.form_id) {
                rows.push(PipItemRow {
                    form_id: entry.form_id,
                    name: entry.name.clone(),
                    count: entry.count,
                    weight_each: info.weight,
                    value_each: info.value,
                    category: info.category,
                });
            }
        }
        rows.sort_by(|a, b| a.name.cmp(&b.name));
        self.item_rows = rows;
        let n = self.row_count();
        if self.selection >= n {
            self.selection = n.saturating_sub(1);
        }
    }

    /// 所持重量の合計 (全カテゴリ)。
    pub fn total_carried_weight(&self) -> f32 {
        self.item_rows.iter().map(|r| r.total_weight()).sum()
    }

    /// Data ページのクエスト行を QuestManager から再構築する。
    /// 表示対象は「開始済み (ステージ > 0) で未完了」および完了済みクエスト。
    pub fn refresh_quests(&mut self, quests: &QuestManager, names: &HashMap<FormId, String>) {
        let mut rows = Vec::new();
        for (form_id, name) in names {
            let stage = quests.get_stage(*form_id);
            let completed = quests.is_quest_completed(*form_id);
            if stage == 0 && !completed {
                continue;
            }
            let mut objectives = Vec::new();
            if let Some(record) = quests.get_quest(*form_id) {
                for obj in &record.objectives {
                    let state = if quests.is_objective_failed(*form_id, obj.index) {
                        ObjectiveState::Failed
                    } else if quests.is_objective_completed(*form_id, obj.index) {
                        ObjectiveState::Completed
                    } else if quests.is_objective_displayed(*form_id, obj.index) {
                        ObjectiveState::Displayed
                    } else {
                        continue;
                    };
                    objectives.push((obj.index, obj.text.clone(), state));
                }
            }
            rows.push(PipQuestRow {
                form_id: *form_id,
                name: name.clone(),
                completed,
                objectives,
            });
        }
        rows.sort_by(|a, b| a.name.cmp(&b.name));
        self.quest_rows = rows;
    }

    /// ラジオを選局する。圏外の局は選局状態にならない (原典: 雑音のみ)。
    /// 既に選局中の局を再選択すると停止する。
    pub fn tune_radio(&mut self, index: usize) -> bool {
        match self.radio_stations.get(index) {
            Some(st) if st.in_range => {
                if self.radio_active == Some(index) {
                    self.radio_active = None;
                } else {
                    self.radio_active = Some(index);
                }
                true
            }
            _ => false,
        }
    }

    /// ファストトラベル可能なマーカーだけを返す (発見済み)。
    pub fn fast_travel_targets(&self) -> Vec<&PipMapMarker> {
        self.world_markers
            .iter()
            .filter(|m| m.discovered && m.can_fast_travel)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> PipBoyState {
        let mut s = PipBoyState::new();
        let mut inv = PlayerInventory::new();
        inv.add_item(FormId(0x1), 2, "10mm Pistol");
        inv.add_item(FormId(0x2), 5, "Stimpak");
        inv.add_item(FormId(0x3), 40, "10mm Round");
        s.refresh_items(&inv, |id| match id {
            FormId(0x1) => Some(PipItemInfo {
                category: ItemCategory::Weapons,
                weight: 3.0,
                value: 50,
            }),
            FormId(0x2) => Some(PipItemInfo {
                category: ItemCategory::Aid,
                weight: 0.0,
                value: 25,
            }),
            FormId(0x3) => Some(PipItemInfo {
                category: ItemCategory::Ammo,
                weight: 0.0,
                value: 1,
            }),
            _ => None,
        });
        s
    }

    #[test]
    fn items_grouping_and_weight() {
        let mut s = sample_state();
        assert_eq!(s.total_carried_weight(), 6.0);
        s.switch_page(PipPage::Items);
        assert_eq!(s.row_count(), 1); // Weapons
        s.items_tab = ItemCategory::Aid;
        assert_eq!(s.row_count(), 1);
        s.items_tab = ItemCategory::Ammo;
        assert_eq!(s.row_count(), 1);
        assert_eq!(s.item_rows[0].total_value(), 100); // 10mm Pistol x2 (名前順で先頭)
    }

    #[test]
    fn toggle_close_side_effects_order() {
        let mut s = PipBoyState::new();
        s.open = true;
        s.menu_present = true;
        s.nodes_present = true;
        s.node_a_flags = 1;
        s.node_b_flags = 1;
        s.image_space_flag = true;
        s.image_space_factor = 2.5;
        s.toggle();
        assert!(!s.open);
        assert_eq!(s.node_a_flags, 0);
        assert_eq!(s.node_b_flags, 0);
        assert!(s.closed_flag && s.access_flag);
        assert_eq!(s.image_space_factor, 0.0);
        assert!(!s.image_space_flag);
        assert_eq!(
            s.fx_events,
            vec![
                "clear_node_flags", "cleanup", "set_closed_flag", "set_access_flag",
                "notify_input(1,1)", "sound_stop", "sound_reset", "sound_load_close",
                "sound_play", "start_random_effect", "activate_tile", "modifier_create",
                "apply_modifier_some",
            ]
        );
    }

    #[test]
    fn toggle_without_menu_has_no_side_effects() {
        let mut s = PipBoyState::new();
        s.open = true;
        s.toggle();
        assert!(!s.open);
        assert!(s.fx_events.is_empty());
    }

    #[test]
    fn toggle_open_side_effects_order() {
        let mut s = PipBoyState::new();
        s.menu_present = true;
        s.nodes_present = true;
        s.player_raised = true;
        s.anim_present = true;
        s.third_person = true;
        s.access_flag = true;
        s.toggle();
        assert!(s.open);
        assert_eq!(s.node_a_flags, 1);
        assert_eq!(s.node_b_flags, 1);
        assert_eq!(s.extra_node_flags, [1, 1, 1]);
        assert!(!s.access_flag);
        assert!(s.image_space_flag);
        assert_eq!(
            s.fx_events,
            vec![
                "set_node_flags", "anim_prepare", "anim_play_first", "anim_play_second",
                "anim_play_third_person", "sound_load_access_down", "sound_play",
                "sound_stop", "sound_reset", "set_extra_node_flags", "post_access_a",
                "post_access_b",
            ]
        );
    }

    #[test]
    fn radio_tuning_rules() {
        let mut s = PipBoyState::new();
        s.radio_stations = vec![
            PipRadioStation {
                name: "Galaxy News Radio".to_string(),
                in_range: true,
            },
            PipRadioStation {
                name: "Enclave Radio".to_string(),
                in_range: false,
            },
        ];
        assert!(s.tune_radio(0));
        assert_eq!(s.radio_active, Some(0));
        // 圏外は選局できない
        assert!(!s.tune_radio(1));
        assert_eq!(s.radio_active, Some(0));
        // 再選択で停止
        assert!(s.tune_radio(0));
        assert_eq!(s.radio_active, None);
    }

    #[test]
    fn selection_clamps() {
        let mut s = sample_state();
        s.switch_page(PipPage::Items);
        s.select_next();
        assert_eq!(s.selection, 0); // Weapons は 1 行のみ
        s.switch_page(PipPage::Stats);
        s.stats_tab = StatsTab::Skills;
        for _ in 0..20 {
            s.select_next();
        }
        assert_eq!(s.selection, 13);
        s.select_prev();
        assert_eq!(s.selection, 12);
    }
}
