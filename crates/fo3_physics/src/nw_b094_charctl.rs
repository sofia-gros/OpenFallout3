//! キャラクタコントローラの状態オブジェクトと速度まわりの下書き。
use crate::nw_b094_vec::{V4, HK_SCALE};

/// キャラクタコントローラ状態（状態値・保存状態・蓄積フィールドを持つ）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CharState {
    pub state: i32,
    pub saved_state: i32,
    pub f3cc: f32,
    pub f388: f32,
    pub f3d4: f32,
}
impl CharState {
    /// 008e8900: 状態が 11 でなければ現状態を保存して 11 にする。
    pub fn latch_state_11(&mut self) {
        if self.state != 11 {
            self.saved_state = self.state;
            self.state = 11;
        }
    }
    /// 008e9260: 状態を 1 にし、x に変換係数を掛けた値を蓄える。
    pub fn set_state1_scaled(&mut self, x: f32) {
        self.state = 1;
        self.f3cc = (x as f64 * HK_SCALE) as f32;
    }
    /// 008ea1d0: f388 を f3d4 に加算する。
    pub fn accumulate(&mut self) {
        self.f3d4 = self.f388 + self.f3d4;
    }
}

/// 008e8f40: サブオブジェクトの状態（シーム）が 5/6/4 のいずれかなら真。
pub fn state_is_456(state: i32) -> bool {
    state == 5 || state == 6 || state == 4
}

/// 008e8f70: 保持フラグがあればキューをリセット（シーム）してフラグを落とす。
pub fn reset_queue_if_held(held: &mut i32, reset: &mut dyn FnMut()) {
    if *held != 0 {
        reset();
        *held = 0;
    }
}

/// 速度蓄積器（008e8970 / 008e9280 / 008e9380 の所有者）。
#[derive(Clone, Debug, Default)]
pub struct SpeedOwner {
    pub remaining: f32,
    pub speed: f32,
    pub max_velocity: V4,
    pub time_at_max: f32,
    pub accum: V4,
    pub pending: V4,
    pub pending_time: f32,
    pub flags: u32,
}
impl SpeedOwner {
    /// 008e8970: 残量がある間、delta と残量の小さい方だけ speed を進め、
    /// 残量は delta 分減らし、speed は 0.05 減る。残量が無ければ speed=0。
    pub fn advance(&mut self, value: f32, delta: f32) -> f32 {
        let mut result = value;
        if self.remaining > 0.0 {
            let rem = self.remaining;
            let step = if delta < rem { delta } else { rem };
            result += self.speed * step;
            self.remaining -= delta;
            self.speed -= 0.05f32;
        } else {
            self.speed = 0.0;
        }
        result
    }
    /// 008e9280: input/time が現在の最大速度の二乗長を超えたら最大として記録する。
    pub fn record_max_velocity(&mut self, input: V4, time: f32) {
        let velocity = input.mul4(1.0 / time);
        if velocity.len_sq3() > self.max_velocity.len_sq3() {
            self.time_at_max = time;
            self.max_velocity = velocity;
        }
    }
    /// 008e9380: 蓄積時間が正なら pending*時間を accum に（フラグ 0x1800 が無い時）加える。
    /// 時間が正でなければ pending をゼロベクトル（シーム値）に戻す。
    pub fn integrate(&mut self, zero: V4) {
        if self.pending_time > 0.0 {
            let delta = self.pending_time;
            let q = self.pending.mul4(delta);
            if (self.flags & 0x1800) == 0 {
                self.accum = self.accum.add4(&q);
            }
        } else {
            self.pending = zero;
        }
    }
}

/// 008e94c0: 対象球（シーム）がある時、距離から半径を引いて 0 でクランプした値を返す。
pub fn sphere_clearance(pos: V4, sphere: Option<V4>) -> Option<f32> {
    sphere.map(|s| {
        let d = V4::new(pos.x - s.x, pos.y - s.y, pos.z - s.z, 0.0);
        (d.len3() - s.w).max(0.0)
    })
}

/// 008ed050: 値が非ゼロなら value - 位置 z * 係数（係数は未特定のためシーム引数）、
/// そうでなければ 0。
pub fn height_value(value: f32, pos_z: Option<f32>, z_coef: f32) -> f32 {
    match pos_z {
        Some(z) if value != 0.0 => value - z * z_coef,
        _ => 0.0,
    }
}

/// 008ec480: 種別が 6 未満または 8 で部分値（シーム）が閾値を超える、または種別 6 なら真。
pub fn is_active_object(kind: Option<i32>, part_value: f32, threshold: f32, type_is_6: bool) -> bool {
    match kind {
        None => false,
        Some(k) => {
            if (k < 6 || k == 8) && part_value > threshold {
                true
            } else {
                type_is_6
            }
        }
    }
}

/// 008e9900 の生成時デフォルト（ハンドル採番はシーム）。
#[derive(Clone, Debug, PartialEq)]
pub struct ControllerDefaults {
    pub handle_word: i32,
    pub f90: f32,
    pub fa8: f32,
    pub f58: f32,
    pub f54: i32,
    pub flag_b0: i32,
}
/// 008e9900: カウンタを +1 して 0xffff でマスク、0 なら 10 にし、
/// handle_word = (h<<16)|0x1e、その他の既定値を置く。
pub fn controller_defaults(counter: &mut u32) -> ControllerDefaults {
    let mut h = (*counter + 1) & 0xffff;
    *counter = h;
    if h == 0 {
        h = 10;
        *counter = h;
    }
    ControllerDefaults {
        handle_word: ((h << 16) | 0x1e) as i32,
        f90: 1.0,
        fa8: 4.4291787,
        f58: 100.0,
        f54: 4,
        flag_b0: 1,
    }
}

/// 008e9dd0: 状態が無ければ生成（シーム）し、生成した時だけ created を立てる経路の判定。
pub fn lazy_state<T>(state: &mut Option<T>, created: &mut bool, make: impl FnOnce() -> T, register: &mut dyn FnMut(&T)) {
    if state.is_none() {
        *state = Some(make());
        if let Some(s) = state.as_ref() {
            register(s);
        }
        *created = true;
    } else {
        *created = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latch() {
        let mut s = CharState { state: 3, ..Default::default() };
        s.latch_state_11();
        assert_eq!((s.saved_state, s.state), (3, 11));
        s.state = 11;
        s.saved_state = 9;
        s.latch_state_11();
        assert_eq!(s.saved_state, 9);
    }
    #[test]
    fn scaled_state1() {
        let mut s = CharState::default();
        s.set_state1_scaled(7.0);
        assert_eq!(s.state, 1);
        assert!((s.f3cc - 1.0001371).abs() < 1e-5);
    }
    #[test]
    fn accumulate_adds() {
        let mut s = CharState { f388: 1.5, f3d4: 2.5, ..Default::default() };
        s.accumulate();
        assert_eq!(s.f3d4, 4.0);
    }
    #[test]
    fn advance_uses_min_step() {
        let mut o = SpeedOwner { remaining: 0.3, speed: 2.0, ..Default::default() };
        let r = o.advance(10.0, 0.5);
        assert!((r - 10.6).abs() < 1e-6);
        assert!((o.remaining - -0.2).abs() < 1e-6);
        assert!((o.speed - 1.95).abs() < 1e-6);
    }
    #[test]
    fn advance_no_remaining_zeroes_speed() {
        let mut o = SpeedOwner { remaining: 0.0, speed: 3.0, ..Default::default() };
        assert_eq!(o.advance(5.0, 0.1), 5.0);
        assert_eq!(o.speed, 0.0);
    }
    #[test]
    fn record_max_only_when_greater() {
        let mut o = SpeedOwner::default();
        o.record_max_velocity(V4::new(2.0, 0.0, 0.0, 0.0), 1.0);
        assert_eq!(o.max_velocity.x, 2.0);
        o.record_max_velocity(V4::new(1.0, 0.0, 0.0, 0.0), 1.0);
        assert_eq!(o.max_velocity.x, 2.0);
    }
    #[test]
    fn defaults_wrap_to_10() {
        let mut c = 0xffffu32;
        let d = controller_defaults(&mut c);
        assert_eq!(d.handle_word, (10 << 16) | 0x1e);
        assert_eq!(d.f58, 100.0);
    }
    #[test]
    fn clearance_clamps() {
        assert_eq!(sphere_clearance(V4::new(0.0, 0.0, 3.0, 0.0), Some(V4::new(0.0, 0.0, 0.0, 5.0))), Some(0.0));
        assert_eq!(sphere_clearance(V4::new(0.0, 0.0, 13.0, 0.0), Some(V4::new(0.0, 0.0, 0.0, 5.0))), Some(8.0));
    }
    #[test]
    fn active_object_rules() {
        assert!(is_active_object(Some(3), 2.0, 1.0, false));
        assert!(!is_active_object(Some(7), 2.0, 1.0, false));
        assert!(is_active_object(Some(7), 0.0, 1.0, true));
        assert!(!is_active_object(None, 9.0, 1.0, true));
    }
}
