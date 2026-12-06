//! B079 反転ラッパ系: 入力/結果を反転して対向エージェントへ委譲する対称エージェント群。
//!
//! 共通パターン: 入力を複写して方向を反転し、コレクタを包み、引数順を入れ替えて
//! 本体 (別関数のシーム) を呼び、戻ってきた結果の接触点・法線・次元情報を反転し直す。

use crate::b079_core::{ContactPoint, Vec4};

/// キャスト入力 (方向ベクトルを持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CastInputVec {
    /// 方向。
    pub dir: Vec4,
    /// その他ペイロード (不透明)。
    pub payload: i32,
}

/// 反転コレクタ (元の方向と対象ボディを持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct FlipCollector {
    /// 早期終了距離。
    pub early_out_distance: f32,
    /// 元の方向ベクトル。
    pub vec: Vec4,
    /// 対象ボディ識別子。
    pub body: usize,
}

fn make_flip_collector(dir: &Vec4, body: usize) -> FlipCollector {
    FlipCollector { early_out_distance: 3.40282e38, vec: *dir, body }
}

/// 方向反転キャストの委譲 (ledger-G029:155)。
/// 入力を複写して dir を全成分反転し、(a2, a1) の順で本体シームへ渡す。
pub fn flip_cast_delegate(
    a1: usize,
    a2: usize,
    input: &CastInputVec,
    a4: usize,
    a5: usize,
    target: &dyn Fn(usize, usize, &CastInputVec, &FlipCollector, Option<&FlipCollector>),
) {
    let mut flipped = *input;
    flipped.dir = input.dir.neg4();
    let first = make_flip_collector(&input.dir, a4);
    if a5 != 0 {
        let second = make_flip_collector(&input.dir, a5);
        target(a2, a1, &flipped, &first, Some(&second));
    } else {
        target(a2, a1, &flipped, &first, None);
    }
}

/// ハイトフィールド最接近委譲への方向反転ラッパ (ledger-G029:187)。
/// 構造は :155 と同じで、委譲先が最接近点エージェントである点だけが違う。
pub fn flip_cast_heightfield_delegate(
    a1: usize,
    a2: usize,
    input: &CastInputVec,
    a4: usize,
    a5: usize,
    target: &dyn Fn(usize, usize, &CastInputVec, &FlipCollector, Option<&FlipCollector>),
) {
    flip_cast_delegate(a1, a2, input, a4, a5, target)
}

/// ベクトルを持つボディ (反転対象)。
#[derive(Clone, Copy, Debug, Default)]
pub struct VecBody {
    /// ベクトル。
    pub v: Vec4,
    /// その他ペイロード (不透明)。
    pub payload: i64,
}

/// フィルタ (元のベクトルと文脈識別子)。
#[derive(Clone, Copy, Debug, Default)]
pub struct VecFilter {
    /// 元のベクトル。
    pub vec: Vec4,
    /// 文脈識別子。
    pub context: usize,
}

fn flip_vec_body_delegate(
    a: usize,
    b: usize,
    body: &VecBody,
    p1: usize,
    p2: usize,
    has_p2: bool,
    target: &dyn Fn(usize, usize, &VecBody, &VecFilter, Option<&VecFilter>),
) {
    let mut copy = *body;
    copy.v = body.v.neg4();
    let f1 = VecFilter { vec: body.v, context: p1 };
    if has_p2 {
        let f2 = VecFilter { vec: body.v, context: p2 };
        target(b, a, &copy, &f1, Some(&f2));
    } else {
        target(b, a, &copy, &f1, None);
    }
}

/// ベクトル反転の委譲 A (ledger-G029:159)。
pub fn flip_vec_body_delegate_a(
    a: usize,
    b: usize,
    body: &VecBody,
    p1: usize,
    p2: Option<usize>,
    target: &dyn Fn(usize, usize, &VecBody, &VecFilter, Option<&VecFilter>),
) {
    flip_vec_body_delegate(a, b, body, p1, p2.unwrap_or(0), p2.is_some(), target)
}

/// ベクトル反転の委譲 B (ledger-G029:172)。
pub fn flip_vec_body_delegate_b(
    a: usize,
    b: usize,
    body: &VecBody,
    p1: usize,
    p2: Option<usize>,
    target: &dyn Fn(usize, usize, &VecBody, &VecFilter, Option<&VecFilter>),
) {
    flip_vec_body_delegate(a, b, body, p1, p2.unwrap_or(0), p2.is_some(), target)
}

/// エージェント引数 (ledger-G029:161 用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct AgentArg {
    /// テーブル識別子 (シーム定数)。
    pub tag: usize,
    /// 定数ワード (シーム定数)。
    pub word: f32,
    /// ベクトル。
    pub v: Vec4,
    /// 末尾値。
    pub last: i32,
}

/// 定数シーム (テーブル識別子と定数ワード)。
#[derive(Clone, Copy, Debug, Default)]
pub struct AgentConsts {
    /// テーブル識別子。
    pub tag: usize,
    /// 定数ワード。
    pub word: f32,
}

/// 大きな入力の反転委譲 (ledger-G029:161)。定数はシーム定数として注入する。
pub fn flip_big_input_delegate(
    a0: usize,
    a1: usize,
    input: &VecBody,
    a3: i32,
    a4: Option<usize>,
    consts: &AgentConsts,
    target: &dyn Fn(usize, usize, &VecBody, &AgentArg, Option<&AgentArg>),
) {
    let mut copy = *input;
    copy.v = input.v.neg4();
    let first = AgentArg { tag: consts.tag, word: consts.word, v: input.v, last: a3 };
    if let Some(a4v) = a4 {
        let second = AgentArg { tag: consts.tag, word: consts.word, v: input.v, last: a4v as i32 };
        target(a1, a0, &copy, &first, Some(&second));
    } else {
        target(a1, a0, &copy, &first, None);
    }
}

/// コレクタ反転つき点収集の委譲 (ledger-G029:157) 用コレクタ。
pub struct PointFlipCollector {
    /// 接触点列。
    pub contacts: Vec<ContactPoint>,
    /// 有効末尾インデクス。
    pub end: usize,
    /// 作業ベクトル (反転対象)。
    pub work_vec: [f32; 3],
    /// ニブル低位。
    pub nib_lo: u8,
    /// ニブル高位。
    pub nib_hi: u8,
    /// 監視スカラ (変化検出用)。
    pub watch_scalar: f32,
    /// 次元カウンタA。
    pub count_a: i32,
    /// 次元カウンタB。
    pub count_b: i32,
    /// ID列。
    pub ids: Vec<i32>,
}

/// 点収集の反転委譲 (ledger-G029:157)。
/// 本体シーム (引数順 p2, p1, p3) が追加した接触点を反転し、
/// 監視スカラが変化していれば次元情報も反転する。
pub fn flip_point_collector_process(
    p1: i32,
    p2: i32,
    p3: i32,
    collector: &mut PointFlipCollector,
    target: &mut dyn FnMut(i32, i32, i32, &mut PointFlipCollector),
) {
    let saved_end = collector.end;
    let saved = collector.watch_scalar;
    target(p2, p1, p3, collector);
    for e in saved_end..collector.end {
        collector.contacts[e].flip();
    }
    if saved != collector.watch_scalar {
        collector.work_vec[0] = -collector.work_vec[0];
        collector.work_vec[1] = -collector.work_vec[1];
        collector.work_vec[2] = -collector.work_vec[2];
        std::mem::swap(&mut collector.nib_lo, &mut collector.nib_hi);
        std::mem::swap(&mut collector.count_a, &mut collector.count_b);
        let n = (collector.count_a + collector.count_b - 1) as usize;
        collector.ids.swap(0, n);
        if (collector.count_a & collector.count_b) == 2 {
            collector.ids.swap(1, 2);
        }
    }
}

/// シンプレックス頂点。
#[derive(Clone, Copy, Debug, Default)]
pub struct SimplexVertex {
    /// 点A。
    pub point_a: Vec4,
    /// 点B (w が重み)。
    pub point_b: Vec4,
}

/// シンプレックス状態 (反転対象)。
#[derive(Clone, Debug, Default)]
pub struct SimplexState {
    /// 頂点列 (末尾がカーソル)。
    pub vertices: Vec<SimplexVertex>,
    /// 距離。
    pub distance: f32,
    /// 法線。
    pub normal: Vec4,
    /// ニブル低位。
    pub nib_lo: u8,
    /// ニブル高位。
    pub nib_hi: u8,
    /// 次元A。
    pub dim_a: i32,
    /// 次元B。
    pub dim_b: i32,
    /// ID列。
    pub ids: Vec<i32>,
}

fn flip_simplex_tail(state: &mut SimplexState, saved_cursor: usize, old_distance: f32) {
    for vertex in &mut state.vertices[saved_cursor..] {
        let multiplier = Vec4::all(vertex.point_b.w());
        vertex.point_a = vertex.point_a.add(&multiplier.mul_comp(&vertex.point_b));
        vertex.point_b = vertex.point_b.neg3();
    }
    if old_distance != state.distance {
        state.normal = state.normal.neg3();
        std::mem::swap(&mut state.nib_lo, &mut state.nib_hi);
        std::mem::swap(&mut state.dim_a, &mut state.dim_b);
        let last = (state.dim_a + state.dim_b - 1) as usize;
        state.ids.swap(0, last);
        if (state.dim_a & state.dim_b) == 2 {
            state.ids.swap(1, 2);
        }
    }
}

/// シンプレックス取得の反転委譲 A (ledger-G029:158)。
pub fn flip_simplex_process_a(
    a: i32,
    b: i32,
    c: i32,
    state: &mut SimplexState,
    target: &mut dyn FnMut(i32, i32, i32, &mut SimplexState),
) {
    let saved_cursor = state.vertices.len();
    let old_distance = state.distance;
    target(b, a, c, state);
    flip_simplex_tail(state, saved_cursor, old_distance);
}

/// シンプレックス取得の反転委譲 B (ledger-G029:203)。
pub fn flip_simplex_process_b(
    a: i32,
    b: i32,
    context: i32,
    state: &mut SimplexState,
    target: &mut dyn FnMut(i32, i32, i32, &mut SimplexState),
) {
    let saved_cursor = state.vertices.len();
    let old_distance = state.distance;
    target(b, a, context, state);
    flip_simplex_tail(state, saved_cursor, old_distance);
}
