//! 小さな所有者オブジェクトの初期化・委譲・コピーと、制約モーター照会の下書き。

/// 値を保持する小オブジェクト（G032:269）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ValueHolder {
    /// ゼロ初期化される値 0。
    pub unk00: i32,
    /// ゼロ初期化される値 1。
    pub unk04: i32,
    /// 与えられた値。
    pub unk08: i32,
}

/// 値を入れて初期化する（G032:269）。
pub fn init_value_holder(value: i32) -> ValueHolder {
    ValueHolder { unk00: 0, unk04: 0, unk08: value }
}

/// 木ノード（双方向リスト連結用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListNode {
    /// 次ノードの添字（None は無し）。
    pub next: Option<usize>,
    /// 前ノードの添字。
    pub prev: Option<usize>,
    /// 親ノードの添字。
    pub parent: Option<usize>,
    /// 最初の子の添字。
    pub first_child: Option<usize>,
    /// 最後の子の添字。
    pub last_child: Option<usize>,
    /// ペイロードを表す値。
    pub payload: i32,
}

/// 木へのノード追加（G032:275）。
/// 親があれば親の末尾へ、無ければ所有者の末尾へ、それも無ければ先頭＝末尾にする。
pub fn append_tree_node(
    nodes: &mut Vec<ListNode>,
    owner_first: &mut Option<usize>,
    owner_last: &mut Option<usize>,
    parent: Option<usize>,
    payload: i32,
) -> usize {
    let node_index = nodes.len();
    nodes.push(ListNode { payload, ..Default::default() });
    if let Some(p) = parent {
        if let Some(t) = nodes[p].last_child {
            nodes[t].next = Some(node_index);
            nodes[node_index].prev = Some(t);
            nodes[node_index].parent = Some(p);
            nodes[p].last_child = Some(node_index);
        } else {
            nodes[p].last_child = Some(node_index);
            nodes[p].first_child = Some(node_index);
            nodes[node_index].parent = Some(p);
        }
    } else if let Some(l) = *owner_last {
        nodes[node_index].prev = Some(l);
        nodes[l].next = Some(node_index);
        *owner_last = Some(node_index);
    } else {
        *owner_first = Some(node_index);
        *owner_last = Some(node_index);
    }
    node_index
}

/// 読み取り結果を持つ所有者（G032:277）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ReadCounter {
    /// 改行の累計。
    pub newline_count: i32,
}

/// バッファを読み、改行 (10) の数を累計する（G032:277）。戻り値は読んだ件数。
pub fn count_read_newlines(counter: &mut ReadCounter, buf: &[u8], read_count: i32) -> i32 {
    for i in 0..read_count.max(0) as usize {
        if buf.get(i) == Some(&10) { counter.newline_count += 1; }
    }
    read_count
}

/// 委譲先シーム（結果が 0 のときだけ所有者側へ写す系）。
pub trait DelegateSlot {
    /// 値付き委譲。
    fn call_with(&mut self, value: i32) -> i32;
    /// 引数なし委譲。
    fn call_without(&mut self) -> i32;
}

/// 委譲結果が 0 のときだけ予備値を現在値へ写す（G032:278）。
pub fn delegate_store_on_zero<D: DelegateSlot>(d: &mut D, current: &mut i32, spare: i32, value: i32) -> i32 {
    let r = d.call_with(value);
    if r == 0 { *current = spare; }
    r
}

/// 委譲結果が 0 のときだけ現在値を予備値へ写す（G032:279）。
pub fn delegate_load_on_zero<D: DelegateSlot>(d: &mut D, current: &mut i32, spare: i32) -> i32 {
    let r = d.call_without();
    if r == 0 { *current = spare; }
    r
}

/// 固定コードで委譲し常に 3 を返す（G032:305）。
pub fn delegate_fixed_code<D: DelegateSlot>(d: &mut D, value: i32, sink: &mut dyn FnMut(i32, i32)) -> i32 {
    sink(0xc, value);
    let _ = d;
    3
}

/// 計測対象の引数レコード。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MeasureArg {
    /// 入力値（オフセット 0x40 相当）。
    pub input: i32,
    /// 結果の写し先（オフセット 0x5c 相当）。
    pub result_copy: i32,
    /// 処理済みフラグ（オフセット 0x38 相当）。
    pub done_flag: i32,
}

/// 委譲前後のカウンタ差を返す（G032:306）。
pub fn measure_delegate(counter: &dyn Fn() -> i32, run: &mut dyn FnMut(i32), arg: &mut MeasureArg) -> i32 {
    let value = arg.input;
    let before = counter();
    run(value);
    let after = counter();
    arg.result_copy = after;
    arg.done_flag = 1;
    after - before
}

/// 6 成分行列の委譲シーム。
pub trait Matrix6Ops {
    /// 加算する。
    fn add_from(&mut self, other: &Matrix6);
    /// 適用する。
    fn apply_from(&mut self, other: &Matrix6);
}

/// 6x6 相当の行列（36 成分）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix6 {
    /// 成分列。
    pub v: [f32; 36],
}
impl Default for Matrix6 {
    fn default() -> Self { Self { v: [0.0; 36] } }
}

/// 行列へ相手を加える委譲（G032:362）。
pub fn matrix6_add(dst: &mut Matrix6, src: &Matrix6) {
    for i in 0..36 { dst.v[i] += src.v[i]; }
}

/// 行列へ相手を適用する委譲の記録（G032:363 の中核は適用シーム）。
/// ここでは成分コピーを適用の既定形として置く。
pub fn matrix6_apply(dst: &mut Matrix6, src: &Matrix6) {
    dst.v = src.v;
}

/// 制約の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind { /// 種別 2。
    Kind2, /// 種別 7。
    Kind7, /// その他。
    Other }

/// 制約オブジェクトのモーター情報シーム。
pub trait ConstraintSource {
    /// 種別。
    fn kind(&self) -> ConstraintKind;
    /// 種別 2 用の値。
    fn value_b0(&self) -> i32;
    /// 種別 7 用の第一値。
    fn motor_a(&self) -> i32;
    /// 種別 7 用の第二値。
    fn motor_b(&self) -> i32;
    /// 種別 7 用の第三値。
    fn motor_c(&self) -> i32;
}

/// 制約のモーター情報を取得する（G032:344）。
/// 種別 2: (値, 0, 0) で 0。種別 7: 3 値で 0。その他: 0 クリアして警告後に 1。
pub fn constraint_motor_info<S: ConstraintSource>(
    source: &S,
    out: &mut (i32, i32, i32),
    warn: &mut dyn FnMut(&str),
) -> i32 {
    match source.kind() {
        ConstraintKind::Kind2 => { *out = (source.value_b0(), 0, 0); 0 }
        ConstraintKind::Kind7 => { *out = (source.motor_a(), source.motor_b(), source.motor_c()); 0 }
        ConstraintKind::Other => {
            *out = (0, 0, 0);
            warn("This type of constraint does not have motors");
            1
        }
    }
}

/// アイテム登録シーム。
pub trait ItemRegistry {
    /// 先頭位置へアイテム参照を登録する。
    fn insert_front(&mut self, item: i32);
    /// アイテムへ通知する。
    fn notify_item(&mut self, item: i32);
}

/// アイテムを登録してから通知する（G032:347）。
pub fn register_and_notify<R: ItemRegistry>(registry: &mut R, item: i32) {
    registry.insert_front(item);
    registry.notify_item(item);
}

/// 行列×ベクトルの変換（G032:352）。
/// 出力成分は y*行 + x*列 + z*列 の順で合成される（原典の項順序どおり）。
pub fn transform_vector_by_matrix(matrix: &[f32; 12], vector: &[f32; 3]) -> [f32; 4] {
    let (x, y, z) = (vector[0], vector[1], vector[2]);
    [
        y * matrix[4] + x * matrix[0] + z * matrix[8],
        y * matrix[5] + x * matrix[1] + z * matrix[9],
        y * matrix[6] + x * matrix[2] + z * matrix[10],
        y * matrix[7] + x * matrix[3] + z * matrix[11],
    ]
}

/// 4 成分ベクトル。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec4 {
    /// x。
    pub x: f32, /// y。
    pub y: f32, /// z。
    pub z: f32, /// w。
    pub w: f32,
}

/// 保持ベクトルを出力へ写す（G032:357）。
pub fn copy_held_vector(held: &Vec4, out: &mut Vec4) { *out = *held; }

/// ベクトル列を出力列へ写す（G032:358）。
/// 各要素の 4 成分を写した直後に w を保持値で上書きする原典の順序を写す。
pub fn copy_vector_array(data: &[[f32; 4]], overwrite_w: f32, out: &mut Vec<Vec4>) {
    out.clear();
    for src in data {
        let mut v = Vec4 { x: src[0], y: src[1], z: src[2], w: src[3] };
        v.w = overwrite_w;
        out.push(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_matches_term_order() {
        let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let out = transform_vector_by_matrix(&m, &[1.0, 1.0, 1.0]);
        assert_eq!(out, [15.0, 18.0, 21.0, 24.0]);
    }
    #[test]
    fn vector_array_overwrites_w() {
        let mut out = vec![];
        copy_vector_array(&[[1.0, 2.0, 3.0, 4.0]], 9.0, &mut out);
        assert_eq!(out[0].w, 9.0);
        assert_eq!(out[0].x, 1.0);
    }
    #[test]
    fn newline_count_accumulates() {
        let mut c = ReadCounter::default();
        assert_eq!(count_read_newlines(&mut c, b"a\nb\n", 4), 4);
        assert_eq!(c.newline_count, 2);
    }
    struct Src;
    impl ConstraintSource for Src {
        fn kind(&self) -> ConstraintKind { ConstraintKind::Other }
        fn value_b0(&self) -> i32 { 0 }
        fn motor_a(&self) -> i32 { 0 }
        fn motor_b(&self) -> i32 { 0 }
        fn motor_c(&self) -> i32 { 0 }
    }
    #[test]
    fn constraint_other_warns_and_returns_1() {
        let mut out = (9, 9, 9);
        let mut warned = String::new();
        let r = constraint_motor_info(&Src, &mut out, &mut |s| warned = s.to_string());
        assert_eq!(r, 1);
        assert_eq!(out, (0, 0, 0));
        assert!(warned.contains("motors"));
    }
}
