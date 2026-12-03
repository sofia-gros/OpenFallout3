//! 戦闘解決用の乱数インターフェース。
//!
//! 原典は `FUN_00401eb0` が返す [0,1) の一様乱数を各所で引く。
//! 差分テストのため、決定論的な実装を差し替え可能にする。

/// [0,1) の一様乱数を供給する。
pub trait CombatRng {
    fn next_f32(&mut self) -> f32;
}

/// xorshift64* による決定論的 RNG (テスト・リプレイ用)。
#[derive(Clone, Debug)]
pub struct XorShiftRng {
    state: u64,
}

impl XorShiftRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }
}

impl CombatRng for XorShiftRng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        // 上位 24 ビットを [0,1) に写す
        ((v >> 40) as f32) / 16_777_216.0
    }
}

/// 固定列を繰り返す RNG (差分テストの期待値計算用)。
#[derive(Clone, Debug)]
pub struct ScriptedRng {
    values: Vec<f32>,
    index: usize,
}

impl ScriptedRng {
    pub fn new(values: Vec<f32>) -> Self {
        Self { values, index: 0 }
    }
}

impl CombatRng for ScriptedRng {
    fn next_f32(&mut self) -> f32 {
        if self.values.is_empty() {
            return 0.0;
        }
        let v = self.values[self.index % self.values.len()];
        self.index += 1;
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xorshift_is_deterministic_and_in_range() {
        let mut a = XorShiftRng::new(42);
        let mut b = XorShiftRng::new(42);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn scripted_cycles() {
        let mut r = ScriptedRng::new(vec![0.25, 0.75]);
        assert_eq!(r.next_f32(), 0.25);
        assert_eq!(r.next_f32(), 0.75);
        assert_eq!(r.next_f32(), 0.25);
    }
}
