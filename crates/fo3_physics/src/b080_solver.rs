//! B080 ソルバ・サポート系: 質量行列構築シーム、チェーンモータ速度、
//! インパルス適用、接触インパルス解法、サポート点、三角形テスト、平面クリップ。

use crate::b080_core::*;

/// 6x6質量行列相当 (対角要素のみを本バンドルで扱う)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Matrix6Diag {
    /// ブロック (0,0) の対角3つ。
    pub d00: [f32; 3],
    /// ブロック (1,1) の対角3つ。
    pub d11: [f32; 3],
}

/// 質量行列構築のシーム群。
pub trait Matrix6Seams {
    /// 前段合成 (2つの作業行列を更新し返す)。
    fn compose_a(&mut self, a: &Matrix6Diag, b: &Matrix6Diag) -> (Matrix6Diag, Matrix6Diag);
    /// 行列抽出。
    fn extract(&mut self) -> Matrix6Diag;
    /// オブジェクト適用。
    fn apply_object(&mut self, m: &Matrix6Diag);
    /// 2行列の合成。
    fn compose(&mut self, a: &Matrix6Diag, b: &Matrix6Diag) -> Matrix6Diag;
    /// 作業行列へ合成結果を組み入れる。
    fn combine(&mut self, base: &Matrix6Diag, c: &Matrix6Diag) -> Matrix6Diag;
    /// 対称化。
    fn symmetrize(&mut self, m: &Matrix6Diag) -> Matrix6Diag;
}

/// 質量行列を構築する (G032:204)。
///
/// 呼び出し順序と代入先は正典通り: 前段合成で更新した第1作業行列へ
/// 合成結果を組み入れ、対角要素の下限クランプ (ε=1.1920928955078125e-07)
/// と対称化を行い、第2作業行列と合成したものを出力ポインタ側へ、
/// 保存済み第2行列を出力行列側へ書く。合成の各段はシームへ委ねる。
pub fn build_matrix6(
    seams: &mut dyn Matrix6Seams, a_in: &Matrix6Diag, b_in: &Matrix6Diag,
    obj_base: &Matrix6Diag, p5_in: &Matrix6Diag,
    out_matrix: &mut Matrix6Diag, out_ptr: &mut Matrix6Diag, stored_b: &Matrix6Diag,
) -> Matrix6Diag {
    let (a, b) = seams.compose_a(a_in, b_in);
    let m = seams.extract();
    seams.apply_object(&m);
    let c = seams.compose(obj_base, p5_in);
    let mut result = seams.combine(&a, &c);
    let eps = 1.1920928955078125e-07f32;
    result.d00[0] = result.d00[0].max(eps);
    result.d11[0] = result.d11[0].max(eps);
    result.d00[1] = result.d00[1].max(eps);
    result.d11[1] = result.d11[1].max(eps);
    result.d00[2] = result.d00[2].max(eps);
    result.d11[2] = result.d11[2].max(eps);
    let e = result;
    result = seams.symmetrize(&e);
    let composed = seams.compose(&result, &b);
    *out_matrix = *stored_b;
    *out_ptr = composed;
    result
}

/// 蓄積器 (線形/角速度と合計)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Accumulator {
    /// 角速度。
    pub angular_vel: Vec4,
    /// 合計角速度。
    pub sum_angular_vel: Vec4,
}

/// チェーンモータのジャコビアン。
#[derive(Clone, Copy, Debug, Default)]
pub struct MotorJacobian {
    /// 角成分A。
    pub angular_a: Vec4,
    /// 角成分B (w は係数)。
    pub angular_b: Vec4,
}

/// チェーンモータ軸の速度項を計算する (G032:206)。
#[allow(clippy::too_many_arguments)]
pub fn chain_motor_axis_velocity(
    a: &Accumulator, b: &Accumulator, j: &MotorJacobian,
    tau: f32, damping: f32, solver_factor: f32,
) -> f32 {
    let rel_a = a.angular_vel.sub4(&a.sum_angular_vel);
    let rel_b = b.angular_vel.sub4(&b.sum_angular_vel);
    let part_a = rel_a.mul_comp(&j.angular_a);
    let part_b = rel_b.mul_comp(&j.angular_b);
    let velocities = part_a.add4(&part_b);
    let sum_a = a.sum_angular_vel;
    let sum_b = b.sum_angular_vel;
    let s_part_a = sum_a.mul_comp(&j.angular_a);
    let s_part_b = sum_b.mul_comp(&j.angular_b);
    let mut sums = s_part_a.add4(&s_part_b);
    sums = sums.mul4(solver_factor * tau);
    let velocities = velocities.mul4(damping);
    let total = sums.add4(&velocities);
    let dot = total.horizontal_add3();
    j.angular_b.w() * tau - dot
}

/// 行列スイープのシーム (要素毎の行列構築)。
pub trait SweepSeam {
    /// 要素を処理する (継続フラグ, 状態, 前状態)。
    fn process(&mut self, has_next: bool, state: &mut Matrix6Diag, prev: &mut Matrix6Diag);
}

/// 状態を伝播しながら要素列を処理する (G032:209)。
///
/// first>0 の場合は直前要素の状態 (s4) と前状態 (s2) で初期化し、
/// first==0 の場合は状態をゼロにし前状態はその状態自身を指す。
pub fn sweep_matrices(
    start: i32, end: i32, count: usize,
    init: Option<(&Matrix6Diag, &Matrix6Diag)>, seam: &mut dyn SweepSeam,
) {
    let first = (start - 1).max(0) as usize;
    let fallback = Matrix6Diag::default();
    let (mut state, mut prev) = if first > 0 {
        let (s, p) = init.unwrap_or((&fallback, &fallback));
        (*s, *p)
    } else {
        (Matrix6Diag::default(), Matrix6Diag::default())
    };
    if first == 0 { prev = state; }
    for i in first..(end as usize).min(count) {
        let has_next = (end as usize - i - 1) != 0;
        seam.process(has_next, &mut state, &mut prev);
    }
}

/// 拘束情報 (基底回転・逆質量・逆慣性)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintInfo {
    /// 基底回転。
    pub base: Rotation,
    /// 逆質量 (A, B)。
    pub inv_mass: [f32; 2],
    /// 逆慣性 (A, B)。
    pub inv_inertia: [Vec4; 2],
}

/// 剛体速度。
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyVelocity {
    /// 線形速度。
    pub linear: Vec4,
    /// 角速度。
    pub angular: Vec4,
}

/// インパルスを両剛体へ適用する (G032:212)。
pub fn apply_impulse(info: &ConstraintInfo, impulse: &Vec4, vel_a: &mut BodyVelocity, vel_b: &mut BodyVelocity) {
    let linear = info.base.rotate_dir(impulse);
    vel_a.linear = vel_a.linear.add_mul4(&linear, info.inv_mass[0]);
    vel_b.linear = vel_b.linear.sub_mul4(&linear, info.inv_mass[1]);
    let angular_a = info.inv_inertia[0].mul_comp(impulse);
    vel_a.angular = vel_a.angular.add4(&angular_a);
    let angular_b = info.inv_inertia[1].mul_comp(impulse);
    vel_b.angular = vel_b.angular.sub4(&angular_b);
    vel_a.angular.v[3] = 0.0;
    vel_b.angular.v[3] = 0.0;
    vel_a.linear.v[3] = 0.0;
    vel_b.linear.v[3] = 0.0;
}

/// 接触パラメータ。
#[derive(Clone, Copy, Debug, Default)]
pub struct CollideParams {
    /// 外部分離速度。
    pub external_separating_velocity: f32,
    /// 追加分離速度。
    pub extra_separating_velocity: f32,
    /// 反発係数。
    pub restitution: f32,
    /// 最大インパルス。
    pub max_impulse: f32,
    /// 摩擦係数。
    pub friction: f32,
    /// 追加勾配。
    pub extra_slope: f32,
    /// インパルス上限超過フラグ。
    pub impulse_limit_breached: bool,
}

/// 逆質量行列 (列と要素アクセス)。
#[derive(Clone, Copy, Debug, Default)]
pub struct InvMassMatrix {
    /// 列 0,1,2。
    pub cols: [Vec4; 3],
    /// 要素 (3,0), (3,1)。
    pub row3: [f32; 2],
    /// 要素 (1,1), (1,2), (2,2)。
    pub m11: f32,
    /// (1,2)。
    pub m12: f32,
    /// (2,2)。
    pub m22: f32,
}
impl InvMassMatrix {
    /// ベクトルへ行列を掛ける (列の線形結合)。
    pub fn mul_vec(&self, v: &Vec4) -> Vec4 {
        self.cols[0].mul4(v.v[0]).add4(&self.cols[1].mul4(v.v[1])).add4(&self.cols[2].mul4(v.v[2]))
    }
}

/// 接触インパルスを解く (G032:214)。delta は速度差シームの結果を引数で受ける。
pub fn solve_contact_impulse(
    info: &ConstraintInfo, inv_mass_matrix: &InvMassMatrix, params: &mut CollideParams,
    delta_in: &Vec4, vel_a: &mut BodyVelocity, vel_b: &mut BodyVelocity,
) -> f32 {
    let mut delta = *delta_in;
    if delta.v[0] > params.external_separating_velocity {
        delta.v[0] = params.external_separating_velocity;
        if params.external_separating_velocity >= params.extra_separating_velocity {
            return 0.0;
        }
    }
    delta = delta.neg4();
    delta.v[0] *= 1.0 + params.restitution;
    delta.v[0] += params.extra_separating_velocity;
    let mut imp = inv_mass_matrix.mul_vec(&delta);
    let max_impulse = params.max_impulse;
    params.impulse_limit_breached = false;
    if imp.v[0] > max_impulse {
        let factor = max_impulse / imp.v[0];
        params.impulse_limit_breached = true;
        imp = imp.mul4(factor);
        delta = delta.mul4(factor);
    }
    let imp_sq = imp.mul_comp(&imp);
    let tang_sq = imp_sq.v[1] + imp_sq.v[2];
    let max_tang_sq = params.friction * params.friction * imp_sq.v[0];
    if tang_sq > max_tang_sq {
        let normal_vel = delta.v[0];
        let vy = delta.v[1];
        let vz = delta.v[2];
        let initial_tang_sq = vy * vy + vz * vz;
        imp = Vec4::zero();
        let normal = normal_vel * inv_mass_matrix.row3[0];
        imp.v[0] += normal;
        delta = delta.sub_mul4(&inv_mass_matrix.cols[0], normal);
        let mut t1 = (inv_mass_matrix.m11 * delta.v[1] - inv_mass_matrix.m12 * delta.v[2]) * inv_mass_matrix.row3[1];
        let mut t2 = (inv_mass_matrix.m22 * delta.v[2] - inv_mass_matrix.m12 * delta.v[2]) * inv_mass_matrix.row3[1];
        let len_sq = t1 * t1 + t2 * t2;
        let max_tang = params.friction * imp.v[0];
        let max_tang_sq2 = max_tang * max_tang;
        if len_sq > max_tang_sq2 {
            let f = (max_tang_sq2 / len_sq).sqrt();
            t1 *= f; t2 *= f;
        }
        imp.v[1] = t1;
        imp.v[2] = t2;
        delta = delta.sub_mul4(&inv_mass_matrix.cols[1], imp.v[1]);
        delta = delta.sub_mul4(&inv_mass_matrix.cols[2], imp.v[2]);
        let extra = delta.v[0] * inv_mass_matrix.row3[0];
        let extra_imp = extra.max(0.0);
        imp.v[0] += extra_imp;
        delta = delta.sub_mul4(&inv_mass_matrix.cols[0], extra_imp);
        let rem_y = delta.v[1];
        let rem_z = delta.v[2];
        let rem_tang_sq = (rem_y * rem_y + rem_z * rem_z).min(initial_tang_sq);
        imp.v[0] += rem_tang_sq.sqrt() * inv_mass_matrix.row3[0] * params.extra_slope;
    }
    // 適用は G032:212 の中核を同じ info で使う。
    apply_impulse(info, &imp, vel_a, vel_b);
    imp.v[0]
}

/// サポート形状シーム。
pub trait SupportShape {
    /// 方向へのサポート点を書く。
    fn support(&self, dir: &Vec4, out: &mut Vec4);
}

/// サポート結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SupportResult {
    /// 第1形状のサポート点。
    pub first: Vec4,
    /// 第2形状のサポート点 (第2形状のローカル空間)。
    pub second: Vec4,
    /// 差分。
    pub difference: Vec4,
}

/// 2形状のサポート対を求める (G032:220)。
pub fn support_pair(
    first: &dyn SupportShape, second: &dyn SupportShape, transform: &Transform, direction: &Vec4,
) -> SupportResult {
    let mut result = SupportResult::default();
    first.support(direction, &mut result.first);
    let neg = Vec4::new(-direction.v[0], -direction.v[1], -direction.v[2], direction.v[3]);
    let dir_b = transform.rotation.rotate_inverse_dir(&neg);
    second.support(&dir_b, &mut result.second);
    let second_in_a = transform.transform_pos(&result.second);
    result.difference = result.first.sub4(&second_in_a);
    result
}

/// 三角形テストのシーム結果。
pub struct TriangleTestSeams {
    /// 重心座標 (成分比較に使う)。
    pub bary: Vec4,
    /// 許容値ベクトル。
    pub tolerance: Vec4,
}

/// 三角形内包テスト (G032:222・部分)。
///
/// 辺ベクトル構築と分岐順序はトレース通り。重心計算と2つの述語はシーム。
pub fn test_triangle(
    pos: &Vec4, tri: &[Vec4; 3], bary: &Vec4, tolerance: &Vec4,
    pred_a: &dyn Fn(&mut i32, &mut i32) -> bool, a_limit_base: i32, a_limit_sub: i32,
    pred_b: &dyn Fn(i32, i32, &Vec4) -> bool, result: &mut i32,
) -> i32 {
    let _edges = [pos.sub4(&tri[0]), pos.sub4(&tri[1]), pos.sub4(&tri[2])];
    // 成分比較: 1つでも tolerance 未満の成分 (x を除くビット 0xe) があれば 0。
    let less = (if bary.v[1] < tolerance.v[1] { 0x2 } else { 0 })
        | (if bary.v[2] < tolerance.v[2] { 0x4 } else { 0 })
        | (if bary.v[3] < tolerance.v[3] { 0x8 } else { 0 });
    if less & 0xe != 0 { *result = 0; return 1; }
    let mut a = 0i32;
    let mut b = 0i32;
    if pred_a(&mut a, &mut b) { *result = 3; return 1; }
    if a_limit_base - a_limit_sub + 100 < a { *result = 2; return 1; }
    if pred_b(a, b, pos) { *result = 3; return 1; }
    0
}

/// 平面サポートの最良点を求める (G032:224)。
pub fn support_plane_best(
    first: &dyn SupportShape, second: &dyn SupportShape, transform: &Transform,
    plane: &Vec4, point: &Vec4, best: &mut SupportResult, dist: &mut f32,
) {
    let neg = plane.neg4();
    let r = support_pair(first, second, transform, plane);
    *best = support_pair(first, second, transform, &neg);
    let d1v = r.first.sub4(point);
    let d1 = plane.v[0]*d1v.v[0] + plane.v[1]*d1v.v[1] + plane.v[2]*d1v.v[2];
    let d2v = best.first.sub4(point);
    let d2 = d2v.v[0]*neg.v[0] + d2v.v[1]*neg.v[1] + d2v.v[2]*neg.v[2];
    if d1 >= d2 {
        *best = r;
        *dist = d1;
    } else {
        *dist = d2;
    }
}

/// 平面クリップ (G032:226)。加算定数は原典データ値 1.0000000116860974e-07。
#[derive(Clone, Copy, Debug, Default)]
pub struct ClipPlane {
    /// 原点。
    pub origin: [f32; 3],
    /// 法線成分 (n0, n1, n2)。
    pub n: [f32; 3],
}
impl ClipPlane {
    /// 点をクリップし lo/hi を更新する。戻り値 1/2/4。
    pub fn clip(&self, point: &[f32; 3], lo: &mut f32, hi: &mut f32) -> i32 {
        let diff = [point[0]-self.origin[0], point[1]-self.origin[1], point[2]-self.origin[2]];
        let t = self.n[1]*diff[1] + self.n[0]*diff[0] + self.n[2]*diff[2];
        let mut result = 1;
        if t > *lo {
            if t < *hi { *hi = t; }
        } else {
            // 加算は倍精度で行い、比較も倍精度、格納時に単精度へ落とす。
            let t2 = t as f64 + 1.0000000116860974e-07f64;
            if (*lo as f64) < t2 { *lo = t2 as f32; }
            result = 2;
        }
        if *lo >= *hi { return 4; }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clip_cases() {
        let p = ClipPlane { origin: [0.0; 3], n: [1.0, 0.0, 0.0] };
        let (mut lo, mut hi) = (0.0f32, 10.0f32);
        assert_eq!(p.clip(&[5.0, 0.0, 0.0], &mut lo, &mut hi), 1);
        assert_eq!(hi, 5.0);
        let (mut lo2, mut hi2) = (0.0f32, 10.0f32);
        assert_eq!(p.clip(&[-1.0, 0.0, 0.0], &mut lo2, &mut hi2), 2);
    }
    #[test]
    fn impulse_apply() {
        let info = ConstraintInfo { base: Rotation::identity(), inv_mass: [0.5, 0.5], inv_inertia: [Vec4::new(1.0,1.0,1.0,0.0), Vec4::new(1.0,1.0,1.0,0.0)] };
        let (mut a, mut b) = (BodyVelocity::default(), BodyVelocity::default());
        apply_impulse(&info, &Vec4::new(2.0,0.0,0.0,0.0), &mut a, &mut b);
        assert_eq!(a.linear.x(), 1.0);
        assert_eq!(b.linear.x(), -1.0);
    }
    #[test]
    fn motor_zero() {
        let a = Accumulator::default(); let b = Accumulator::default();
        let j = MotorJacobian { angular_a: Vec4::new(1.0,0.0,0.0,0.0), angular_b: Vec4::new(0.0,0.0,0.0,2.0) };
        assert_eq!(chain_motor_axis_velocity(&a, &b, &j, 3.0, 1.0, 1.0), 6.0);
    }
    #[test]
    fn contact_early_return() {
        let info = ConstraintInfo::default();
        let m = InvMassMatrix::default();
        let mut params = CollideParams { external_separating_velocity: 1.0, extra_separating_velocity: 0.5, ..Default::default() };
        let (mut a, mut b) = (BodyVelocity::default(), BodyVelocity::default());
        let r = solve_contact_impulse(&info, &m, &mut params, &Vec4::new(5.0,0.0,0.0,0.0), &mut a, &mut b);
        assert_eq!(r, 0.0);
    }
}
