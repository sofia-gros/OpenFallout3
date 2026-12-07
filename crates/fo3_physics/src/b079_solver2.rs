//! B079 ソルバ系 (後半): 速度アキュムレータ構築 (ledger-G029:56)。

use crate::b079_core::{max2, Vec4};

/// モーション種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    /// 無効。
    Invalid,
    /// ボックス慣性。
    BoxInertia,
    /// 安定化ボックス慣性。
    StabilizedBoxInertia,
    /// 薄型ボックス慣性。
    ThinBoxInertia,
    /// キャラクタ。
    Character,
    /// 球慣性。
    SphereInertia,
    /// 安定化球慣性。
    StabilizedSphereInertia,
    /// 固定。
    Fixed,
    /// キーフレーム。
    Keyframed,
    /// その他 (デフォルト分岐)。
    Other,
}

/// モーション (アキュムレータ構築の入力シーム)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MotionState {
    /// 線形減衰。
    pub linear_damping: f32,
    /// 角減衰。
    pub angular_damping: f32,
    /// 非活性化クラス。
    pub deactivation_class: u8,
    /// 回転 (変換)。
    pub rotation: crate::b079_core::Transform,
    /// スイープ中心 (キーフレーム用)。
    pub center_of_mass1: Vec4,
}

/// モーション本体。
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    /// 種別。
    pub kind: i32,
    /// 線速度 (減衰が直接書き込まれる)。
    pub linear_velocity: Vec4,
    /// 角速度 (減衰が直接書き込まれる)。
    pub angular_velocity: Vec4,
    /// 慣性と質量逆数 (球系)。
    pub inertia_and_mass_inv: Vec4,
    /// ボックスモーション側の慣性と質量逆数 (ボックス系はこちらを読む)。
    pub box_inertia_and_mass_inv: Vec4,
    /// モーション状態。
    pub state: MotionState,
}

/// 種別コード→列挙への対応 (シーム: コード値は呼び出し側定義)。
pub fn motion_kind(code: i32) -> MotionKind {
    match code {
        0 => MotionKind::Invalid,
        1 => MotionKind::BoxInertia,
        2 => MotionKind::StabilizedBoxInertia,
        3 => MotionKind::ThinBoxInertia,
        4 => MotionKind::Character,
        5 => MotionKind::SphereInertia,
        6 => MotionKind::StabilizedSphereInertia,
        7 => MotionKind::Fixed,
        8 => MotionKind::Keyframed,
        _ => MotionKind::Other,
    }
}

/// アキュムレータ種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccumulatorKind {
    /// 剛体。
    RigidBody,
    /// 重力なし剛体。
    NoGravityRigidBody,
    /// キーフレーム剛体。
    KeyframedRigidBody,
    /// 固定。
    Fixed,
    /// 未設定。
    Unset,
}

/// 速度アキュムレータ。
#[derive(Clone, Debug)]
pub struct VelocityAccumulator {
    /// 種別。
    pub kind: AccumulatorKind,
    /// 質量逆数ベクトル。
    pub inv_masses: Vec4,
    /// 線速度。
    pub linear_vel: Vec4,
    /// 角速度。
    pub angular_vel: Vec4,
    /// ワールド重心。
    pub center_of_mass_world: Vec4,
    /// コア←ワールド行列 (回転)。
    pub core_from_world: crate::b079_core::Transform,
    /// 行列が単位か。
    pub matrix_is_identity: bool,
    /// 非活性化クラス。
    pub deactivation_class: u8,
}

impl Default for VelocityAccumulator {
    fn default() -> Self {
        Self {
            kind: AccumulatorKind::Unset,
            inv_masses: Vec4::zero(),
            linear_vel: Vec4::zero(),
            angular_vel: Vec4::zero(),
            center_of_mass_world: Vec4::zero(),
            core_from_world: crate::b079_core::Transform::identity(),
            matrix_is_identity: true,
            deactivation_class: 0,
        }
    }
}

impl VelocityAccumulator {
    /// 固定として設定する。
    pub fn set_fixed(&mut self) {
        self.kind = AccumulatorKind::Fixed;
        self.inv_masses = Vec4::zero();
    }
}

/// ステップ情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct StepInfo {
    /// 経過時間。
    pub delta_time: f32,
    /// 開始時刻。
    pub start_time: f32,
    /// 経過時間の逆数。
    pub inv_delta_time: f32,
}

/// 速度アキュムレータ列の構築 (ledger-G029:56)。
///
/// motions は (モーション, オフセット適用済みか) ではなく素の列として渡し、
/// `calc_com` はスイープ変換から開始時刻時点の重心を求めるシーム。
/// 処理した件数 (= num_motions) を返す。
pub fn build_velocity_accumulators(
    info: &StepInfo,
    motions: &mut [Motion],
    accumulators: &mut [VelocityAccumulator],
    calc_com: &dyn Fn(&MotionState, f32) -> Vec4,
) -> usize {
    let num = motions.len();
    for i in 0..num {
        let motion = &mut motions[i];
        let acc = &mut accumulators[i];
        match motion_kind(motion.kind) {
            MotionKind::BoxInertia | MotionKind::StabilizedBoxInertia | MotionKind::ThinBoxInertia => {
                let one = 1.0f32;
                let dt = info.delta_time;
                motion.linear_velocity = motion.linear_velocity.mul_scalar(max2(0.0, one - dt * motion.state.linear_damping));
                motion.angular_velocity = motion.angular_velocity.mul_scalar(max2(0.0, one - dt * motion.state.angular_damping));
                acc.core_from_world = motion.state.rotation.transposed_rotation();
                acc.kind = AccumulatorKind::RigidBody;
                acc.inv_masses = motion.box_inertia_and_mass_inv;
                acc.linear_vel = motion.linear_velocity;
                acc.center_of_mass_world = calc_com(&motion.state, info.start_time);
                acc.angular_vel = acc.core_from_world.rotated_dir(&motion.angular_velocity);
                acc.matrix_is_identity = false;
                acc.deactivation_class = motion.state.deactivation_class;
            }
            MotionKind::Character | MotionKind::SphereInertia | MotionKind::StabilizedSphereInertia => {
                if motion_kind(motion.kind) == MotionKind::Character {
                    acc.kind = AccumulatorKind::NoGravityRigidBody;
                } else {
                    acc.kind = AccumulatorKind::RigidBody;
                }
                let one = 1.0f32;
                let dt = info.delta_time;
                motion.linear_velocity = motion.linear_velocity.mul_scalar(max2(0.0, one - dt * motion.state.linear_damping));
                motion.angular_velocity = motion.angular_velocity.mul_scalar(max2(0.0, one - dt * motion.state.angular_damping));
                acc.inv_masses = motion.inertia_and_mass_inv;
                acc.center_of_mass_world = calc_com(&motion.state, info.start_time);
                acc.angular_vel = motion.angular_velocity;
                acc.linear_vel = motion.linear_velocity;
                acc.core_from_world = crate::b079_core::Transform::identity();
                acc.matrix_is_identity = true;
                acc.deactivation_class = motion.state.deactivation_class;
            }
            MotionKind::Fixed => {
                acc.set_fixed();
            }
            MotionKind::Keyframed => {
                acc.kind = AccumulatorKind::KeyframedRigidBody;
                acc.inv_masses = Vec4::zero();
                acc.center_of_mass_world = motion.state.center_of_mass1;
                acc.angular_vel = motion.angular_velocity;
                acc.linear_vel = motion.linear_velocity;
                acc.core_from_world = crate::b079_core::Transform::identity();
                acc.matrix_is_identity = true;
            }
            _ => {}
        }
    }
    num
}
