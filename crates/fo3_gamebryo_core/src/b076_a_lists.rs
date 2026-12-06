//! B076 リスト・単純セッタ群の下書き。
//! 対象: プールリスト先頭追加、三値ゼロ化、クランプ付きセッタ、生成時既定値、
//! 引数格納、フェード添字リセット、二つのサブオブジェクト破棄、リスト内移動、
//! 整数等値比較、三整数格納、オフセット浮動小数比較、フリーリスト全解放、末尾ノード追加。

/// プール確保済みノードを保持する双方向リストの最小表現。
#[derive(Debug, Default)]
pub struct PoolList {
    /// 先頭ノード添字。
    pub head: Option<usize>,
    /// 末尾ノード添字。
    pub tail: Option<usize>,
    /// 要素数カウンタ。
    pub count: u32,
    /// ノード実体 (prev, next, source からコピーした値)。
    pub nodes: Vec<(Option<usize>, Option<usize>, usize)>,
}
impl PoolList {
    /// プールからノードを取り先頭へ追加し、source の値をコピーして返す添字。
    /// 順序: ノード確保→値コピー→prev=None→旧 tail を prev に→旧 tail があればその next を新ノードへ
    /// →count 増加→tail 更新。旧 tail が無ければ head も新ノードにする (count 増加は両分岐共通で1回)。
    pub fn add_head_from(&mut self, pool_next: usize, source_value: usize) -> usize {
        let idx = pool_next;
        while self.nodes.len() <= idx { self.nodes.push((None, None, 0)); }
        self.nodes[idx].2 = source_value;
        self.nodes[idx].0 = None;
        self.nodes[idx].1 = self.tail;
        let old_tail = self.tail;
        if let Some(t) = old_tail { self.nodes[t].0 = Some(idx); }
        self.count += 1;
        if old_tail.is_some() { self.tail = Some(idx); } else { self.head = Some(idx); self.tail = Some(idx); }
        idx
    }
}

/// 三つの i32 フィールドを全て 0 にして自身を返す生成処理。
#[derive(Debug, Default, PartialEq)]
pub struct TripleZero { /// フィールド 0。
    pub f0: i32, /// フィールド 4。
    pub f4: i32, /// フィールド 8。
    pub f8: i32 }
impl TripleZero { /// 全フィールド 0 で構築する。
    pub fn new_zeroed() -> Self { Self { f0: 0, f4: 0, f8: 0 } } }

/// 値が 3 のときだけ 0、それ以外は 3 を格納するセッタ (0x84 相当フィールド)。
#[derive(Debug, Default)]
pub struct ClampSetter { /// 格納先。
    pub field_84: i32 }
impl ClampSetter { /// (value != 3) ? 3 : 0 を格納する。
    pub fn set_clamped(&mut self, value: i32) { self.field_84 = if value != 3 { 3 } else { 0 }; } }

/// 生成時の既定値を持つ構造。
#[derive(Debug, PartialEq)]
pub struct CtorDefaults { /// 既定 0。
    pub i32_f: i32, /// 既定 0。
    pub i31: i32, /// 既定 3。
    pub i22: i32, /// 既定 2。
    pub i07: i32 }
impl Default for CtorDefaults { fn default() -> Self { Self { i32_f: 0, i31: 0, i22: 3, i07: 2 } } }

/// 引数をそのまま 0x84 相当フィールドへ格納するセッタ。
#[derive(Debug, Default)]
pub struct ArgStore { /// 格納先。
    pub field_84: i32 }
impl ArgStore { /// value を無条件に格納する。
    pub fn store(&mut self, value: i32) { self.field_84 = value; } }

/// 破棄時にフェード添字だけを 0 へ戻す構造。
#[derive(Debug, Default)]
pub struct FadeHolder { /// フェード添字。
    pub fade_index: i32 }
impl FadeHolder { /// 破棄相当処理: 添字を 0 にする。
    pub fn destroy(&mut self) { self.fade_index = 0; } }

/// 破棄時に二つのサブオブジェクトの破棄処理を順に呼ぶ構造 (シーム: 呼び出し回数を数える)。
#[derive(Debug, Default)]
pub struct TwoSubHolder { /// 一つ目のサブ破棄回数。
    pub sub212_destroyed: u32, /// 二つ目のサブ破棄回数。
    pub sub220_destroyed: u32 }
impl TwoSubHolder { /// 212 相当→220 相当の順に破棄する。
    pub fn destroy(&mut self) { self.sub212_destroyed += 1; self.sub220_destroyed += 1; } }

/// 双方向リストノード (MoveBefore 用、添字表現)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ListNode { /// 前方向リンク (second)。
    pub prev: Option<usize>, /// 後方向リンク。
    pub next: Option<usize> }
/// MoveBefore を持つリスト。
#[derive(Debug, Default)]
pub struct MoveList { /// 先頭。
    pub first: Option<usize>, /// 末尾。
    pub tail: Option<usize>, /// ノード群。
    pub nodes: Vec<ListNode> }
impl MoveList {
    /// node を before の直前へ移動する。同一なら何もしない。
    /// 順序: 先頭/末尾の付け替え→隣接リンクの切断→before の前へ挿入。
    pub fn move_before(&mut self, node: usize, before: usize) {
        if node == before { return; }
        if self.first == Some(node) { self.first = self.nodes[node].prev; }
        if self.tail == Some(node) { self.tail = self.nodes[node].next; }
        if self.tail == Some(before) { self.tail = Some(node); }
        if let Some(p) = self.nodes[node].prev { self.nodes[p].next = self.nodes[node].next; }
        if let Some(n) = self.nodes[node].next { self.nodes[n].prev = self.nodes[node].prev; }
        self.nodes[node].prev = self.nodes[before].prev;
        self.nodes[node].next = Some(before);
        if let Some(p) = self.nodes[node].prev { self.nodes[p].next = Some(node); }
        self.nodes[before].prev = Some(node);
    }
}

/// 二つの i32 を指す値同士が等しいかを返す比較。
pub fn ints_equal(left: i32, right: i32) -> i32 { (left == right) as i32 }

/// 三つの i32 を 0x100/0x104/0x108 相当へ順に格納する構造。
#[derive(Debug, Default)]
pub struct TripleInts { /// 第一値。
    pub first: i32, /// 第二値。
    pub second: i32, /// 第三値。
    pub third: i32 }
impl TripleInts { /// 三値を順に格納する。
    pub fn set_triple(&mut self, a: i32, b: i32, c: i32) { self.first = a; self.second = b; self.third = c; } }

/// ポインタ先頭の i32 を基点アドレスとして +0xC の f32 を比較する。
/// 大きければ -1、小さければ 1、等しければ 0。
pub fn compare_float_at_offset_c(left_base: &[u8], right_base: &[u8], left_ptr: usize, right_ptr: usize) -> i32 {
    let rd = |buf: &[u8], ptr: usize| f32::from_le_bytes(buf[ptr + 0xC..ptr + 0x10].try_into().unwrap());
    let (x, y) = (rd(left_base, left_ptr), rd(right_base, right_ptr));
    if x > y { -1 } else if x < y { 1 } else { 0 }
}

/// フリーリスト全解放: 連結を辿り各ノードのリンクを切り解放コールバックを呼び、最後に各カウンタを 0 にする。
pub fn free_all_nodes(nodes: &mut Vec<ListNode>, head: &mut Option<usize>, counts: &mut [u32; 3], mut free: impl FnMut(usize)) {
    let mut cur = *head;
    while let Some(c) = cur { let node = nodes[c]; cur = node.next; nodes[c].prev = None; free(c); }
    counts[2] = 0; *head = None; counts[0] = 0; counts[1] = 0;
}

/// 末尾へ新規ノードを追加するリスト (確保はシーム)。
#[derive(Debug, Default)]
pub struct TailList { /// 先頭。
    pub head: Option<usize>, /// 末尾。
    pub tail: Option<usize>, /// 要素数。
    pub count: u32, /// ノード群 (data, prev, next)。
    pub nodes: Vec<(usize, Option<usize>, Option<usize>)> }
impl TailList {
    /// データをコピーした新ノードを末尾へ追加し添字を返す。
    /// 旧末尾があればその prev リンク側へ接続し count を増やす。空なら head=tail=新ノード。
    pub fn append(&mut self, data: usize) -> usize {
        let idx = self.nodes.len();
        self.nodes.push((data, None, self.tail));
        if let Some(t) = self.tail { self.nodes[t].1 = Some(idx); self.count += 1; self.tail = Some(idx); }
        else { self.count += 1; self.head = Some(idx); self.tail = Some(idx); }
        idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pool_add() { let mut l = PoolList::default(); let a = l.add_head_from(0, 42); assert_eq!((a, l.count, l.head, l.tail), (0, 1, Some(0), Some(0))); let b = l.add_head_from(1, 7); assert_eq!((b, l.count, l.tail), (1, 2, Some(1))); assert_eq!(l.nodes[0].0, Some(1)); }
    #[test] fn clamp() { let mut s = ClampSetter::default(); s.set_clamped(3); assert_eq!(s.field_84, 0); s.set_clamped(9); assert_eq!(s.field_84, 3); }
    #[test] fn defaults() { assert_eq!(CtorDefaults::default(), CtorDefaults { i32_f: 0, i31: 0, i22: 3, i07: 2 }); }
    #[test] fn move_before_works() { let mut l = MoveList { first: Some(2), tail: Some(0), nodes: vec![ListNode{prev:Some(1),next:None},ListNode{prev:Some(2),next:Some(0)},ListNode{prev:None,next:Some(1)}] }; l.move_before(0, 2); assert_eq!(l.nodes[2].prev, Some(0)); assert_eq!(l.nodes[0].next, Some(2)); }
    #[test] fn cmp_float() { let mk = |v: f32| { let mut b = vec![0u8; 16]; b[12..16].copy_from_slice(&v.to_le_bytes()); b }; assert_eq!(compare_float_at_offset_c(&mk(2.0), &mk(1.0), 0, 0), -1); assert_eq!(compare_float_at_offset_c(&mk(1.0), &mk(2.0), 0, 0), 1); assert_eq!(compare_float_at_offset_c(&mk(1.0), &mk(1.0), 0, 0), 0); }
    #[test] fn tail_append() { let mut l = TailList::default(); assert_eq!(l.append(5), 0); assert_eq!(l.append(6), 1); assert_eq!((l.head, l.tail, l.count), (Some(0), Some(1), 2)); }
}
