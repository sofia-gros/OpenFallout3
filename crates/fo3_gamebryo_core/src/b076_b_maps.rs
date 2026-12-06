//! B076 マップ・参照カウント群の下書き。
//! 対象: パック済みゼロフラグ、ルートのカリング切替、ポインタマップ挿入、
//! 内容コピー、容量37マップ取得、文字列マップ取得シーム、ブロブ生成シーム、
//! 名前付きオブジェクト存在確認シーム、キュー付き破棄、マップ全消去シーム、
//! 描画ターゲット項目の取得または生成 (中核計算は着地、外部呼出は名前付きシーム)。

/// バイト列 0xE6..=0xE9 が 0 かどうかを下位ビットから順に詰めた値を返す。
pub fn packed_zero_flags(bytes: &[u8; 0xEA]) -> u32 {
    ((((bytes[0xE9] == 0) as u32 * 2 | (bytes[0xE8] == 0) as u32) * 2 | (bytes[0xE7] == 0) as u32) * 2) | (bytes[0xE6] == 0) as u32
}

/// カリング状態を持つルートオブジェクトのシーム。
pub trait AppCullRoot { /// 現在のカリング状態を返す。
    fn app_culled(&self) -> bool; /// カリング状態を設定する。
    fn set_app_culled(&mut self, v: bool); }
/// ルートへ新しいカリング状態を設定し、以前の状態を返す。
pub fn set_root_app_culled(root: &mut dyn AppCullRoot, culled: bool) -> bool {
    let was = root.app_culled(); root.set_app_culled(culled); was
}

/// ポインタマップのノード。
#[derive(Debug, Clone, PartialEq)]
pub struct MapNode { /// キー。
    pub key: u32, /// 値。
    pub value: usize, /// 次ノード添字。
    pub next: Option<usize> }
/// バケット配列を持つポインタマップ (ハッシュはシームとして関数ポインタで受ける)。
#[derive(Debug, Default)]
pub struct PointerMap { /// バケット先頭添字群。
    pub buckets: Vec<Option<usize>>, /// ノード群。
    pub nodes: Vec<MapNode>, /// 要素数。
    pub count: u32 }
impl PointerMap {
    /// キーが既存なら値を上書きして戻り、新規ならノードを作りバケット先頭へ挿入し count を増やす。
    pub fn insert_or_assign(&mut self, key: u32, value: usize, hash: impl Fn(u32) -> usize) {
        let h = hash(key) % self.buckets.len().max(1);
        while self.buckets.len() <= h { self.buckets.push(None); }
        let mut cur = self.buckets[h];
        while let Some(c) = cur { if self.nodes[c].key == key { self.nodes[c].value = value; return; } cur = self.nodes[c].next; }
        let idx = self.nodes.len();
        self.nodes.push(MapNode { key, value, next: self.buckets[h] });
        self.buckets[h] = Some(idx); self.count += 1;
    }
}

/// 参照カウント対象のシーム。
pub trait RefCounted { /// 参照を減らす。
    fn dec_ref(&mut self); /// 参照を増やす。
    fn inc_ref(&mut self); }
/// コピー元/先の保持構造 (参照フィールドと三つのコピー値)。
#[derive(Debug, Default, PartialEq)]
pub struct CopySource { /// 参照フィールド識別子 (0 はなし)。
    pub reference80: usize, /// コピー値 84。
    pub value84: i32, /// コピー値 88。
    pub value88: i32, /// コピー値 7C。
    pub value7c: i32 }
/// 内容コピー: 先行コピー呼出 (シーム) の後、参照が異なれば旧参照を減らし新参照を増やし、
/// 最後に三値を 84→88→7C の順でコピーする。
pub fn copy_to(src: &CopySource, dst: &mut CopySource, flags: u32, base_copy: &mut dyn FnMut(u32), refs: &mut dyn FnMut(usize, bool)) {
    base_copy(flags);
    if dst.reference80 != src.reference80 {
        if dst.reference80 != 0 { refs(dst.reference80, false); }
        dst.reference80 = src.reference80;
        if dst.reference80 != 0 { refs(dst.reference80, true); }
    }
    dst.value84 = src.value84; dst.value88 = src.value88; dst.value7c = src.value7c;
}

/// 容量 37 で生成されるマップの記述 (シングルトン取得の中核)。
#[derive(Debug, PartialEq)]
pub struct CapacityMap { /// バケット容量。
    pub capacity: u32 }
/// 静的マップを容量 37 で用意しその記述を返す。
pub fn static_map_37() -> CapacityMap { CapacityMap { capacity: 37 } }

/// 文字列マップのシングルトン取得シーム (実体は後段で接続する名前付きシーム)。
pub fn string_map_singleton_id() -> &'static str { "b076_string_map_singleton_seam" }

/// ブロブ生成シーム: 生成 (シーム) の後に内容コピーを行い返す流れの中核順序を記録する。
pub fn create_blob_order() -> [&'static str; 2] { ["allocate", "copy_to"] }

/// 名前付きオブジェクト存在確認: 名前が null 相当 (None) なら即 false、
/// 検索シームが保持オブジェクトを返し非空なら true。
pub fn named_object_present(name: Option<&str>, lookup: impl Fn(&str) -> Option<usize>) -> bool {
    match name { None => false, Some(n) => lookup(n).is_some_and(|v| v != 0) }
}

/// 破棄処理: 参照を 0 にし、キューを消去し、エントリを順に削除し、最後に全除去する。
#[derive(Debug, Default)]
pub struct QueueHolder { /// 参照オブジェクト識別子。
    pub referenced: usize, /// キュー要素数。
    pub queue_len: u32, /// エントリ群 (削除対象)。
    pub entries: Vec<usize>, /// 削除済みエントリの記録。
    pub deleted: Vec<usize> }
impl QueueHolder {
    /// 破棄相当処理をトレース順に行う。
    pub fn destroy(&mut self) {
        self.referenced = 0; self.queue_len = 0;
        let old = std::mem::take(&mut self.entries);
        for e in old { self.deleted.push(e); }
    }
}

/// マップ全消去シームの順序記録: 走査削除→全除去→二つのカウンタを 0 にする。
pub fn clear_map_order() -> [&'static str; 4] { ["iterate_delete_values", "remove_all", "counter_a_zero", "counter_b_zero"] }

/// スナップ値の中核計算: n<=1 なら n。その他は pos の下位/上位 16 ビットへ
/// それぞれ n/2 - (値 % n) を加え、符号付き 16 ビットとして再構成する。
pub fn compute_snap(n: i32, pos: u32) -> u32 {
    if n <= 1 { return n as u32; }
    let mut x = (pos & 0xFFFF) as i16 as i32;
    let mut y = ((pos >> 16) & 0xFFFF) as i16 as i32;
    y += n / 2 - y % n;
    x += n / 2 - x % n;
    let hi = (y << 16) as u32;
    let snap = (x as u16) as u32 | hi;
    snap
}
/// 描画ターゲット項目: 使用数/総数とキーを持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct RtItem { /// 総数。
    pub total: u16, /// 使用数。
    pub used: u16, /// スナップキー。
    pub snap: u32 }
/// 既存項目群から (未使用があり snap が一致する) 最初の項目を探す。
pub fn find_reusable<'a>(items: &'a [RtItem], snap: u32) -> Option<&'a RtItem> {
    items.iter().find(|it| it.used != it.total && snap == it.snap)
}
/// 項目が再利用不可 (なし、または残量 0) かどうか。
pub fn needs_new_item(item: Option<&RtItem>) -> bool {
    item.is_none() || item.is_some_and(|i| (i.total.wrapping_sub(i.used)) == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flags() { let mut b = [1u8; 0xEA]; assert_eq!(packed_zero_flags(&b), 0); b[0xE6] = 0; assert_eq!(packed_zero_flags(&b), 1); b[0xE9] = 0; assert_eq!(packed_zero_flags(&b), 0b1001); }
    #[test] fn snap_cases() { assert_eq!(compute_snap(1, 0x12345678), 1); assert_eq!(compute_snap(0, 5), 0); /* n=4,pos=0: x=0+2-0=2,y=2 => 0x00020002 */ assert_eq!(compute_snap(4, 0), 0x0002_0002); }
    #[test] fn map_insert() { let mut m = PointerMap { buckets: vec![None; 4], ..Default::default() }; m.insert_or_assign(5, 10, |k| k as usize); m.insert_or_assign(5, 20, |k| k as usize); assert_eq!((m.count, m.nodes[0].value), (1, 20)); }
    #[test] fn named() { assert!(!named_object_present(None, |_| Some(1))); assert!(named_object_present(Some("a"), |_| Some(3))); assert!(!named_object_present(Some("a"), |_| Some(0))); }
    #[test] fn copy_order() { let src = CopySource { reference80: 7, value84: 1, value88: 2, value7c: 3 }; let mut dst = CopySource { reference80: 9, ..Default::default() }; let log = std::cell::RefCell::new(Vec::new()); copy_to(&src, &mut dst, 0, &mut |_| log.borrow_mut().push("base"), &mut |_id, inc| log.borrow_mut().push(if inc { "inc" } else { "dec" })); assert_eq!(dst, src); assert_eq!(*log.borrow(), ["base", "dec", "inc"]); }
}
