//! B079 反転ラッパ系 (後半): GJK/処理出力の反転・線形キャスト反転・入力反転委譲。

use crate::b079_core::{ContactPoint, Vec4};

/// GJK 出力 (反転対象、ledger-G029:188)。
#[derive(Clone, Debug, Default)]
pub struct GjkFlipOutput {
    /// 接触点列。
    pub points: Vec<ContactPoint>,
    /// 距離。
    pub distance: f32,
    /// 軸。
    pub axis: Vec4,
    /// フラグ低位。
    pub flag_lo: u8,
    /// フラグ高位。
    pub flag_hi: u8,
    /// カウントA。
    pub count_a: i32,
    /// カウントB。
    pub count_b: i32,
    /// キー列。
    pub keys: Vec<i32>,
}

/// GJK 取得の反転委譲 (ledger-G029:188)。
pub fn flip_gjk_process(
    first: usize,
    second: usize,
    context: usize,
    output: &mut GjkFlipOutput,
    target: &mut dyn FnMut(usize, usize, usize, &mut GjkFlipOutput),
) {
    let saved_begin = output.points.len();
    let old_distance = output.distance;
    target(second, first, context, output);
    for p in &mut output.points[saved_begin..] {
        p.flip();
    }
    if old_distance != output.distance {
        output.axis = output.axis.neg3();
        std::mem::swap(&mut output.flag_lo, &mut output.flag_hi);
        std::mem::swap(&mut output.count_a, &mut output.count_b);
        let last = (output.count_b + output.count_a - 1) as usize;
        output.keys.swap(0, last);
        if (output.count_a & output.count_b) == 2 {
            output.keys.swap(1, 2);
        }
    }
}

/// 処理出力 (反転対象、ledger-G029:207)。
#[derive(Clone, Debug, Default)]
pub struct ProcessFlipOutput {
    /// 接触点列。
    pub points: Vec<ContactPoint>,
    /// TOI 時刻。
    pub toi_time: f32,
    /// TOI 法線。
    pub toi_normal: Vec4,
    /// 次元ペア低位。
    pub dim_low: u8,
    /// 次元ペア高位。
    pub dim_high: u8,
    /// 次元A。
    pub dim_a: i32,
    /// 次元B。
    pub dim_b: i32,
    /// ID列。
    pub ids: Vec<i32>,
}

/// 処理の反転委譲 (ledger-G029:207)。
pub fn flip_process_output(
    body_a: i32,
    body_b: i32,
    input: i32,
    result: &mut ProcessFlipOutput,
    target: &mut dyn FnMut(i32, i32, i32, &mut ProcessFlipOutput),
) {
    let saved_first_free = result.points.len();
    let old_time = result.toi_time;
    target(body_b, body_a, input, result);
    for p in &mut result.points[saved_first_free..] {
        p.flip();
    }
    if old_time != result.toi_time {
        result.toi_normal = result.toi_normal.neg3();
        std::mem::swap(&mut result.dim_low, &mut result.dim_high);
        std::mem::swap(&mut result.dim_a, &mut result.dim_b);
        let last = (result.dim_a + result.dim_b - 1) as usize;
        result.ids.swap(0, last);
        if (result.dim_a & result.dim_b) == 2 {
            result.ids.swap(1, 2);
        }
    }
}

/// スタンドイン処理出力 (ledger-G029:164)。
#[derive(Clone, Debug, Default)]
pub struct StandInOutput {
    /// 接触点列。
    pub points: Vec<ContactPoint>,
    /// TOI 時刻。
    pub toi_time: f32,
}

/// スタンドインの反転処理 (ledger-G029:164)。
/// 本体シームが追加した接触点を反転し、TOI 時刻が変われば TOI 反転シームを呼ぶ。
pub fn stand_in_process(
    body_a: usize,
    body_b: usize,
    input: usize,
    result: &mut StandInOutput,
    target: &mut dyn FnMut(usize, usize, usize, &mut StandInOutput),
    flip_toi: &mut dyn FnMut(&mut StandInOutput),
) {
    let saved_first_free = result.points.len();
    let toi = result.toi_time;
    target(body_b, body_a, input, result);
    for p in &mut result.points[saved_first_free..] {
        p.flip();
    }
    if toi != result.toi_time {
        flip_toi(result);
    }
}

/// 線形キャスト入力。
#[derive(Clone, Copy, Debug, Default)]
pub struct LinearCastInput {
    /// 経路ベクトル。
    pub path: Vec4,
    /// 許容誤差。
    pub tolerance: f32,
}

/// 反転キャストコレクタ。
#[derive(Clone, Copy, Debug, Default)]
pub struct FlipCastCollector {
    /// 元の経路ベクトル。
    pub path: Vec4,
    /// 内側コレクタ識別子。
    pub collector: usize,
}

fn linear_cast_flip(
    body_a: usize,
    body_b: usize,
    input: &LinearCastInput,
    collector: usize,
    start_collector: Option<usize>,
    target: &dyn Fn(usize, usize, &LinearCastInput, &FlipCastCollector, Option<&FlipCastCollector>),
) {
    let mut flipped = *input;
    flipped.path = input.path.neg4();
    let fc = FlipCastCollector { path: input.path, collector };
    if let Some(sc) = start_collector {
        let fsc = FlipCastCollector { path: input.path, collector: sc };
        target(body_b, body_a, &flipped, &fc, Some(&fsc));
    } else {
        target(body_b, body_a, &flipped, &fc, None);
    }
}

/// 線形キャストの反転委譲 A (ledger-G029:189)。
pub fn linear_cast_flip_a(
    body_a: usize,
    body_b: usize,
    input: &LinearCastInput,
    collector: usize,
    start_collector: Option<usize>,
    target: &dyn Fn(usize, usize, &LinearCastInput, &FlipCastCollector, Option<&FlipCastCollector>),
) {
    linear_cast_flip(body_a, body_b, input, collector, start_collector, target)
}

/// 線形キャストの反転委譲 B (ledger-G029:202)。
pub fn linear_cast_flip_b(
    body_a: usize,
    body_b: usize,
    input: &LinearCastInput,
    collector: usize,
    start_collector: Option<usize>,
    target: &dyn Fn(usize, usize, &LinearCastInput, &FlipCastCollector, Option<&FlipCastCollector>),
) {
    linear_cast_flip(body_a, body_b, input, collector, start_collector, target)
}

/// 線形キャストの反転委譲 C (ledger-G029:208)。
pub fn linear_cast_flip_c(
    body_a: usize,
    body_b: usize,
    input: &LinearCastInput,
    collector: usize,
    start_collector: Option<usize>,
    target: &dyn Fn(usize, usize, &LinearCastInput, &FlipCastCollector, Option<&FlipCastCollector>),
) {
    linear_cast_flip(body_a, body_b, input, collector, start_collector, target)
}

/// ベクトル入力 (ledger-G029:198)。
#[derive(Clone, Copy, Debug, Default)]
pub struct VectorInput {
    /// ベクトル。
    pub vector: Vec4,
    /// その他ペイロード (不透明)。
    pub payload: i32,
}

/// 形状コレクタ (ledger-G029:198)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShapeCollectorArg {
    /// 元のベクトル。
    pub vec: Vec4,
    /// 対象オブジェクト識別子。
    pub object: usize,
}

/// ベクトル反転の委譲 (ledger-G029:198)。
pub fn flip_vector_input_delegate(
    a: usize,
    b: usize,
    input: &VectorInput,
    object: usize,
    optional: Option<usize>,
    target: &dyn Fn(usize, usize, &VectorInput, &ShapeCollectorArg, Option<&ShapeCollectorArg>),
) {
    let mut copy = *input;
    copy.vector = input.vector.neg4();
    let first = ShapeCollectorArg { vec: input.vector, object };
    if let Some(opt) = optional {
        let second = ShapeCollectorArg { vec: input.vector, object: opt };
        target(b, a, &copy, &first, Some(&second));
    } else {
        target(b, a, &copy, &first, None);
    }
}

/// 変換 (v50 ベクトルを持つ、ledger-G029:201)。
#[derive(Clone, Copy, Debug, Default)]
pub struct VecTransform {
    /// 対象ベクトル。
    pub v50: Vec4,
    /// その他成分 (不透明)。
    pub rest: [f32; 4],
}

/// クエリ引数 (ledger-G029:201)。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryArg {
    /// 元のベクトル。
    pub vec: Vec4,
    /// 対象識別子。
    pub target: usize,
}

/// 変換ベクトル反転の委譲 (ledger-G029:201)。
pub fn flip_transform_delegate(
    a: usize,
    b: usize,
    source: &VecTransform,
    first: usize,
    second: Option<usize>,
    target: &dyn Fn(usize, usize, &VecTransform, &QueryArg, Option<&QueryArg>),
) {
    let mut inverse = *source;
    inverse.v50 = source.v50.neg4();
    let left = QueryArg { vec: source.v50, target: first };
    if let Some(sec) = second {
        let right = QueryArg { vec: source.v50, target: sec };
        target(b, a, &inverse, &left, Some(&right));
    } else {
        target(b, a, &inverse, &left, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_flip::{
        flip_cast_delegate, flip_point_collector_process, flip_simplex_process_a, flip_simplex_process_b,
        CastInputVec, PointFlipCollector, SimplexState, SimplexVertex,
    };
    use std::cell::RefCell;

    #[test]
    fn flip_cast_swaps_and_negates() {
        let seen = RefCell::new((0usize, 0usize, Vec4::zero(), false));
        let input = CastInputVec { dir: Vec4::new(1.0, 2.0, 3.0, 4.0), payload: 9 };
        flip_cast_delegate(10, 20, &input, 30, 0, &|a2, a1, flipped, first, second| {
            *seen.borrow_mut() = (a2, a1, flipped.dir, second.is_some());
            assert_eq!(first.body, 30);
            assert_eq!(first.vec, input.dir);
            assert_eq!(first.early_out_distance, 3.40282e38);
        });
        let s = seen.borrow();
        assert_eq!((s.0, s.1), (20, 10));
        assert_eq!(s.2, Vec4::new(-1.0, -2.0, -3.0, -4.0));
        assert!(!s.3);
    }

    #[test]
    fn simplex_flip_on_distance_change() {
        let mut state = SimplexState {
            vertices: vec![],
            distance: 1.0,
            normal: Vec4::new(0.0, 0.0, 1.0, 0.0),
            nib_lo: 1,
            nib_hi: 2,
            dim_a: 2,
            dim_b: 2,
            ids: vec![10, 11, 12, 13],
        };
        flip_simplex_process_a(1, 2, 3, &mut state, &mut |b, a, _c, st| {
            assert_eq!((b, a), (2, 1));
            st.vertices.push(SimplexVertex { point_a: Vec4::new(1.0, 0.0, 0.0, 0.0), point_b: Vec4::new(1.0, 1.0, 1.0, 0.5) });
            st.distance = 2.0;
        });
        // point_a += point_b * w(0.5) = (1.5, 0.5, 0.5, 0.25); point_b は xyz 反転
        assert_eq!(state.vertices[0].point_a, Vec4::new(1.5, 0.5, 0.5, 0.25));
        assert_eq!(state.vertices[0].point_b, Vec4::new(-1.0, -1.0, -1.0, 0.5));
        assert_eq!(state.normal, Vec4::new(0.0, 0.0, -1.0, 0.0));
        assert_eq!((state.nib_lo, state.nib_hi), (2, 1));
        // dim は 2,2 のまま (交換)、last = 2+2-1 = 3 → ids[0] と ids[3] 交換、(2&2)==2 で ids[1],ids[2] 交換
        assert_eq!(state.ids, vec![13, 12, 11, 10]);
    }

    #[test]
    fn simplex_no_flip_when_distance_same() {
        let mut state = SimplexState { distance: 1.0, normal: Vec4::new(0.0, 0.0, 1.0, 0.0), ids: vec![1, 2], ..Default::default() };
        flip_simplex_process_b(1, 2, 3, &mut state, &mut |_, _, _, _| {});
        assert_eq!(state.normal, Vec4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(state.ids, vec![1, 2]);
    }

    #[test]
    fn point_collector_flip() {
        let mut col = PointFlipCollector {
            contacts: vec![],
            end: 0,
            work_vec: [1.0, 2.0, 3.0],
            nib_lo: 0,
            nib_hi: 1,
            watch_scalar: 5.0,
            count_a: 1,
            count_b: 1,
            ids: vec![7, 8],
        };
        flip_point_collector_process(1, 2, 3, &mut col, &mut |p2, p1, _p3, c| {
            assert_eq!((p2, p1), (2, 1));
            c.contacts.push(ContactPoint { position: Vec4::new(1.0, 0.0, 0.0, 0.0), separating_normal: Vec4::new(0.0, 1.0, 0.0, 0.25) });
            c.end = 1;
            c.watch_scalar = 6.0;
        });
        assert_eq!(col.contacts[0].position, Vec4::new(1.0, 0.25, 0.0, 0.0625));
        assert_eq!(col.contacts[0].separating_normal, Vec4::new(0.0, -1.0, 0.0, 0.25));
        assert_eq!(col.work_vec, [-1.0, -2.0, -3.0]);
        // count は 1,1 交換、n = 1+1-1 = 1 → ids[0] と ids[1] 交換
        assert_eq!(col.ids, vec![8, 7]);
    }

    #[test]
    fn linear_cast_flip_path() {
        let seen = RefCell::new(Vec4::zero());
        let input = LinearCastInput { path: Vec4::new(1.0, -2.0, 3.0, -4.0), tolerance: 0.1 };
        linear_cast_flip_a(1, 2, &input, 7, None, &|b, a, flipped, fc, sc| {
            assert_eq!((b, a), (2, 1));
            assert_eq!(fc.collector, 7);
            assert!(sc.is_none());
            *seen.borrow_mut() = flipped.path;
        });
        assert_eq!(*seen.borrow(), Vec4::new(-1.0, 2.0, -3.0, 4.0));
    }
}
