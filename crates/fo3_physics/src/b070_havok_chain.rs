//! B070 下書き: チェーン制約の三重対角解法とボールソケットチェーン解法。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。未知の被呼び出しは
//! 名前つきシーム (クロージャ引数) として明示する。検証は後段フェーズ。

use super::b070_havok_copies::{vec4_add, vec4_scale, vec4_sub, Vec3, Vec4};

// ---------------------------------------------------------------------------
// G030:422 チェーン制約の三重対角解法
// ---------------------------------------------------------------------------

/// チェーンのヤコビアン1行分。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainJac {
    /// 線形部分 (w を含む)。
    pub lin: Vec4,
    /// A側の角部分。
    pub ang_a: Vec3,
    /// B側の角部分。
    pub ang_b: Vec3,
}

/// 三重対角の1行分。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainDiag {
    /// 下成分。
    pub lower: f32,
    /// 対角成分。
    pub diag: f32,
    /// 上成分。
    pub upper: f32,
}

/// 蓄積器 (現在速度・初期速度・逆質量)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainAccum {
    /// 線形速度。
    pub lin_vel: Vec4,
    /// 角速度。
    pub ang_vel: Vec4,
    /// 初期線形速度。
    pub lin_vel0: Vec4,
    /// 初期角速度。
    pub ang_vel0: Vec4,
    /// 逆質量 (成分ごと、w は線形スケール)。
    pub inv_masses: Vec4,
}

/// チェーン情報を保持する入力。
pub struct ChainInput<'a> {
    /// ヤコビアン列。
    pub jacs: &'a [ChainJac],
    /// 対角列。
    pub diags: &'a [ChainDiag],
    /// 蓄積器オフセット列 (リンク数+1)。
    pub offsets: &'a [usize],
    /// tau 値。
    pub tau: f32,
    /// 減衰。
    pub damping: f32,
    /// 逆デルタ時間を含む情報値。
    pub inv_delta_time: f32,
}

/// チェーン解法を実行し、インパルス列へ加算する。
///
/// ヤコビアンと速度の内積 (calcJv) はシームとして受け取る (部分着地)。
/// lam 配列の先頭には番兵として lam[-1] = 0.0 が置かれる。
pub fn solve_chain(
    input: &ChainInput,
    accums: &mut [ChainAccum],
    impulses: &mut [f32],
    calc_jv: &dyn Fn(&ChainJac, Vec4, Vec4, Vec4, Vec4) -> Vec4,
) {
    let n = input.jacs.len();
    // lam[0] が番兵 (元 lam[-1])、lam[i+1] が元 lam[i]。
    let mut lam = vec![0.0f32; n + 1];
    lam[0] = 0.0;
    for i in 0..n {
        let s = input.tau;
        let a = &accums[input.offsets[i]];
        let b = &accums[input.offsets[i + 1]];
        let d_lin_a = vec4_sub(a.lin_vel, a.lin_vel0);
        let d_ang_a = vec4_sub(a.ang_vel, a.ang_vel0);
        let d_lin_b = vec4_sub(b.lin_vel, b.lin_vel0);
        let d_ang_b = vec4_sub(b.ang_vel, b.ang_vel0);
        let r1 = calc_jv(&input.jacs[i], d_lin_a, d_ang_a, d_lin_b, d_ang_b);
        let r2 = calc_jv(
            &input.jacs[i],
            a.lin_vel0,
            a.ang_vel0,
            b.lin_vel0,
            b.ang_vel0,
        );
        let r2 = vec4_scale(r2, input.inv_delta_time * s);
        let r1 = vec4_scale(r1, input.damping);
        let sum = vec4_add(r2, r1);
        let horiz = sum[0] + sum[1] + sum[2];
        let rhs = s * input.jacs[i].lin[3] - horiz;
        lam[i + 1] = (rhs - lam[i] * input.diags[i].lower) / input.diags[i].diag;
    }
    let mut x = 0.0f32;
    for i in (0..n).rev() {
        let up = input.diags[i].upper;
        x = lam[i + 1] - x * up;
        let a_idx = input.offsets[i];
        let b_idx = input.offsets[i + 1];
        let (a, b) = {
            let (lo, hi) = if a_idx < b_idx {
                let (l, h) = accums.split_at_mut(b_idx);
                (&mut l[a_idx], &mut h[0])
            } else {
                let (l, h) = accums.split_at_mut(a_idx);
                (&mut h[0], &mut l[b_idx])
            };
            (lo, hi)
        };
        let va: Vec4 = [
            a.inv_masses[0] * x,
            a.inv_masses[1] * x,
            a.inv_masses[2] * x,
            a.inv_masses[3] * x,
        ];
        let vb: Vec4 = [
            b.inv_masses[0] * x,
            b.inv_masses[1] * x,
            b.inv_masses[2] * x,
            b.inv_masses[3] * x,
        ];
        let la = vec4_scale(input.jacs[i].lin, va[3]);
        let lb = vec4_scale(input.jacs[i].lin, vb[3]);
        a.lin_vel[0] += la[0];
        a.lin_vel[1] += la[1];
        a.lin_vel[2] += la[2];
        b.lin_vel[0] -= lb[0];
        b.lin_vel[1] -= lb[1];
        b.lin_vel[2] -= lb[2];
        let va_ang = [
            va[0] * input.jacs[i].ang_a[0],
            va[1] * input.jacs[i].ang_a[1],
            va[2] * input.jacs[i].ang_a[2],
            va[3],
        ];
        let vb_ang = [
            vb[0] * input.jacs[i].ang_b[0],
            vb[1] * input.jacs[i].ang_b[1],
            vb[2] * input.jacs[i].ang_b[2],
            vb[3],
        ];
        a.ang_vel = vec4_add(a.ang_vel, va_ang);
        // 元トレースでは B 側も加算 (減算ではない) である。
        b.ang_vel = vec4_add(b.ang_vel, vb_ang);
        impulses[i] += x;
    }
}

// ---------------------------------------------------------------------------
// G030:423 ボールソケットチェーンの前進・後退代入
// ---------------------------------------------------------------------------

/// 前進代入で中間ベクトル列 g を計算し、後退代入でインパルス適用シームを呼ぶ。
///
/// 線形 dv の計算とインパルス適用はシームとして受け取る (部分着地)。
/// triple は (lower, diagonalInv, upper) の3成分ベクトル列。
pub fn solve_ball_socket_chain(
    num_constraints: usize,
    triples: &[[Vec4; 3]],
    linear_dv: &dyn Fn(usize, usize) -> f32,
    apply_impulse: &mut dyn FnMut(f32, usize),
) {
    let mut g = vec![[0.0f32; 4]; num_constraints + 1];
    // g[-1] に相当する番兵は 0 初期化で表す (添字を +1 ずらす)。
    for gi in 0..num_constraints {
        let mut dv = [0.0f32; 4];
        for k in 0..3 {
            dv[k] = linear_dv(gi, k);
        }
        dv[3] = 0.0;
        let tmp = [
            triples[gi][0][0] * g[gi][0],
            triples[gi][0][1] * g[gi][1],
            triples[gi][0][2] * g[gi][2],
            triples[gi][0][3] * g[gi][3],
        ];
        let diff = vec4_sub(dv, tmp);
        g[gi + 1] = [
            triples[gi][1][0] * diff[0],
            triples[gi][1][1] * diff[1],
            triples[gi][1][2] * diff[2],
            triples[gi][1][3] * diff[3],
        ];
    }
    let mut imp = [0.0f32; 4];
    for gi in (0..num_constraints).rev() {
        let tmp = [
            triples[gi][2][0] * imp[0],
            triples[gi][2][1] * imp[1],
            triples[gi][2][2] * imp[2],
            triples[gi][2][3] * imp[3],
        ];
        imp = vec4_sub(g[gi + 1], tmp);
        let j_idx = gi * 3;
        apply_impulse(imp[0], j_idx);
        apply_impulse(imp[1], j_idx + 1);
        apply_impulse(imp[2], j_idx + 2);
    }
}

// ---------------------------------------------------------------------------
// G030:257 接触制約の集計部分 (ヤコビアン構築はシーム)
// ---------------------------------------------------------------------------

/// 接触点1つ分。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactPointInfo {
    /// 位置。
    pub position: Vec4,
    /// 法線。
    pub normal: Vec4,
    /// 摩擦。
    pub friction: f32,
    /// 適用済みインパルス。
    pub impulse_applied: f32,
}

/// 接触集計の結果。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactAggregates {
    /// インパルス合計。
    pub sum_impulse: f32,
    /// 摩擦合計。
    pub sum_friction: f32,
    /// 平均位置。
    pub avg_position: Vec4,
    /// 平均法線。
    pub avg_normal: Vec4,
    /// 最大インパルス (合計×摩擦×逆数)。
    pub max_impulse: f32,
}

/// 接触点列から合計と平均をトレース順に集計する。
pub fn aggregate_contacts(contacts: &[ContactPointInfo]) -> ContactAggregates {
    let num = contacts.len() as f32;
    let inv_num = 1.0 / num;
    let mut sum_impulse = 0.0f32;
    let mut sum_friction = 0.0f32;
    let mut avg_position = [0.0f32; 4];
    let mut avg_normal = [0.0f32; 4];
    for c in contacts {
        sum_friction += c.friction;
        sum_impulse += c.impulse_applied;
        avg_position = vec4_add(avg_position, c.position);
        avg_normal = vec4_add(avg_normal, c.normal);
    }
    let max_impulse = sum_impulse * sum_friction * inv_num;
    avg_position = vec4_scale(avg_position, inv_num);
    ContactAggregates {
        sum_impulse,
        sum_friction,
        avg_position,
        avg_normal,
        max_impulse,
    }
}

/// 平均法線から二法線軸を選ぶ。
///
/// 長さ二乗×逆数の二乗が 0.9999 を超えれば最初の法線を使い (呼び出し側処理)、
/// ここでは軸選択部分のみを写す: 現在軸と平均法線の外積が小さければ、
/// 平均法線の最小成分の軸へ切り替え、摩擦結果の初期化要否を返す。
pub fn select_binormal_axis(avg_normal: Vec4, current_axis: u16) -> (u16, bool) {
    let identity_column = |axis: u16| -> Vec4 {
        let mut v = [0.0f32; 4];
        v[axis as usize] = 1.0;
        v
    };
    let bi = identity_column(current_axis);
    let cross = [
        bi[1] * avg_normal[2] - bi[2] * avg_normal[1],
        bi[2] * avg_normal[0] - bi[0] * avg_normal[2],
        bi[0] * avg_normal[1] - bi[1] * avg_normal[0],
        0.0,
    ];
    let len_sq = cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2];
    if len_sq > 0.1 {
        return (current_axis, false);
    }
    let abs = [avg_normal[0].abs(), avg_normal[1].abs(), avg_normal[2].abs()];
    let axis = if abs[0] < abs[1] {
        if abs[0] < abs[2] {
            0
        } else {
            2
        }
    } else if abs[1] < abs[2] {
        1
    } else {
        2
    };
    (axis, true)
}

#[cfg(test)]
    #[test]
    fn chain_solve_single_link() {
        // calc_jv が常に 0 を返すなら rhs = tau * lin.w、lam = rhs / diag。
        let jacs = [ChainJac {
            lin: [0.0, 0.0, 0.0, 2.0],
            ang_a: [0.0; 3],
            ang_b: [0.0; 3],
        }];
        let diags = [ChainDiag {
            lower: 0.0,
            diag: 2.0,
            upper: 0.0,
        }];
        let input = ChainInput {
            jacs: &jacs,
            diags: &diags,
            offsets: &[0, 1],
            tau: 1.0,
            damping: 1.0,
            inv_delta_time: 1.0,
        };
        let mut accums = [
            ChainAccum {
                inv_masses: [1.0, 1.0, 1.0, 1.0],
                ..Default::default()
            },
            ChainAccum {
                inv_masses: [1.0, 1.0, 1.0, 1.0],
                ..Default::default()
            },
        ];
        let mut impulses = [0.0f32; 1];
        let calc = |_j: &ChainJac, _a: Vec4, _b: Vec4, _c: Vec4, _d: Vec4| [0.0f32; 4];
        solve_chain(&input, &mut accums, &mut impulses, &calc);
        // lam = 2.0 / 2.0 = 1.0 がインパルスへ。
        assert_eq!(impulses[0], 1.0);
    }

    #[test]
    fn aggregate_two_contacts() {
        let cs = [
            ContactPointInfo {
                position: [2.0, 0.0, 0.0, 0.0],
                normal: [0.0, 1.0, 0.0, 0.0],
                friction: 0.5,
                impulse_applied: 4.0,
            },
            ContactPointInfo {
                position: [4.0, 0.0, 0.0, 0.0],
                normal: [0.0, 1.0, 0.0, 0.0],
                friction: 1.5,
                impulse_applied: 6.0,
            },
        ];
        let a = aggregate_contacts(&cs);
        assert_eq!(a.sum_impulse, 10.0);
        assert_eq!(a.sum_friction, 2.0);
        assert_eq!(a.max_impulse, 10.0);
        assert_eq!(a.avg_position, [3.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn binormal_axis_switches_when_parallel() {
        // 平均法線が現在の軸 (x) と平行なら、最小成分の軸へ切り替える。
        let (axis, reset) = select_binormal_axis([1.0, 0.0, 0.0, 0.0], 0);
        assert!(reset);
        assert_eq!(axis, 2);
    }
