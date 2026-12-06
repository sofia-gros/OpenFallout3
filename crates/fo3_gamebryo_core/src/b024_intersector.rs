//! # 交点ソルバー（衝突判定）
//!
//! 係数を持つ求根ソルバーの初期化と、ニュートン法による求根処理、
//! および仮想関数表オブジェクトへの解放転送を実装する。
//! 評価関数と終了処理は名前つきシーム（クロージャ）として明示する。

/// 係数フィールドの既定値（単精度浮動小数の最大値）。
const FIELD_DEFAULT: f32 = f32::MAX;
/// 求根失敗時の結果センチネル（単精度浮動小数の最大値）。
const NO_SOLUTION: f32 = f32::MAX;
/// 終端傾きの閾値。
const END_SLOPE_LIMIT: f32 = 0.0;

/// ソルバーの係数ブロック。
///
/// 初期化順序: 6 個の浮動小数フィールドへ既定値を入れ、整数フィールドへ
/// 引数 d と 0 を入れ、係数 a・b・c と b の逆数を入れる。
#[derive(Clone, Debug, PartialEq)]
pub struct SolverCoefficients {
    /// 係数フィールド群（既定値で初期化される 6 要素）。
    pub fields: [f32; 6],
    /// 整数パラメータ d。
    pub int_d: i32,
    /// 整数フィールド（0 で初期化される）。
    pub int_18: i32,
    /// 係数 a。
    pub coeff_a: f32,
    /// 係数 b。
    pub coeff_b: f32,
    /// 係数 b の逆数（1 / b）。
    pub inv_b: f32,
    /// 係数 c。
    pub coeff_c: f32,
    /// 末尾フィールド（既定値で初期化される）。
    pub field_1c: f32,
}

impl SolverCoefficients {
    /// 係数 a・b・c と整数 d から係数ブロックを初期化する。
    pub fn new(a: f32, b: f32, c: f32, d: i32) -> Self {
        Self {
            fields: [FIELD_DEFAULT; 6],
            int_d: d,
            int_18: 0,
            coeff_a: a,
            coeff_b: b,
            inv_b: 1.0 / b,
            coeff_c: c,
            field_1c: FIELD_DEFAULT,
        }
    }
}

/// 求根対象の点（等値比較で同一判定に使う）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverPoint {
    /// 座標 3 要素。
    pub coords: [f32; 3],
}

/// 求根ソルバーの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct RootSolver {
    /// 許容誤差の下限量。
    pub min_x: f32,
    /// 探索範囲の上限。
    pub max_x: f32,
    /// 差分ステップ。
    pub step: f32,
    /// ステップの逆数。
    pub inv_step: f32,
    /// 反復回数の上限。
    pub max_iter: i32,
    /// 求根結果。
    pub result: f32,
    /// 結果コード（1 = 解なし、2 = 収束、3 = 初期点で収束）。
    pub result_code: i32,
}

impl RootSolver {
    /// 2 点とパラメータ x に対する評価（シーム）と終了処理（シーム）を使い求根する。
    ///
    /// 処理順序は原典通り: x = 0 で評価し、-min_x 以下なら結果コード 3 で終了処理、
    /// 単精度イプシロン以下なら結果コード 2 で終了処理、2 点が同一なら解なし、
    /// 初期傾きが 0 以上なら解なし、上限点の値と傾きを確認した後、
    /// ニュートン反復（1..=max_iter）で収束判定を繰り返す。
    /// 反復を尽くした場合は現在値を結果コード 2 で確定する。
    pub fn solve(
        &mut self,
        point_a: &SolverPoint,
        point_b: &SolverPoint,
        evaluate: &dyn Fn(&SolverPoint, &SolverPoint, f32) -> f32,
        finish: &mut dyn FnMut(&SolverPoint, &SolverPoint),
    ) {
        let mut x = 0.0f32;
        let mut value = evaluate(point_a, point_b, x);
        if value <= -self.min_x {
            self.result = x;
            self.result_code = 3;
            finish(point_a, point_b);
            return;
        }
        if value <= f32::EPSILON {
            self.result = x;
            self.result_code = 2;
            finish(point_a, point_b);
            return;
        }
        if point_a == point_b {
            self.result = NO_SOLUTION;
            self.result_code = 1;
            return;
        }
        let mut prev_value = evaluate(point_a, point_b, x - self.step);
        let mut slope = (value - prev_value) * self.inv_step;
        if slope >= 0.0 {
            self.result = NO_SOLUTION;
            self.result_code = 1;
            return;
        }
        let max_value = evaluate(point_a, point_b, self.max_x);
        if max_value > 0.0 {
            prev_value = evaluate(point_a, point_b, self.max_x - self.step);
            let max_slope = (max_value - prev_value) * self.inv_step;
            if max_slope < END_SLOPE_LIMIT {
                self.result = NO_SOLUTION;
                self.result_code = 1;
                return;
            }
        }
        for _ in 1..=self.max_iter {
            x -= value / slope;
            if x > self.max_x {
                self.result = NO_SOLUTION;
                self.result_code = 1;
                return;
            }
            value = evaluate(point_a, point_b, x);
            if value <= self.min_x {
                self.result = x;
                self.result_code = 2;
                finish(point_a, point_b);
                return;
            }
            prev_value = evaluate(point_a, point_b, x - self.step);
            slope = (value - prev_value) * self.inv_step;
            if slope >= 0.0 {
                self.result = NO_SOLUTION;
                self.result_code = 1;
                return;
            }
        }
        self.result = x;
        self.result_code = 2;
        finish(point_a, point_b);
    }
}

/// 解放可能なオブジェクトのシーム。
pub trait Releasable {
    /// 値つきで解放する。
    fn release(&mut self, value: i32);
}

/// 仮想関数表オブジェクトへの解放転送（値そのまま転送する）。
pub fn release_vtable_object(object: &mut dyn Releasable, value: i32) {
    object.release(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solver() -> RootSolver {
        RootSolver {
            min_x: 0.001,
            max_x: 10.0,
            step: 0.01,
            inv_step: 100.0,
            max_iter: 32,
            result: 0.0,
            result_code: 0,
        }
    }

    fn point(x: f32) -> SolverPoint {
        SolverPoint {
            coords: [x, 0.0, 0.0],
        }
    }

    #[test]
    fn coefficients_initialize_in_order() {
        let c = SolverCoefficients::new(2.0, 4.0, 8.0, -3);
        assert_eq!(c.fields, [f32::MAX; 6]);
        assert_eq!(c.field_1c, f32::MAX);
        assert_eq!(c.int_d, -3);
        assert_eq!(c.int_18, 0);
        assert_eq!(c.coeff_a, 2.0);
        assert_eq!(c.coeff_b, 4.0);
        assert_eq!(c.inv_b, 0.25);
        assert_eq!(c.coeff_c, 8.0);
    }

    #[test]
    fn solve_initial_point_below_negative_min_is_code3() {
        let mut s = solver();
        let mut finished = false;
        s.solve(
            &point(0.0),
            &point(1.0),
            &|_, _, _| -1.0,
            &mut |_, _| finished = true,
        );
        assert_eq!(s.result_code, 3);
        assert_eq!(s.result, 0.0);
        assert!(finished);
    }

    #[test]
    fn solve_equal_points_is_no_solution() {
        let mut s = solver();
        let p = point(3.0);
        s.solve(&p, &p, &|_, _, _| 5.0, &mut |_, _| {});
        assert_eq!(s.result_code, 1);
        assert_eq!(s.result, f32::MAX);
    }

    #[test]
    fn solve_positive_slope_is_no_solution() {
        let mut s = solver();
        // 評価値が x とともに増える（傾き正）ケース。
        s.solve(
            &point(0.0),
            &point(1.0),
            &|_, _, x| 1.0 + x,
            &mut |_, _| {},
        );
        assert_eq!(s.result_code, 1);
        assert_eq!(s.result, f32::MAX);
    }

    #[test]
    fn solve_newton_converges_to_root() {
        let mut s = solver();
        let mut finished = false;
        // f(x) = 2 - x: 根は x = 2。傾きは常に負。
        s.solve(
            &point(0.0),
            &point(1.0),
            &|_, _, x| 2.0 - x,
            &mut |_, _| finished = true,
        );
        assert_eq!(s.result_code, 2);
        assert!((s.result - 2.0).abs() < 0.01);
        assert!(finished);
    }

    struct Recorder {
        seen: Vec<i32>,
    }

    impl Releasable for Recorder {
        fn release(&mut self, value: i32) {
            self.seen.push(value);
        }
    }

    #[test]
    fn release_forwards_value() {
        let mut r = Recorder { seen: Vec::new() };
        release_vtable_object(&mut r, 42);
        assert_eq!(r.seen, [42]);
    }
}
