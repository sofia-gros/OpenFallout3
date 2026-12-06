//! m01: 0x0046dd40, 0x00474c20, 0x0047b460, 0x00474ae0, 0x00477fa0,
//! 0x0047b2e0, 0x00470870, 0x0047df50, 0x00468fd0, 0x00478c40 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

/// 浮動小数値を受け取る側の seam。
pub trait FloatSink {
    /// 値を受け取る。
    fn apply(&mut self, value: f32);
}

/// 0x0046dd40: 参照先の値を読み取り、そのまま sink へ転送する。
pub fn forward_deref<S: FloatSink>(sink: &mut S, value: &f32) {
    sink.apply(*value);
}

/// 0x00474c20 の内側ペア。生成時に両フィールドは 0。
#[derive(Default)]
pub struct ZeroPair {
    /// 先頭フィールド。
    pub first: i32,
    /// 後続フィールド。
    pub second: i32,
}

/// ペアの追加初期化 seam。
pub trait PairInit {
    /// 初期化処理を行う。
    fn init(&mut self);
}

/// 0x00474c20: 先頭フィールドを 0 にし、内側ペアの初期化 seam を呼ぶ。
pub struct PairOuter<P: PairInit> {
    /// 先頭フィールド。
    pub unk00: i32,
    /// 内側ペア。
    pub member04: P,
}

impl<P: PairInit> PairOuter<P> {
    /// 原典の構築順: unk00=0 の代入の後、member の初期化を呼ぶ。
    pub fn new(mut member: P) -> Self {
        let unk00 = 0;
        member.init();
        Self { unk00, member04: member }
    }
}

/// 0x0047b460 の正方行列。要素は行優先。
pub struct SwapMatrix {
    /// 辺の長さ。
    pub size: usize,
    /// 要素群。
    pub data: Vec<i32>,
}

impl SwapMatrix {
    /// 範囲内なら要素への参照、範囲外なら None（原典は 0 を返す）。
    pub fn get(&self, row: usize, col: usize) -> Option<&i32> {
        if row < self.size && col < self.size {
            self.data.get(row * self.size + col)
        } else {
            None
        }
    }
    /// 範囲内なら、値があればコピーし、無ければ clear seam を呼ぶ。
    pub fn set(&mut self, row: usize, col: usize, value: Option<&i32>, clear: &mut dyn FnMut(usize, usize)) {
        if row < self.size && col < self.size {
            match value {
                Some(v) => {
                    let copied = *v;
                    self.data[row * self.size + col] = copied;
                }
                None => clear(row, col),
            }
        }
    }
    /// 0x0047b460: (r,c) と (r2,c2) の要素を入れ替える。
    /// 原典は範囲外 get の結果を無ガードで解参照する（未定義動作のため、
    /// 範囲外では早期 return として記録のみ・MAPPING 参照）。
    pub fn swap_cells(&mut self, r: usize, c: usize, r2: usize, c2: usize, clear: &mut dyn FnMut(usize, usize)) {
        let temp = match self.get(r, c) {
            Some(v) => *v,
            None => return,
        };
        let other = self.get(r2, c2).copied();
        self.set(r, c, other.as_ref(), clear);
        self.set(r2, c2, Some(&temp), clear);
    }
}

/// ポインタペア。生成時は両方とも空。
#[derive(Default)]
pub struct PtrPair {
    /// 先頭ポインタ（識別子トークン）。
    pub first: usize,
    /// 後続ポインタ（識別子トークン）。
    pub second: usize,
}

/// 0x00474ae0: グローバル初期化 seam を1回呼ぶだけの構築。
pub struct GlobalInitOuter {
    /// 内側ペア。
    pub pair: PtrPair,
}

impl GlobalInitOuter {
    /// 原典の構築: ペアは空で初期化され、グローバル seam が呼ばれる。
    pub fn new(global_init: &mut dyn FnMut()) -> Self {
        let pair = PtrPair::default();
        global_init();
        Self { pair }
    }
}

/// 0x00477fa0 / 0x00478c40 で共有する制御オブジェクト。
pub struct Controller {
    /// 種別値。
    pub kind: i32,
    /// 書き込み先の値。
    pub value: i32,
}

/// 0x00477fa0 側の妥当性判定: 種別が 7..=11。
pub fn controller_valid_7_to_11(c: &Controller) -> bool {
    (7..=11).contains(&c.kind)
}

/// ツリー節点（0x00477fa0 用）。controller は種別3取得 seam の結果を表す。
pub struct FindNode {
    /// 節点かどうか。
    pub is_node: bool,
    /// 葉かどうか。
    pub is_leaf: bool,
    /// 種別3で得られる制御オブジェクト。
    pub controller: Option<Controller>,
    /// 子要素群。
    pub children: Vec<FindNode>,
}

/// 0x00477fa0: 子を順に走査し、最初に見つかった妥当な制御オブジェクトを返す。
/// 節点の子は再帰し、結果が無ければ走査を続ける。葉の子は種別3を取得し、
/// 妥当なら即座に返す。妥当でない場合は走査を続ける。
pub fn find_controller(object: &FindNode) -> Option<&Controller> {
    let count = object.children.len();
    if count == 0 {
        return None;
    }
    let mut result: Option<&Controller> = None;
    let mut i = 0;
    while i < count && result.is_none() {
        let child = &object.children[i];
        if child.is_node {
            result = find_controller(child);
        } else if child.is_leaf {
            if let Some(c) = &child.controller {
                if controller_valid_7_to_11(c) {
                    return Some(c);
                }
            }
        }
        i += 1;
    }
    result
}

/// 0x0047b2e0: 2つの seam を順に呼ぶ。
pub fn forward_pair(first: &mut dyn FnMut(), second: &mut dyn FnMut()) {
    first();
    second();
}

/// 破棄順序を記録できるスロット（0x00470870 用）。
pub struct DropSlot {
    /// 記録先ログ。
    pub log: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
    /// スロット名。
    pub name: &'static str,
}

impl Drop for DropSlot {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

/// 0x00470870: first を破棄し、次に second を破棄する。
pub struct TwoSlots {
    /// 先に破棄される要素。
    pub first: Option<DropSlot>,
    /// 後に破棄される要素。
    pub second: Option<DropSlot>,
}

impl TwoSlots {
    /// 原典の順序どおりに破棄する。
    pub fn dispose(&mut self) {
        self.first.take();
        self.second.take();
    }
}

/// リスト要素の訪問 seam（0x0047df50 用）。
pub trait VisitItem {
    /// 引数と文脈を受けて処理する。
    fn visit(&mut self, arg: usize, context: usize);
}

/// 0x0047df50: 連結リストを辿り、要素がある節点だけ visit を呼ぶ。
pub struct VisitList {
    /// 節点群（連結順）。
    pub nodes: Vec<Option<Box<dyn VisitItem>>>,
    /// 文脈トークン。
    pub context: usize,
}

impl VisitList {
    /// 先頭から順に訪問する。
    pub fn run(&mut self, arg: usize) {
        for node in self.nodes.iter_mut() {
            if let Some(item) = node {
                item.visit(arg, self.context);
            }
        }
    }
}

/// 乱数源 seam（0x00468fd0 用）。
pub trait RandomSource {
    /// maximum を引数に乱数を取得する seam。
    fn next_below_or_eq(&mut self, maximum: u32) -> u32;
}

/// 0x00468fd0: 乱数源 seam から u32 最大値で取得し、定数を掛けて返す。
/// 原典は (float)value * 1.462918119976564e-09（倍精度で乗算し単精度で返す）。
pub fn random_unit(rng: &mut dyn RandomSource) -> f32 {
    let value = rng.next_below_or_eq(0xffffffff);
    (value as f64 * 1.462918119976564e-09) as f32
}

/// 0x00478c40 側の妥当性判定: 種別が 1..=11。
pub fn controller_valid_1_to_11(c: &Controller) -> bool {
    (1..=11).contains(&c.kind)
}

/// ツリー節点（0x00478c40 用）。
pub struct AssignNode {
    /// 葉かどうか。
    pub is_leaf: bool,
    /// 種別3で得られる制御オブジェクト。
    pub controller: Option<Controller>,
    /// 子要素群。
    pub children: Vec<AssignNode>,
}

/// 0x00478c40: 葉なら妥当な制御オブジェクトへ値を書き、内部節点なら子へ再帰する。
pub fn assign_value(object: &mut AssignNode, value: i32) {
    if object.is_leaf {
        if let Some(c) = &mut object.controller {
            if controller_valid_1_to_11(c) {
                c.value = value;
            }
        }
    } else {
        for child in object.children.iter_mut() {
            assign_value(child, value);
        }
    }
}
