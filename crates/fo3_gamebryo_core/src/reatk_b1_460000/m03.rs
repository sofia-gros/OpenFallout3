//! m03: 0x00475280, 0x004751d0, 0x004751f0, 0x0047fd30, 0x004768c0,
//! 0x0047b370, 0x0047cbf0, 0x0047d120, 0x0046c0f0, 0x00475660, 0x004756f0 の下書き。

/// 3成分点（0x00475280 用）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Point3 {
    /// 0x00475280: 外積 (y*p.z - z*p.y, z*p.x - x*p.z, x*p.y - y*p.x)。
    pub fn cross(&self, p: &Point3) -> Point3 {
        Point3 {
            x: self.y * p.z - self.z * p.y,
            y: self.z * p.x - self.x * p.z,
            z: self.x * p.y - self.y * p.x,
        }
    }
}

/// 検索結果ペア（0x004751d0 / 0x004751f0 用）。
pub struct LookupPair {
    /// 1つ目の値（index として使われる）。
    pub first: u32,
    /// 2つ目の値（second として使われる）。
    pub second: i32,
}

/// 0x004751d0: キーの id で検索 seam を呼び、結果の second を返す。
pub fn lookup_second(id: u16, lookup: &mut dyn FnMut(u32) -> LookupPair) -> i32 {
    let pair = lookup(id as u32);
    pair.second
}

/// 0x004751f0: 保持値で検索 seam を呼び、結果の index（first）を返す。
pub fn lookup_index(value: u16, lookup: &mut dyn FnMut(u16) -> LookupPair) -> u32 {
    lookup(value).first
}

/// 後始末 seam を持つ節点（0x0047fd30 用）。
pub trait CleanNode {
    /// 後始末 seam。
    fn clean(&mut self);
    /// 識別子。
    fn id(&self) -> usize;
}

/// 0x0047fd30: head があれば clean を呼び、再度 clean してから
/// ヒープ解放 seam へ渡し、最後に head を空にする。
/// 原典は head に対して clean が合計2回呼ばれる。
pub fn clean_and_free_head(
    head: &mut Option<Box<dyn CleanNode>>,
    heap_free: &mut dyn FnMut(usize),
) {
    if let Some(node) = head.as_mut() {
        node.clean();
    }
    if let Some(node) = head.as_mut() {
        node.clean();
        heap_free(node.id());
    }
    *head = None;
}

/// 受け渡し用レコード（0x004768c0 用）。
pub struct TripleRecord {
    /// a フィールド。
    pub a: i32,
    /// b フィールド。
    pub b: i32,
    /// c フィールド。
    pub c: i32,
    /// f フィールド。
    pub f: f32,
}

/// 0x004768c0: p4 が無ければ false。あればレコードを組み立てて seam へ渡す。
pub fn forward_record(
    a1: i32,
    a2: i32,
    a3: i32,
    p4: Option<usize>,
    a5: f32,
    seam: &mut dyn FnMut(&TripleRecord, usize) -> bool,
) -> bool {
    match p4 {
        None => false,
        Some(p) => {
            let s = TripleRecord { a: a1, b: a2, c: a3, f: a5 };
            seam(&s, p)
        }
    }
}

/// 削除対象要素 seam（0x0047b370 用）。
pub trait RemoveItem {
    /// 引数付き呼び出し seam。
    fn call_with(&mut self, arg: i32);
}

/// 0x0047b370 の所有者。remove は仮想 seam で、ここでは取り除きを記録する。
pub struct RemoveGrid {
    /// 辺の長さ。
    pub dimension: usize,
    /// 要素群。
    pub data: Vec<Option<Box<dyn RemoveItem>>>,
    /// remove seam の呼び出し記録。
    pub remove_log: Vec<(usize, usize)>,
}

impl RemoveGrid {
    /// 範囲内なら要素への参照（原典の at は範囲外で 0）。
    pub fn at(&self, row: usize, col: usize) -> Option<&Option<Box<dyn RemoveItem>>> {
        if row < self.dimension && col < self.dimension {
            self.data.get(row * self.dimension + col)
        } else {
            None
        }
    }
    /// remove seam: 記録し要素を取り除く。
    pub fn remove(&mut self, row: usize, col: usize) {
        self.remove_log.push((row, col));
        if row < self.dimension && col < self.dimension {
            self.data[row * self.dimension + col] = None;
        }
    }
    /// 0x0047b370: 要素があれば call_with(1) の後に remove する。
    /// 原典は範囲外 at の結果を無ガードで解参照する（未定義動作・記録のみ）。
    pub fn remove_cell(&mut self, row: usize, col: usize) {
        let present = matches!(self.at(row, col), Some(Some(_)));
        if present {
            if let Some(item) = &mut self.data[row * self.dimension + col] {
                item.call_with(1);
            }
            self.remove(row, col);
        }
    }
}

/// 破棄 seam を持つ単体オブジェクト（0x0047cbf0 用）。
pub trait DeleteThis {
    /// free フラグ付き破棄 seam。
    fn delete_this(&mut self, free: bool);
}

/// 0x0047cbf0: グローバルがあれば delete_this(true) を呼び、その後に空へ戻す。
pub fn delete_singleton(slot: &mut Option<Box<dyn DeleteThis>>) {
    if let Some(obj) = slot.as_mut() {
        obj.delete_this(true);
    }
    *slot = None;
}

/// 0x0047d120: form 値 seam と mode 値 seam を max seam で合わせ、
/// 刻み丸め seam（刻み 0.1）を適用した結果を返す。
/// 呼び出し順は原典の式の記述順: form 値、mode 値(1)、max、丸め。
pub fn rounded_form_value(
    form_token: usize,
    form_value: &mut dyn FnMut(usize) -> i32,
    mode_value: &mut dyn FnMut(i32) -> f32,
    max_seam: &mut dyn FnMut(f32, f32) -> f32,
    round_step: &mut dyn FnMut(f32, f32) -> f32,
) -> f32 {
    let raw = form_value(form_token);
    let mode = mode_value(1);
    let maxed = max_seam(raw as f32, mode);
    round_step(maxed, 0.1)
}

/// 2成分ペア（0x0046c0f0 用）。
#[derive(Clone, Copy, Default)]
pub struct PairU {
    /// x 成分。
    pub x: u32,
    /// y 成分。
    pub y: u32,
}

/// 3x3 行列（0x0046c0f0 用）。
#[derive(Clone, Copy, Default)]
pub struct Matrix9 {
    /// 要素群。
    pub elements: [f32; 9],
}

/// 0x0046c0f0 の構築対象。平面群のマスクは内部構築で 0x3f。
pub struct TaskObject {
    /// 中心点。
    pub center: Point3,
    /// ペア。
    pub pair: PairU,
    /// 行列。
    pub matrix: Matrix9,
    /// value40。
    pub value40: u32,
    /// 平面群マスク。
    pub planes_mask: u32,
    /// flag_e4。
    pub flag_e4: bool,
    /// flag_e5。
    pub flag_e5: bool,
    /// flag_ea。
    pub flag_ea: bool,
}

impl TaskObject {
    /// 原典の構築順: center/pair/matrix をコピーし、
    /// flag_e4=1、flag_e5=1、value40=0、flag_ea=1 を代入する。
    pub fn new(center: Point3, pair: PairU, matrix: Matrix9) -> Self {
        Self {
            center,
            pair,
            matrix,
            value40: 0,
            planes_mask: 0x3f,
            flag_e4: true,
            flag_e5: true,
            flag_ea: true,
        }
    }
}

/// 相対値レコード（0x00475660 / 0x004756f0 用）。
pub struct RelativeValue {
    /// オフセット（符号付き1バイト）。
    pub offset: i8,
    /// タグ。
    pub tag: u8,
}

/// 0x00475660: タグが 2 のときだけ base+offset の相対位置（オフセット値）を返す。
pub fn relative_target_2(value: &RelativeValue) -> Option<isize> {
    if value.tag == 2 {
        Some(value.offset as isize)
    } else {
        None
    }
}

/// 0x004756f0: タグが 1 のときだけ base+offset の相対位置（オフセット値）を返す。
pub fn relative_target_1(value: &RelativeValue) -> Option<isize> {
    if value.tag == 1 {
        Some(value.offset as isize)
    } else {
        None
    }
}
