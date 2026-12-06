//! m05: 0x0047d200, 0x0047b810, 0x0046c840, 0x0046f720, 0x0047b560,
//! 0x00460e20, 0x00468d80, 0x0046dc90, 0x00470900, 0x0047f880 の下書き。
use std::cell::RefCell;
use std::rc::Rc;

/// ゲート付きオブジェクト seam（0x0047d200 用）。
pub trait ZeroGateObject {
    /// 問い合わせ seam。
    fn query(&mut self) -> i32;
    /// 値設定 seam。
    fn set_value(&mut self, value: i32);
}

/// 0x0047d200: 先頭オブジェクトがあり、query が 0 のときだけ set_value する。
pub fn set_first_if_zero(objects: &mut [Option<Box<dyn ZeroGateObject>>], value: i32) {
    if !objects.is_empty() {
        if let Some(object) = &mut objects[0] {
            if object.query() == 0 {
                object.set_value(value);
            }
        }
    }
}

/// 参照カウンタ対象（0x0047b810 / 0x0046c840 用）。
pub struct RefObj {
    /// 参照数。
    pub refs: i32,
    /// 破棄済みかどうか。
    pub destroyed: bool,
}

impl RefObj {
    /// 参照を1つ増やす。
    pub fn inc(&mut self) {
        self.refs += 1;
    }
    /// 参照を1つ減らし、0 になったら破棄済みにして true を返す。
    pub fn dec(&mut self) -> bool {
        self.refs -= 1;
        if self.refs == 0 {
            self.destroyed = true;
            return true;
        }
        false
    }
}

/// 参照の共有ハンドル。
pub type SharedRef = Rc<RefCell<RefObj>>;

/// 0x0047b810: 保持参照を差し替える。旧参照が新参照と異なる場合だけ、
/// 旧参照を dec（0 で破棄）、新参照へ差し替え、新参照を inc する。
/// status は無条件で 0 に戻す。
pub struct RefSlot {
    /// 保持参照。
    pub stored: Option<SharedRef>,
    /// ステータス。
    pub status: i32,
}

impl RefSlot {
    /// 原典の順序どおりに差し替える。
    pub fn set_ref(&mut self, value: Option<SharedRef>) {
        let same = match (&self.stored, &value) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            if let Some(old) = &self.stored {
                old.borrow_mut().dec();
            }
            self.stored = value;
            if let Some(new) = &self.stored {
                new.borrow_mut().inc();
            }
        }
        self.status = 0;
    }
}

/// 0x0046c840: a, b, c の順に、各参照があれば dec（0 で破棄）し空へ戻す。
pub struct ThreeRefs {
    /// 参照 a。
    pub a: Option<SharedRef>,
    /// 参照 b。
    pub b: Option<SharedRef>,
    /// 参照 c。
    pub c: Option<SharedRef>,
}

impl ThreeRefs {
    /// 原典の順序: 参照を取り出して dec し、その後にフィールドを空にする。
    pub fn release_all(&mut self) {
        for slot in [&mut self.a, &mut self.b, &mut self.c] {
            if let Some(p) = slot.clone() {
                p.borrow_mut().dec();
                *slot = None;
            }
        }
    }
}

/// 0x0046f720: メモリ使用量の表示文字列を組み立てる。
/// total は use_cached ならキャッシュ seam 値、そうでなければ取得 seam の戻り値。
/// percent = used*100/total を先に計算し、total は MB へ変換する。
/// used > 1048576 なら MB 表記、used > 1024 なら KB 表記、それ以外は bytes 表記。
pub fn format_memory_usage(
    used: f32,
    cached_total: u32,
    query_total: &mut dyn FnMut() -> u32,
    use_cached: bool,
) -> String {
    let total_raw = if use_cached { cached_total } else { query_total() };
    let mut total = total_raw as f32;
    let percent = used * 100.0 / total;
    total /= 1048576.0;
    if used > 1048576.0 {
        let used_mb = used / 1048576.0;
        format!("{percent:.2}% ({used_mb:.2} MB / {total:.2} MB)")
    } else if used > 1024.0 {
        let used_kb = used / 1024.0;
        format!("{percent:.2}% ({used_kb:.2} KB / {total:.2} MB)")
    } else {
        format!("{percent:.2}% ({used:.0} bytes / {total:.2} MB)")
    }
}

/// セル seam（0x0047b560 用）。
pub trait CellAction {
    /// 引数付き処理 seam。
    fn act(&mut self, arg: i32);
}

/// 0x0047b560: (x, y) のセルを取り、セルがあれば act seam を呼ぶ。
/// 原典は範囲外で 0 を返す取得結果を無ガードで解参照する（未定義動作・記録のみ）。
pub fn act_on_cell(
    cells: &mut [Option<Box<dyn CellAction>>],
    size: usize,
    arg: i32,
    x: usize,
    y: usize,
) {
    if x < size && y < size {
        if let Some(cell) = &mut cells[x * size + y] {
            cell.act(arg);
        }
    }
}

/// 0x00460e20 の破棄順序を再現するモデル。
/// 原典の破棄順: 本体 seam → メンバ逆順（entries[1], entries[0], second ポインタ,
/// first ポインタ）→ 基底（グローバルカウンタ dec）。
pub struct DestructOrder {
    /// 実行ログ。
    pub log: Vec<&'static str>,
}

impl DestructOrder {
    /// 破棄シーケンスを実行する。body は本体 seam。
    pub fn destroy(&mut self, body: &mut dyn FnMut()) {
        body();
        self.log.push("entry1_dtor");
        self.log.push("entry0_dtor");
        self.log.push("second_ptr_dec");
        self.log.push("first_ptr_dec");
        self.log.push("base_global_dec");
    }
}

/// 0x00468d80: sin/cos seam から得た値で Z 回転行列を埋める。
pub struct Matrix3 {
    /// 要素群。
    pub m: [[f32; 3]; 3],
}

impl Matrix3 {
    /// 原典の代入順: (c, s, 0), (-s, c, 0), (0, 0, 1)。
    pub fn set_rotation_z(&mut self, angle: f32, sin_cos: &mut dyn FnMut(f32) -> (f32, f32)) {
        let (s, c) = sin_cos(angle);
        self.m[0][0] = c;
        self.m[0][1] = s;
        self.m[0][2] = 0.0;
        self.m[1][0] = -s;
        self.m[1][1] = c;
        self.m[1][2] = 0.0;
        self.m[2][0] = 0.0;
        self.m[2][1] = 0.0;
        self.m[2][2] = 1.0;
    }
}

/// リセット可能な参照（0x0046dc90 用）。
pub struct ResetRef {
    /// 保持参照。
    pub stored: Option<SharedRef>,
}

impl ResetRef {
    /// 保持があれば dec（0 で破棄）し空へ戻す。
    pub fn reset(&mut self) {
        if let Some(old) = &self.stored {
            old.borrow_mut().dec();
        }
        self.stored = None;
    }
}

/// 0x0046dc90: 基底構築の後、first と second を reset し、種別に 2 を代入する。
pub struct KindTwo {
    /// 種別。
    pub kind: i32,
    /// 1つ目の参照。
    pub first: ResetRef,
    /// 2つ目の参照。
    pub second: ResetRef,
}

impl KindTwo {
    /// 原典の構築順どおりに初期化する。
    pub fn new(mut first: ResetRef, mut second: ResetRef) -> Self {
        first.reset();
        second.reset();
        Self { kind: 2, first, second }
    }
}

/// 子要素（0x00470900 用）。
pub struct ChildInfo {
    /// 種別値。
    pub kind: i32,
}

/// 対象オブジェクト seam（0x00470900 用）。
pub trait CastObject {
    /// 仮想関数 seam（非空判定）。
    fn has_extra(&mut self) -> bool;
    /// 種別キャスト seam。
    fn cast(&mut self, kind: u32) -> Option<ChildInfo>;
}

/// 0x00470900: 対象があり has_extra が真なら、種別 2 と 5 のキャスト seam を
/// 順に呼んで破棄し、種別 3 のキャスト結果が種別 7..=11 ならそれを返す。
pub fn find_child_7_to_11(object: &mut dyn CastObject) -> Option<ChildInfo> {
    if object.has_extra() {
        let _ = object.cast(2);
        let _ = object.cast(5);
        let found = object.cast(3);
        let valid = matches!(&found, Some(c) if (7..=11).contains(&c.kind));
        if valid {
            return found;
        }
    }
    None
}

/// 実行 seam を持つ所有者（0x0047f880 用）。
pub trait RunOwner {
    /// 実行 seam。
    fn run(&mut self);
}

/// 連結節点（0x0047f880 用）。
pub struct RunNode {
    /// 所有者。
    pub owner: Option<Box<dyn RunOwner>>,
    /// 次節点の添字。
    pub next: Option<usize>,
}

/// 0x0047f880: 節点を辿る。次節点が無く所有者も無い節点で停止する。
/// 所有者があれば run seam を呼んでから次へ進む。
pub fn run_chain(nodes: &mut [RunNode], head: Option<usize>) {
    let mut current = head;
    while let Some(idx) = current {
        if nodes[idx].next.is_none() && nodes[idx].owner.is_none() {
            break;
        }
        if let Some(owner) = &mut nodes[idx].owner {
            owner.run();
        }
        current = nodes[idx].next;
    }
}
