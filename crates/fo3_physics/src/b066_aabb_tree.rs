//! Havok AABB ツリー内部プールと境界ノードの下書きモジュール。
//! 割り当て・走査・境界伝播の中核計算を所有データで表す。外部アロケータは名前つきシームに分離する。

/// 32バイトブロック値。低位ブロックと高位ブロックを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Block32 { pub low: [f32; 4], pub high: [f32; 4] }

/// キー付きブロック格納。現在キーの差し替えと他キーの挿入時の入れ替えを表す。
#[derive(Clone, Debug, Default)]
pub struct BlockMap {
    /// 現在キー。
    pub current_key: i32,
    /// キーからブロックへの表。
    pub entries: std::collections::HashMap<i32, Block32>,
}
impl BlockMap {
    /// 同一キーなら高位→低位の順で既存ブロックへコピーし、他キーなら低位→高位の順でコピーした後に入れ替えシームを呼ぶ。
    pub fn store(&mut self, key: i32, src: &Block32, mut swap_current: impl FnMut(i32, i32, u32)) {
        if self.current_key == key {
            let out = self.entries.entry(key).or_default();
            out.high = src.high; out.low = src.low; return;
        }
        let tmp = swap_key_value(key);
        let out = self.entries.entry(key).or_default();
        let hi = src.high; let lo = src.low; out.low = lo; out.high = hi;
        swap_current(self.current_key, key, tmp);
    }
}
/// キーから一時値を得る外部処理のシーム。呼び出し側が実処理を差し込む。
pub fn swap_key_value(key: i32) -> u32 { key as u32 }

/// 境界マージ用ノード。
#[derive(Clone, Copy, Debug, Default)]
pub struct MergeNode {
    /// フラグ。最上位ビットが葉判定に使われる。
    pub flags: u32,
    /// 左子インデックスキー。
    pub left_key: usize,
    /// 右子インデックスキー。
    pub right_key: usize,
    /// 末尾値。
    pub tail: i32,
    /// 最小コーナー。
    pub min_corner: [f32; 4],
    /// 最大コーナー。
    pub max_corner: [f32; 4],
}
/// ノードプール上で境界を再帰マージする。末尾値を先に書き、非葉なら子フラグへ値を伝播してから最小・最大を合成する。
pub fn merge_node(pool: &mut [MergeNode], idx: usize, a: i32, b: i32) {
    pool[idx].tail = b;
    if pool[idx].flags & 0x8000_0000 == 0 {
        let lk = pool[idx].left_key; let rk = pool[idx].right_key;
        pool[lk].flags = (pool[lk].flags & 0x8000_0000) | (a as u32);
        pool[rk].flags = (pool[rk].flags & 0x8000_0000) | (a as u32);
        merge_node(pool, lk, pool[idx].left_key as i32, pool[idx].right_key as i32);
        // 2回目は元の右キーと末尾値を使うため値を保持する
        let rk2 = pool[idx].right_key; let b2 = pool[idx].tail;
        merge_node(pool, rk2, rk2 as i32, b2);
        let l = pool[lk]; let r = pool[rk];
        pool[idx].min_corner = std::array::from_fn(|i| l.min_corner[i].min(r.min_corner[i]));
        pool[idx].max_corner = std::array::from_fn(|i| l.max_corner[i].max(r.max_corner[i]));
    }
}

/// 量化境界ノード。各成分は16ビット値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundsNode {
    /// 成分0。
    pub c00: u16, /// 成分2。
    pub c02: u16, /// 成分4。
    pub c04: u16, /// 成分6。
    pub c06: u16, /// 成分8。
    pub c08: u16, /// 成分10。
    pub c0a: u16, /// 子1キー。
    pub child1: u16, /// 子2キー。
    pub child2: u16, /// フラグ兼値。
    pub flags: u16, /// 末尾値。
    pub tail: u16,
}
/// 境界ノードを更新する。末尾を先に書き、葉なら戻り、非葉なら子へ値を伝播して再帰し、最後に成分ごとの最小・最大を合成する。
pub fn update_bounds_node(pool: &mut [BoundsNode], idx: usize, value: u16, value2: u16) {
    pool[idx].tail = value2;
    if pool[idx].flags & 0x8000 != 0 { return; }
    let c1 = pool[idx].child1 as usize; let c2 = pool[idx].child2 as usize;
    pool[c1].flags = (pool[c1].flags & 0x8000) | value;
    pool[c2].flags = (pool[c2].flags & 0x8000) | value;
    let k1 = pool[idx].child1; let k2 = pool[idx].child2;
    update_bounds_node(pool, c1, k1, k2);
    update_bounds_node(pool, c2, k2, value2);
    let a = pool[c1]; let b = pool[c2]; let n = &mut pool[idx];
    n.c06 = a.c06.min(b.c06); n.c00 = a.c00.max(b.c00); n.c08 = a.c08.min(b.c08);
    n.c02 = a.c02.max(b.c02); n.c0a = a.c0a.min(b.c0a); n.c04 = a.c04.max(b.c04);
}

/// 2フィールドをゼロ化する小オブジェクト初期化。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairZero { pub field4: i32, pub field16: i32 }
impl PairZero { /// 両フィールドをゼロにする。
    pub fn new_zero() -> Self { Self { field4: 0, field16: 0 } } }

/// 内部プールを内包する初期化オブジェクト。
#[derive(Clone, Debug, PartialEq)]
pub struct HolderInit { pub inner: PairZero, pub field16: i32, pub field20: i32, pub field24: i32 }
impl Default for HolderInit { fn default() -> Self { Self::new() } }
impl HolderInit { /// 内部をゼロ化し、上限値を最大値、他をゼロにする。
    pub fn new() -> Self { Self { inner: PairZero::new_zero(), field16: 0, field20: 0x7fff_ffff, field24: 0 } }
    /// 別バリアント。16ビット上限を使う。
    pub fn new_short_limit() -> Self { Self { inner: PairZero::new_zero(), field16: 0, field20: 0x7fff, field24: 0 } } }

/// 伸長可能な16ビット要素バッファ。容量フラグの上位ビットは所有形態を表すシームとして保持する。
#[derive(Clone, Debug, Default)]
pub struct ShortBuffer { pub elements: Vec<u16>, pub capacity_flags: u32 }
impl ShortBuffer {
    /// 要素を末尾へ追加し、その位置を返す。容量不足なら2倍相当へ伸長する。
    pub fn append(&mut self, value: u16) -> usize {
        if self.elements.len() as u32 == (self.capacity_flags & 0x3fff_ffff) { self.capacity_flags = (self.elements.len() as u32 * 2).max(1); }
        self.elements.push(value); self.elements.len() - 1
    }
}

/// レコードプール。空きスロット列とレコード列を持つ。
#[derive(Clone, Debug, Default)]
pub struct RecordPool<T: Copy + Default> {
    /// レコード列。
    pub records: Vec<T>,
    /// 空きスロット列。末尾が次に使われる。
    pub available: Vec<u16>,
    /// レコード種別。
    pub kind: u16,
}
impl<T: Copy + Default> RecordPool<T> {
    /// 必要なら種別+128件を確保シームで用意し、末尾スロットへコピーしてそのスロットを返す。
    pub fn add_record(&mut self, item: &T, mut grow: impl FnMut(&mut Self, u16)) -> u16 {
        if self.available.is_empty() { grow(self, self.kind + 0x80); }
        let slot = *self.available.last().unwrap();
        let remaining = self.available.len() - 1;
        let _ = remaining; self.available.pop();
        if (slot as usize) >= self.records.len() { self.records.resize(slot as usize + 1, T::default()); }
        self.records[slot as usize] = *item; slot
    }
    /// スタックが空なら確保し、スタック末尾の文字に対応するレコード位置を返すためのインデックスを取り出す。
    pub fn pop_glyph_index(&mut self, stack: &mut Vec<u16>, mut grow: impl FnMut(&mut Self)) -> u16 {
        if stack.is_empty() { grow(self); }
        let ch = *stack.last().unwrap(); stack.pop(); ch
    }
}

/// ハンドルプール。サイズ変更時に新規インデックスを空き列へ逆順に追加する。
#[derive(Clone, Debug, Default)]
pub struct HandlePool { pub handles: Vec<i32>, pub free_list: Vec<i32> }
impl HandlePool {
    /// 新サイズへ伸ばし、新規分を逆順に空き列へ積み、指定インデックスが有効ならそのハンドル位置を返す。
    pub fn grow_handles(&mut self, new_size: i32, index: i32) -> Option<usize> {
        let old = self.handles.len() as i32;
        if new_size > old { self.handles.resize(new_size as usize, 0); }
        let mut i = new_size - 1; while i >= old { self.free_list.push(i); i -= 1; }
        if index != 0x7fff_ffff { Some(index as usize) } else { None }
    }
    /// 件数がゼロなら確保シームを呼び、末尾を取り出して要素アドレス相当の位置を返す。
    pub fn pop_item(&mut self, items: &mut Vec<i32>, base: usize, mut grow: impl FnMut(&mut Self)) -> (i32, usize) {
        if items.is_empty() { grow(self); }
        let out = *items.last().unwrap(); items.pop(); (out, ((out * 3) << 4) as usize + base)
    }
}

/// 要素プール。空き列が空なら成長シームを呼ぶ。
#[derive(Clone, Debug, Default)]
pub struct ElemPool<T: Copy> { pub elements: Vec<T>, pub free: Vec<usize>, pub cursor: usize }
impl<T: Copy> ElemPool<T> {
    /// 空き末尾のインデックスへ要素をコピーして返す。
    pub fn alloc_elem(&mut self, elem: &T, mut grow: impl FnMut(&mut Self, usize)) -> usize {
        if self.free.is_empty() { grow(self, self.cursor + 128); }
        let idx = *self.free.last().unwrap(); self.free.pop();
        if idx >= self.elements.len() { panic!("要素プールのインデックスが範囲外です"); }
        self.elements[idx] = *elem; idx
    }
}

/// ツリーノード走査用の最小ノード。
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeNode { pub flags: u32, pub child: usize, pub sibling: i32 }
/// 明示スタックでツリーを走査する。葉ではスタックから取り出し、非葉では子へ進み兄弟を積む。訪問順を返す。
pub fn traverse_tree(nodes: &[TreeNode], start: Option<usize>) -> Vec<usize> {
    let mut visited = Vec::new(); let Some(mut cur) = start else { return visited };
    let mut stack: Vec<usize> = Vec::new();
    loop {
        if nodes[cur].flags & 0x8000_0000 != 0 {
            if stack.is_empty() { break; }
            cur = stack.pop().unwrap(); continue;
        }
        visited.push(cur);
        let node = nodes[cur];
        cur = node.child;
        if node.sibling != 0x7fff_ffff { stack.push(node.sibling as usize); }
    }
    visited
}

/// 2つのバッファを解放する保持構造。容量の最上位ビットが立っていれば解放しない。
#[derive(Clone, Debug, Default)]
pub struct DualBuffer { pub data1: Vec<u32>, pub cap1: u32, pub count1: usize, pub data0: Vec<u32>, pub cap0: u32, pub count0: usize }
impl DualBuffer {
    /// 件数をゼロにし、所有する場合のみデータを空にして容量を所有ビットのみにする。1番目→0番目の順。
    pub fn clear_buffers(&mut self) {
        self.count1 = 0; if self.cap1 & 0x8000_0000 == 0 { self.data1.clear(); } self.cap1 = 0x8000_0000;
        self.count0 = 0; if self.cap0 & 0x8000_0000 == 0 { self.data0.clear(); } self.cap0 = 0x8000_0000;
    }
    /// 16ビット版の二重配列クリア。同じ順序と条件で処理する。
    pub fn clear_arrays(&mut self) { self.clear_buffers(); }
}

/// 既定値で初期化される変換保持構造。
#[derive(Clone, Debug, PartialEq)]
pub struct TransformHolder { pub field16: i32, pub field20: i32, pub field24: i32, pub scale: [f32; 4], pub scale2: [f32; 4] }
impl TransformHolder { /// 単位スケールと最大上限で初期化する。
    pub fn new() -> Self { Self { field16: 0, field20: 0x7fff_ffff, field24: 0, scale: [1.0, 1.0, 1.0, 0.0], scale2: [1.0, 1.0, 1.0, 0.0] } } }

/// 3ベクトルから逆数近似系の値を計算する保持構造。中核の成分シャッフルと逆数補正だけを着地し、残部はシームとする。
pub fn reciprocal_correct(v: [f32; 4]) -> [f32; 4] {
    // 入力を [z,y,x,w] 相当へ並べ替え、r = 1/x 近似の後に r*v*r の補正を行う形をスカラーで表す。
    let shuffled = [v[2], v[1], v[0], v[3]];
    std::array::from_fn(|i| { let r = 1.0 / shuffled[i]; r * shuffled[i] * r })
}

/// ノード除去。非葉なら相手ノードを求めて解放列へ入れ、葉なら値を最大へ戻して参照を空にする。最後に対象を解放列へ入れ件数を減らす。
#[derive(Clone, Debug, Default)]
pub struct NodeRemover { pub tree_flags: u16, pub value: u16, pub has_tree: bool, pub len: usize, pub freed: Vec<usize> }
impl NodeRemover {
    /// 除去手順を実行する。相手探索はシーム。
    pub fn remove(&mut self, node: usize, mut find_other: impl FnMut(usize) -> usize) {
        if self.tree_flags & 0x8000 == 0 { let other = find_other(node); self.freed.push(other); }
        else { self.value = 0x7fff; self.has_tree = false; }
        self.freed.push(node); self.len -= 1;
    }
}

/// 破棄処理。フラグの1ビットが立っていれば解放シームを呼ぶ。
pub fn destroy_with_flag(flags: u8, mut free: impl FnMut()) -> bool { if flags & 1 != 0 { free(); } true }

/// ツリー構築の入口。件数を記録し、0でなければ出力サイズ確保とノード確保をシームで行う部分着地。
pub fn build_tree_counts(n: i32) -> (i32, Option<usize>) { (n, if n != 0 { Some((2 * n - 1) as usize) } else { None }) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bounds_leaf() { let mut p = vec![BoundsNode{flags:0x8000,..Default::default()}]; update_bounds_node(&mut p,0,5,9); assert_eq!(p[0].tail,9); }
    #[test] fn bounds_parent_minmax() { let mut p=vec![BoundsNode{child1:1,child2:2,..Default::default()}, BoundsNode{flags:0x8000,c00:10,c06:3,..Default::default()}, BoundsNode{flags:0x8000,c00:4,c06:7,..Default::default()}]; update_bounds_node(&mut p,0,1,2); assert_eq!(p[0].c00,10); assert_eq!(p[0].c06,3); }
    #[test] fn holder_defaults() { assert_eq!(HolderInit::new().field20, 0x7fff_ffff); assert_eq!(HolderInit::new_short_limit().field20, 0x7fff); }
    #[test] fn map_same_key() { let mut m=BlockMap{current_key:7,..Default::default()}; let s=Block32{low:[1.0;4],high:[2.0;4]}; m.store(7,&s,|_,_,_| panic!("呼ばれない")); assert_eq!(m.entries[&7],s); }
    #[test] fn pop_item_pos() { let mut h=HandlePool::default(); let mut items=vec![2]; let (o,pos)=h.pop_item(&mut items,100,|_|{}); assert_eq!(o,2); assert_eq!(pos,196); }
    #[test] fn clear_buffers_keeps_borrowed() { let mut d=DualBuffer{data1:vec![1],cap1:0x8000_0004,count1:1,..Default::default()}; d.clear_buffers(); assert_eq!(d.data1.len(),1); assert_eq!(d.cap1,0x8000_0000); }
}
