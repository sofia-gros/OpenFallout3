//! B075 下書き (続き): 速度制限つき両側拘束・複数軸スキーマ・
//! 単一エントリ・モータ拘束・線形両側ラッパ。
//!
//! 検証は後段フェーズで行う。

use crate::b075_constraint::{BilateralInfo, ConstraintBody, ConstraintQueryIn, JacobianRow, EPSILON_BIAS};
use crate::b075_gsk::Vec4;

/// 速度制限つき両側拘束の再構築シーム (3 軸ぶんの行を作り直す本体は別系統)。
pub trait LimitedBilateralSeam {
    /// 位置組から初期ヤコビアン (3 行) を作る。
    fn build_initial(&mut self, pos_a: &Vec4, pos_b: &Vec4, query: &ConstraintQueryIn) -> [JacobianRow; 3];
    /// 指定ピボット組と軸方向で 1 行作る。
    fn build_axis(
        &mut self,
        p1: &Vec4,
        p2: &Vec4,
        dir: &Vec4,
        query: &ConstraintQueryIn,
    ) -> JacobianRow;
}

/// 速度制限つき両側拘束: 誤差ベクトルの長さが上限を超えたら、
/// 4 乗根の割合で重心から寄せた点で 3 軸を作り直し、
/// 誤差成分へその割合を掛けて線形 w へ戻す。
pub fn build_limited_bilateral<S: LimitedBilateralSeam>(
    seam: &mut S,
    pos_a: &Vec4,
    pos_b: &Vec4,
    max_velocity: f32,
    query: &ConstraintQueryIn,
    body_a_pos: &Vec4,
    body_b_pos: &Vec4,
) -> [JacobianRow; 3] {
    let mut jac = seam.build_initial(pos_a, pos_b, query);
    let error = Vec4::new(jac[0].linear.w, jac[1].linear.w, jac[2].linear.w, 0.0);
    let len = error.length_squared3().sqrt();
    let limit = max_velocity * query.rhs_factor;
    if len > limit {
        let fraction = (limit / len).sqrt().sqrt();
        let p1 = Vec4::interpolate4(body_a_pos, pos_a, fraction);
        let p2 = Vec4::interpolate4(body_b_pos, pos_b, fraction);
        let axes = [
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
        ];
        for (i, axis) in axes.iter().enumerate() {
            jac[i] = seam.build_axis(&p1, &p2, axis, query);
        }
        jac[0].linear.w = error.x * fraction;
        jac[1].linear.w = error.y * fraction;
        jac[2].linear.w = error.z * fraction;
    }
    jac
}

/// 複数軸スキーマの構築: 軸の数だけ末尾から逆順に 1 行ずつ作り、
/// 書き込み位置を進める (各行の生成はシーム)。
pub fn build_multi_axis_schema<F: FnMut(usize) -> JacobianRow>(
    num_axes: i32,
    mut build_axis: F,
    out: &mut Vec<JacobianRow>,
) {
    let mut i = num_axes - 1;
    while i >= 0 {
        let row = build_axis(i as usize);
        out.push(row);
        i -= 1;
    }
}

/// 単一拘束エントリの発行 (種別 8): 構築シームの結果へ
/// 付随値 (入力値 × 相手値) を入れ、線形 x にイプシロンを加え種別 8 を打つ。
pub fn emit_single_entry<F: FnMut() -> JacobianRow>(
    mut build: F,
    input_field: f32,
    pair_field: f32,
) -> JacobianRow {
    let mut row = build();
    row.field30 = input_field * pair_field;
    row.linear.x = row.linear.x + EPSILON_BIAS;
    row.type_byte = 8;
    row
}

/// モータ拘束の構築シーム。
pub trait MotorSeam {
    /// モータ行を構築する。
    fn build(&mut self, v: &Vec4, p: &Vec4, a: &ConstraintBody, b: &ConstraintBody) -> JacobianRow;
    /// 構築済み行の有効質量を返す。
    fn mass(&mut self, a: &ConstraintBody, b: &ConstraintBody, row: &JacobianRow) -> f32;
}

/// モータ拘束: 構築してから有効質量を求め、参照へ返す。
pub fn build_motor<S: MotorSeam>(
    seam: &mut S,
    v: &Vec4,
    p: &Vec4,
    a: &ConstraintBody,
    b: &ConstraintBody,
) -> (JacobianRow, f32) {
    let row = seam.build(v, p, a, b);
    let r = seam.mass(a, b, &row);
    (row, r)
}

/// 線形両側拘束のラッパ: 開始・終了・書き出しの 3 段を順に呼ぶ。
pub trait LinearBilateralFlow {
    /// 開始段 (ピボットと方向から行の下地を作る)。
    fn begin(&mut self, info: &BilateralInfo, query: &ConstraintQueryIn) -> JacobianRow;
    /// 終了段 (右辺を確定する)。
    fn end(&mut self, row: &mut JacobianRow, custom_rhs: f32, rhs_factor: f32);
    /// 書き出し段。
    fn flush(&mut self, row: &JacobianRow);
}

/// 線形両側拘束ラッパの実行順序。
pub fn run_linear_bilateral<F: LinearBilateralFlow>(
    flow: &mut F,
    info: &BilateralInfo,
    query: &ConstraintQueryIn,
    custom_rhs: f32,
) -> JacobianRow {
    let mut row = flow.begin(info, query);
    flow.end(&mut row, custom_rhs, query.rhs_factor);
    flow.flush(&row);
    row
}

