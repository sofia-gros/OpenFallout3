//! m01: 0x00468bd0, 0x00478ae0, 0x0047af10, 0x0047deb0, 0x0047af50,
//! 0x0047b6e0, 0x00464600, 0x0046ff60, 0x00470b70 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x00468bd0 ----------

/// 0x00468bd0 のセル。cell_flags の bit1 が水の有無。
pub struct WaterCell {
    /// セルフラグ。
    pub cell_flags: u8,
}

impl WaterCell {
    /// 水があるか（flags & 2）。
    pub fn has_water(&self) -> bool {
        self.cell_flags & 2 != 0
    }
}

/// 0x00468bd0 の外部ステップ seam 群。
pub trait WaterSteps {
    /// メモリコンテキスト（RAII ガード）の開始。タグは原典の 0x1d。
    fn push_context(&mut self, tag: u32);
    /// グローバル水ポイント一覧の clear。
    fn clear_points(&mut self);
    /// グローバルポイントリストの再初期化呼び出し。
    fn reset_points(&mut self);
    /// 第1の構築ステップ。
    fn step_one(&mut self, cell: &WaterCell);
    /// 第2の構築ステップ。
    fn step_two(&mut self, cell: &WaterCell);
    /// 第3の構築ステップ。
    fn step_three(&mut self, cell: &WaterCell);
}

/// 0x00468bd0: コンテキスト開始後、水のあるセルだけを処理する。
/// グローバルが無い場合はその呼び出しだけを飛ばす。
pub fn update_water_cell<S: WaterSteps>(
    steps: &mut S,
    cell: Option<&WaterCell>,
    has_points: bool,
    has_list: bool,
) {
    steps.push_context(0x1d);
    let cell = match cell {
        Some(c) if c.has_water() => c,
        _ => return,
    };
    if has_points {
        steps.clear_points();
    }
    if has_list {
        steps.reset_points();
    }
    steps.step_one(cell);
    steps.step_two(cell);
    steps.step_three(cell);
}

// ---------- 0x00478ae0 ----------

/// 0x00478ae0 の検索パラメータ。walker seam が callback 経由で result を書く。
pub struct KeySearch {
    /// 先頭フィールド（未使用）。
    pub unk00: i32,
    /// 検索フラグ（原典は true で初期化）。
    pub flag: bool,
    /// 検索種別（原典は 0x12 で初期化）。
    pub search_type: i32,
    /// 予備フィールド（原典は 0 で初期化）。
    pub unk0c: i32,
    /// 検索キー。
    pub key: i32,
    /// 結果（原典は -1 で初期化）。
    pub result: i32,
}

/// 0x00478ae0: 検索構造体を初期化し、ツリー走査 seam に委ね、result を返す。
pub fn find_by_key<W: FnMut(&mut KeySearch)>(mut walk: W, key: i32) -> i32 {
    let mut s = KeySearch {
        unk00: 0,
        flag: true,
        search_type: 0x12,
        unk0c: 0,
        key,
        result: -1,
    };
    walk(&mut s);
    let r = s.result;
    if r == -1 {
        return -1;
    }
    r
}

// ---------- 0x0047af10 ----------

/// 0x0047af10 の正方グリッド所有者。辺の長さ count。
pub struct CellVisitor {
    /// 辺の長さ。
    pub count: u32,
}

impl CellVisitor {
    /// 0x0047af10: row 0..count × col 0..count の順に visit seam を呼ぶ。
    pub fn visit_all<V: FnMut(u32, u32)>(&self, mut visit: V) {
        for row in 0..self.count {
            for col in 0..self.count {
                visit(row, col);
            }
        }
    }
}

// ---------- 0x0047deb0 ----------

/// 0x0047deb0 のリストノード。target は targets 配列への添字。
pub struct NotifyNode {
    /// 通知先（無い場合は None）。
    pub target: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 通知先 seam。
pub trait NotifyTarget {
    /// 通知呼び出し。引数は原典どおり (0, 0, 0, 所有者の値)。
    fn notify(&mut self, a: i32, b: i32, c: i32, arg: i32);
}

/// 0x0047deb0: リストを辿って通知する。次も通知先も無いノードで打ち切る
/// （そのノード自身は通知しない）。
pub fn notify_list<T: NotifyTarget>(
    nodes: &[NotifyNode],
    targets: &mut [Option<T>],
    head: Option<usize>,
    arg: i32,
) {
    let mut n = head;
    while let Some(i) = n {
        let node = &nodes[i];
        if node.next.is_none() && node.target.is_none() {
            break;
        }
        if let Some(t) = node.target {
            if let Some(obj) = targets[t].as_mut() {
                obj.notify(0, 0, 0, arg);
            }
        }
        n = node.next;
    }
}

// ---------- 0x0047af50 ----------

/// 0x0047af50 のセル。基準座標を持つ。
pub struct GridCellPos {
    /// 基準 x。
    pub unk04: i32,
    /// 基準 y。
    pub unk08: i32,
}

/// 0x0047af50: 差分を計算して仮想関数 seam へ渡し、(0,0) でなければ true。
pub fn cell_delta<V: FnMut(i32, i32)>(cell: &GridCellPos, x: i32, y: i32, mut vf: V) -> bool {
    let dx = x - cell.unk04;
    let dy = y - cell.unk08;
    vf(dx, dy);
    if dx == 0 && dy == 0 {
        return false;
    }
    true
}

// ---------- 0x0047b6e0 ----------

/// 要素の後片付け seam。
pub trait Cleanup {
    /// 後片付け呼び出し。
    fn cleanup(&mut self);
}

/// 0x0047b6e0: dim×dim を行優先に辿り、要素があれば cleanup を呼ぶ。
pub fn cleanup_all<E: Cleanup>(dim: u32, elems: &mut [Option<E>]) {
    let mut i = 0;
    while i < dim {
        let mut j = 0;
        while j < dim {
            let idx = (i * dim + j) as usize;
            if let Some(e) = elems[idx].as_mut() {
                e.cleanup();
            }
            j += 1;
        }
        i += 1;
    }
}

// ---------- 0x00464600 ----------

/// 0x00464600 のアニメーション参照 seam 群。
pub trait AnimSource {
    /// パスでアニメーションを探す。見つかれば true。
    fn find(&mut self, path: &str) -> bool;
    /// フラグ取得。
    fn flag(&mut self) -> bool;
    /// アニメーション追加。
    fn add(&mut self, flag: bool);
}

/// 0x00464600: 名前リストを辿り、`folder\SpecialAnims\name` を構築して探し、
/// フラグは常時取得し、見つかった場合だけ追加する。
pub fn load_special_anims<S: AnimSource>(src: &mut S, names: &[&str], folder: &str) {
    for name in names {
        let path = format!("{folder}\\SpecialAnims\\{name}");
        let found = src.find(&path);
        let flag = src.flag();
        if found {
            src.add(flag);
        }
    }
}

// ---------- 0x0046ff60 ----------

/// 0x0046ff60 のノード。
pub struct SumNode {
    /// 加算対象フィールド。
    pub unk04: i32,
}

/// 最初の非 null 要素の添字（原典の First()）。
pub fn first_non_null(items: &[Option<SumNode>]) -> Option<usize> {
    for (i, it) in items.iter().enumerate() {
        if it.is_some() {
            return Some(i);
        }
    }
    None
}

/// 0x0046ff60: イテレータ seam がカーソルを進めつつ出力値を返し、
/// 出力があれば unk04 相当を合計する。カーソルが尽きたら終了。
pub fn sum_list<I: FnMut(&mut Option<usize>) -> Option<i32>>(
    first: Option<usize>,
    advance: &mut I,
) -> i32 {
    let mut sum = 0;
    let mut cur = first;
    while cur.is_some() {
        let out = advance(&mut cur);
        if let Some(v) = out {
            sum += v;
        }
    }
    sum
}

// ---------- 0x00470b70 ----------

/// 参照カウント対象 seam。
pub trait RefObj {
    /// 参照カウントを減らし、新しい値を返す。
    fn dec_ref(&mut self) -> i64;
    /// カウント 0 での削除呼び出し。
    fn delete_this(&mut self);
    /// 参照カウントを増やす。
    fn inc_ref(&mut self);
}

/// 0x00470b70: スロットへ別オブジェクトを割り当てる。値が同じなら何もしない。
/// 旧オブジェクトを減らし（0 なら削除）、代入し、新オブジェクトを増やす順序。
pub fn assign_ref_slot<T: RefObj>(slot: &mut Option<usize>, objs: &mut [T], new: Option<usize>) {
    let old = *slot;
    if old != new {
        if let Some(o) = old {
            if objs[o].dec_ref() == 0 {
                objs[o].delete_this();
            }
        }
        *slot = new;
        if let Some(n) = new {
            objs[n].inc_ref();
        }
    }
}
