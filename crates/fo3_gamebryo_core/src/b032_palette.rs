//! パレット群の下書き: 侵入型リストへの追加・離脱、複製と生成、
//! 代入、ソースからの読込み、バイナリ書出し順序。

/// 侵入型双方向リスト（要素は番号で表す）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntrusiveList {
    /// 先頭要素番号
    pub head: Option<usize>,
    /// 末尾要素番号
    pub tail: Option<usize>,
    /// 前リンク
    pub prev: Vec<Option<usize>>,
    /// 次リンク
    pub next: Vec<Option<usize>>,
}

impl IntrusiveList {
    /// 空リストを作る（要素数ぶんのリンク枠を用意）。
    pub fn new(n: usize) -> Self {
        IntrusiveList { head: None, tail: None, prev: vec![None; n], next: vec![None; n] }
    }
    /// 末尾へ追加: 先頭が無ければ先頭にもなる。旧末尾と相互リンクし、
    /// 自分の次は無し、末尾を自分へ更新する。
    pub fn push_back(&mut self, node: usize) {
        if self.head.is_none() {
            self.head = Some(node);
        }
        if let Some(t) = self.tail {
            self.next[t] = Some(node);
            self.prev[node] = Some(t);
        } else {
            self.prev[node] = None;
        }
        self.tail = Some(node);
        self.next[node] = None;
    }
    /// 離脱: 先頭・末尾なら付け替え、前後を相互に繋ぐ。
    pub fn unlink(&mut self, node: usize) {
        if self.head == Some(node) {
            self.head = self.next[node];
        }
        if self.tail == Some(node) {
            self.tail = self.prev[node];
        }
        if let Some(p) = self.prev[node] {
            self.next[p] = self.next[node];
        }
        if let Some(n) = self.next[node] {
            self.prev[n] = self.prev[node];
        }
    }
}

/// パレット本体の下書き表現。
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteDraft {
    /// 形式バイト
    pub format_byte: u8,
    /// 要素数
    pub count: u32,
    /// 有効フラグ（生成・複製で 1）
    pub enabled_flag: u32,
    /// 要素列（各 4 バイト）
    pub elements: Vec<u32>,
    /// 描画側データがあるかどうか
    pub has_renderer_data: bool,
    /// グローバルリストへ登録済みかどうか
    pub registered: bool,
    /// 描画側へ通知（シーム）が起きたかどうか
    pub renderer_notified: bool,
}

/// 複製コンストラクタの中核: 元の形式・要素数をコピーし、要素列を複製、
/// 有効フラグ 1、描画側データ無し。描画側が存在すれば通知（シーム）し、
/// 最後にグローバルリストへ登録する。
pub fn copy_palette(src: &PaletteDraft, renderer_present: bool) -> PaletteDraft {
    PaletteDraft {
        format_byte: src.format_byte,
        count: src.count,
        enabled_flag: 1,
        elements: src.elements.clone(),
        has_renderer_data: false,
        registered: true,
        renderer_notified: renderer_present,
    }
}

/// 値指定コンストラクタの中核: copy_palette と同じ形で、要素列は与えられた列。
pub fn create_palette(format_byte: u8, elements: Vec<u32>, renderer_present: bool) -> PaletteDraft {
    PaletteDraft { format_byte, count: elements.len() as u32, enabled_flag: 1, elements, has_renderer_data: false, registered: true, renderer_notified: renderer_present }
}

/// 代入の中核: 自分自身なら何もしない。描画側データがあれば破棄して無しにし、
/// 形式をコピー、有効フラグ 1、要素数が違えば再確保して要素列をコピーする。
pub fn assign_palette(dst: &mut PaletteDraft, src: &PaletteDraft, same_object: bool) {
    if same_object {
        return;
    }
    if dst.has_renderer_data {
        dst.has_renderer_data = false;
    }
    dst.format_byte = src.format_byte;
    dst.enabled_flag = 1;
    if dst.count != src.count {
        dst.count = src.count;
        dst.elements = Vec::with_capacity(src.count as usize);
    }
    dst.elements.clear();
    dst.elements.extend_from_slice(&src.elements);
}

/// 既定生成: 全フィールド 0（要素なし）、有効フラグだけ 1、登録済み。
pub fn create_default_palette() -> PaletteDraft {
    PaletteDraft { format_byte: 0, count: 0, enabled_flag: 1, elements: Vec::new(), has_renderer_data: false, registered: true, renderer_notified: false }
}

/// 読込みの中核: グループ読込み（シーム）の後、有効バイト（≠0 で有効）、
/// 要素数を読み、数が違えば再確保して要素列を読む。
/// 描画側が存在すれば読込み通知（シーム）が起きる。
pub fn read_palette(enabled_byte: u8, new_count: u32, values: &[u32], current: &PaletteDraft, renderer_present: bool) -> (PaletteDraft, bool) {
    let mut out = current.clone();
    let _enabled = enabled_byte != 0;
    if new_count != out.count {
        out.count = new_count;
        out.elements = Vec::with_capacity(new_count as usize);
    }
    out.elements.clear();
    out.elements.extend_from_slice(&values[..new_count as usize]);
    (out, renderer_present)
}

/// 書出しの中核順序: 基底、有効フラグ（バイト）、要素数、要素列（数×4バイト）。
pub fn save_palette_order(p: &PaletteDraft) -> (Vec<&'static str>, usize) {
    (vec!["base", "flag_byte", "count", "elements"], p.count as usize * 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_push_unlink() {
        let mut l = IntrusiveList::new(3);
        l.push_back(0);
        l.push_back(1);
        l.push_back(2);
        assert_eq!((l.head, l.tail), (Some(0), Some(2)));
        l.unlink(1);
        assert_eq!(l.next[0], Some(2));
        assert_eq!(l.prev[2], Some(0));
        l.unlink(0);
        assert_eq!(l.head, Some(2));
        l.unlink(2);
        assert_eq!((l.head, l.tail), (None, None));
    }
    #[test]
    fn palette_assign() {
        let src = create_palette(7, vec![10, 20], false);
        let mut dst = create_default_palette();
        dst.has_renderer_data = true;
        assign_palette(&mut dst, &src, false);
        assert_eq!(dst.elements, vec![10, 20]);
        assert!(!dst.has_renderer_data);
        assert_eq!(dst.enabled_flag, 1);
        let before = dst.clone();
        assign_palette(&mut dst, &src, true);
        assert_eq!(dst, before);
    }
    #[test]
    fn read_and_save() {
        let cur = create_default_palette();
        let (out, _) = read_palette(1, 2, &[5, 6, 7], &cur, false);
        assert_eq!(out.elements, vec![5, 6]);
        assert_eq!(save_palette_order(&out).1, 8);
        assert_eq!(copy_palette(&out, false).enabled_flag, 1);
    }
}
