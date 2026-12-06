//! B038 下書き: Havok 系エージェントとモーション積分の中核トレース移植。
//!
//! BV ツリー／リスト／高さフィールドの各エージェントの制御流れと、
//! デルタ速度／蓄積器によるモーション積分の分岐を扱う。回転変換・
//! 積分サブステップ・非活性化判定は名前つきシームとして明示する。

use super::b038_havok_solver::Vec4;

/// モーション種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    /// 無効。
    Invalid,
    /// 薄箱慣性。
    ThinBox,
    /// 箱慣性。
    BoxInertia,
    /// 安定化箱慣性。
    StabilizedBox,
    /// 安定化球慣性。
    StabilizedSphere,
    /// 球慣性。
    Sphere,
    /// キャラクター。
    Character,
    /// キーフレーム。
    Keyframed,
    /// 固定。
    Fixed,
    /// その他。
    Other,
}

/// モーション。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// 種別。
    pub kind: MotionKind,
    /// 線形速度。
    pub linear_velocity: Vec4,
    /// 角速度。
    pub angular_velocity: Vec4,
    /// 線形減衰。
    pub linear_damping: f32,
    /// 角減衰。
    pub angular_damping: f32,
    /// 慣性と質量逆数の合成値。
    pub inertia_and_mass_inv: Vec4,
    /// 回転行列（行優先 3x3）。
    pub rotation: [[f32; 3]; 3],
}

/// 回転で方向を移す（M * v）。
pub fn rotate_dir(m: &[[f32; 3]; 3], v: Vec4) -> Vec4 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
        v[3],
    ]
}

/// 回転の転置で方向を移す（M^T * v）。
pub fn inverse_rotate_dir(m: &[[f32; 3]; 3], v: Vec4) -> Vec4 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
        v[3],
    ]
}

fn damp(v: Vec4, dt: f32, damping: f32) -> Vec4 {
    let f = (1.0 - dt * damping).max(0.0);
    [v[0] * f, v[1] * f, v[2] * f, v[3] * f]
}

/// 積分シーム群。
pub struct StepSeams<'a> {
    /// 状態積分シーム (dt, 線形速度, 角速度, モーション添字)。
    pub step_state: &'a mut dyn FnMut(f32, &mut Vec4, &mut Vec4, usize),
    /// 速度クランプシーム。
    pub clip: &'a mut dyn FnMut(&mut Motion),
    /// 非活性化判定シーム: 非活性フレーム数を返す。
    pub check_deactivation: &'a mut dyn FnMut(&Motion) -> i32,
}

/// デルタ速度でモーション群を進める。薄箱は角運動量変換込み、
/// その他はデルタ加算からキャラクター経路へ流れ込み、キャラクターは
/// 減衰してキーフレーム経路へ流れ込む。固定は判定ごとスキップ。
/// 戻り値は非活性フレーム数の最小値。
pub fn step_motions_with_delta(
    motions: &mut [Motion],
    delta_time: f32,
    delta_vel: Vec4,
    seams: &mut StepSeams,
) -> i32 {
    let mut num_inactive = i32::MAX;
    for idx in 0..motions.len() {
        let m = &mut motions[idx];
        match m.kind {
            MotionKind::ThinBox => {
                for k in 0..4 {
                    m.linear_velocity[k] += delta_vel[k];
                }
                m.linear_velocity = damp(m.linear_velocity, delta_time, m.linear_damping);
                m.angular_velocity = damp(m.angular_velocity, delta_time, m.angular_damping);
                let h = inverse_rotate_dir(&m.rotation, m.angular_velocity);
                let recip = [
                    1.0 / m.inertia_and_mass_inv[0],
                    1.0 / m.inertia_and_mass_inv[1],
                    1.0 / m.inertia_and_mass_inv[2],
                    1.0 / m.inertia_and_mass_inv[3],
                ];
                let momentum_local = [
                    h[0] * recip[0],
                    h[1] * recip[1],
                    h[2] * recip[2],
                    h[3] * recip[3],
                ];
                let angular_momentum = rotate_dir(&m.rotation, momentum_local);
                let mut lin = m.linear_velocity;
                let mut ang = m.angular_velocity;
                (seams.step_state)(delta_time, &mut lin, &mut ang, idx);
                m.linear_velocity = lin;
                m.angular_velocity = ang;
                let h2 = inverse_rotate_dir(&m.rotation, angular_momentum);
                let scaled = [
                    h2[0] * m.inertia_and_mass_inv[0],
                    h2[1] * m.inertia_and_mass_inv[1],
                    h2[2] * m.inertia_and_mass_inv[2],
                    h2[3] * m.inertia_and_mass_inv[3],
                ];
                m.angular_velocity = rotate_dir(&m.rotation, scaled);
                (seams.clip)(m);
            }
            MotionKind::Fixed => continue,
            MotionKind::Other => {
                for k in 0..4 {
                    m.linear_velocity[k] += delta_vel[k];
                }
                // キャラクター経路へ流れ込む。
                m.linear_velocity = damp(m.linear_velocity, delta_time, m.linear_damping);
                m.angular_velocity = damp(m.angular_velocity, delta_time, m.angular_damping);
                let mut lin = m.linear_velocity;
                let mut ang = m.angular_velocity;
                (seams.step_state)(delta_time, &mut lin, &mut ang, idx);
                m.linear_velocity = lin;
                m.angular_velocity = ang;
            }
            MotionKind::Character => {
                m.linear_velocity = damp(m.linear_velocity, delta_time, m.linear_damping);
                m.angular_velocity = damp(m.angular_velocity, delta_time, m.angular_damping);
                let mut lin = m.linear_velocity;
                let mut ang = m.angular_velocity;
                (seams.step_state)(delta_time, &mut lin, &mut ang, idx);
                m.linear_velocity = lin;
                m.angular_velocity = ang;
            }
            MotionKind::Keyframed => {
                let mut lin = m.linear_velocity;
                let mut ang = m.angular_velocity;
                (seams.step_state)(delta_time, &mut lin, &mut ang, idx);
                m.linear_velocity = lin;
                m.angular_velocity = ang;
            }
            _ => {
                let mut lin = m.linear_velocity;
                let mut ang = m.angular_velocity;
                (seams.step_state)(delta_time, &mut lin, &mut ang, idx);
                m.linear_velocity = lin;
                m.angular_velocity = ang;
            }
        }
        let frames = (seams.check_deactivation)(&motions[idx]);
        num_inactive = num_inactive.min(frames);
    }
    num_inactive
}

/// 蓄積器（速度の蓄積）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accumulator {
    /// 線形速度。
    pub linear_vel: Vec4,
    /// 角速度。
    pub angular_vel: Vec4,
    /// 合計線形速度。
    pub sum_linear_vel: Vec4,
    /// 合計角速度。
    pub sum_angular_vel: Vec4,
}

/// 蓄積器でモーション群を進める。種別ごとに蓄積値の取り込み方が
/// 異なり、薄箱は後段で角運動量から角速度を復元する。
/// 戻り値は非活性フレーム数の最小値。
pub fn step_motions_with_accumulators(
    motions: &mut [Motion],
    accs: &[Accumulator],
    delta_time: f32,
    seams: &mut StepSeams,
) -> i32 {
    let mut num_inactive = i32::MAX;
    for idx in 0..motions.len() {
        let acc = accs[idx];
        let m = &mut motions[idx];
        let mut angular_momentum: Vec4 = [0.0; 4];
        let mut integration_lin = m.linear_velocity;
        let mut integration_ang = m.angular_velocity;
        let mut do_step = true;
        match m.kind {
            MotionKind::Invalid | MotionKind::ThinBox => {
                let recip = [
                    1.0 / m.inertia_and_mass_inv[0],
                    1.0 / m.inertia_and_mass_inv[1],
                    1.0 / m.inertia_and_mass_inv[2],
                    1.0 / m.inertia_and_mass_inv[3],
                ];
                let local = [
                    acc.angular_vel[0] * recip[0],
                    acc.angular_vel[1] * recip[1],
                    acc.angular_vel[2] * recip[2],
                    acc.angular_vel[3] * recip[3],
                ];
                angular_momentum = rotate_dir(&m.rotation, local);
                // 箱慣性経路へ流れ込む。
                m.linear_velocity = acc.linear_vel;
                m.angular_velocity = rotate_dir(&m.rotation, acc.angular_vel);
                integration_lin = acc.sum_linear_vel;
                integration_ang = rotate_dir(&m.rotation, acc.sum_angular_vel);
            }
            MotionKind::BoxInertia => {
                m.linear_velocity = acc.linear_vel;
                m.angular_velocity = rotate_dir(&m.rotation, acc.angular_vel);
                integration_lin = acc.sum_linear_vel;
                integration_ang = rotate_dir(&m.rotation, acc.sum_angular_vel);
            }
            MotionKind::StabilizedBox => {
                m.linear_velocity = acc.sum_linear_vel;
                m.angular_velocity = acc.sum_angular_vel;
                integration_lin = acc.sum_linear_vel;
                integration_ang = rotate_dir(&m.rotation, acc.sum_angular_vel);
            }
            MotionKind::StabilizedSphere => {
                m.linear_velocity = acc.sum_linear_vel;
                m.angular_velocity = acc.sum_angular_vel;
                integration_lin = acc.sum_linear_vel;
                integration_ang = acc.sum_angular_vel;
            }
            MotionKind::Keyframed => {
                integration_lin = m.linear_velocity;
                integration_ang = m.angular_velocity;
            }
            MotionKind::Sphere | MotionKind::Character => {
                m.linear_velocity = acc.linear_vel;
                m.angular_velocity = acc.angular_vel;
                integration_lin = acc.sum_linear_vel;
                integration_ang = acc.sum_angular_vel;
            }
            _ => {
                do_step = false;
            }
        }
        if do_step {
            (seams.step_state)(delta_time, &mut integration_lin, &mut integration_ang, idx);
        }
        if motions[idx].kind == MotionKind::ThinBox {
            let m = &mut motions[idx];
            m.linear_velocity = acc.linear_vel;
            let h = inverse_rotate_dir(&m.rotation, angular_momentum);
            let scaled = [
                h[0] * m.inertia_and_mass_inv[0],
                h[1] * m.inertia_and_mass_inv[1],
                h[2] * m.inertia_and_mass_inv[2],
                h[3] * m.inertia_and_mass_inv[3],
            ];
            m.angular_velocity = rotate_dir(&m.rotation, scaled);
        }
        (seams.clip)(&mut motions[idx]);
        let frames = (seams.check_deactivation)(&motions[idx]);
        num_inactive = num_inactive.min(frames);
    }
    num_inactive
}

/// BV ツリーエージェントの制御流れ。準備シームの成否で処理対象が
/// 変わり、メモリ不足時は状態を記録して即リターンする。
pub fn bv_tree_agent_process(
    events: &mut Vec<String>,
    prepare: &mut dyn FnMut() -> Option<Vec<u32>>,
    sectors: usize,
    sector_size: usize,
    memory_available: &dyn Fn(i32) -> bool,
    set_out_of_memory: &mut dyn FnMut(),
    sort_hits: &mut dyn FnMut(&mut [u32]),
    process: &mut dyn FnMut(Option<&[u32]>),
) {
    events.push("LtBvTree3".to_string());
    match prepare() {
        Some(mut hits) => {
            events.push("StNarrow".to_string());
            let new_needed = (hits.len() as i32 / 4 + 1 - sectors as i32) * sector_size as i32;
            if !memory_available(new_needed) {
                set_out_of_memory();
                events.push("lt".to_string());
                return;
            }
            sort_hits(&mut hits);
            process(Some(&hits));
        }
        None => {
            process(None);
        }
    }
    events.push("lt".to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn motion(kind: MotionKind) -> Motion {
        Motion {
            kind,
            linear_velocity: [1.0, 0.0, 0.0, 0.0],
            angular_velocity: [0.0; 4],
            linear_damping: 0.0,
            angular_damping: 0.0,
            inertia_and_mass_inv: [1.0; 4],
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    #[test]
    fn delta_step_fixed_skips_deactivation() {
        let mut motions = [motion(MotionKind::Fixed), motion(MotionKind::Keyframed)];
        let mut checks = 0;
        let mut seams = StepSeams {
            step_state: &mut |_, _, _, _| {},
            clip: &mut |_| {},
            check_deactivation: &mut |_| {
                checks += 1;
                5
            },
        };
        let r = step_motions_with_delta(&mut motions, 0.016, [0.0; 4], &mut seams);
        assert_eq!(checks, 1);
        assert_eq!(r, 5);
    }


}
