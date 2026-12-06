//! Havok 配列・リスト基盤の計算核（バンドル B082、下書き）。
//!
//! 容量ビット列（最上位ビット = 所有なし標識、下位 30 ビット = 容量）と
//! 2 倍成長規則を再現する。実メモリ解放は解放ログへのシームで表す。

/// 所有なし標識ビット。
pub const NO_OWN_FLAG: u32 = 0x8000_0000;
/// 容量マスク。
pub const CAPACITY_MASK: u32 = 0x3fff_ffff;

/// 解放シーム: 解放されたバイト数を順に記録する。
pub type FreeLog = Vec<usize>;

/// 容量ビット列から実容量を取り出す。
pub fn capacity_of(cap_bits: u32) -> u32 {
    cap_bits & CAPACITY_MASK
}
/// 成長後の容量: 現在の 2 倍、必要数がそれ以上なら必要数。
pub fn grown_capacity(current_cap: u32, needed: u32) -> u32 {
    let doubled = current_cap * 2;
    if needed >= doubled { needed } else { doubled }
}
/// 固定長要素の配列（容量ビット列つき）。
pub struct PodArray<T: Copy> {
    /// 要素列。
    pub data: Vec<T>,
    /// 容量ビット列。
    pub cap_bits: u32,
}
impl<T: Copy> PodArray<T> {
    /// 空の所有なし配列を作る。
    pub fn new() -> Self {
        Self { data: Vec::new(), cap_bits: NO_OWN_FLAG }
    }
    /// 要素数を返す。
    pub fn len(&self) -> usize {
        self.data.len()
    }
    /// 空かどうか。
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    /// 必要なら成長させてから要素列を末尾へコピーする（要素サイズは型側）。
    pub fn append_items(&mut self, src: &[T]) {
        let new_count = self.data.len() as u32 + src.len() as u32;
        if capacity_of(self.cap_bits) < new_count {
            self.cap_bits = grown_capacity(capacity_of(self.cap_bits), new_count);
        }
        self.data.extend_from_slice(src);
    }
    /// 他配列の内容で置き換える。容量不足なら旧バッファを解放して確保し直す。
    pub fn assign(&mut self, source: &Self, elem_size: usize, free_log: &mut FreeLog) {
        if capacity_of(self.cap_bits) < source.data.len() as u32 {
            if self.cap_bits & NO_OWN_FLAG == 0 {
                free_log.push(capacity_of(self.cap_bits) as usize * elem_size);
            }
            let req_bytes = source.data.len() * elem_size;
            self.cap_bits = (req_bytes / elem_size) as u32;
        }
        self.data.clear();
        self.data.extend_from_slice(&source.data);
    }
    /// 全要素を解放シームへ渡し、要素数だけを 0 にする（バッファは保持）。
    pub fn free_all_items(&mut self, item_size: usize, free_log: &mut FreeLog) {
        for _ in 0..self.data.len() {
            free_log.push(item_size);
        }
        self.data.clear();
    }
    /// 全要素を解放し、バッファ自体も解放して初期状態へ戻す。
    pub fn clear_and_free_items(&mut self, item_size: usize, elem_size: usize, free_log: &mut FreeLog) {
        self.free_all_items(item_size, free_log);
        let cap = self.cap_bits;
        if cap & NO_OWN_FLAG == 0 {
            free_log.push(capacity_of(cap) as usize * elem_size);
        }
        self.cap_bits = NO_OWN_FLAG;
    }
}
impl<T: Copy> Default for PodArray<T> {
    fn default() -> Self {
        Self::new()
    }
}
/// 要素数と補助カウンタ 2 つを持つ所有配列の全要素解放。
pub struct OwnedItemArray<T: Copy> {
    /// 本体配列。
    pub array: PodArray<T>,
    /// 補助カウンタ 1。
    pub counter_a: u32,
    /// 補助カウンタ 2。
    pub counter_b: u32,
}
impl<T: Copy> OwnedItemArray<T> {
    /// 全要素を 1 件ずつ解放し、要素数と両カウンタを 0 にする。
    pub fn free_all_items(&mut self, item_size: usize, free_log: &mut FreeLog) {
        self.array.free_all_items(item_size, free_log);
        self.counter_a = 0;
        self.counter_b = 0;
    }
}

/// ブロック列の全解放: 各ブロックを解放し要素数を 0 にし、後始末シームを呼ぶ。
pub fn free_all_blocks(blocks: &mut Vec<usize>, block_size: usize, free_log: &mut FreeLog, release: &mut dyn FnMut()) {
    for _ in blocks.iter() {
        free_log.push(block_size);
    }
    blocks.clear();
    release();
}

/// バッファのクリアと解放（要素サイズ 4 系）: 解放後に所有なしへ戻す。
pub fn clear_and_free_buffer(len: &mut usize, cap_bits: &mut u32, elem_size: usize, free_log: &mut FreeLog) {
    *len = 0;
    let flags = *cap_bits;
    if flags & NO_OWN_FLAG == 0 {
        free_log.push(capacity_of(flags) as usize * elem_size);
    }
    *cap_bits = NO_OWN_FLAG;
}

/// サイズ付きバッファのクリア・解放と任意の自己解放。戻り値は自己解放したか。
pub fn clear_and_free_sized(
    count: &mut usize,
    cap_bits: &mut u32,
    elem_size: usize,
    delete_flags: u8,
    self_size: usize,
    free_log: &mut FreeLog,
) -> bool {
    *count = 0;
    let flags = *cap_bits;
    if flags & NO_OWN_FLAG == 0 {
        free_log.push(capacity_of(flags) as usize * elem_size);
    }
    *cap_bits = NO_OWN_FLAG;
    if delete_flags & 1 != 0 {
        free_log.push(self_size);
        return true;
    }
    false
}

/// 配列のスカラー削除デストラクタ相当: バッファ解放→容量初期化→任意で自己解放。
pub fn array_scalar_destructor(
    cap_bits: &mut u32,
    elem_size: usize,
    flags: u8,
    self_size: usize,
    free_log: &mut FreeLog,
) -> bool {
    let c = *cap_bits;
    if c & NO_OWN_FLAG == 0 {
        free_log.push(capacity_of(c) as usize * elem_size);
    }
    *cap_bits = NO_OWN_FLAG;
    if flags & 1 != 0 {
        free_log.push(self_size);
        return true;
    }
    false
}

/// 削除デストラクタの共通形: 本体処理シームの後に、フラグ 1 で自己解放する。
pub fn deleting_destructor(flags: u8, self_size: usize, body: &mut dyn FnMut(), free_log: &mut FreeLog) -> bool {
    body();
    if flags & 1 != 0 {
        free_log.push(self_size);
        return true;
    }
    false
}

/// 14 個の 32 ビット値を持つデータブロックの代入コピー（順序通り全項目）。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct DataBlock14 {
    /// 項目列（オフセット順）。
    pub fields: [i32; 14],
}

impl DataBlock14 {
    /// 元ブロックの全項目を順にコピーする。
    pub fn copy_from(&mut self, source: &DataBlock14) {
        for i in 0..14 {
            self.fields[i] = source.fields[i];
        }
    }
}

/// 状態ブロックの代入コピー（10 項目、順序通り）。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct StateBlock {
    /// 先頭 6 項目。
    pub head: [i32; 6],
    /// モード値。
    pub mode: u32,
    /// フラグ。
    pub flag: bool,
    /// 要素数。
    pub item_count: u32,
    /// 末尾項目。
    pub tail: u16,
}

impl StateBlock {
    /// 元ブロックの全項目を順にコピーする。
    pub fn copy_from(&mut self, source: &StateBlock) {
        self.head = source.head;
        self.mode = source.mode;
        self.flag = source.flag;
        self.item_count = source.item_count;
        self.tail = source.tail;
    }
}

/// 自己参照ヘッダの初期化結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InlineHeader {
    /// 先頭値（0）。
    pub first: u32,
    /// 自己参照オフセットを持つかどうか（本体 +0x10 を指す）。
    pub self_referential: bool,
    /// 3 番目の値（0）。
    pub third: u32,
    /// 容量ビット列（0x80000004）。
    pub cap_bits: u32,
}

/// 自己参照ヘッダを初期化する。
pub fn init_inline_header() -> InlineHeader {
    InlineHeader { first: 0, self_referential: true, third: 0, cap_bits: 0x8000_0004 }
}

/// 双方向リストのノード置き場（フリープールと本体リストを同じ置き場で表す）。
pub struct NodePool<T: Copy> {
    /// ノード列（値・前・次）。
    pub nodes: Vec<(T, Option<usize>, Option<usize>)>,
    /// フリープールの先頭。
    pub free_head: Option<usize>,
    /// プール内ノード数のカウンタ。
    pub pool_count: u32,
}

/// フリープールから 1 ノードを取り、本体リストの先頭へ挿入する。
/// 戻り値は挿入したノードの添字。プールが空なら None。
pub fn push_front_from_pool<T: Copy>(
    pool: &mut NodePool<T>,
    head: &mut Option<usize>,
    count: &mut u32,
    value: T,
) -> Option<usize> {
    let node_idx = pool.free_head?;
    let next_free = pool.nodes[node_idx].2;
    pool.pool_count += 1;
    pool.free_head = next_free;
    pool.nodes[node_idx].0 = value;
    pool.nodes[node_idx].1 = None;
    pool.nodes[node_idx].2 = *head;
    if let Some(h) = *head {
        pool.nodes[h].1 = Some(node_idx);
    }
    *count += 1;
    *head = Some(node_idx);
    Some(node_idx)
}

/// フリープールから 1 ノードを取り、本体リストの末尾へ追加する。
pub fn push_back_from_pool<T: Copy>(
    pool: &mut NodePool<T>,
    tail: &mut Option<usize>,
    count: &mut u32,
    value: T,
) -> Option<usize> {
    let node_idx = pool.free_head?;
    let next_free = pool.nodes[node_idx].2;
    pool.free_head = next_free;
    pool.pool_count += 1;
    pool.nodes[node_idx].0 = value;
    pool.nodes[node_idx].1 = None;
    pool.nodes[node_idx].2 = *tail;
    if let Some(t) = *tail {
        pool.nodes[t].1 = Some(node_idx);
    }
    *count += 1;
    *tail = Some(node_idx);
    Some(node_idx)
}

/// エラー状態の照会と報告: 照会シームの結果が 0 でない場合だけ報告シームを呼び、
/// 戻り値は「エラーなし（結果 == 0）」。
pub fn check_error(query: &dyn Fn() -> i32, report: bool, report_sink: &mut dyn FnMut(i32)) -> bool {
    let error = query();
    if report && error != 0 {
        report_sink(error);
    }
    error == 0
}

/// 未実装報告: 報告シームへ固定文面を渡し、0 を返す。
pub fn report_not_implemented(report_sink: &mut dyn FnMut(&str)) -> i32 {
    report_sink("Not implemented");
    0
}

/// 転送専用オブジェクト: 保持する転送先シームへ値をそのまま渡す。
pub fn forward_value(value: i32, forward: &mut dyn FnMut(i32)) {
    forward(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_items_grows_double_then_needed() {
        let mut a: PodArray<[u8; 0x30]> = PodArray::new();
        a.cap_bits = 2;
        a.append_items(&[[1u8; 0x30]; 3]);
        // cap 2 → 2倍=4、必要 3 < 4 なので容量は 4
        assert_eq!(a.cap_bits, 4);
        assert_eq!(a.len(), 3);
        a.append_items(&[[2u8; 0x30]; 5]);
        // cap 4 → 2倍=8、必要 8 >= 8 なので容量は 8
        assert_eq!(a.cap_bits, 8);
        assert_eq!(a.len(), 8);
    }

    #[test]
    fn append_ints_growth() {
        let mut a: PodArray<i32> = PodArray::new();
        a.cap_bits = 1;
        a.append_items(&[10, 20, 30]);
        // cap 1 → 2倍=2、必要 3 >= 2 なので容量は 3
        assert_eq!(a.cap_bits, 3);
        assert_eq!(a.data, vec![10, 20, 30]);
    }

    #[test]
    fn assign_frees_and_copies() {
        let mut dst: PodArray<i32> = PodArray::new();
        dst.cap_bits = 2;
        dst.data = vec![9, 9];
        let mut src: PodArray<i32> = PodArray::new();
        src.data = vec![1, 2, 3, 4];
        let mut log = Vec::new();
        dst.assign(&src, 4, &mut log);
        assert_eq!(log, vec![8]); // 旧容量 2 × 要素 4 バイト
        assert_eq!(dst.data, vec![1, 2, 3, 4]);
        assert_eq!(dst.cap_bits, 4);
    }

    #[test]
    fn clear_and_free_items_logs() {
        let mut a: PodArray<u32> = PodArray::new();
        a.cap_bits = 3;
        a.data = vec![1, 2];
        let mut log = Vec::new();
        a.clear_and_free_items(0x288, 4, &mut log);
        assert_eq!(log, vec![0x288, 0x288, 12]);
        assert_eq!(a.cap_bits, NO_OWN_FLAG);
        assert!(a.is_empty());
    }

    #[test]
    fn data_block_copy() {
        let src = DataBlock14 { fields: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14] };
        let mut dst = DataBlock14::default();
        dst.copy_from(&src);
        assert_eq!(dst, src);
        let s = StateBlock { head: [1; 6], mode: 7, flag: true, item_count: 9, tail: 3 };
        let mut d = StateBlock::default();
        d.copy_from(&s);
        assert_eq!(d, s);
    }

    #[test]
    fn push_front_pool_order() {
        let mut pool = NodePool { nodes: vec![(0, None, Some(1)), (0, None, None)], free_head: Some(0), pool_count: 0 };
        let mut head = None;
        let mut count = 0;
        assert_eq!(push_front_from_pool(&mut pool, &mut head, &mut count, 42), Some(0));
        assert_eq!(push_front_from_pool(&mut pool, &mut head, &mut count, 43), Some(1));
        assert_eq!(count, 2);
        assert_eq!(pool.nodes[1].2, Some(0));
        assert_eq!(pool.nodes[0].1, Some(1));
        assert_eq!(init_inline_header().cap_bits, 0x8000_0004);
    }

    #[test]
    fn check_error_semantics() {
        let mut seen = Vec::new();
        assert!(check_error(&|| 0, true, &mut |e| seen.push(e)));
        assert!(seen.is_empty());
        assert!(!check_error(&|| 5, true, &mut |e| seen.push(e)));
        assert_eq!(seen, vec![5]);
        assert_eq!(report_not_implemented(&mut |_| {}), 0);
    }
}
