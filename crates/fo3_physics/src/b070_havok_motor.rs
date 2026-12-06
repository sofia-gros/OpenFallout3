//! B070 下書き: キーフレームモーター駆動・参照数キュー・行列分解・累積器確保。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。未知の被呼び出しは
//! 名前つきシーム (クロージャ引数) として明示する。検証は後段フェーズ。

use super::b070_havok_copies::{quat_motor_difference, vec4_add, vec4_add_scaled, vec4_scale, vec4_sub, MotorQuat, Vec4};

// ---------------------------------------------------------------------------
// G030:254 キーフレームモーター駆動 (中核計算)
// ---------------------------------------------------------------------------

/// モーターのパラメータ一式。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorParams {
    /// 減衰量の元になる値 (使用時は 1.0 - damping)。
    pub damping: f32,
    /// 比例ゲイン。
    pub kp: f32,
    /// 微分ゲイン。
    pub kd: f32,
    /// 補正ゲイン。
    pub correction: f32,
    /// 線形上限。
    pub max_linear: f32,
    /// 角上限。
    pub max_angular: f32,
    /// バネ係数 (0 ならバネ処理なし)。
    pub spring: f32,
    /// 線形バネ係数。
    pub linear_factor: f32,
    /// 角バネ係数。
    pub angular_factor: f32,
    /// 線形バネ速度上限。
    pub max_velocity: f32,
    /// 角バネ速度上限。
    pub max_spin: f32,
}

/// 対象ボディの現在状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorBody {
    /// 位置履歴の元になる値 (元オフセット 0x130)。
    pub pos_base: Vec4,
    /// 線形力 (元オフセット 0x1a0)。
    pub force: Vec4,
    /// 角力 (元オフセット 0x1b0)。
    pub angular_force: Vec4,
    /// 現在の回転。
    pub rotation: MotorQuat,
    /// バネ軸まわりの基準点 (元オフセット 0x160)。
    pub spring_anchor: Vec4,
}

/// 目標変換。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorTarget {
    /// 目標位置。
    pub pos: Vec4,
    /// 目標回転。
    pub rot: MotorQuat,
    /// バネ軸 (回転として使う)。
    pub axis: MotorQuat,
    /// 軸まわりの追加点 (元オフセット 0x30)。
    pub axis_point: Vec4,
}

/// 履歴 (前ステップの位置・速度・回転・角速度)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorHistory {
    /// 前位置。
    pub pos: Vec4,
    /// 前線形速度。
    pub linear: Vec4,
    /// 前回転。
    pub rot: MotorQuat,
    /// 前角速度。
    pub angular: Vec4,
}

/// モーター駆動の結果 (設定される線形・角の目標速度)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorOutput {
    /// 線形目標。
    pub linear_target: Vec4,
    /// 角目標。
    pub angular_target: Vec4,
}

/// 1ボディ分のモーター計算を行う。
///
/// 長さクランプとバネ比率は被呼び出しシームとして受け取る (部分着地)。
/// 戻り値はバネ比率の寄与 (出力配列へ書く値)。バネなしなら None。
#[allow(clippy::too_many_arguments)]
pub fn motor_step_body(
    timestep: f32,
    params: &MotorParams,
    body: &MotorBody,
    target: &MotorTarget,
    history: &mut MotorHistory,
    clamp_len: &dyn Fn(Vec4, f32) -> Vec4,
    spring_ratio: &dyn Fn(&Vec4, f32, f32) -> f32,
) -> (MotorOutput, Option<f32>) {
    let inverse = 1.0 / timestep;
    let damping = 1.0 - params.damping;
    // 線形側
    let mut linear = vec4_scale(vec4_sub(target.pos, body.pos_base), inverse);
    let mut velocity = vec4_scale(vec4_sub(target.pos, history.pos), inverse);
    history.pos = target.pos;
    let acceleration = vec4_sub(velocity, history.linear);
    history.linear = velocity;
    let force = body.force;
    let mut tgt = vec4_scale(force, damping);
    tgt = vec4_add_scaled(tgt, acceleration, params.kp);
    velocity = vec4_sub(velocity, tgt);
    let derivative = vec4_scale(velocity, params.kd);
    tgt = vec4_add(tgt, derivative);
    linear = vec4_sub(linear, tgt);
    let correction = clamp_len(vec4_scale(linear, params.correction), params.max_linear);
    tgt = vec4_add(tgt, correction);
    let mut ratio_out: Option<f32> = None;
    if params.spring != 0.0 {
        // 軸回転で基準点を回し、追加点を足す (回転適用はトレースの rotateVector 相当)。
        let rotated = rotate_vec_by_quat(body.spring_anchor, &target.axis);
        let doubled = vec4_add(rotated, target.axis_point);
        let mut spring = vec4_scale(vec4_sub(doubled, body.pos_base), inverse);
        spring = vec4_sub(spring, tgt);
        spring = vec4_scale(spring, params.spring);
        let factor = inverse * params.linear_factor * params.spring;
        let ratio = spring_ratio(&spring, params.max_velocity, factor);
        ratio_out = Some(ratio);
        tgt = vec4_add(tgt, spring);
    }
    // 角側
    let mut angular_q = MotorQuat::default();
    quat_motor_difference(&body.rotation, &target.rot, &mut angular_q);
    let mut angular = vec4_scale([angular_q.x, angular_q.y, angular_q.z, angular_q.w], inverse);
    let mut old_q = MotorQuat::default();
    quat_motor_difference(&history.rot, &target.rot, &mut old_q);
    history.rot = target.rot;
    let mut old_velocity = vec4_scale([old_q.x, old_q.y, old_q.z, old_q.w], inverse);
    let angular_acceleration = vec4_sub(old_velocity, history.angular);
    history.angular = old_velocity;
    let angular_force = body.angular_force;
    let mut angular_tgt = vec4_scale(angular_force, damping);
    angular_tgt = vec4_add_scaled(angular_tgt, angular_acceleration, params.kp);
    old_velocity = vec4_sub(old_velocity, angular_tgt);
    let angular_derivative = vec4_scale(old_velocity, params.kd);
    angular_tgt = vec4_add(angular_tgt, angular_derivative);
    angular = vec4_sub(angular, angular_tgt);
    let angular_correction = clamp_len(vec4_scale(angular, params.correction), params.max_angular);
    angular_tgt = vec4_add(angular_tgt, angular_correction);
    if params.spring != 0.0 {
        let mut spring_q = MotorQuat::default();
        quat_motor_difference(&body.rotation, &target.axis, &mut spring_q);
        let mut spring = vec4_scale([spring_q.x, spring_q.y, spring_q.z, spring_q.w], inverse);
        spring = vec4_sub(spring, angular_tgt);
        spring = vec4_scale(spring, params.spring);
        let factor = inverse * params.angular_factor * params.spring;
        let ratio = spring_ratio(&spring, params.max_spin, factor);
        ratio_out = Some(match ratio_out {
            Some(prev) => prev + ratio,
            None => ratio,
        });
        angular_tgt = vec4_add(angular_tgt, spring);
    }
    (
        MotorOutput {
            linear_target: tgt,
            angular_target: angular_tgt,
        },
        ratio_out,
    )
}

/// 四元数でベクトルを回す (回転適用の素朴な展開。w 成分は 0 として扱う)。
pub fn rotate_vec_by_quat(v: Vec4, q: &MotorQuat) -> Vec4 {
    // v' = q * (v,0) * q^-1 を成分展開したもの。
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    let tx = 2.0 * (y * v[2] - z * v[1]);
    let ty = 2.0 * (z * v[0] - x * v[2]);
    let tz = 2.0 * (x * v[1] - y * v[0]);
    [
        v[0] + w * tx + (y * tz - z * ty),
        v[1] + w * ty + (z * tx - x * tz),
        v[2] + w * tz + (x * ty - y * tx),
        0.0,
    ]
}

// ---------------------------------------------------------------------------
// G030:255 / 256 参照数キューへの登録
// ---------------------------------------------------------------------------

/// キューキーのデータ。子キー列挙は外部に委ねる。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueKey {
    /// 有効フラグ (0 でなければ登録時に参照数が増える)。
    pub unk04: u32,
    /// 参照数カウンタ。
    pub unk06: u16,
    /// 子キーの識別子列。
    pub children: Vec<u64>,
}

/// キューの1エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QueueEntry {
    /// キー識別子。
    pub key: u64,
    /// 補助値 (常に 0 で初期化)。
    pub unk04: u32,
    /// 参照数。
    pub count: u32,
}

/// 参照数キュー。
#[derive(Clone, Debug, Default)]
pub struct RefCountQueue {
    /// エントリ列。
    pub data: Vec<QueueEntry>,
    /// 容量フラグ (下位30ビットが容量)。
    pub cap_flags: u32,
}

impl RefCountQueue {
    /// キーを登録する。既にあれば参照数を増やして終わる。
    ///
    /// 新規の場合はエントリを追加し、キーの有効フラグがあればその参照数を増やし、
    /// 子キーを再帰登録する。容量拡張そのものは Vec に委ねる (部分着地)。
    pub fn register(&mut self, keys: &mut std::collections::HashMap<u64, QueueKey>, key_id: u64) {
        let mut idx: i32 = -1;
        for (i, e) in self.data.iter().enumerate() {
            if e.key == key_id {
                idx = i as i32;
                break;
            }
        }
        if idx >= 0 {
            self.data[idx as usize].count += 1;
            return;
        }
        let e = QueueEntry {
            key: key_id,
            unk04: 0,
            count: 1,
        };
        // 容量不足時の拡張は基盤配列に委ねる (トレースでは専用拡張呼び出し)。
        let _capacity_check = self.data.len() as u32 == (self.cap_flags & 0x3fff_ffff);
        self.data.push(e);
        let children = {
            let k = keys.entry(key_id).or_default();
            if k.unk04 != 0 {
                k.unk06 += 1;
            }
            k.children.clone()
        };
        for child in children {
            self.register(keys, child);
        }
    }
}

/// 単一要素の配列を作って問い合わせ処理へ渡す (G030:256)。
///
/// 問い合わせ本体はシームとして受け取る (部分着地)。
pub fn query_single_entity(
    entity: u64,
    solve: &dyn Fn(&[u64]) -> i32,
) -> i32 {
    let entities = [entity];
    solve(&entities)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_register_counts_and_recurses() {
        let mut q = RefCountQueue::default();
        let mut keys = std::collections::HashMap::new();
        keys.insert(1u64, QueueKey { unk04: 1, unk06: 0, children: vec![2] });
        keys.insert(2u64, QueueKey { unk04: 0, unk06: 0, children: vec![] });
        q.register(&mut keys, 1);
        q.register(&mut keys, 1);
        assert_eq!(q.data.len(), 2);
        assert_eq!(q.data[0].count, 2);
        assert_eq!(q.data[1].count, 1);
        assert_eq!(keys[&1].unk06, 1);
    }

    #[test]
    fn motor_step_no_spring_zero_params() {
        // 全パラメータ 0・目標=現在位置なら目標速度は 0。
        let p = MotorParams::default();
        let body = MotorBody {
            pos_base: [1.0, 2.0, 3.0, 0.0],
            ..Default::default()
        };
        let target = MotorTarget {
            pos: [1.0, 2.0, 3.0, 0.0],
            rot: MotorQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            ..Default::default()
        };
        let mut hist = MotorHistory {
            pos: [1.0, 2.0, 3.0, 0.0],
            rot: MotorQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            ..Default::default()
        };
        let clamp = |v: Vec4, _m: f32| v;
        let ratio = |_s: &Vec4, _m: f32, _f: f32| 0.0f32;
        let (out, r) = motor_step_body(0.5, &p, &body, &target, &mut hist, &clamp, &ratio);
        assert_eq!(out.linear_target, [0.0; 4]);
        assert_eq!(r, None);
    }
}
