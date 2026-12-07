//! B075 下書き: 拘束ヤコビアンの構築群。
//!
//! 角度拘束・線形両側拘束・モータ拘束のヤコビアン行を、
//! 計算トレースどおりの演算順序と定数 (イプシロン加算、種別バイト)
//! で組み立てる。検証は後段フェーズで行う。

use crate::b075_gsk::{Transform, Vec4};

/// 浮動小数点の微小バイアス (行の退化回避に加える値)。
pub const EPSILON_BIAS: f32 = 1.1920928955078125e-7;

/// 拘束剛体の要約 (回転・逆慣性・重心・逆質量)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintBody {
    /// ワールド回転。
    pub rotation: Transform,
    /// 回転が恒等かどうか。
    pub identity_rotation: bool,
    /// 逆慣性 (成分ごと)。
    pub inverse_inertia: Vec4,
    /// 重心 (ワールド)。
    pub center_of_mass: Vec4,
    /// 逆質量 (xyz は角成分の重み、w は線形の逆質量)。
    pub inv_masses: Vec4,
    /// コア変換が恒等かどうか。
    pub matrix_is_identity: bool,
    /// ワールドからコアへの回転。
    pub core_from_world: Transform,
}

/// ヤコビアン行 (線形部と両剛体の角部)。
#[derive(Clone, Copy, Debug, Default)]
pub struct JacobianRow {
    /// 線形部 (w に右辺またはスケール済み値)。
    pub linear: Vec4,
    /// A 側角部 (w に有効質量の逆数など)。
    pub angular_a: Vec4,
    /// B 側角部。
    pub angular_b: Vec4,
    /// 付随スカラ 1。
    pub field30: f32,
    /// 付随スカラ 2。
    pub field34: f32,
}

/// 種別バイトを行の先頭要素 (線形 x) の最下位バイトへ書き込む。
pub fn stamp_type_byte(x: f32, byte: u8) -> f32 {
    f32::from_bits((x.to_bits() & !0xFF) | byte as u32)
}

/// 角部の二乗重み付き合計から有効質量を作る共通手順:
/// 角部同士の成分積に各剛体の逆慣性 (ここでは逆質量 xyz) を掛けて合算し、
/// 線形逆質量 (w) も足し、イプシロンを加えたものを合計として返す。
fn weighted_sum(angular_a: &Vec4, angular_b: &Vec4, a: &ConstraintBody, b: &ConstraintBody) -> f32 {
    let mut sa = Vec4::new(
        angular_a.x * angular_a.x,
        angular_a.y * angular_a.y,
        angular_a.z * angular_a.z,
        0.0,
    );
    let mut sb = Vec4::new(
        angular_b.x * angular_b.x,
        angular_b.y * angular_b.y,
        angular_b.z * angular_b.z,
        0.0,
    );
    sa.x *= a.inv_masses.x;
    sa.y *= a.inv_masses.y;
    sa.z *= a.inv_masses.z;
    sb.x *= b.inv_masses.x;
    sb.y *= b.inv_masses.y;
    sb.z *= b.inv_masses.z;
    sa.x = sb.x + sa.x;
    sa.y = sb.y + sa.y;
    sa.z = sb.z + sa.z;
    sa.w = b.inv_masses.w + a.inv_masses.w;
    let s = sa.y + sa.x + sa.z + sa.w;
    s + EPSILON_BIAS
}

/// 方向ベクトルを剛体の回転で写す (恒等回転ならそのまま)。
fn rotated_or_identity(body: &ConstraintBody, dir: &Vec4) -> Vec4 {
    if body.identity_rotation {
        *dir
    } else {
        body.rotation.rotate_dir(dir)
    }
}

/// 角度拘束ヤコビアン行の構築。
/// 方向を両剛体で回転 (B 側は反転してから) し、二乗重み合計の逆数に
/// 応答スケールを掛けたものを A 角部の w へ、速度スケール付きの
/// 内積の符号反転を B 角部の w へ入れ、種別バイト 0x0B を打つ。
pub fn build_angular_jacobian(
    direction: &Vec4,
    vector0: &Vec4,
    vector20: &Vec4,
    body_a: &ConstraintBody,
    body_b: &ConstraintBody,
    response_scale: f32,
    velocity_scale: f32,
) -> JacobianRow {
    let angular_a = rotated_or_identity(body_a, direction);
    let angular_b = if body_b.identity_rotation {
        direction.neg4()
    } else {
        body_b.rotation.rotate_dir(&direction.neg4())
    };
    let mut weighted_a = Vec4::new(
        angular_a.x * angular_a.x,
        angular_a.y * angular_a.y,
        angular_a.z * angular_a.z,
        angular_a.w * angular_a.w,
    );
    let mut weighted_b = Vec4::new(
        angular_b.x * angular_b.x,
        angular_b.y * angular_b.y,
        angular_b.z * angular_b.z,
        angular_b.w * angular_b.w,
    );
    weighted_a = Vec4::new(
        weighted_a.x * body_a.inverse_inertia.x,
        weighted_a.y * body_a.inverse_inertia.y,
        weighted_a.z * body_a.inverse_inertia.z,
        weighted_a.w * body_a.inverse_inertia.w,
    );
    weighted_b = Vec4::new(
        weighted_b.x * body_b.inverse_inertia.x,
        weighted_b.y * body_b.inverse_inertia.y,
        weighted_b.z * body_b.inverse_inertia.z,
        weighted_b.w * body_b.inverse_inertia.w,
    );
    weighted_a = weighted_a.add4(&weighted_b);
    let sum3 = weighted_a.x + weighted_a.y + weighted_a.z;
    let sum = sum3 + EPSILON_BIAS;
    let dot = vector0.x * vector20.x + vector0.y * vector20.y + vector0.z * vector20.z;
    let velocity = -dot * velocity_scale;
    JacobianRow {
        linear: Vec4::default(),
        angular_a: Vec4::new(
            stamp_type_byte(angular_a.x + EPSILON_BIAS, 0x0B),
            angular_a.y,
            angular_a.z,
            response_scale / sum,
        ),
        angular_b: Vec4::new(angular_b.x, angular_b.y, angular_b.z, velocity),
        field30: 0.0,
        field34: 0.0,
    }
}

/// 線形両側拘束の情報 (ピボットと拘束方向)。
#[derive(Clone, Copy, Debug, Default)]
pub struct BilateralInfo {
    /// A 側ピボット。
    pub pivot_a: Vec4,
    /// B 側ピボット。
    pub pivot_b: Vec4,
    /// 拘束方向 (w 付き)。
    pub constrained_dof: Vec4,
    /// 付随スカラ 1。
    pub field30: f32,
    /// 付随スカラ 2。
    pub field34: f32,
}

/// 拘束クエリの共通入力。
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintQueryIn {
    /// A 剛体。
    pub body_a: ConstraintBody,
    /// B 剛体。
    pub body_b: ConstraintBody,
    /// 右辺スケール。
    pub rhs_factor: f32,
    /// 仮想質量係数。
    pub virt_mass_factor: f32,
}

/// 線形両側ヤコビアンの中核計算 (ピボット組版)。
/// 線形部へ拘束方向を入れ、腕 (ピボット - 重心) と方向の外積を角部へ、
/// 重み合計から有効質量を作り、右辺は (第2ピボット - 第1ピボット) と
/// 方向の内積に右辺スケールを掛けたものになる。種別バイトは打たない。
pub fn build_linear_bilateral_core(
    pivot_a: &Vec4,
    pivot_b: &Vec4,
    dof: &Vec4,
    query: &ConstraintQueryIn,
    row: &mut JacobianRow,
) {
    let tau = query.virt_mass_factor;
    let a = &query.body_a;
    let b = &query.body_b;
    row.linear.x = dof.x;
    row.linear.y = dof.y;
    row.linear.z = dof.z;
    row.linear.w = dof.w;
    let r_a = pivot_a.sub4(&a.center_of_mass);
    let r_b = pivot_b.sub4(&b.center_of_mass);
    let t = r_a.cross3(dof);
    if a.matrix_is_identity {
        row.angular_a.x = t.x;
        row.angular_a.y = t.y;
        row.angular_a.z = t.z;
    } else {
        row.angular_a = a.core_from_world.rotate_dir(&t);
    }
    row.angular_a.w = 0.0;
    let t2 = dof.cross3(&r_b);
    if b.matrix_is_identity {
        row.angular_b.x = t2.x;
        row.angular_b.y = t2.y;
        row.angular_b.z = t2.z;
    } else {
        row.angular_b = b.core_from_world.rotate_dir(&t2);
    }
    row.angular_b.w = 0.0;
    let s = weighted_sum(&row.angular_a, &row.angular_b, a, b);
    row.angular_b.w = s;
    row.angular_a.w = tau / s;
    let diff = pivot_b.sub4(pivot_a);
    let rhs = dof.dot3(&diff);
    row.linear.w = rhs * query.rhs_factor;
}

/// 線形両側ヤコビアンの発行 (自己ピボット版)。
/// 中核計算のあと線形 w を上書きし、x にイプシロンを加え種別 5 を打つ。
pub fn emit_linear_bilateral_self(
    info: &BilateralInfo,
    query: &ConstraintQueryIn,
    custom_rhs: f32,
) -> JacobianRow {
    let mut row = JacobianRow::default();
    build_linear_bilateral_core(&info.pivot_a, &info.pivot_a, &info.constrained_dof, query, &mut row);
    row.linear.w = query.rhs_factor * custom_rhs;
    row.linear.x = stamp_type_byte(row.linear.x + EPSILON_BIAS, 5);
    row
}

/// 線形両側ヤコビアンの発行 (ピボット差分右辺版、種別 5)。
/// 自己ピボットで中核計算をし、右辺を (第2ピボット - 第1ピボット) と
/// 方向の内積に右辺スケールを掛けたもので上書きし、x にイプシロンを
/// 加え種別 5 を打つ。
pub fn emit_linear_bilateral_pivot_rhs(info: &BilateralInfo, query: &ConstraintQueryIn) -> JacobianRow {
    let mut row = JacobianRow::default();
    build_linear_bilateral_core(&info.pivot_a, &info.pivot_a, &info.constrained_dof, query, &mut row);
    let d = info.pivot_b.sub4(&info.pivot_a);
    let rhs2 = d.dot3(&info.constrained_dof);
    row.linear.w = rhs2 * query.rhs_factor;
    row.linear.x = stamp_type_byte(row.linear.x + EPSILON_BIAS, 5);
    row
}

/// 線形両側ヤコビアンの発行 (インライン版、種別バイトなし)。
/// 自己ピボットで中核計算をし、右辺だけを任意値×右辺スケールで確定する。
pub fn emit_linear_bilateral_inline(
    info: &BilateralInfo,
    query: &ConstraintQueryIn,
    custom_rhs: f32,
) -> JacobianRow {
    let mut row = JacobianRow::default();
    build_linear_bilateral_core(&info.pivot_a, &info.pivot_a, &info.constrained_dof, query, &mut row);
    row.linear.w = custom_rhs * query.rhs_factor;
    row
}

/// 線形両側ヤコビアンの発行 (両ピボット版、種別 6)。
/// 中核の戻す右辺を線形 w へ入れ、付随スカラをそのまま写し、
/// x にイプシロンを加え種別 6 を打つ。この版の中核は仮想質量係数を
/// 読まず、A 角部の w は対角 (B 角部の w に入っている) の逆数になる。
pub fn emit_linear_bilateral_pair(info: &BilateralInfo, query: &ConstraintQueryIn) -> JacobianRow {
    let mut row = JacobianRow::default();
    build_linear_bilateral_core(&info.pivot_a, &info.pivot_b, &info.constrained_dof, query, &mut row);
    row.angular_a.w = 1.0 / row.angular_b.w;
    row.field30 = info.field30;
    row.field34 = info.field34;
    row.linear.x = stamp_type_byte(row.linear.x + EPSILON_BIAS, 6);
    row
}

/// 線形両側ヤコビアンの発行 (種別 7)。
/// 付随スカラへ右辺スケールの符号反転を掛けて写し、
/// x にイプシロンを加え種別 7 を打つ。
pub fn emit_linear_bilateral_negated(info: &BilateralInfo, query: &ConstraintQueryIn) -> JacobianRow {
    let mut row = JacobianRow::default();
    build_linear_bilateral_core(&info.pivot_a, &info.pivot_b, &info.constrained_dof, query, &mut row);
    let neg_tau = -query.rhs_factor;
    row.field30 = info.field30 * neg_tau;
    row.field34 = neg_tau * info.field34;
    row.linear.x = stamp_type_byte(row.linear.x + EPSILON_BIAS, 7);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_body(inv_mass_w: f32) -> ConstraintBody {
        ConstraintBody {
            identity_rotation: true,
            matrix_is_identity: true,
            inv_masses: Vec4::new(0.0, 0.0, 0.0, inv_mass_w),
            ..Default::default()
        }
    }

    /// 自己ピボット版: 重心一致・単位方向では角部 0、有効質量は逆質量和 + eps。
    #[test]
    fn self_pivot_row() {
        let info = BilateralInfo {
            pivot_a: Vec4::new(1.0, 0.0, 0.0, 0.0),
            constrained_dof: Vec4::new(0.0, 1.0, 0.0, 0.0),
            ..Default::default()
        };
        let query = ConstraintQueryIn {
            body_a: identity_body(1.0),
            body_b: identity_body(1.0),
            rhs_factor: 2.0,
            virt_mass_factor: 4.0,
        };
        let row = emit_linear_bilateral_self(&info, &query, 3.0);
        assert_eq!(row.linear.x.to_bits() & 0xFF, 5);
        assert_eq!(row.linear.w, 6.0);
        let s = 2.0 + EPSILON_BIAS;
        assert!((row.angular_a.w - 4.0 / s).abs() < 1e-6);
        assert!((row.linear.x - EPSILON_BIAS).abs() < 1e-5);
    }

    /// 両ピボット版: 仮想質量係数が 4 でも A 角部 w は対角の逆数 (1/s)。
    #[test]
    fn pair_angular_w_is_reciprocal_diag() {
        let info = BilateralInfo { pivot_a: Vec4::new(1.0, 0.0, 0.0, 0.0), pivot_b: Vec4::new(1.0, 0.0, 0.0, 0.0), constrained_dof: Vec4::new(0.0, 1.0, 0.0, 0.0), field30: 2.0, field34: 3.0 };
        let query = ConstraintQueryIn { body_a: identity_body(1.0), body_b: identity_body(1.0), rhs_factor: 2.0, virt_mass_factor: 4.0 };
        let row = emit_linear_bilateral_pair(&info, &query);
        let s = 2.0 + EPSILON_BIAS;
        assert!((row.angular_b.w - s).abs() < 1e-6);
        assert!((row.angular_a.w - 1.0 / s).abs() < 1e-6);
        assert_eq!(row.field30, 2.0);
        assert_eq!(row.field34, 3.0);
        assert_eq!(row.linear.x.to_bits() & 0xFF, 6);
    }

    /// 種別 7: 付随スカラは右辺スケールの符号反転で写る。
    #[test]
    fn negated_fields() {
        let info = BilateralInfo {
            pivot_a: Vec4::default(),
            pivot_b: Vec4::default(),
            constrained_dof: Vec4::new(1.0, 0.0, 0.0, 0.0),
            field30: 2.0,
            field34: 3.0,
        };
        let query = ConstraintQueryIn {
            body_a: identity_body(1.0),
            body_b: identity_body(1.0),
            rhs_factor: 2.0,
            virt_mass_factor: 1.0,
        };
        let row = emit_linear_bilateral_negated(&info, &query);
        assert_eq!(row.linear.x.to_bits() & 0xFF, 7);
        assert_eq!(row.field30, -4.0);
        assert_eq!(row.field34, -6.0);
    }

    /// 角度行: 恒等回転・逆慣性 1 では合計 2 + eps、種別 0x0B。
    #[test]
    fn angular_row_type() {
        let a = ConstraintBody {
            identity_rotation: true,
            inverse_inertia: Vec4::new(1.0, 1.0, 1.0, 1.0),
            ..Default::default()
        };
        let b = a;
        let row = build_angular_jacobian(
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(2.0, 0.0, 0.0, 0.0),
            &a,
            &b,
            1.0,
            1.0,
        );
        assert_eq!(row.angular_a.x.to_bits() & 0xFF, 0x0B);
        assert!((row.angular_a.w - 1.0 / (2.0 + EPSILON_BIAS)).abs() < 1e-6);
        assert_eq!(row.angular_b.w, -2.0);
    }
}
