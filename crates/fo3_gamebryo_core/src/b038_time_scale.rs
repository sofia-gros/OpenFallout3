//! B038 下書き: 時間スケールとタイマーの計算トレース移植。
//!
//! グローバルな現在値／目標値／変化率を持ち、現在値を目標値へ寄せる進行、
//! スケール設定（即時適用の有無と、対象スケール値の再基準化）、固定ステップ
//! 対応のタイマー更新（下限でのスリープ呼出はシーム）を扱う。

/// 時間スケールのグローバル状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeScaleState {
    /// 現在値。
    pub current: f32,
    /// 目標値。
    pub target: f32,
    /// 1 回の進行での変化率。
    pub rate: f32,
}

impl TimeScaleState {
    /// 現在値を目標値へ 1 段寄せる。下回れば増やし、上回れば減らし、
    /// 行き過ぎたら目標値にクランプする。等しい場合は何もしない。
    pub fn advance(&mut self) {
        if self.current < self.target {
            self.current = (1.0 + self.rate) * self.current;
            if self.current > self.target {
                self.current = self.target;
            }
        } else if self.current > self.target {
            self.current = (1.0 - self.rate) * self.current;
            if self.current < self.target {
                self.current = self.target;
            }
        }
    }

    /// スケールを設定する。グローバル使用時は即時適用のみで再基準化しない。
    /// 非グローバル時は、現在値と異なる場合だけ対象スケール値を
    /// 現在値で割り、新しい値で掛け直してから現在値を差し替える。
    pub fn set_scale(&mut self, mult: f32, now: bool, use_global: bool, scaled_value: &mut f32) {
        if use_global {
            self.target = mult;
            if now {
                self.current = self.target;
            }
        } else {
            self.target = mult;
            if mult == self.current {
                return;
            }
            *scaled_value /= self.current;
            self.current = mult;
            *scaled_value *= self.current;
        }
    }
}

/// 初期化される小オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimedObject {
    /// 浮動小数フィールド群（初期値 0）。
    pub a4: f32,
    /// 浮動小数フィールド。
    pub a8: f32,
    /// 整数フィールド。
    pub a0: i32,
    /// 浮動小数フィールド。
    pub ac: f32,
    /// 整数フィールド。
    pub a10: i32,
    /// 引数で与えられる整数フィールド。
    pub a14: i32,
    /// バイトフィールド。
    pub a19: u8,
    /// バイトフィールド。
    pub a18: u8,
}

impl TimedObject {
    /// 全フィールドを 0 にし、a14 にだけ引数を入れる。
    pub fn new(param: i32) -> Self {
        TimedObject {
            a4: 0.0,
            a8: 0.0,
            a0: 0,
            ac: 0.0,
            a10: 0,
            a14: param,
            a19: 0,
            a18: 0,
        }
    }
}

/// 固定ステップ対応タイマー。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepTimer {
    /// 一時停止オフセット。
    pub pause_offset: u32,
    /// 一時停止中か。
    pub paused: bool,
    /// 固定ステップ（0 は可変ステップ）。
    pub fixed_step: f32,
    /// 固定ステップの端数蓄積。
    pub accum: f32,
    /// 前回時刻。
    pub last_time: u32,
    /// スケール済みデルタ。
    pub scaled_value: f32,
    /// デルタが 0 だったか。
    pub zero_delta: bool,
}

impl StepTimer {
    /// 現在時刻でタイマーを進める。スリープはシーム経由。
    /// 戻り値として更新後のスケール済みデルタを持つ。
    pub fn update(&mut self, current_time: u32, global_current: f32, sleep: &mut dyn FnMut(u32)) {
        let mut adjusted = current_time.wrapping_sub(self.pause_offset);
        if self.paused {
            self.scaled_value = 0.0;
            return;
        }
        if self.fixed_step != 0.0 {
            let total = self.accum + self.fixed_step;
            let whole = total as u32;
            self.accum = total - whole as f32;
            adjusted = self.last_time.wrapping_add(whole);
            self.scaled_value = self.fixed_step * 0.0010000000474974513;
        } else {
            let mut diff = adjusted.wrapping_sub(self.last_time);
            if diff == 0 {
                diff = 1;
                self.zero_delta = true;
            } else {
                self.zero_delta = false;
            }
            if diff > 0xa6 {
                diff = 0xa6;
            } else if diff < 0xa {
                sleep(0xa - diff);
                diff = 0xa;
            }
            self.scaled_value = diff as f32 * 0.0010000000474974513;
        }
        self.last_time = adjusted;
        self.scaled_value *= global_current;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_clamps_to_target() {
        let mut s = TimeScaleState { current: 0.9, target: 1.0, rate: 0.5 };
        s.advance();
        assert_eq!(s.current, 1.0);
        let mut s2 = TimeScaleState { current: 2.0, target: 1.0, rate: 0.75 };
        s2.advance();
        assert_eq!(s2.current, 1.0);
    }

    #[test]
    fn set_scale_rebases_scaled_value() {
        let mut s = TimeScaleState { current: 2.0, target: 0.0, rate: 0.0 };
        let mut v = 8.0f32;
        s.set_scale(4.0, false, false, &mut v);
        assert_eq!(v, 16.0);
        assert_eq!(s.current, 4.0);
        // 同値設定では早期リターンし、値は変わらない。
        s.set_scale(4.0, false, false, &mut v);
        assert_eq!(v, 16.0);
    }

    #[test]
    fn timer_min_delta_sleeps() {
        let mut t = StepTimer {
            pause_offset: 0,
            paused: false,
            fixed_step: 0.0,
            accum: 0.0,
            last_time: 100,
            scaled_value: 0.0,
            zero_delta: false,
        };
        let mut slept = 0u32;
        t.update(105, 1.0, &mut |ms| slept = ms);
        assert_eq!(slept, 5);
        assert_eq!(t.scaled_value, 10.0 * 0.0010000000474974513);
        assert_eq!(t.last_time, 105);
    }

    #[test]
    fn timer_paused_zeroes() {
        let mut t = StepTimer {
            pause_offset: 0,
            paused: true,
            fixed_step: 0.0,
            accum: 0.0,
            last_time: 0,
            scaled_value: 9.0,
            zero_delta: false,
        };
        t.update(500, 1.0, &mut |_| panic!("sleep must not be called"));
        assert_eq!(t.scaled_value, 0.0);
    }
}
