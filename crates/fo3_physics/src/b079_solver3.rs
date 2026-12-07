//! B079 ソルバ系 (その3): 最近傍ピッカーとヒンジ付きボディ作用。

use crate::b079_core::Vec4;
use crate::b079_solver2::StepInfo;

/// 最近傍ピッカー (ledger-G029:61)。
pub struct Picker {
    /// 現在の最良値。
    pub best: f32,
    /// 書き込みスロット位置。
    pub slot: usize,
    /// スロット列。
    pub slots: Vec<i32>,
    /// 補間結果。
    pub out: Vec4,
    /// 選ばれたインデクス。
    pub index: i32,
}

/// 点群から値最小のものを選び、参照ペアで補間して out へ書く。見つからなければ -1。
pub fn picker_pick(
    picker: &mut Picker,
    points: &[Vec4],
    values: &[f32],
    indices: &[i32],
    reference: &(Vec4, Vec4),
) -> i32 {
    let mut t = picker.best;
    let mut found: i32 = -1;
    for (i, &v) in values.iter().enumerate() {
        if v < t {
            found = i as i32;
            t = v;
        }
    }
    if found != -1 {
        picker.slots[picker.slot] = -1;
        let idx = indices[found as usize];
        picker.best = t;
        let db = reference.1.sub(&points[idx as usize]);
        let da = reference.0.sub(&points[idx as usize]);
        // Lerp(da, db, t) = (1 - t) * da + t * db (成分ごと、正典の Lerp 定義どおり)
        picker.out = da.mul_scalar(1.0 - t).add(&db.mul_scalar(t));
        let k = 1.0 / points[idx as usize].w();
        picker.out = picker.out.mul_scalar(k);
        picker.index = idx;
        return found;
    }
    -1
}

/// ヒンジ付きボディ作用 (ledger-G029:66) のシーム入力。
pub struct HingedBody<'a> {
    /// 有効フラグ。
    pub enabled: bool,
    /// ローカル参照方向。
    pub local_reference: Vec4,
    /// ローカル軸。
    pub local_axis: Vec4,
    /// 目標参照方向。
    pub desired_reference: Vec4,
    /// 補正ゲイン。
    pub correction_gain: f32,
    /// 減衰ゲイン。
    pub damping_gain: f32,
    /// ボディ回転。
    pub rotation: crate::b079_core::Transform,
    /// 角速度。
    pub angular_velocity: Vec4,
    /// 角インパルス適用シーム (引数はインパルス)。
    pub apply_angular_impulse: &'a mut dyn FnMut(Vec4),
    /// 補正インパルス生成シーム (大きさ, 軸, 減衰) → インパルス。
    pub make_corrective_impulse: &'a dyn Fn(f32, &Vec4, &Vec4) -> Vec4,
}

/// ヒンジ作用の適用。無効なら即戻る。
pub fn hinged_body_apply(body: &mut HingedBody, step_info: &StepInfo) {
    if !body.enabled {
        return;
    }
    let body_reference = body.rotation.rotated_dir(&body.local_reference);
    let body_axis = body.rotation.rotated_dir(&body.local_axis);
    let mut projected_reference = body.desired_reference;
    let distance = projected_reference.dot3(&body_axis);
    projected_reference = projected_reference.add_mul(&body_axis, -distance);
    projected_reference = projected_reference.normalize3();
    let dot = projected_reference.dot3(&body_reference);
    let mut signed_angle = if dot.abs() >= 1.0 {
        if dot > 0.0 { 0.0 } else { 3.14159274f32 }
    } else {
        dot.acos()
    };
    let calculated_axis = body_reference.cross(&projected_reference);
    let cross_component = calculated_axis.comp(calculated_axis.major_axis3());
    let axis_component = body_axis.comp(body_axis.major_axis3());
    if (cross_component < 0.0) != (axis_component < 0.0) {
        signed_angle = -signed_angle;
    }
    let damping = body.angular_velocity.mul_scalar(body.damping_gain * step_info.inv_delta_time);
    let impulse = (body.make_corrective_impulse)(
        body.correction_gain * signed_angle * step_info.inv_delta_time,
        &body_axis,
        &damping,
    );
    (body.apply_angular_impulse)(impulse);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_solver::{simplex_solve_three_planes, PlaneInteraction, SimplexSolverInfo, SurfaceConstraintInfo};
    use crate::b079_solver2::{
        build_velocity_accumulators, AccumulatorKind, Motion, MotionState, VelocityAccumulator,
    };

    #[test]
    fn three_planes_direct_solve() {
        // 3平面 = 単位軸法線、速度は各軸方向 → 解は速度そのもの
        let constraints = [
            SurfaceConstraintInfo { plane: Vec4::new(1.0, 0.0, 0.0, 0.0), velocity: Vec4::new(1.0, 0.0, 0.0, 0.0) },
            SurfaceConstraintInfo { plane: Vec4::new(0.0, 1.0, 0.0, 0.0), velocity: Vec4::new(0.0, 2.0, 0.0, 0.0) },
            SurfaceConstraintInfo { plane: Vec4::new(0.0, 0.0, 1.0, 0.0), velocity: Vec4::new(0.0, 0.0, 3.0, 0.0) },
        ];
        let mut info = SimplexSolverInfo {
            max_surface_velocity: Vec4::all(100.0),
            constraints_len: 3,
            plane_interactions: vec![PlaneInteraction::default(); 3],
            support_planes: [0, 1, 2],
            num_support_planes: 3,
        };
        let mut out = Vec4::zero();
        simplex_solve_three_planes(
            &mut info,
            &constraints,
            0,
            1,
            2,
            false,
            &Vec4::zero(),
            &mut out,
            &mut |_| panic!("resort should not run"),
            &mut |_, _, _, _, _| panic!("two-plane should not run"),
        );
        assert_eq!(out, Vec4::new(1.0, 2.0, 3.0, 0.0));
        assert_eq!(info.plane_interactions[0].touched, 0);
    }

    #[test]
    fn three_planes_fallback_marks_touched() {
        // 平行な平面 (det=0) → フォールバックし touched=1、2平面解法が呼ばれる
        let constraints = [
            SurfaceConstraintInfo { plane: Vec4::new(1.0, 0.0, 0.0, 0.0), velocity: Vec4::zero() },
            SurfaceConstraintInfo { plane: Vec4::new(1.0, 0.0, 0.0, 0.0), velocity: Vec4::zero() },
            SurfaceConstraintInfo { plane: Vec4::new(0.0, 1.0, 0.0, 0.0), velocity: Vec4::zero() },
        ];
        let mut info = SimplexSolverInfo {
            max_surface_velocity: Vec4::all(100.0),
            constraints_len: 3,
            plane_interactions: vec![PlaneInteraction::default(); 3],
            support_planes: [0, 1, 2],
            num_support_planes: 3,
        };
        let mut out = Vec4::zero();
        let mut calls = 0;
        simplex_solve_three_planes(
            &mut info,
            &constraints,
            0,
            1,
            2,
            false,
            &Vec4::new(7.0, 0.0, 0.0, 0.0),
            &mut out,
            &mut |_| panic!("resort disabled"),
            &mut |_, _, _, vin, vout| {
                calls += 1;
                *vout = *vin;
            },
        );
        assert_eq!(calls, 3);
        assert!(info.plane_interactions.iter().all(|p| p.touched == 1));
    }

    #[test]
    fn accumulator_sphere_damping() {
        let mut motions = [Motion {
            kind: 5,
            linear_velocity: Vec4::new(10.0, 0.0, 0.0, 0.0),
            angular_velocity: Vec4::new(0.0, 4.0, 0.0, 0.0),
            inertia_and_mass_inv: Vec4::new(1.0, 1.0, 1.0, 0.5),
            state: MotionState { linear_damping: 0.5, angular_damping: 0.25, deactivation_class: 2, ..Default::default() },
            ..Default::default()
        }];
        let mut accs = [VelocityAccumulator::default()];
        let info = StepInfo { delta_time: 0.5, start_time: 0.0, inv_delta_time: 2.0 };
        let n = build_velocity_accumulators(&info, &mut motions, &mut accs, &|_, _| Vec4::new(1.0, 2.0, 3.0, 0.0));
        assert_eq!(n, 1);
        // 線形: 10 * max(0, 1-0.5*0.5)=7.5 / 角: 4 * max(0,1-0.5*0.25)=3.5
        assert_eq!(accs[0].linear_vel, Vec4::new(7.5, 0.0, 0.0, 0.0));
        assert_eq!(accs[0].angular_vel, Vec4::new(0.0, 3.5, 0.0, 0.0));
        assert_eq!(accs[0].kind, AccumulatorKind::RigidBody);
        assert!(accs[0].matrix_is_identity);
        assert_eq!(accs[0].deactivation_class, 2);
    }

    #[test]
    fn accumulator_keyframed_and_fixed() {
        let mut motions = [
            Motion { kind: 8, linear_velocity: Vec4::new(1.0, 0.0, 0.0, 0.0), state: MotionState { center_of_mass1: Vec4::new(5.0, 6.0, 7.0, 0.0), ..Default::default() }, ..Default::default() },
            Motion { kind: 7, ..Default::default() },
        ];
        let mut accs = [VelocityAccumulator::default(), VelocityAccumulator::default()];
        let info = StepInfo::default();
        build_velocity_accumulators(&info, &mut motions, &mut accs, &|_, _| Vec4::zero());
        assert_eq!(accs[0].kind, AccumulatorKind::KeyframedRigidBody);
        assert_eq!(accs[0].center_of_mass_world, Vec4::new(5.0, 6.0, 7.0, 0.0));
        assert_eq!(accs[0].inv_masses, Vec4::zero());
        assert_eq!(accs[1].kind, AccumulatorKind::Fixed);
    }

    #[test]
    fn picker_finds_min() {
        let mut picker = Picker { best: 10.0, slot: 0, slots: vec![9, 9], out: Vec4::zero(), index: -1 };
        let points = [Vec4::new(0.0, 0.0, 0.0, 2.0), Vec4::new(1.0, 0.0, 0.0, 1.0)];
        let values = [3.0, 1.5];
        let indices = [0, 1];
        let reference = (Vec4::new(3.0, 0.0, 0.0, 0.0), Vec4::new(5.0, 0.0, 0.0, 0.0));
        let found = picker_pick(&mut picker, &points, &values, &indices, &reference);
        assert_eq!(found, 1);
        assert_eq!(picker.best, 1.5);
        assert_eq!(picker.slots[0], -1);
        assert_eq!(picker.index, 1);
        // da=(2,0,0,-1), db=(4,0,0,-1), t=1.5 → lerp=(5,0,0,-1); k=1/w=1
        assert_eq!(picker.out, Vec4::new(5.0, 0.0, 0.0, -1.0));
        // 見つからない場合
        let mut picker2 = Picker { best: 1.0, slot: 0, slots: vec![0], out: Vec4::zero(), index: -1 };
        assert_eq!(picker_pick(&mut picker2, &points, &values, &indices, &reference), -1);
    }

    #[test]
    fn hinged_disabled_no_impulse() {
        let mut applied: Vec<Vec4> = Vec::new();
        let mut body = HingedBody {
            enabled: false,
            local_reference: Vec4::new(1.0, 0.0, 0.0, 0.0),
            local_axis: Vec4::new(0.0, 0.0, 1.0, 0.0),
            desired_reference: Vec4::new(1.0, 0.0, 0.0, 0.0),
            correction_gain: 1.0,
            damping_gain: 1.0,
            rotation: crate::b079_core::Transform::identity(),
            angular_velocity: Vec4::zero(),
            apply_angular_impulse: &mut |v| applied.push(v),
            make_corrective_impulse: &|m, axis, _| axis.mul_scalar(m),
        };
        hinged_body_apply(&mut body, &StepInfo { inv_delta_time: 60.0, ..Default::default() });
        assert!(applied.is_empty());
    }

    #[test]
    fn hinged_negative_zero_cross_component_negates_angle() {
        // 外積の主軸成分が -0.0 で軸成分が負の場合、正典の素の < 0 比較では
        // 符号が異なると判定され符号付き角度が反転する (角度 0.0 → -0.0)。
        let mut applied: Vec<Vec4> = Vec::new();
        let mut body = HingedBody {
            enabled: true,
            local_reference: Vec4::new(1.0, -0.0, 0.0, 0.0),
            local_axis: Vec4::new(0.0, -1.0, 0.0, 0.0),
            desired_reference: Vec4::new(1.0, 0.0, 0.0, 0.0),
            correction_gain: 1.0,
            damping_gain: 0.0,
            rotation: crate::b079_core::Transform::identity(),
            angular_velocity: Vec4::zero(),
            apply_angular_impulse: &mut |v| applied.push(v),
            make_corrective_impulse: &|m, _, _| Vec4::new(m, 0.0, 0.0, 0.0),
        };
        hinged_body_apply(&mut body, &StepInfo { inv_delta_time: 1.0, ..Default::default() });
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].x(), 0.0);
        assert!(applied[0].x().is_sign_negative());
    }

    #[test]
    fn hinged_dot_slightly_above_one_gives_zero_angle() {
        // 内積が 1.0 をわずかに超える場合、正典のクランプにより角度は 0.0 (NaN ではない)。
        let mut applied: Vec<Vec4> = Vec::new();
        let mut body = HingedBody {
            enabled: true,
            local_reference: Vec4::new(1.0001, 0.0, 0.0, 0.0),
            local_axis: Vec4::new(0.0, 0.0, 1.0, 0.0),
            desired_reference: Vec4::new(1.0, 0.0, 0.0, 0.0),
            correction_gain: 1.0,
            damping_gain: 0.0,
            rotation: crate::b079_core::Transform::identity(),
            angular_velocity: Vec4::zero(),
            apply_angular_impulse: &mut |v| applied.push(v),
            make_corrective_impulse: &|m, _, _| Vec4::new(m, 0.0, 0.0, 0.0),
        };
        hinged_body_apply(&mut body, &StepInfo { inv_delta_time: 1.0, ..Default::default() });
        assert_eq!(applied.len(), 1);
        assert!(!applied[0].x().is_nan());
        assert_eq!(applied[0].x(), 0.0);
    }
}
