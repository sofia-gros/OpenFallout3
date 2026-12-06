//! キャラクタコントローラ本体まわりの下書き（大きな関数は核となる判定・計算を実装し、
//! 未モデル化 callee はシーム引数で受ける）。
use crate::nw_b094_vec::V4;

/// 008e0300 の頭部ポーズ射影量: projected と対象位置の内積 / projected の長さ。
pub fn head_projection_amount(projected: V4, head_pos: V4) -> f32 {
    projected.dot3(&head_pos) / projected.len3()
}
/// 008e0300: 距離が射影量未満なら target を方向へ射影量まで伸ばす。
pub fn extend_target(target: V4, bone_pos: V4, amount: f32) -> V4 {
    let mut direction = target.sub4(&bone_pos);
    let distance = direction.len3();
    direction.normalize3();
    if distance < amount {
        direction = direction.mul4(amount);
        return target.add4(&direction);
    }
    target
}
/// 008e0300 終盤の分岐: easeOut かつ角度が閾値未満で前回転をリセットし、
/// 頭骨でなく頭ポーズ不使用なら easeOut/active を落とす。そうでなければ現骨を無効化する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LookState {
    pub ease_out: bool,
    pub active_look: bool,
    pub current_bone_active: bool,
    pub current_bone: i32,
    pub prev_rotation_reset: bool,
}
pub fn look_finish(s: &mut LookState, which: i32, use_head_pose: bool, angle: f32, threshold: f32, solved_rotation_ok: bool) {
    if !solved_rotation_ok {
        return;
    }
    if s.ease_out && angle < threshold {
        s.prev_rotation_reset = true;
        if which == 0 || !use_head_pose {
            s.ease_out = false;
            s.active_look = false;
        } else {
            s.current_bone_active = false;
            s.current_bone -= 1;
        }
    }
}

/// 008e3ab0: ピッチ/ヨー = π/2 - acos(前方・軸)。
pub fn pitch_yaw(forward: V4, right: V4, up: V4) -> (f32, f32) {
    let half_pi = 1.5707963267948966f32;
    let pitch = half_pi - forward.dot3(&up).acos();
    let yaw = half_pi - forward.dot3(&right).acos();
    (pitch, yaw)
}
/// 008e3ab0: |yaw|>yawLimit または |pitch|>pitchLimit で changed。
pub fn pitch_yaw_changed(pitch: f32, yaw: f32, pitch_limit: f32, yaw_limit: f32) -> bool {
    yaw.abs() > yaw_limit || pitch.abs() > pitch_limit
}

/// 008ea9c0 の距離選択: radius が limit より大きければ radius、そうでなければ
/// limit+limit-radius。above なら +5。
pub fn support_distance(radius: f32, limit: f32, above: bool) -> f32 {
    let mut d = if radius > limit { radius } else { limit + limit - radius };
    if above {
        d += 5.0;
    }
    d
}
/// 008ea9c0 の above 判定: gap>0 で height/3<gap なら早期に真を返し、
/// そうでなければ above=true。
pub enum GapOutcome {
    EarlyTrue,
    Above,
    NotAbove,
}
pub fn gap_outcome(gap: f32, height: f32) -> GapOutcome {
    if gap > 0.0 {
        if height / 3.0 < gap {
            return GapOutcome::EarlyTrue;
        }
        return GapOutcome::Above;
    }
    GapOutcome::NotAbove
}

/// 008eadd0 の段差判定。
pub enum StepOutcome {
    Pass,
    Blocked,
    EarlyTrue,
}
/// step>height/3 で、フラグ無しなら早期真、フラグ有りなら再計算して再判定する。
pub fn step_outcome(step: f32, height: f32, has_flag1: bool, alt_step: f32) -> StepOutcome {
    if step > 0.0 {
        if step > height / 3.0 {
            if !has_flag1 {
                return StepOutcome::EarlyTrue;
            }
            if alt_step > 0.0 {
                if alt_step > height / 3.0 {
                    return StepOutcome::EarlyTrue;
                }
                return StepOutcome::Blocked;
            }
            return StepOutcome::Pass;
        }
        return StepOutcome::Blocked;
    }
    StepOutcome::Pass
}
/// 008ed6f0 の層別応答分類。
#[derive(Clone, Debug, PartialEq)]
pub enum LayerAction {
    ExtraFriction,
    FlatTopNoFriction,
    SlowFlatTop,
    Default,
    ZeroVelocitySkip,
    ZeroVelocityIfFlagHi,
    Owner30PlaneFix,
}
/// 所有者がいる場合の層スイッチ（2 / 10 / 4..=6 / その他）。
pub fn layer_action_owned(layer: i32, flag_hi: bool, motion_value: f32, slow_threshold: f32) -> LayerAction {
    match layer {
        2 => LayerAction::ExtraFriction,
        10 => {
            if !flag_hi {
                LayerAction::FlatTopNoFriction
            } else {
                LayerAction::Default
            }
        }
        4 | 5 | 6 => {
            if !flag_hi && motion_value < slow_threshold {
                LayerAction::SlowFlatTop
            } else {
                LayerAction::Default
            }
        }
        _ => LayerAction::Default,
    }
}
/// 所有者がいない場合の層スイッチ。
pub fn layer_action_unowned(layer: i32, _flag_hi: bool) -> LayerAction {
    match layer {
        12 | 16 | 22 | 23 | 24 | 41 => LayerAction::ZeroVelocitySkip,
        14 => LayerAction::ZeroVelocityIfFlagHi,
        30 => LayerAction::Owner30PlaneFix,
        _ => LayerAction::Default,
    }
}

/// 008efe30 終盤の色選択: bit2 なら橙、未変更なら緑、状態 2 なら青、
/// 状態 5 なら紫、それ以外は黄。
pub fn debug_colour(bit2: bool, changed: bool, state: i32) -> (f32, f32, f32) {
    if bit2 {
        (1.0, 0.2, 0.0)
    } else if !changed {
        (0.0, 1.0, 0.2)
    } else {
        match state {
            2 => (0.0, 0.5, 1.0),
            5 => (0.5, 0.0, 0.5),
            _ => (1.0, 1.0, 0.0),
        }
    }
}
/// 008efe30: フラグ 0xc0 のどちらかが立っていれば結果 2、そうでなければ 0。
pub fn movement_result(flags: u32) -> i32 {
    if flags & 0xc0 != 0 {
        2
    } else {
        0
    }
}
/// 008efe30 前段の skip 判定: dt が微小値以下、または準備未完なら skip。
pub fn movement_skip(dt: f32, ready: bool, eps: f32) -> bool {
    dt <= eps || !ready
}

/// 008f1290 コントローラ生成時デフォルト。
#[derive(Clone, Debug, PartialEq)]
pub struct ControllerCtor {
    pub surface_state: i32,
    pub surface_flags: i32,
    pub value480: i32,
    pub value488: i32,
    pub value484: i32,
    pub value48c: i32,
    pub mode430: i32,
    pub mode434: i32,
    pub direction_z: V4,
    pub direction_x: V4,
}
impl Default for ControllerCtor {
    fn default() -> Self {
        Self {
            surface_state: 2,
            surface_flags: 7,
            value480: 2,
            value488: 2,
            value484: 10,
            value48c: -1,
            mode430: 2,
            mode434: 2,
            direction_z: V4::new(0.0, 0.0, 1.0, 0.0),
            direction_x: V4::new(1.0, 0.0, 0.0, 0.0),
        }
    }
}

/// 008e5190: -1 の引数は名前引き（シーム）で解決し、それ以外は u16 化する。
pub fn resolve_bone_id(value: i16, lookup: impl FnOnce() -> i32) -> u16 {
    if value != -1 {
        value as u16
    } else {
        lookup() as u16
    }
}

/// 008ed3e0: フラグ bit0 で早期終了。入力を上限（係数倍シーム）で抑え、
/// 0 以下なら既定値にし、現値と違えば状態を 2 にして値を更新する。
#[derive(Clone, Debug, Default)]
pub struct Mover {
    pub flags: u32,
    pub value480: f32,
    pub value484_scaled_src: f32,
    pub current488: f32,
    pub state490: i32,
    pub mode434: i32,
    pub mode430: i32,
}
pub fn mover_set_input(m: &mut Mover, mut input: f32, coef: f32, switch_mode: &mut dyn FnMut(i32)) {
    if m.flags & 1 != 0 {
        return;
    }
    let maximum = m.value484_scaled_src * coef;
    if input > maximum {
        input = maximum;
    }
    let value = if input <= 0.0 { m.value480 } else { input };
    let input = value;
    if input != m.current488 {
        if m.mode434 == 2 {
            m.mode434 = m.mode430;
            switch_mode(0);
        }
        m.state490 = 2;
        m.current488 = input;
    }
}

/// 008ed480 の値前進: 目標へ delta 以内で近づける（前進シームの核）。
pub fn advance_value(v: f32, target: f32, delta: f32) -> f32 {
    if v < target {
        (v + delta).min(target)
    } else if v > target {
        (v - delta).max(target)
    } else {
        v
    }
}
/// 008ed480 終盤の状態遷移: 目標到達かつ既定値一致で 0、到達のみで 1、未到達は現状維持。
pub fn mover_finish_state(v: f32, target: f32, default_v: f32, current: i32) -> i32 {
    if v != target {
        return current;
    }
    if v == default_v {
        0
    } else {
        1
    }
}

/// 008ed680: useVector かつ特殊状態（シームで状態==2）ならベクトル経路、それ以外は値経路。
pub fn mover_dispatch(use_vector: bool, state: i32) -> bool {
    use_vector && state == 2
}

/// 008ef910: 投射物とファントム（シーム）が両方ある時だけ掃引経路を取る。
pub fn sweep_path(has_projectile: bool, has_phantom: bool) -> bool {
    has_projectile && has_phantom
}
/// 008ef910: 終点 = 始点 + 速度 * 時間。
pub fn sweep_end(start: V4, velocity: V4, dt: f32) -> V4 {
    start.add4(&velocity.mul4(dt))
}

/// 008eb980 の種別スイッチ（type&0x7f）による係数選択。
pub fn shaping_factor(type_bits: i32, a: f32, big: f32, mid: f32, small: f32, alt: f32, threshold_product: f32) -> f32 {
    match type_bits & 0x7f {
        t if t == 0 => 0.0,
        1 => {
            if threshold_product < a {
                big
            } else {
                mid
            }
        }
        2 => big,
        3 => small,
        _ => alt,
    }
}
/// 008eb980: r=len/a が上限を超えたら係数を上限/r 倍する。
pub fn shaping_clamp(s: f32, len: f32, a: f32, cap: f64) -> f32 {
    let r = (len / a) as f64;
    if cap < r {
        (cap / r * s as f64) as f32
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extend_only_when_short() {
        let t = extend_target(V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 0.0, 0.0, 0.0), 3.0);
        assert_eq!(t.x, 4.0);
        let t2 = extend_target(V4::new(5.0, 0.0, 0.0, 0.0), V4::new(0.0, 0.0, 0.0, 0.0), 3.0);
        assert_eq!(t2.x, 5.0);
    }
    #[test]
    fn pitch_yaw_forward_up() {
        let (p, y) = pitch_yaw(V4::new(0.0, 0.0, 1.0, 0.0), V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 0.0, 1.0, 0.0));
        assert!((p - 1.5707963).abs() < 1e-5);
        assert!((y - 0.0).abs() < 1e-5);
    }
    #[test]
    fn support_distance_cases() {
        assert_eq!(support_distance(10.0, 3.0, false), 10.0);
        assert_eq!(support_distance(2.0, 3.0, false), 4.0);
        assert_eq!(support_distance(2.0, 3.0, true), 9.0);
    }
    #[test]
    fn layer_actions() {
        assert_eq!(layer_action_owned(2, false, 0.0, 1.0), LayerAction::ExtraFriction);
        assert_eq!(layer_action_owned(10, false, 0.0, 1.0), LayerAction::FlatTopNoFriction);
        assert_eq!(layer_action_owned(5, false, 0.5, 1.0), LayerAction::SlowFlatTop);
        assert_eq!(layer_action_unowned(16, false), LayerAction::ZeroVelocitySkip);
        assert_eq!(layer_action_unowned(30, false), LayerAction::Owner30PlaneFix);
    }
    #[test]
    fn colours_and_result() {
        assert_eq!(debug_colour(true, true, 2), (1.0, 0.2, 0.0));
        assert_eq!(debug_colour(false, false, 2), (0.0, 1.0, 0.2));
        assert_eq!(debug_colour(false, true, 5), (0.5, 0.0, 0.5));
        assert_eq!(movement_result(0x80), 2);
        assert_eq!(movement_result(0x01), 0);
    }
    #[test]
    fn mover_input_and_advance() {
        let mut m = Mover { value480: 7.0, value484_scaled_src: 10.0, current488: 1.0, mode434: 0, ..Default::default() };
        mover_set_input(&mut m, -1.0, 2.0, &mut |_| {});
        assert_eq!(m.current488, 7.0);
        assert_eq!(m.state490, 2);
        assert_eq!(advance_value(0.0, 10.0, 3.0), 3.0);
        assert_eq!(advance_value(9.0, 10.0, 3.0), 10.0);
        assert_eq!(mover_finish_state(7.0, 7.0, 7.0, 9), 0);
    }
    #[test]
    fn shaping() {
        assert_eq!(shaping_factor(0, 1.0, 3.0, 2.0, 1.0, 0.5, 0.0), 0.0);
        assert_eq!(shaping_factor(2, 1.0, 3.0, 2.0, 1.0, 0.5, 0.0), 3.0);
        assert_eq!(shaping_clamp(2.0, 4.0, 1.0, 2.0), 1.0);
    }
}
