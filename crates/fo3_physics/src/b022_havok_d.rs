//! 角度制限情報構築の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use super::b022_havok_b::{cross3, dot3, len3, len_sq3, mul4, Transform, Vec4};

/// 1 自由度角度制限アトムのモデル。
#[derive(Debug, Clone, Copy)]
pub struct AngularLimitAtom {
    /// 有効かどうか。
    pub enabled: bool,
    /// 制限軸。
    pub limit_axis: usize,
    /// tau 係数。
    pub tau_factor: f32,
    /// 最小角度。
    pub min_angle: f32,
    /// 最大角度。
    pub max_angle: f32,
}

/// 角度制限情報のモデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct AngularLimitInfo {
    /// tau。
    pub tau: f32,
    /// 拘束方向。
    pub constrained_dof_w: Vec4,
    /// 計算済み角度。
    pub computed_angle: f32,
    /// 最小角度。
    pub min: f32,
    /// 最大角度。
    pub max: f32,
}

/// 1 自由度角度制限の情報を構築する。
///
/// 無効なら 1 を返す。有効なら軸表（シーム引数）から直交軸と
/// もう一方の軸を引き、tau・拘束方向・最小最大を設定し、
/// atan2 近似シームで角度を求めて基準値との差が π を超える間
/// 2π 単位で巻き戻す。戻り値は 0。
#[allow(clippy::too_many_arguments)]
pub fn build_angular_limit_info<Atan2>(
    atom: &AngularLimitAtom,
    query_tau: f32,
    body_factor: f32,
    base_a: &Transform,
    base_b: &Transform,
    perp_table: &[i32],
    other_table: &[i32],
    info: &mut AngularLimitInfo,
    atan2_approx: Atan2,
) -> i32
where
    Atan2: Fn(f32, f32) -> f32,
{
    if !atom.enabled {
        return 1;
    }
    let free_axis = atom.limit_axis;
    let perp_axis = perp_table[free_axis] as usize;
    let other_axis = other_table[free_axis] as usize;
    info.tau = query_tau * atom.tau_factor;
    info.constrained_dof_w = base_a.column(free_axis);
    let w = base_a.column(perp_axis);
    let u = base_b.column(other_axis);
    let v = base_b.column(free_axis);
    info.min = atom.min_angle;
    info.max = atom.max_angle;
    let c = cross3(u, v);
    info.computed_angle = atan2_approx(dot3(u, w), dot3(c, w));
    let n = body_factor * -1.0;
    let pi = 3.14159265358979323846f32;
    let two = 6.28318530717958647692f32;
    while n - info.computed_angle > pi {
        info.computed_angle += two;
    }
    while info.computed_angle - n > pi {
        info.computed_angle -= two;
    }
    0
}

/// 結果区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HkResult {
    /// 成功。
    Success,
    /// 失敗。
    Failure,
}

/// 円錐制限アトムのモデル。
#[derive(Debug, Clone, Copy)]
pub struct ConeLimitAtom {
    /// A 側のねじり軸。
    pub twist_axis_in_a: usize,
    /// B 側の基準軸。
    pub ref_axis_in_b: usize,
    /// 角度計測モード。
    pub mode: usize,
    /// tau 係数。
    pub tau_factor: f32,
    /// 最小角度。
    pub min_angle: f32,
    /// 最大角度。
    pub max_angle: f32,
    /// 角度オフセットへのメモリオフセット。
    pub mem_offset_to_angle_offset: usize,
}

/// 拘束ランタイムのモデル。
#[derive(Debug)]
pub struct ConstraintRuntime<'a> {
    /// バイト列（オフセット読み書き用）。
    pub bytes: &'a mut [u8],
    /// ソルバ内部値。
    pub solver_internal: f32,
}

/// 円錐制限の情報を構築する。
///
/// 内包される構築手順: ねじり軸と基準軸の外積の二乗長が
/// イプシロン未満なら失敗。atan2 近似へ符号反転表と位相ずらし表
/// （モードで引く）を適用して角度を求め、拘束方向は外積を
/// 正規化して符号を掛けたもの。成功かつオフセットが 1 より大の
/// 場合は、ランタイム内の角度オフセットを読み、インパルスとの
/// 誤差から段差（オフセットの 5% とフレーム時間の半分の大きい方）
/// だけ寄せ、誤差が閾値を超えていれば誤差分も寄せ、イプシロンで
/// 下限を付けて書き戻し、計算角度へ反映する。
#[allow(clippy::too_many_arguments)]
pub fn build_cone_limit_info<Atan2>(
    atom: &ConeLimitAtom,
    query_tau: f32,
    frame_delta_time: f32,
    base_a: &Transform,
    base_b: &Transform,
    info: &mut AngularLimitInfo,
    runtime: &mut ConstraintRuntime,
    real_epsilon: f32,
    atan2_approx: Atan2,
) -> HkResult
where
    Atan2: Fn(f32, f32) -> f32,
{
    let twist = base_a.column(atom.twist_axis_in_a);
    let reference = base_b.column(atom.ref_axis_in_b);
    let mut cross = cross3(twist, reference);
    let sin_sq = len_sq3(cross);
    if sin_sq < real_epsilon {
        return HkResult::Failure;
    }
    let flip: [f32; 2] = [1.0, -1.0];
    let shift: [f32; 2] = [0.0, 3.14159265358979 * 0.5];
    let mode = atom.mode;
    let cos_angle = dot3(twist, reference);
    let angle = atan2_approx(len3(cross), cos_angle) * flip[mode] + shift[mode];
    let sign = flip[1 - mode];
    info.tau = query_tau * atom.tau_factor;
    cross = mul4(cross, 1.0 / len3(cross));
    info.constrained_dof_w = mul4(cross, sign);
    info.computed_angle = angle;
    info.min = atom.min_angle;
    info.max = atom.max_angle;
    let result = HkResult::Success;
    if result == HkResult::Success && atom.mem_offset_to_angle_offset > 1 {
        let offset = atom.mem_offset_to_angle_offset;
        let mut cone_offset = f32::from_le_bytes(
            runtime.bytes[offset..offset + 4].try_into().unwrap(),
        );
        let impulse = -runtime.solver_internal;
        let mut angle2 = info.computed_angle - cone_offset;
        let error = impulse - angle2;
        let max_step = frame_delta_time * 0.5;
        let step = (cone_offset * 0.05).max(max_step);
        cone_offset -= step;
        angle2 += step;
        let neg_error = -error;
        let threshold = (max_step + 2.0 * step) * 0.5;
        if neg_error > threshold && impulse != 0.0 {
            cone_offset -= error;
            angle2 += error;
        }
        cone_offset = cone_offset.max(real_epsilon);
        runtime.bytes[offset..offset + 4].copy_from_slice(&cone_offset.to_le_bytes());
        info.computed_angle = angle2;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angular_limit_disabled() {
        let atom = AngularLimitAtom {
            enabled: false,
            limit_axis: 0,
            tau_factor: 1.0,
            min_angle: 0.0,
            max_angle: 0.0,
        };
        let t = Transform::default();
        let mut info = AngularLimitInfo::default();
        let r = build_angular_limit_info(
            &atom,
            1.0,
            0.0,
            &t,
            &t,
            &[0],
            &[0],
            &mut info,
            |y, x| y.atan2(x),
        );
        assert_eq!(r, 1);
    }

    #[test]
    fn cone_limit_parallel_axes_fail() {
        let atom = ConeLimitAtom {
            twist_axis_in_a: 0,
            ref_axis_in_b: 0,
            mode: 0,
            tau_factor: 1.0,
            min_angle: -1.0,
            max_angle: 1.0,
            mem_offset_to_angle_offset: 0,
        };
        let t = Transform {
            cols: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            translation: [0.0; 4],
        };
        let mut info = AngularLimitInfo::default();
        let mut bytes = [0u8; 16];
        let mut runtime = ConstraintRuntime {
            bytes: &mut bytes,
            solver_internal: 0.0,
        };
        let r = build_cone_limit_info(
            &atom,
            1.0,
            0.016,
            &t,
            &t,
            &mut info,
            &mut runtime,
            1e-6,
            |y, x| y.atan2(x),
        );
        assert_eq!(r, HkResult::Failure);
    }

    #[test]
    fn cone_limit_success_angle() {
        let atom = ConeLimitAtom {
            twist_axis_in_a: 0,
            ref_axis_in_b: 1,
            mode: 0,
            tau_factor: 2.0,
            min_angle: -1.0,
            max_angle: 1.0,
            mem_offset_to_angle_offset: 0,
        };
        let t = Transform {
            cols: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            translation: [0.0; 4],
        };
        let mut info = AngularLimitInfo::default();
        let mut bytes = [0u8; 16];
        let mut runtime = ConstraintRuntime {
            bytes: &mut bytes,
            solver_internal: 0.0,
        };
        let r = build_cone_limit_info(
            &atom,
            0.5,
            0.016,
            &t,
            &t,
            &mut info,
            &mut runtime,
            1e-6,
            |y, x| y.atan2(x),
        );
        assert_eq!(r, HkResult::Success);
        // x 軸と y 軸のなす角は π/2、tau は 0.5*2 = 1。
        assert!((info.computed_angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(info.tau, 1.0);
    }
}
