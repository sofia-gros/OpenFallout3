//! UI モデル用の乱数インタフェース。
//!
//! 原典は GetTickCount で種をまく大域 RNG (`FUN_0044a2d0` / `FUN_0086c4b0` 系)
//! を使う。ここではモデルが乱数を必要とする箇所を trait 越しにし、
//! テストでは決定論的な実装を差し込めるようにする。

/// UI モデルの乱数源。
pub trait UiRng {
    /// 次の u32 を返す。
    fn next_u32(&mut self) -> u32;
    /// [0, 1) の一様乱数。原典のスケール (rand_u32 x 2^-32、`_DAT_00dbb288`) と同じ。
    fn next_unit(&mut self) -> f32 {
        self.next_u32() as f32 * 2.3283064365386963e-10
    }
    /// [0, n) の一様整数 (原典 `FUN_0086c4b0(n)` 相当)。
    fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        self.next_u32() % n
    }
}

/// xorshift64* ベースの決定的 RNG (実行時用)。
#[derive(Clone, Debug)]
pub struct XorShiftRng {
    state: u64,
}

impl XorShiftRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    /// 原典が GetTickCount で種をまくのに倣った種生成。
    pub fn from_tick_count(tick_ms: u32) -> Self {
        Self::new((tick_ms as u64) << 32 | 0x2545F491)
    }
}

impl UiRng for XorShiftRng {
    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        ((x.wrapping_mul(0x2545F4914F6CDD1D)) >> 32) as u32
    }
}

/// テスト用: 予め用意した u32 列を順に返す RNG。尽きたら 0 を返す。
#[derive(Clone, Debug, Default)]
pub struct ScriptedRng {
    values: std::collections::VecDeque<u32>,
}

impl ScriptedRng {
    pub fn new(values: &[u32]) -> Self {
        Self {
            values: values.iter().copied().collect(),
        }
    }
}

impl UiRng for ScriptedRng {
    fn next_u32(&mut self) -> u32 {
        self.values.pop_front().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_scale_matches_original() {
        let mut r = ScriptedRng::new(&[0xFFFFFFFF]);
        assert!((r.next_unit() - 0.99999994).abs() < 1e-6);
        let mut r = ScriptedRng::new(&[0]);
        assert_eq!(r.next_unit(), 0.0);
    }

    #[test]
    fn xorshift_is_deterministic() {
        let mut a = XorShiftRng::new(42);
        let mut b = XorShiftRng::new(42);
        for _ in 0..16 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }
}
