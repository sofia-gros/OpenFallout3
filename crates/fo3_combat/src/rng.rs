//! 戦闘解決用の乱数インターフェース。
//!
//! 原典は大域 RNG が返す一様乱数を各所で引く。
//! 差分テストのため、決定論的な実装を差し替え可能にする。

/// [0,1) の一様乱数を供給する。
pub trait CombatRng {
    fn next_f32(&mut self) -> f32;
}

/// 状態ワード数 (ねじり生成の周期)。
const STATE_WORDS: usize = 624;
/// ねじり生成で参照する先行ワードとの距離。
const TWIST_DISTANCE: usize = 397;
/// 種まきの線形合同乗数。原典は標準 MT19937 の種まき定数を使わない。
const SEED_MULTIPLIER: u32 = 69069;
/// ねじり行列テーブル (下位ビット 0 / 1 で選択)。
const TWIST_MATRIX: [u32; 2] = [0, 0x9908b0df];

/// ミリ秒ティックの現在値 (原典の GetTickCount に相当する再種まき源)。
fn tick_count_ms() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(0)
}

/// 原典の大域 RNG (テスト・リプレイ用)。
///
/// 624 ワードの状態を持ち、種まきは state[i] = state[i-1] * 69069 の
/// 線形合同列、生成は tempering を行わない素のねじり生成で、生の状態
/// ワードをそのまま返す。標準 MT19937 とは種まきも出力も異なる。
/// コンストラクタは index を 625 に置き、最初の引きでティックカウント
/// から再種まきする (遅延種まき)。[0,1) への写像は原典のスケール
/// (生ワード x 2^-32) に従う。
#[derive(Clone, Debug)]
pub struct GlobalRng {
    // 原典オブジェクト先頭の 2 ワード。コンストラクタが 1 / 0 を書く。
    #[allow(dead_code)]
    header_word_0: u32,
    #[allow(dead_code)]
    header_word_4: u32,
    state: [u32; STATE_WORDS],
    index: usize,
}

impl Default for GlobalRng {
    fn default() -> Self {
        Self::new()
    }
}

impl GlobalRng {
    /// 原典コンストラクタ相当: 先頭ワード 1 / 0、index = 625
    /// (初回の引きで遅延種まきが走る)。
    pub fn new() -> Self {
        Self {
            header_word_0: 1,
            header_word_4: 0,
            state: [0; STATE_WORDS],
            index: STATE_WORDS + 1,
        }
    }

    /// 原典の種まきそのもの: state[0] = seed、以後は前ワードに
    /// 69069 を掛けた線形合同列で埋める。index は 624 に残る
    /// (最初の引きでは再種まきせず、すぐねじり生成に入る)。
    pub fn seed(&mut self, seed: u32) {
        self.state[0] = seed;
        let mut index = 1;
        while index < STATE_WORDS {
            self.state[index] = self.state[index - 1].wrapping_mul(SEED_MULTIPLIER);
            index += 1;
        }
        self.index = index;
    }

    /// 明示した種で初期化した生成器。
    pub fn seeded(seed: u32) -> Self {
        let mut rng = Self::new();
        rng.seed(seed);
        rng
    }

    /// 次の生ワードを返す (範囲なしの引き)。
    fn next_word(&mut self) -> u32 {
        if self.index >= STATE_WORDS {
            if self.index == STATE_WORDS + 1 {
                self.seed(tick_count_ms());
            }
            // ねじり生成 (tempering なし)。
            let mut k = 0;
            while k < STATE_WORDS - TWIST_DISTANCE {
                let value = (self.state[k] & 0x8000_0000) | (self.state[k + 1] & 0x7fff_ffff);
                self.state[k] = self.state[k + TWIST_DISTANCE]
                    ^ (value >> 1)
                    ^ TWIST_MATRIX[(value & 1) as usize];
                k += 1;
            }
            while k < STATE_WORDS - 1 {
                let value = (self.state[k] & 0x8000_0000) | (self.state[k + 1] & 0x7fff_ffff);
                self.state[k] = self.state[k - (STATE_WORDS - TWIST_DISTANCE)]
                    ^ (value >> 1)
                    ^ TWIST_MATRIX[(value & 1) as usize];
                k += 1;
            }
            let value = (self.state[STATE_WORDS - 1] & 0x8000_0000) | (self.state[0] & 0x7fff_ffff);
            self.state[STATE_WORDS - 1] = self.state[TWIST_DISTANCE - 1]
                ^ (value >> 1)
                ^ TWIST_MATRIX[(value & 1) as usize];
            self.index = 0;
        }
        let result = self.state[self.index];
        self.index += 1;
        result
    }
}

impl CombatRng for GlobalRng {
    fn next_f32(&mut self) -> f32 {
        self.next_word() as f32 * 2.3283064365386963e-10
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
    fn global_rng_is_deterministic_and_in_range() {
        let mut a = GlobalRng::seeded(42);
        let mut b = GlobalRng::seeded(42);
        for _ in 0..1000 {
            let (x, y) = (a.next_f32(), b.next_f32());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn raw_words_match_original_sequence() {
        // 種 1 で種まき直後の生ワード列 (原典の生成手順どおり)。
        let mut r = GlobalRng::seeded(1);
        assert_eq!(r.next_word(), 0xff70_9c84);
        assert_eq!(r.next_word(), 0x4d2d_d992);
        assert_eq!(r.next_word(), 0xee89_1f70);
    }

    #[test]
    fn scripted_cycles() {
        let mut r = ScriptedRng::new(vec![0.25, 0.75]);
        assert_eq!(r.next_f32(), 0.25);
        assert_eq!(r.next_f32(), 0.75);
        assert_eq!(r.next_f32(), 0.25);
    }
}
