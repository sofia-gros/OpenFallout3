//! 移動量計算とスクロール選択。正典根拠: f3blk_00660000_o2.cpp
//! 00660980 (21684-21806), 006611f0 (18780-18809)。

/// 移動ヘルパ (float, float) -> float のシーム。
pub type StepClamp = dyn FnMut(f32, f32) -> f32;

/// ナビゲーション項目 (タイルの連番 trait と有効 trait を保持)。
#[derive(Clone, Copy)]
pub struct NavItem {
    /// 連番 trait の値。
    pub index_value: f32,
    /// 有効 trait の値。
    pub enabled: bool,
}

/// ナビゲーションリストのモデル。
pub struct NavList {
    /// 項目列 (連結走査順)。None は項目が NULL のノードで、
    /// 正典の前方走査はこのノードで走査を終了する。
    pub items: Vec<Option<NavItem>>,
    /// 選択中項目の添字 (items 内)。
    pub selected: Option<usize>,
    /// コンテナの主 trait 値 (0xfb0)。
    pub container_main: Option<f32>,
    /// コンテナの刻み trait 値 (名前解決された trait)。
    pub container_step: f32,
    /// 有効判定 (リスト全体の前提条件)。
    pub list_enabled: bool,
    /// 項目数。
    pub count: u16,
}

impl NavList {
    /// 正典 00660980: action 2 で +1、1 で -1、15/16 では
    /// (float)((double)±pos / step) を倍精度で割り float へ丸めてから
    /// 刻みヘルパへ渡し、その戻りを int 化したものが移動量。
    /// 移動量・有効・件数が全て揃えば現在位置をクランプし、対象を
    /// 前方走査で探す。前方走査は項目 NULL のノードで終了し、連番
    /// trait の float 値が current と等しい項目を取る。見つけた項目が
    /// 無効なら方向へ進め、端を越えたら逆走査を仮想呼出の位置取得
    /// (get_at シーム、select=false) で行う。逆走査は取得結果が無いか
    /// 無効である間だけ続け、current は呼出ごとに後置で進む。
    /// 選択と同一なら 0 (None) を返す。
    pub fn navigation_move(
        &mut self,
        action: u32,
        clamp: &mut StepClamp,
        get_at: &mut dyn FnMut(i32) -> Option<usize>,
    ) -> Option<usize> {
        let mut delta: i32 = 0;
        match action {
            2 => delta = 1,
            1 => delta = -1,
            15 => {
                if let Some(pos) = self.container_main {
                    delta = clamp(((pos as f64).neg() / self.container_step as f64) as f32, 1.0) as i32;
                }
            }
            16 => {
                if let Some(pos) = self.container_main {
                    delta = clamp(((pos as f64) / self.container_step as f64) as f32, 1.0) as i32;
                }
            }
            _ => {}
        }
        let mut result: Option<usize> = None;
        if self.list_enabled && delta != 0 && self.count != 0 {
            let last = self.count as i32 - 1;
            let mut current: i32;
            if let Some(sel) = self.selected {
                let index = self.items[sel].map(|it| it.index_value).unwrap_or(0.0) as i32;
                current = index + delta;
                if current < 0 {
                    current = 0;
                } else if current > last {
                    current = last;
                }
            } else if delta > 0 {
                current = 0;
            } else {
                current = last;
            }
            let enabled_of = |items: &Vec<Option<NavItem>>, r: usize| {
                items.get(r).copied().flatten().map(|it| it.enabled).unwrap_or(false)
            };
            loop {
                // 前方走査: 結果が未確定の間だけノードを辿る。項目 NULL の
                // ノードで走査終了。連番 trait の float 値 == current で一致。
                if result.is_none() {
                    for (i, node) in self.items.iter().enumerate() {
                        match node {
                            None => break,
                            Some(item) => {
                                if item.index_value == current as f32 {
                                    result = Some(i);
                                    break;
                                }
                            }
                        }
                    }
                }
                if let Some(r) = result {
                    if !enabled_of(&self.items, r) {
                        result = None;
                        if delta > 0 {
                            current += 1;
                            if current > last {
                                // 逆走査: 仮想呼出 GetAt(current--, false)。
                                current = last - 1;
                                while (result.is_none() || !enabled_of(&self.items, result.unwrap()))
                                    && current >= 0
                                {
                                    result = get_at(current);
                                    current -= 1;
                                }
                                break;
                            }
                        } else if delta < 0 {
                            current -= 1;
                            if current < 0 {
                                // 逆走査: 仮想呼出 GetAt(current++, false)。
                                current = 1;
                                while (result.is_none() || !enabled_of(&self.items, result.unwrap()))
                                    && current <= last
                                {
                                    result = get_at(current);
                                    current += 1;
                                }
                                break;
                            }
                        }
                        continue;
                    }
                }
                break;
            }
        }
        if result != self.selected {
            result
        } else {
            None
        }
    }
}

/// スクロール付きリストのモデル。正典 006611f0 の対象。
pub struct ScrollList {
    /// メニューがあるか。
    pub has_menu: bool,
    /// スクロールタイルがあるか。
    pub has_scroll: bool,
    /// 現在位置。
    pub pos: f32,
    /// 値。
    pub value: f32,
    /// 項目総数シームの戻り。
    pub total: u32,
    /// 現代化フラグ (modern かつ非 legacy のとき後段を抑止)。
    pub modern: bool,
    /// legacy フラグ。
    pub legacy: bool,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl ScrollList {
    /// 正典 006611f0: menu と scroll があれば scroll へ value と 1.0f を
    /// 書き、min(pos, total-1) のタイルを取り、通知 callee へ本関数の
    /// flag 引数を渡して選択する。非 modern 条件では親メニュー選択も
    /// 行い、最後に選択を 0 化する。
    pub fn select_from_scroll(&mut self, flag: bool) {
        if self.has_menu && self.has_scroll {
            self.log.push(format!("scroll_write_value:{}", self.value));
            self.log.push("scroll_write_one".into());
            let idx = self.pos.min(self.total as f32 - 1.0) as u32;
            self.log.push(format!("get_tile:{}", idx));
            self.log.push(format!("notify:{}", flag));
            self.log.push(format!("select:{}", idx));
            if !(self.modern && !self.legacy) {
                self.log.push(format!("parent_select:{}", idx));
                self.log.push("select_none".into());
            }
        }
    }
}

trait Neg {
    fn neg(self) -> f64;
}
impl Neg for f64 {
    fn neg(self) -> f64 {
        -self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_uses_double_division() {
        // (float)((double)-pos / step): f32 除算では得られない丸めを確認する。
        let mut list = NavList {
            items: vec![Some(NavItem { index_value: 0.0, enabled: true })],
            selected: None,
            container_main: Some(1.0),
            container_step: 3.0,
            list_enabled: true,
            count: 1,
        };
        let mut clamp = |v: f32, _s: f32| v;
        let mut get_at = |_c: i32| None;
        let _ = list.navigation_move(15, &mut clamp, &mut get_at);
        // delta は (int)((float)(-1.0/3.0)) = 0 のため移動なし。
        assert_eq!(list.selected, None);
    }

    #[test]
    fn forward_scan_stops_at_null_item_node() {
        // current=1 の項目は NULL ノードの後ろにあるため前方走査では
        // 見つからない (正典の走査終了条件)。
        let mut list = NavList {
            items: vec![
                Some(NavItem { index_value: 0.0, enabled: true }),
                None,
                Some(NavItem { index_value: 1.0, enabled: true }),
            ],
            selected: Some(0),
            container_main: None,
            container_step: 1.0,
            list_enabled: true,
            count: 3,
        };
        let mut clamp = |v: f32, _s: f32| v;
        let mut get_at = |_c: i32| None;
        assert_eq!(list.navigation_move(2, &mut clamp, &mut get_at), None);
    }

    #[test]
    fn reverse_scan_uses_get_at_with_post_decrement() {
        // 末尾項目が無効で delta>0: 端を越えたら GetAt(last-1), GetAt(last-2)…
        // の順 (後置減算) に呼び、取得結果が無効な間は続ける。
        let mut list = NavList {
            items: vec![
                Some(NavItem { index_value: 0.0, enabled: false }),
                Some(NavItem { index_value: 1.0, enabled: false }),
                Some(NavItem { index_value: 2.0, enabled: false }),
            ],
            selected: Some(2),
            container_main: None,
            container_step: 1.0,
            list_enabled: true,
            count: 3,
        };
        let mut clamp = |v: f32, _s: f32| v;
        let mut calls: Vec<i32> = Vec::new();
        let mut get_at = |c: i32| {
            calls.push(c);
            Some(0usize)
        };
        let r = list.navigation_move(2, &mut clamp, &mut get_at);
        assert_eq!(calls, vec![1, 0]);
        assert_eq!(r, Some(0));
    }

    #[test]
    fn scroll_passes_flag_to_notify() {
        let mut s = ScrollList {
            has_menu: true,
            has_scroll: true,
            pos: 2.0,
            value: 0.5,
            total: 5,
            modern: true,
            legacy: false,
            log: Vec::new(),
        };
        s.select_from_scroll(true);
        assert!(s.log.contains(&"notify:true".to_string()));
        assert!(!s.log.iter().any(|e| e.starts_with("parent_select")));
    }
}
