//! リスト破棄とフィルタ適用。正典根拠: f3blk_00660000_o2.cpp
//! 00661050 (27553-27641), 00661720 (15880-15927), 00661d80 (13349-13429),
//! 00662c00 (17387-17467), 00662fb0 (27476-27552), 006633e0 (27399-27475),
//! 00663810 (25234-25308)。
//! 破棄ループ本体は 4 変種で共通: 抑制フラグが無ければ値オブジェクトを
//! 破棄し、所有ビットがあれば補助データを解体+解放し、項目を解放し、
//! ノードを解体+解放する。違いは末尾処理の順序と呼出先だけであり、
//! それを変種ごとに正典どおりに分ける。

/// 連結リストの 1 項目 (値オブジェクトと補助データの有無)。
#[derive(Clone, Copy, Default)]
pub struct ListItem {
    /// 値オブジェクトがあるか。
    pub has_value: bool,
    /// 補助データがあるか。
    pub has_data: bool,
}

/// 破棄対象リストのモデル。
pub struct ClearList {
    /// ノード列の項目 (走査順)。
    pub items: Vec<ListItem>,
    /// 先頭に別置きされる項目。
    pub head: Option<ListItem>,
    /// 所有ビット (フラグワードの bit1)。
    pub own_bit: bool,
    /// 値破棄を抑制する大域フラグ。
    pub suppress_delete: bool,
    /// 浮動小数フィールド (破棄後に 0.0 になる)。
    pub value_field: f32,
    /// 項目数 (破棄後に 0 になる)。
    pub count: u16,
    /// 短いカウンタ (00661d80/00662c00 で 0 になる)。
    pub short_count: i16,
    /// タイルがあるか。
    pub has_tile: bool,
    /// 選択インデックス (00661720 で末尾処理の間に 0 になる)。
    pub selection: i32,
    /// 汎用フィールド (00661050/00661d80/00662c00 で末尾処理の間に 0 になる)。
    pub field10: i32,
    /// シーム呼出の記録 (順序検証用)。
    pub log: Vec<String>,
}

impl ClearList {
    /// 空のリスト。
    pub fn new() -> Self {
        ClearList {
            items: Vec::new(),
            head: None,
            own_bit: false,
            suppress_delete: false,
            value_field: 0.0,
            count: 0,
            short_count: 0,
            has_tile: false,
            selection: 0,
            field10: 0,
            log: Vec::new(),
        }
    }

    fn destroy_item(&mut self, item: ListItem, via_destroy: bool) {
        if !self.suppress_delete && item.has_value {
            self.log.push(if via_destroy { "destroy_value".into() } else { "delete_value".into() });
        }
        if self.own_bit && item.has_data {
            self.log.push("teardown_data".into());
            self.log.push("free_data".into());
        }
        self.log.push("free_item".into());
    }

    fn destroy_chain(&mut self, via_destroy: bool) {
        let items = std::mem::take(&mut self.items);
        for item in items {
            self.destroy_item(item, via_destroy);
            self.log.push("free_node".into());
        }
        if let Some(head) = self.head.take() {
            self.destroy_item(head, via_destroy);
        }
    }

    fn tile_zero_write(&mut self) {
        if self.has_tile {
            self.log.push("tile_write_zero".into());
        }
    }

    /// 正典 00661050: 破棄後 value=0/entry=0/count=0、タイルの有無に
    /// かかわらず 後処理1 → field10=0 → 後処理2 の順。
    pub fn clear_node_list(&mut self) {
        self.destroy_chain(false);
        self.value_field = 0.0;
        self.count = 0;
        self.tile_zero_write();
        self.log.push("tail_first".into());
        self.field10 = 0;
        self.log.push("field10_zero".into());
        self.log.push("tail_second".into());
    }

    /// 正典 00661720: 破棄後 value/head/count=0、タイルがあれば
    /// trait=0.0f 書込、後処理1、selection=0、後処理2 の順。
    /// 値の破棄は delete でなく destroy(1) 呼出。
    pub fn clear_list_b(&mut self) {
        self.destroy_chain(true);
        self.value_field = 0.0;
        self.count = 0;
        self.tile_zero_write();
        self.log.push("tail_first".into());
        self.selection = 0;
        self.log.push("selection_zero".into());
        self.log.push("tail_second".into());
    }

    /// 正典 00661d80: 破棄後 value=0/head=0/short_count=0、タイル書込、
    /// 後処理1、field10=0、後処理2 の順。
    pub fn clear_list_a(&mut self) {
        self.destroy_chain(false);
        self.value_field = 0.0;
        self.short_count = 0;
        self.tile_zero_write();
        self.log.push("tail_first".into());
        self.field10 = 0;
        self.log.push("field10_zero".into());
        self.log.push("tail_second".into());
    }

    /// 正典 00662c00: 00661d80 と同型で、後処理1 がスクロール刻み
    /// 再計算、後処理2 が別呼出先になる変種。
    pub fn clear_list_a_variant(&mut self) {
        self.destroy_chain(false);
        self.value_field = 0.0;
        self.short_count = 0;
        self.tile_zero_write();
        self.log.push("tail_scroll_recalc".into());
        self.field10 = 0;
        self.log.push("field10_zero".into());
        self.log.push("tail_second".into());
    }
}

/// フィルタ対象の 1 項目。
pub struct FilterItem {
    /// オブジェクト識別子 (選択対象との同一性判定用)。
    pub obj: i32,
    /// フィルタへ渡すデータ値。
    pub data: i32,
    /// 除外されたか。
    pub filtered: bool,
    /// 書かれた連番 trait (除外時は -1.0)。
    pub index_trait: f32,
}

/// フィルタ適用先リストのモデル。
pub struct FilterList {
    /// 項目列 (走査順)。
    pub items: Vec<FilterItem>,
    /// 現在の選択オブジェクト (無ければ None)。
    pub selected: Option<i32>,
    /// 項目数 (再計算される)。
    pub count: u16,
    /// 浮動小数フィールド (先頭で 0.0 になる)。
    pub value_field: f32,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl FilterList {
    fn apply_filter_core(
        &mut self,
        filter: Option<&dyn Fn(i32) -> bool>,
        get_at: &mut dyn FnMut(i32) -> Option<i32>,
        total_count: &mut dyn FnMut() -> i32,
        tail_first_label: &str,
        tail_second_label: &str,
    ) {
        let mut num_filtered: u32 = 0;
        let mut sel_index: i32 = -1;
        self.value_field = 0.0;
        self.count = 0;
        let mut selected = self.selected;
        for item in self.items.iter_mut() {
            item.filtered = matches!(filter, Some(f) if f(item.data));
            if item.filtered {
                if Some(item.obj) == selected {
                    sel_index = item.index_trait as i32;
                    selected = None;
                }
                item.index_trait = -1.0;
                num_filtered += 1;
            } else {
                if sel_index >= 0 && (self.count as i32) == sel_index {
                    selected = Some(item.obj);
                }
                let index = self.count;
                self.count += 1;
                item.index_trait = index as f32;
                self.log.push(format!("refresh_item:{}", item.obj));
            }
        }
        self.selected = selected;
        self.log.push(format!("write_num_filtered:{}", num_filtered));
        self.log.push(tail_first_label.into());
        if self.selected.is_none() {
            if sel_index >= 0 {
                self.selected = get_at(sel_index);
            }
            if self.selected.is_none() && sel_index >= 0 {
                let last = total_count() - 1;
                self.selected = get_at(last);
            }
        }
        self.log.push(tail_second_label.into());
    }

    /// 正典 00662fb0: 後処理は 再選択の前 (tail_first) と後 (tail_second)。
    pub fn apply_filter(
        &mut self,
        filter: Option<&dyn Fn(i32) -> bool>,
        get_at: &mut dyn FnMut(i32) -> Option<i32>,
        total_count: &mut dyn FnMut() -> i32,
    ) {
        self.apply_filter_core(filter, get_at, total_count, "tail_first", "tail_second");
    }

    /// 正典 006633e0: 同型で末尾呼出先が異なる変種。
    pub fn apply_filter_variant_b(
        &mut self,
        filter: Option<&dyn Fn(i32) -> bool>,
        get_at: &mut dyn FnMut(i32) -> Option<i32>,
        total_count: &mut dyn FnMut() -> i32,
    ) {
        self.apply_filter_core(filter, get_at, total_count, "tail_first_b", "tail_second_b");
    }

    /// 正典 00663810: 同型で末尾呼出先が異なる変種。
    pub fn apply_filter_variant_c(
        &mut self,
        filter: Option<&dyn Fn(i32) -> bool>,
        get_at: &mut dyn FnMut(i32) -> Option<i32>,
        total_count: &mut dyn FnMut() -> i32,
    ) {
        self.apply_filter_core(filter, get_at, total_count, "tail_first_c", "tail_second_c");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_node_list_order() {
        let mut l = ClearList::new();
        l.items = vec![ListItem { has_value: true, has_data: true }];
        l.own_bit = true;
        l.has_tile = true;
        l.field10 = 7;
        l.clear_node_list();
        assert_eq!(
            l.log,
            vec!["delete_value", "teardown_data", "free_data", "free_item", "free_node", "tile_write_zero", "tail_first", "field10_zero", "tail_second"]
        );
        assert_eq!(l.field10, 0);
        assert_eq!(l.count, 0);
    }

    #[test]
    fn clear_list_b_selection_between_tails() {
        let mut l = ClearList::new();
        l.has_tile = true;
        l.selection = 3;
        l.clear_list_b();
        assert_eq!(l.log, vec!["tile_write_zero", "tail_first", "selection_zero", "tail_second"]);
        assert_eq!(l.selection, 0);
    }

    #[test]
    fn filter_reindexes_and_reselects() {
        let mut l = FilterList {
            items: vec![
                FilterItem { obj: 1, data: 10, filtered: false, index_trait: 0.0 },
                FilterItem { obj: 2, data: 20, filtered: false, index_trait: 1.0 },
                FilterItem { obj: 3, data: 30, filtered: false, index_trait: 2.0 },
            ],
            selected: Some(2),
            count: 3,
            value_field: 9.0,
            log: Vec::new(),
        };
        let f = |d: i32| d == 20;
        let mut get_at = |i: i32| if i == 1 { Some(3) } else { None };
        let mut total = || 2;
        l.apply_filter(Some(&f), &mut get_at, &mut total);
        assert_eq!(l.count, 2);
        assert_eq!(l.items[0].index_trait, 0.0);
        assert_eq!(l.items[1].index_trait, -1.0);
        assert_eq!(l.items[2].index_trait, 1.0);
        assert_eq!(l.selected, Some(3));
        assert_eq!(l.value_field, 0.0);
    }
}
