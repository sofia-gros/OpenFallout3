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

use crate::inventory::PlayerInventory;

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
        }
    }
}

impl PipBoyState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pip-Boy を開く/閉じる。開くときは前回のページを保持する (原典挙動)。
    pub fn toggle(&mut self) {
        self.open = !self.open;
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
