//! 拘束アトム互換変換の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use super::b022_havok_a::{Transform, Vec4};

/// 拘束アトム互換変換の記録シーム。
#[derive(Debug, Clone, PartialEq)]
pub enum AtomCall {
    /// ローカル変換ペアを設定する（アトム名つき）。
    SetTransforms {
        /// アトム名。
        atom: &'static str,
        /// 変換 A。
        a: Transform,
        /// 変換 B。
        b: Transform,
    },
    /// ローカル回転ペアを設定する。
    SetRotations {
        /// アトム名。
        atom: &'static str,
        /// 回転 A（列の組）。
        a: [Vec4; 3],
        /// 回転 B。
        b: [Vec4; 3],
    },
    /// モータを設定する。
    SetMotor {
        /// アトム名。
        atom: &'static str,
        /// 有効かどうか。
        active: bool,
        /// 目標位置。
        target_position: f32,
        /// モータトークンがあるか。
        has_motor: bool,
    },
    /// トラッカへモータ参照を通知する。
    TrackMotor,
    /// 摩擦を設定する。
    SetFriction {
        /// アトム名。
        atom: &'static str,
        /// モータが無い場合に有効。
        enabled_when_no_motor: bool,
        /// 最大摩擦力。
        max_force: f32,
    },
    /// 線形アトムを設定する。
    SetLinear {
        /// アトム名。
        atom: &'static str,
        /// 自由度番号。
        dof: i32,
    },
    /// 線形制限を設定する。
    SetLinearLimit {
        /// アトム名。
        atom: &'static str,
        /// 自由度番号。
        dof: i32,
        /// 最小値。
        min: f32,
        /// 最大値。
        max: f32,
    },
    /// 線形ソフトを設定する。
    SetLinearSoft {
        /// アトム名。
        atom: &'static str,
        /// 自由度番号。
        dof: i32,
        /// 強さ。
        strength: f32,
        /// 減衰。
        damping: f32,
    },
    /// 角度アトムを設定する。
    SetAngular {
        /// アトム名。
        atom: &'static str,
        /// 自由度番号。
        dof: i32,
        /// 種別値。
        kind: i32,
    },
    /// 2 次元角度アトムを設定する。
    Set2dAngular {
        /// アトム名。
        atom: &'static str,
        /// 自由度番号。
        dof: i32,
    },
}

/// 直交基底を作るシームの出力（回転の 3 列）。
pub type Basis = [Vec4; 3];

/// 単位回転の基底。
pub fn identity_basis() -> Basis {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]
}

/// 点‐平面アトムの互換変換（部分着地）。
///
/// サイズキャッシュ（シーム状態）が未初期化なら一度だけ取得する。
/// 変換 X は単位回転＋ピボット B を平行移動とし、フレームは法線
/// から直交基底シームで作った回転＋ピボット A を平行移動とする。
/// その後、変換アトム設定と線形アトム消去を順に記録する。
/// メンバアクセス自体は入力モデルへ寄せてある。
#[allow(clippy::too_many_arguments)]
pub fn convert_point_plane_atom<BuildBasis, Sink>(
    cache: &mut i16,
    size_of_atoms: impl Fn() -> i16,
    pivot_a: Vec4,
    pivot_b: Vec4,
    plane_normal: Vec4,
    build_basis: BuildBasis,
    sink: &mut Sink,
) where
    BuildBasis: Fn(Vec4) -> Basis,
    Sink: FnMut(AtomCall),
{
    if *cache == -1 {
        *cache = size_of_atoms();
    }
    let xf = Transform {
        col0: [1.0, 0.0, 0.0, 0.0],
        col1: [0.0, 1.0, 0.0, 0.0],
        col2: [0.0, 0.0, 1.0, 0.0],
        translation: pivot_b,
    };
    let basis = build_basis(plane_normal);
    let frame = Transform {
        col0: basis[0],
        col1: basis[1],
        col2: basis[2],
        translation: pivot_a,
    };
    sink(AtomCall::SetTransforms {
        atom: "transforms",
        a: xf,
        b: frame,
    });
    sink(AtomCall::SetLinear {
        atom: "lin",
        dof: 0,
    });
}

/// ヒンジアトムの旧データモデル。
#[derive(Debug, Clone, Copy)]
pub struct HingeOldData {
    /// ピボット A。
    pub pivot_a: Vec4,
    /// ピボット B。
    pub pivot_b: Vec4,
    /// 軸 B。
    pub shaft_b: Vec4,
    /// 軸 B に直交するベクトル。
    pub perp_b: Vec4,
    /// モータ（目標位置とトークン有無）。
    pub motor: Option<f32>,
    /// 最大摩擦力。
    pub max_friction: f32,
    /// 最小制限。
    pub min_limit: f32,
    /// 最大制限。
    pub max_limit: f32,
}

/// ヒンジアトムの互換変換（部分着地）。
///
/// 変換 B は軸と直交ベクトルからの直交基底シーム＋ピボット B、
/// 変換 A はオフセット回転シームで B 回転へ合成＋ピボット A。
/// その後モータ、（モータがある場合）トラッカ通知、摩擦、角度、
/// 線形 0/1、線形制限の順に記録する。
pub fn convert_hinge_atom<BuildBasis, Compose, Sink>(
    old: &HingeOldData,
    build_basis: BuildBasis,
    compose_offset: Compose,
    sink: &mut Sink,
) where
    BuildBasis: Fn(Vec4, Vec4) -> Basis,
    Compose: Fn(Basis) -> Basis,
    Sink: FnMut(AtomCall),
{
    let basis_b = build_basis(old.shaft_b, old.perp_b);
    let transform_b = Transform {
        col0: basis_b[0],
        col1: basis_b[1],
        col2: basis_b[2],
        translation: old.pivot_b,
    };
    let basis_a = compose_offset(basis_b);
    let transform_a = Transform {
        col0: basis_a[0],
        col1: basis_a[1],
        col2: basis_a[2],
        translation: old.pivot_a,
    };
    sink(AtomCall::SetTransforms {
        atom: "transforms",
        a: transform_a,
        b: transform_b,
    });
    let is_motor_active = old.motor.is_some();
    sink(AtomCall::SetMotor {
        atom: "motor",
        active: is_motor_active,
        target_position: old.motor.unwrap_or(0.0),
        has_motor: is_motor_active,
    });
    if is_motor_active {
        sink(AtomCall::TrackMotor);
    }
    sink(AtomCall::SetFriction {
        atom: "friction",
        enabled_when_no_motor: !is_motor_active,
        max_force: old.max_friction,
    });
    sink(AtomCall::SetAngular {
        atom: "ang",
        dof: 0,
        kind: 3,
    });
    sink(AtomCall::SetLinear {
        atom: "lin0",
        dof: 1,
    });
    sink(AtomCall::SetLinear {
        atom: "lin1",
        dof: 2,
    });
    sink(AtomCall::SetLinearLimit {
        atom: "linLimit",
        dof: 0,
        min: old.min_limit,
        max: old.max_limit,
    });
}

/// サスペンションアトムの旧データモデル。
#[derive(Debug, Clone, Copy)]
pub struct SuspensionOldData {
    /// ピボット A。
    pub pivot_a: Vec4,
    /// ピボット B。
    pub pivot_b: Vec4,
    /// サスペンション軸。
    pub suspension_axis: Vec4,
    /// 最小制限。
    pub min_limit: f32,
    /// 最大制限。
    pub max_limit: f32,
    /// 強さ。
    pub strength: f32,
    /// 減衰。
    pub damping: f32,
    /// 車軸。
    pub axle: Vec4,
    /// 基準車軸。
    pub reference_axle: Vec4,
    /// ステアリング軸。
    pub steering_axis: Vec4,
}

/// サスペンションアトムの互換変換（部分着地）。
///
/// 変換 A は単位回転＋ピボット A、変換 B は軸からの直交基底＋
/// ピボット B。その後、線形制限・線形ソフト・線形 1/2、回転ペア
/// （車軸基底と基準車軸・ステアリング軸基底）、2 次元角度の順に
/// 記録する。
pub fn convert_suspension_atom<BuildBasis, BuildBasis2, Sink>(
    old: &SuspensionOldData,
    build_basis: BuildBasis,
    build_basis2: BuildBasis2,
    sink: &mut Sink,
) where
    BuildBasis: Fn(Vec4) -> Basis,
    BuildBasis2: Fn(Vec4, Vec4) -> Basis,
    Sink: FnMut(AtomCall),
{
    let transform_a = Transform {
        col0: [1.0, 0.0, 0.0, 0.0],
        col1: [0.0, 1.0, 0.0, 0.0],
        col2: [0.0, 0.0, 1.0, 0.0],
        translation: old.pivot_a,
    };
    let basis_b = build_basis(old.suspension_axis);
    let transform_b = Transform {
        col0: basis_b[0],
        col1: basis_b[1],
        col2: basis_b[2],
        translation: old.pivot_b,
    };
    sink(AtomCall::SetTransforms {
        atom: "suspensionBase",
        a: transform_a,
        b: transform_b,
    });
    sink(AtomCall::SetLinearLimit {
        atom: "lin0Limit",
        dof: 0,
        min: old.min_limit,
        max: old.max_limit,
    });
    sink(AtomCall::SetLinearSoft {
        atom: "lin0Soft",
        dof: 0,
        strength: old.strength,
        damping: old.damping,
    });
    sink(AtomCall::SetLinear {
        atom: "lin1",
        dof: 1,
    });
    sink(AtomCall::SetLinear {
        atom: "lin2",
        dof: 2,
    });
    let rotation_a = build_basis(old.axle);
    let rotation_b = build_basis2(old.reference_axle, old.steering_axis);
    sink(AtomCall::SetRotations {
        atom: "steeringBase",
        a: rotation_a,
        b: rotation_b,
    });
    sink(AtomCall::Set2dAngular {
        atom: "2dAng",
        dof: 0,
    });
}

/// 車輪配列を変換する。
///
/// 旧配列の件数だけ、添字ごとに変換シーム（接触ボディの消去を
/// 含む）を呼ぶ。
pub fn convert_wheels(old_count: usize, convert: impl FnMut(usize)) {
    let mut convert = convert;
    for i in 0..old_count {
        convert(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hinge_call_order() {
        let old = HingeOldData {
            pivot_a: [0.0; 4],
            pivot_b: [0.0; 4],
            shaft_b: [0.0, 1.0, 0.0, 0.0],
            perp_b: [1.0, 0.0, 0.0, 0.0],
            motor: Some(0.5),
            max_friction: 10.0,
            min_limit: -1.0,
            max_limit: 1.0,
        };
        let mut calls = Vec::new();
        convert_hinge_atom(
            &old,
            |_, _| identity_basis(),
            |b| b,
            &mut |c| calls.push(c),
        );
        assert!(matches!(calls[0], AtomCall::SetTransforms { .. }));
        assert!(matches!(calls[1], AtomCall::SetMotor { active: true, .. }));
        assert!(matches!(calls[2], AtomCall::TrackMotor));
        assert!(matches!(calls[7], AtomCall::SetLinearLimit { .. }));
    }

    #[test]
    fn wheels_convert_each() {
        let mut seen = Vec::new();
        convert_wheels(3, |i| seen.push(i));
        assert_eq!(seen, vec![0, 1, 2]);
    }
}
