//! 複数対象トレッド変換コントローラの項目操作群。
//!
//! 項目配列・リンク配列に対する検索、スロット書込み、活動時間範囲の
//! 一斉設定、およびブレンド結果の対象ノードへの反映を扱う。

/// 検索で見つからなかったときに返す無効な項目番号。
pub const INVALID_INDEX: u16 = u16::MAX;

/// トレッド項目。補間器参照と対象へのフラグを持つ対象を模す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreadEntry {
    /// スロット先頭の 16 ビット値。
    pub head_value: u16,
    /// 項目の主参照（オフセット 4 相当）。`None` は空き。
    pub primary: Option<usize>,
    /// 項目の副参照（オフセット 8 相当）。
    pub secondary: Option<usize>,
    /// 名前文字列（名前検索用）。
    pub name: Option<String>,
    /// 活動時間範囲（開始, 終了）。
    pub active_range: (f32, f32),
}

/// 参照先オブジェクトのフラグ語。スロット書込みで 0x80 が立つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaggedTarget {
    /// フラグ語（オフセット 0x30 相当）。
    pub flags: i32,
}

/// 複数対象トレッド変換コントローラの下書きモデル。
#[derive(Clone, Debug, Default)]
pub struct TreadController {
    /// 項目配列。
    pub entries: Vec<TreadEntry>,
    /// リンク先ハンドル配列（リンク検索用、項目とは別配列）。
    pub link_handles: Vec<Option<usize>>,
}

impl TreadController {
    /// 指定番号の項目の補間器参照を取り出す（項目そのものへの参照を返す原典相当）。
    pub fn interpolator_at(&mut self, index: u16) -> Option<&mut TreadEntry> {
        self.entries.get_mut(index as usize)
    }

    /// 指定番号の項目を返す。引数の余分な 4 値は原典でも使われない。
    pub fn entry_at(&self, index: u16) -> Option<&TreadEntry> {
        self.entries.get(index as usize)
    }

    /// 項目番号の補間器を空の一時保持へ移して消去する。
    /// 戻り値は消去前に保持していた主参照（解放される参照）。
    pub fn clear_interpolator(&mut self, index: u32) -> Option<usize> {
        let entry = self.entries.get_mut(index as usize)?;
        let held = entry.primary.take();
        entry.secondary = None;
        held
    }

    /// 全項目へ活動時間範囲を先頭から順に設定する。
    pub fn set_active_time_range_all(&mut self, start: f32, end: f32) {
        let mut us: u16 = 0;
        let num = self.entries.len() as u16;
        if us < num {
            loop {
                self.entries[us as usize].active_range = (start, end);
                us += 1;
                if !(us < num) {
                    break;
                }
            }
        }
    }

    /// 主参照の 32 ビット値が引数（16 ビットを 32 ビット化）と一致する最初の項目番号。
    /// 比較は主参照を `u32` 化した値と、引数を符号なし 32 ビット化した値で行う。
    pub fn find_index_by_value(&self, value: u16) -> u16 {
        let mut i: u16 = 0;
        let n = self.entries.len() as u16;
        if i < n {
            loop {
                if self.entries[i as usize].primary.map(|p| p as u32) == Some(value as u32) {
                    return i;
                }
                i += 1;
                if !(i < n) {
                    break;
                }
            }
        }
        INVALID_INDEX
    }

    /// 指定項目の第 3 要素（副参照の先の第 3 要素相当）を返すシーム。
    /// 原典は項目→ポインタ配列→要素[2] をたどる。ここでは副参照をそのまま返す。
    pub fn third_element_of(&self, index: u16) -> Option<usize> {
        self.entries.get(index as usize).and_then(|e| e.secondary)
    }

    /// 名前で項目を検索する。名前が `None` なら無効番号。
    pub fn find_by_name(&self, name: Option<&str>) -> u16 {
        let Some(name) = name else { return INVALID_INDEX };
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.primary.is_some() {
                if entry.name.as_deref() == Some(name) {
                    return index as u16;
                }
            }
        }
        INVALID_INDEX
    }

    /// リンクハンドルが一致する最初のリンク番号。
    pub fn find_link_index(&self, handle: usize) -> u16 {
        for (us, link) in self.link_handles.iter().enumerate() {
            if let Some(h) = link {
                if *h == handle {
                    return us as u16;
                }
            }
        }
        INVALID_INDEX
    }

    /// スロットへ主参照・副参照・先頭値を書き、主参照先に 0x80 を立てる。
    pub fn set_slot_entry(
        &mut self,
        index: u16,
        primary: Option<&mut FlaggedTarget>,
        head: u16,
        secondary: Option<usize>,
        primary_id: Option<usize>,
    ) {
        if let Some(e) = self.entries.get_mut(index as usize) {
            e.primary = primary_id;
            e.secondary = secondary;
            e.head_value = head;
        }
        if let Some(t) = primary {
            t.flags |= 0x80;
        }
    }

    /// スロットの主参照だけを書き換え、参照先に 0x80 を立てる。
    pub fn set_slot_value(
        &mut self,
        index: u16,
        value: Option<&mut FlaggedTarget>,
        value_id: Option<usize>,
    ) {
        if let Some(e) = self.entries.get_mut(index as usize) {
            e.primary = value_id;
        }
        if let Some(t) = value {
            t.flags |= 0x80;
        }
    }

    /// 空き（主参照なし）の最初の項目へ対象を登録し、その番号を返す。
    pub fn register_into_free_slot(
        &mut self,
        target: &mut FlaggedTarget,
        id: u16,
        value: Option<usize>,
        target_id: Option<usize>,
    ) -> u16 {
        for (index, entry) in self.entries.iter_mut().enumerate() {
            if entry.primary.is_none() {
                entry.secondary = value;
                entry.head_value = id;
                entry.primary = target_id;
                target.flags |= 0x80;
                return index as u16;
            }
        }
        INVALID_INDEX
    }
}

/// ブレンド入力 1 件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendInput {
    /// 更新が成功したかどうかと重みを持つ。
    pub updated: bool,
    /// ブレンド重み。
    pub weight: f32,
}

/// リンク先ノードへ書き込む変換。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkNodeTransform {
    /// 位置。
    pub position: [f32; 3],
}

/// リンク 1 件（対象番号、ノード有効フラグ、2 組の位置）。
#[derive(Clone, Debug, PartialEq)]
pub struct TreadLink {
    /// ブレンド番号。
    pub index: i32,
    /// ノードが有効かどうか。
    pub node_active: bool,
    /// 位置 0。
    pub position0: [f32; 3],
    /// 位置 1。
    pub position1: [f32; 3],
    /// 書き込み先ノード変換。
    pub node: LinkNodeTransform,
}

/// コントローラ全体が有効なときだけ、ブレンド結果をリンク先へ反映する。
/// 位置は `position0 * (1 - weight) + position1 * weight`。
/// 回転の球面補間は名前つきシームとして呼び出し側に残す（部分着地）。
pub fn apply_tread_blends(controller_active: bool, blends: &[BlendInput], links: &mut [TreadLink]) {
    if controller_active {
        for (i, blend) in blends.iter().enumerate() {
            if blend.updated {
                let weight = blend.weight;
                for link in links.iter_mut() {
                    if i as i32 == link.index && link.node_active {
                        let complement = 1.0 - weight;
                        let mut position = [0.0f32; 3];
                        for k in 0..3 {
                            let weighted = link.position1[k] * weight;
                            position[k] = link.position0[k] * complement + weighted;
                        }
                        link.node.position = position;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl() -> TreadController {
        TreadController {
            entries: vec![
                TreadEntry { primary: Some(7), name: Some("a".into()), ..Default::default() },
                TreadEntry { primary: None, ..Default::default() },
                TreadEntry { primary: Some(9), name: Some("b".into()), ..Default::default() },
            ],
            link_handles: vec![None, Some(42)],
        }
    }

    #[test]
    fn find_literals() {
        let c = ctrl();
        assert_eq!(c.find_index_by_value(9), 2);
        assert_eq!(c.find_index_by_value(3), INVALID_INDEX);
        assert_eq!(c.find_by_name(Some("b")), 2);
        assert_eq!(c.find_by_name(None), INVALID_INDEX);
        assert_eq!(c.find_by_name(Some("z")), INVALID_INDEX);
        assert_eq!(c.find_link_index(42), 1);
        assert_eq!(c.find_link_index(1), INVALID_INDEX);
    }

    #[test]
    fn range_and_register() {
        let mut c = ctrl();
        c.set_active_time_range_all(1.5, 4.5);
        assert!(c.entries.iter().all(|e| e.active_range == (1.5, 4.5)));
        let mut t = FlaggedTarget::default();
        assert_eq!(c.register_into_free_slot(&mut t, 5, Some(11), Some(99)), 1);
        assert_eq!(t.flags, 0x80);
        assert_eq!(c.entries[1].head_value, 5);
    }

    #[test]
    fn blend_position() {
        let mut links = vec![TreadLink {
            index: 0,
            node_active: true,
            position0: [10.0, 0.0, 0.0],
            position1: [0.0, 20.0, 0.0],
            node: LinkNodeTransform { position: [0.0; 3] },
        }];
        apply_tread_blends(true, &[BlendInput { updated: true, weight: 0.25 }], &mut links);
        assert_eq!(links[0].node.position, [7.5, 5.0, 0.0]);
        apply_tread_blends(false, &[BlendInput { updated: true, weight: 1.0 }], &mut links);
        assert_eq!(links[0].node.position, [7.5, 5.0, 0.0]);
    }
}
