//! ディスパッチ・コピー・探索など制御フロー中心の下書き。
//! 外部呼出しは名前つきシーム（トレイト／クロージャ）として明示する。

/// ロック付きデータ取得シーム群（G031:9）。
pub trait LockedDataOps {
    /// 文脈からデータを得る。
    fn get_data(&mut self) -> u32;
    /// モード0用処理。
    fn process_mode0(&mut self, value: i32);
    /// モード非0用処理。
    fn process_other(&mut self, value: i32);
    /// データを登録する。
    fn register(&mut self, index: i32, data: u32);
    /// 文脈を閉じる。
    fn close(&mut self);
}
/// データ取得→モード分岐処理→登録→終了の順序（G031:9）。
pub fn dispatch_with_locked_data<O: LockedDataOps>(ops: &mut O, value: i32, mode: i32, index: i32) {
    let data = ops.get_data();
    if mode == 0 { ops.process_mode0(value); } else { ops.process_other(value); }
    ops.register(index, data);
    ops.close();
}

/// 生成元レコード（G031:28 コンストラクタ相当）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ConstructedRecord {
    /// 生成元への参照識別値。
    pub source: u32,
    /// 第2引数。
    pub b: i32,
    /// 第3引数。
    pub c: i32,
    /// 生成元内の情報値のコピー。
    pub info: u32,
    /// 生成元＋0x1a0 側サブ値。
    pub sub_a: u32,
    /// 生成元＋0x190 側サブ値。
    pub sub_b: u32,
}
/// 生成元から各値を読み、初期化順に組み立てる。
pub fn construct_record(source: u32, info: u32, sub_a: u32, sub_b: u32, b: i32, c: i32) -> ConstructedRecord {
    ConstructedRecord { source, b, c, info, sub_a, sub_b }
}

/// 仮想呼出し対象シーム（G031:50）。
pub trait VirtualTarget {
    /// 識別値・引数・自身を渡す呼出し。
    fn vf4(&mut self, id: u32, arg: i32, this_id: u32);
    /// 引数なし呼出し。
    fn vf18(&mut self);
}
/// 対象へ2回続けて呼ぶ：識別値付き呼出しの後に無引数呼出し（G031:50）。
pub fn call_target_pair<T: VirtualTarget>(target: &mut T, this_id: u32) {
    target.vf4(0x00e8_5744, 2, this_id);
    target.vf18();
}

/// 値保持オブジェクト（G031:62）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GuardedValue {
    /// 退避される値。
    pub unk1c: i32,
}
/// 値を退避し 0 にして処理を呼び、元の値へ戻す（G031:62）。
pub fn call_with_cleared_value(obj: &mut GuardedValue, arg: i32, call: &mut dyn FnMut(i32)) {
    let saved = obj.unk1c;
    obj.unk1c = 0;
    call(arg);
    obj.unk1c = saved;
}

/// 二重渡しシーム（G031:64）。
pub trait DoublePass {
    /// 同じ値を2回渡す呼出し。
    fn call_twice_same(&mut self, a: i32, b: i32);
}
/// 所有者の内部へ同じ値を2引数とも渡す。
pub fn forward_value_doubled<T: DoublePass>(inner: &mut T, value: i32) { inner.call_twice_same(value, value); }

/// ディスパッチノード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchNode {
    /// 種別。負でなければ走査対象、0x17 以上で分岐表対象。
    pub kind: i32,
    /// 次ノードのインデックス。負で終端。
    pub next: i32,
}
/// ノード列を辿るディスパッチ走査の中核（G031:42/43 共通形）。
/// ノードが無ければ即戻り、種別が 0x17 以上の間はハンドラを呼び次へ進む。
pub fn walk_dispatch_nodes(nodes: &[DispatchNode], start: Option<usize>, handler: &mut dyn FnMut(i32)) {
    let mut cur = match start { Some(i) => i, None => return };
    loop {
        let node = nodes[cur];
        if node.kind < 0x17 { break; }
        handler(node.kind);
        if node.next < 0 { break; }
        cur = node.next as usize;
        if cur >= nodes.len() { break; }
    }
}

/// セクタ要素の訪問シーム（G031:46）。
pub trait SectorVisitor {
    /// 要素種別に応じた関数ポインタ相当の有無を返し、あれば訪問する。
    fn visit(&mut self, elem_kind: u8, offset: usize);
}
/// セクタ列の収集順序の中核：先に全セクタを登録し、次に要素を辿る（G031:46 の部分）。
/// 要素サイズは種別 2/6 で 0x20、4 で 0x30、それ以外はヘッダ値で進む。
pub fn sector_element_sizes(bytes: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < bytes.len() {
        match bytes[p] {
            2 | 6 => out.push(0x20),
            4 => out.push(0x30),
            _ => {}
        }
        let step = if p + 3 < bytes.len() { bytes[p + 3] as usize } else { 0 };
        if step == 0 { break; }
        p += step;
    }
    out
}

/// レコードブロックのコピー（G031:45 の中核）。
/// ヘッダと件数を写し、件数分だけ 8成分ブロック＋末尾整数列を写す。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BlockRecord {
    /// ヘッダ値。
    pub hdr: u32,
    /// 件数。
    pub count4: i32,
    /// ブロック数（末尾位置計算用）。
    pub count6: usize,
    /// 1ブロックあたりバイト数。
    pub stride: usize,
    /// 本体成分列（8成分×件数）。
    pub body: Vec<f32>,
    /// 末尾整数列。
    pub tail: Vec<i32>,
}
/// ブロックレコードを写す。
pub fn copy_block_record(dst: &mut BlockRecord, src: &BlockRecord) {
    dst.hdr = src.hdr;
    dst.count4 = src.count4;
    dst.count6 = src.count6;
    dst.stride = src.stride;
    dst.body = src.body.clone();
    dst.tail = src.tail.clone();
}

/// 情報レコード初期化の結果判定（G031:52 の中核）。
/// 検証が通ればサイズ等を埋めて 0、通らなければ 1 を返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct AllocInfo {
    /// サイズ。
    pub size: i32,
    /// バッファ識別値。
    pub buffer: u32,
    /// 固定値群。
    pub fixed: [i32; 6],
}
/// 検証シームと確保シームを受けて初期化する。
pub fn init_alloc_info(valid: bool, size: i32, allocate: &mut dyn FnMut(i32) -> u32, info: &mut AllocInfo) -> i32 {
    if valid {
        info.size = size;
        info.buffer = allocate(size);
        info.fixed = [1000, 1000, 1000, 3, 4, 2];
        return 0;
    }
    1
}

/// ハッシュエントリ探索の中核（G031:87）。
/// 種別でデータ開始オフセットを決め、キーが両方一致すればそのオフセットを返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HashEntry {
    /// 種別。
    pub kind: u8,
    /// 第1キー。
    pub key1: i32,
    /// 第2キー。
    pub key2: i32,
    /// 次エントリまでのサイズ。
    pub size: usize,
}
/// エントリ列からキーを探す。種別1は終端（なし）、種別0は読み飛ばす。
pub fn find_hash_entry(entries: &[HashEntry], key1: i32, key2: i32) -> Option<(usize, usize)> {
    for (idx, e) in entries.iter().enumerate() {
        match e.kind {
            2 | 3 | 6 => { if e.key2 == key2 && e.key1 == key1 { return Some((idx, 0x10)); } }
            4 | 5 => { if e.key2 == key2 && e.key1 == key1 { return Some((idx, 0x20)); } }
            1 => return None,
            _ => {}
        }
    }
    None
}

/// 配列の初期確保判定（G031:88 の中核計算）。
/// 容量が 4 未満なら倍化（下限4）した新容量を返す。確保自体はシーム側。
pub fn initial_array_capacity(capacity_and_flags: u32) -> Option<u32> {
    let capacity = capacity_and_flags & 0x3fff_ffff;
    if capacity < 4 {
        let doubled = capacity * 2;
        return Some(if doubled > 4 { doubled } else { 4 });
    }
    None
}

/// 新規エントリの初期値（G031:88 の末尾代入）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayEntryInit {
    /// 値群。
    pub values: [i32; 5],
}
/// エントリ初期値：順に 0x10、1、-1、-1、0x10 の位置対応を返す。
pub fn new_array_entry_init() -> ArrayEntryInit {
    ArrayEntryInit { values: [0x10, 1, -1, -1, 0x10] }
}

/// クラスからの確保サイズ決定（G031:70 の中核走査）。
/// 末尾から辿り、-1 でない最初のオフセットについて サイズ＋オフセット を返す。
pub fn pick_alloc_size(offsets: &[i32], sizes: &[i32]) -> Option<i32> {
    let mut i = offsets.len() as i32 - 1;
    // 原典はクラス件数から数えるが、ここでは与えられた列長を件数とする。
    while i >= 0 {
        let idx = i as usize;
        if offsets[idx] != -1 { return Some(sizes[idx] + offsets[idx]); }
        i -= 1;
    }
    Some(0)
}

/// 軸数レコードの集計（G031:131 の中核）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct AxisEntry {
    /// 種別。
    pub kind: u8,
    /// コード。
    pub code: u8,
}
/// 未対応ペア有無の判定：どちらかのカウントに 0x555555 パターンが残れば真。
pub fn has_unpaired(first_counts: u32, second_counts: u32) -> bool {
    ((first_counts & 0x555555) > 0) || ((second_counts & 0x555555) > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guarded_restores() {
        let mut o = GuardedValue { unk1c: 42 };
        let mut seen = 0;
        call_with_cleared_value(&mut o, 7, &mut |a| seen = a);
        assert_eq!(seen, 7);
        assert_eq!(o.unk1c, 42);
    }
    #[test]
    fn hash_find() {
        let es = [HashEntry { kind: 0, key1: 0, key2: 0, size: 16 }, HashEntry { kind: 4, key1: 3, key2: 5, size: 32 }, HashEntry { kind: 1, key1: 0, key2: 0, size: 0 }];
        assert_eq!(find_hash_entry(&es, 3, 5), Some((1, 0x20)));
        assert_eq!(find_hash_entry(&es, 9, 9), None);
    }
    #[test]
    fn capacity_calc() {
        assert_eq!(initial_array_capacity(0), Some(4));
        assert_eq!(initial_array_capacity(3), Some(6));
        assert_eq!(initial_array_capacity(10), None);
        assert_eq!(initial_array_capacity(0x8000_0002), Some(4));
    }
    #[test]
    fn alloc_size_pick() {
        assert_eq!(pick_alloc_size(&[-1, 10, -1], &[100, 200, 300]), Some(210));
        assert_eq!(pick_alloc_size(&[-1, -1], &[100, 200]), Some(0));
    }
    #[test]
    fn sector_sizes() {
        // [kind=2, ?, ?, step=4, kind=4, ?, ?, step=0] second step 0 stops
        let bytes = [2u8, 0, 0, 4, 4, 0, 0, 0];
        assert_eq!(sector_element_sizes(&bytes), vec![0x20, 0x30]);
    }
    #[test]
    fn walk_nodes() {
        let nodes = [DispatchNode { kind: 0x20, next: 1 }, DispatchNode { kind: 0x30, next: 2 }, DispatchNode { kind: 0x10, next: -1 }];
        let mut got = Vec::new();
        walk_dispatch_nodes(&nodes, Some(0), &mut |k| got.push(k));
        assert_eq!(got, vec![0x20, 0x30]);
        let mut got2 = Vec::new();
        walk_dispatch_nodes(&nodes, None, &mut |k| got2.push(k));
        assert!(got2.is_empty());
    }
    #[test]
    fn alloc_info_ok() {
        let mut info = AllocInfo::default();
        let r = init_alloc_info(true, 64, &mut |s| (s * 2) as u32, &mut info);
        assert_eq!(r, 0); assert_eq!(info.buffer, 128); assert_eq!(info.fixed, [1000, 1000, 1000, 3, 4, 2]);
        let mut info2 = AllocInfo::default();
        assert_eq!(init_alloc_info(false, 64, &mut |_| 0, &mut info2), 1);
    }
}
