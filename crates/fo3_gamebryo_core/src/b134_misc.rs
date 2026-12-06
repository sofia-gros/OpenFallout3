//! B134 バンドルの小物ヘルパー群の下書き（整数・配列・文字列・走査）。
//! 計算トレースを原典に一致させる。同定できない呼び先はシーム引数で分離する。

use std::sync::atomic::{AtomicI32, Ordering};

use crate::b134_geo::Point3;

/// 00aa2ea0: 64 ビットキーを 32 ビットへ落としてバケット数で割った余り。
pub fn hash_bucket(key: u64, bucket_count: u32) -> u32 {
    (key as u32) % bucket_count
}

/// 00aa2ec0: 64 ビット値の単純ストア。
pub fn store_i64(value: i64, destination: &mut i64) {
    *destination = value;
}

/// 00aa2ee0: `first >= second` を int として返す。
pub fn ge_i64(first: i64, second: i64) -> i32 {
    (first >= second) as i32
}

/// 00aa2f10: ペア等価 `a == c && b == d`。
pub fn pair_eq(a: u32, b: u32, c: u32, d: u32) -> bool {
    a == c && b == d
}

/// 00aa4990: キーのバイト 2（グループ）とバイト 7（インデックス）から `index + group * 4`。
pub fn settings_index(key: i64) -> i32 {
    let group = ((key >> 16) & 0xff) as i32;
    let index = ((key >> 56) & 0xff) as i32;
    index + group * 4
}

/// Interlocked 系カウンタの所有者（00aa2ce0 / 00aa2cf0 / 00aa2f40 の共通形）。
#[derive(Default)]
pub struct CountedState {
    count: AtomicI32,
}

impl CountedState {
    /// InterlockedIncrement 相当。
    pub fn increment(&self) -> i32 {
        self.count.fetch_add(1, Ordering::SeqCst) + 1
    }
    /// InterlockedDecrement 相当。
    pub fn decrement(&self) -> i32 {
        self.count.fetch_sub(1, Ordering::SeqCst) - 1
    }
    pub fn value(&self) -> i32 {
        self.count.load(Ordering::SeqCst)
    }
}

/// 00aa7ab0: 0x64 バイトブロック列のコピー。重なり方向で走査方向が決まる。
/// 要素コピーはシーム（dst 要素番号, src 要素番号）。
pub fn copy_blocks(dst: usize, src: usize, count: u32, copy_one: &mut dyn FnMut(usize, usize)) {
    if count == 0 {
        return;
    }
    if dst < src {
        for i in 0..count as usize {
            copy_one(dst + i, src + i);
        }
    } else if dst > src {
        let mut i = count as i32 - 1;
        while i >= 0 {
            copy_one(dst + i as usize, src + i as usize);
            i -= 1;
        }
    }
}

/// 00aa5810 / 00ab4040 共通形: 範囲削除。残りが amount 未満なら残りを、そうでなければ amount を移動量とする。
/// 要素破棄と要素移動はシーム。
pub fn erase_range(
    size: &mut usize,
    index: usize,
    amount: usize,
    destroy: &mut dyn FnMut(usize, usize),
    shift: &mut dyn FnMut(usize, usize, usize),
) {
    let rest = *size - index - amount;
    let moved = if rest < amount { rest } else { amount };
    destroy(index, amount);
    shift(index, *size - moved, moved);
    *size -= amount;
}

/// 00aae7d0: 先頭から線形探索し、見つかればインデックス、無ければ -1。
pub struct IntSearch {
    pub items: Vec<i32>,
}

impl IntSearch {
    pub fn find(&self, item: i32) -> i32 {
        let count = self.items.len();
        let mut i = 0;
        while i < count {
            if self.items[i] == item {
                return i as i32;
            }
            i += 1;
        }
        -1
    }
}

/// 00aa9fe0: 要素列の等価比較（null は false、件数不一致は false）。
pub fn items_equal<T: PartialEq>(a: &[T], b: Option<&[T]>) -> bool {
    let b = match b {
        None => return false,
        Some(b) => b,
    };
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

/// 00abb860: 0 は全域値シーム A、1 は全域値シーム B、それ以外は 0。
pub fn map_short_value(value: i16, global_for_zero: i32, global_for_one: i32) -> i32 {
    if value == 0 {
        return global_for_zero;
    }
    if value == 1 {
        global_for_one
    } else {
        0
    }
}

/// 00ab7b40: 述語シームの結果が 0 のとき true。
pub fn pred_is_zero(value: i32, pred: &dyn Fn(i32) -> i32) -> bool {
    pred(value) == 0
}

/// 00ab0140: 5 フィールド等価（m_0e / m_0c の評価が後段に連なる原典形）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntryKey {
    pub m00: u32,
    pub m04: u32,
    pub m08: u32,
    pub m0c: u16,
    pub m0e: u16,
}

pub fn entry_key_eq(a: &EntryKey, b: &EntryKey) -> bool {
    ((a.m00 == b.m00) && (a.m04 == b.m04) && (a.m08 == b.m08)) && (a.m0e == b.m0e) && (a.m0c == b.m0c)
}

/// 00ab0190: 等価の否定。
pub fn entry_key_ne(a: &EntryKey, b: &EntryKey) -> bool {
    !entry_key_eq(a, b)
}

/// 00ab3db0: テーブル参照。
pub fn entry_table_get(entries: &[u32], index: usize) -> u32 {
    entries[index]
}

/// 00aad3a0: 現在値をスタックへ退避してから現在値を差し替える。
pub struct ValueStack {
    pub stack: [i32; 8],
    pub depth: usize,
    pub current: i32,
    pub counter: usize,
    pub restored: i32,
    pub saved: [i32; 8],
}

impl ValueStack {
    pub fn push(&mut self, value: i32) {
        self.stack[self.depth] = self.current;
        self.depth += 1;
        self.current = value;
    }
    /// 00aad3d0: カウンタを 1 減らし、その位置の保存値を復元スロットへ写す。
    pub fn pop_index(&mut self) {
        self.counter -= 1;
        self.restored = self.saved[self.counter];
    }
}

/// 00ab00a0: 角度を周期シームで [0, period) へ巻き戻してから 1000 倍して u16 化する。
pub struct AngleValue {
    pub value: u16,
}

impl AngleValue {
    pub fn set_from_angle(&mut self, mut angle: f32, period: f32) {
        while angle < 0.0 {
            angle += period;
        }
        while angle >= period {
            angle -= period;
        }
        // 原典の C キャストは剰余で切り詰めるため、u32 経由で u16 化する（飽和させない）。
        self.value = (angle * 1000.0) as u32 as u16;
    }
}

/// 00aa73e0: パス文字列の最初の ':' 以降を名前とする。パスが無ければ "MAIN"。
pub fn section_name(path: Option<&str>) -> &str {
    let mut name = "MAIN";
    if let Some(path) = path {
        if let Some(pos) = path.find(':') {
            name = &path[pos + 1..];
        } else {
            name = path;
        }
    }
    name
}

/// 00aa7420: 設定名の ':' までをキーとする。名前が無ければ空文字列。
pub fn key_name(name: Option<&str>) -> &str {
    match name {
        None => "",
        Some(n) => match n.find(':') {
            Some(pos) => &n[..pos],
            None => n,
        },
    }
}

/// 00aa7b30 のコンテナ: 6 エントリ＋処理済みフラグ。
pub struct FlagContainer {
    pub flags: u32,
    pub entries: [i32; 6],
}

/// 00aa7b30: フラグの立つエントリを順に処理する。結果 2 で中断、1 でそのビットを落とす。
/// 全 6 件を回り切れば true。
pub fn tree_walk(container: &mut FlagContainer, method: &mut dyn FnMut(&i32) -> i32) -> bool {
    if container.flags == 0 {
        return true;
    }
    let mut i = 0usize;
    loop {
        let flags = container.flags;
        let mask = 1u32 << i;
        if flags & mask != 0 {
            let result = method(&container.entries[i]);
            if result == 2 {
                break;
            }
            if result == 1 {
                container.flags = flags & !mask;
            }
        }
        i += 1;
        if i >= 6 {
            break;
        }
    }
    i == 6
}

/// 00aa7ba0: マスクの立つエントリを順に検査し、失敗で中断する。ビットは volatile 的に都度読み直す。
pub struct MaskSet {
    pub mask: u32,
    pub entries: [i32; 6],
}

pub fn mask_set_walk(set: &mut MaskSet, check: &dyn Fn(&i32) -> i32) -> bool {
    if set.mask == 0 {
        return false;
    }
    let mut i = 0usize;
    loop {
        let mask = set.mask;
        let bit = 1u32 << i;
        if mask & bit != 0 {
            if check(&set.entries[i]) != 1 {
                break;
            }
            set.mask = mask & !bit;
        }
        i += 1;
        if i >= 6 {
            break;
        }
    }
    i != 6
}

/// 2 成分点列のポリゴン。
pub struct Polygon2 {
    pub points: Vec<[f32; 2]>,
}

impl Polygon2 {
    /// 00aac080: 符号付き面積の半分。
    pub fn area(&self) -> f32 {
        let mut area = 0.0f32;
        let n = self.points.len();
        for i in 0..n {
            let j = (i + 1) % n;
            area += self.points[i][0] * self.points[j][1];
            area -= self.points[i][1] * self.points[j][0];
        }
        area * 0.5
    }
}

/// 3 成分点列のポリゴン。
pub struct Polygon3 {
    pub points: Vec<Point3>,
}

impl Polygon3 {
    /// 00aac030: 全点の z を 0 にする（コピー経由の原典形）。
    pub fn flatten_z(&mut self) {
        for i in 0..self.points.len() {
            let mut tmp = self.points[i];
            tmp.z = 0.0;
            self.points[i] = tmp;
        }
    }
}

/// 00aac5f0: 両端から交換しながら反転する。
pub fn reverse_in_place<T: Copy>(data: &mut [T]) {
    if data.is_empty() {
        return;
    }
    let mut j = data.len() - 1;
    let mut i = 0;
    while i < j {
        let tmp = data[i];
        data[i] = data[j];
        data[j] = tmp;
        i += 1;
        j -= 1;
    }
}

/// 00aac1f0 の三角形: (x 成分, y 成分) の 3 点。A/B/C の添字順で原典の差分列を再現する。
pub struct Triangle2 {
    pub pts: [[f32; 2]; 3],
}

impl Triangle2 {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let (a, b, c) = (0usize, 1usize, 2usize);
        let pts = &self.pts;
        let eb = pts[c][0] as f64 - pts[b][0] as f64;
        let a1 = pts[c][1] - pts[b][1];
        let cf = (pts[a][0] - pts[c][0]) as f64;
        let e = pts[a][1] - pts[c][1];
        let h = (pts[b][0] - pts[a][0]) as f64;
        let k = pts[b][1] - pts[a][1];
        let p = x as f64 - pts[a][0] as f64;
        let f = y - pts[a][1];
        let ba = x as f64 - pts[b][0] as f64;
        let b1 = y - pts[b][1];
        let q = x as f64 - pts[c][0] as f64;
        let c1 = y - pts[c][1];
        let l = eb * b1 as f64 - a1 as f64 * ba;
        let i = h * f as f64 - k as f64 * p;
        let s = cf * c1 as f64 - e as f64 * q;
        l <= 0.0 && s <= 0.0 && i <= 0.0
    }
}

/// スマートポインタ風の要素配列（00ab8130 / 00ab8300 の対象形）。
pub struct PtrArray<T: Copy + PartialEq + Default> {
    pub base: Vec<T>,
    pub size: u16,
    pub max_size: u16,
    pub effective_size: u16,
}

impl<T: Copy + PartialEq + Default> PtrArray<T> {
    pub fn new(base: Vec<T>, size: u16, max_size: u16, effective_size: u16) -> Self {
        PtrArray { base, size, max_size, effective_size }
    }

    /// 00ab8130: サイズ変更。縮小時は切り捨て範囲の非空要素を数えて実効サイズを減らす。
    pub fn resize(&mut self, new_max: u32) {
        if new_max == self.max_size as u32 {
            return;
        }
        if new_max < self.size as u32 {
            let mut i = new_max as u16;
            while i < self.size {
                if self.base[i as usize] != T::default() {
                    self.base[i as usize] = T::default();
                    self.effective_size -= 1;
                }
                i += 1;
            }
            self.size = new_max as u16;
        }
        let saved = std::mem::take(&mut self.base);
        self.max_size = new_max as u16;
        if new_max > 0 {
            let mut next = vec![T::default(); new_max as usize];
            for i in 0..self.size as usize {
                next[i] = saved[i];
            }
            self.base = next;
        } else {
            self.base = Vec::new();
        }
    }

    /// 00ab8300: 空要素を詰めて実効サイズへ縮める。
    pub fn compact(&mut self) {
        if self.effective_size == self.size {
            return;
        }
        if self.effective_size != 0 {
            let mut j = 0usize;
            for i in 0..self.size as usize {
                if self.base[i] != T::default() {
                    if self.base[j] != self.base[i] {
                        self.base[j] = self.base[i];
                    }
                    j += 1;
                }
            }
        }
        let saved = std::mem::take(&mut self.base);
        self.max_size = self.effective_size;
        self.size = self.effective_size;
        if self.max_size > 0 {
            let mut next = vec![T::default(); self.max_size as usize];
            for i in 0..self.size as usize {
                next[i] = saved[i];
            }
            self.base = next;
        } else {
            self.base = Vec::new();
        }
    }
}

/// 空要素センチネル付き SetAt 配列（00abd420 / 00ab0270 の共通形、センチネルは 0 相当）。
pub struct SetAtArray<T: Copy + PartialEq + Default> {
    pub base: Vec<T>,
    pub size: u16,
    pub used: u16,
}

impl<T: Copy + PartialEq + Default> SetAtArray<T> {
    pub fn new(base: Vec<T>, size: u16, used: u16) -> Self {
        SetAtArray { base, size, used }
    }

    /// 添字が範囲外なら size を広げ、空⇔非空の遷移で used を増減させてから格納する。
    pub fn set_at(&mut self, index: usize, elem: T) {
        let empty = T::default();
        if index >= self.size as usize {
            self.size = (index + 1) as u16;
            if self.base.len() < self.size as usize {
                self.base.resize(self.size as usize, empty);
            }
            if elem != empty {
                self.used += 1;
            }
        } else if elem != empty {
            if self.base[index] == empty {
                self.used += 1;
            }
        } else if self.base[index] != empty {
            self.used -= 1;
        }
        self.base[index] = elem;
    }
}

/// 00ab8ab0: 末尾追加。容量不足なら成長シーム経由で広げてから格納し、添字を返す。
pub fn append_with_grow<T: Copy>(
    size: usize,
    capacity: usize,
    growth: usize,
    value: T,
    resize: &mut dyn FnMut(usize),
    set_at: &mut dyn FnMut(usize, T),
) -> usize {
    let index = size;
    if index >= capacity {
        resize(index + growth);
    }
    set_at(index, value);
    index
}

/// 00ab8f60 の積分対象データ。
pub struct IntegrateData {
    pub a: Vec<IntegratePair>,
    pub b: Vec<Point3>,
}

#[derive(Clone, Copy, Default)]
pub struct IntegratePair {
    pub v: Point3,
}

/// 00ab8f60: a.v += v、b -= v * s の順序を保持する。
pub struct Integrator {
    pub v: Point3,
    pub s: f32,
}

impl Integrator {
    pub fn step(&self, d: &mut IntegrateData, i: usize) {
        let pa = &mut d.a[i].v;
        pa.x = self.v.x + pa.x;
        pa.y = self.v.y + pa.y;
        pa.z = self.v.z + pa.z;
        let s2 = self.s;
        let t = Point3 { x: self.v.x * s2, y: self.v.y * s2, z: self.v.z * s2 };
        let pb = &mut d.b[i];
        pb.x -= t.x;
        pb.y -= t.y;
        pb.z -= t.z;
    }
}
