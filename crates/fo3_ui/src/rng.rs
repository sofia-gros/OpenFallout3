//! UI モデル用の乱数インタフェース。
//!
//! 原典はティックカウントで種をまく大域 RNG を使う。ここではモデルが
//! 乱数を必要とする箇所を trait 越しにし、テストでは決定論的な実装を
//! 差し込めるようにする。

/// UI モデルの乱数源。
pub trait UiRng {
    /// 次の u32 を返す。
    fn next_u32(&mut self) -> u32;
    /// [0, 1) の一様乱数。原典のスケール (rand_u32 x 2^-32) と同じ。
    fn next_unit(&mut self) -> f32 {
        self.next_u32() as f32 * 2.3283064365386963e-10
    }
    /// [0, n) の一様整数。原典の大域 RNG の範囲規則そのもの:
    /// n == 0 なら引かずに 0、n == u32::MAX または 0x7fff なら
    /// 生のワードとの AND、それ以外は剰余。
    fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        let result = self.next_u32();
        if n == u32::MAX || n == 0x7fff {
            result & n
        } else {
            result % n
        }
    }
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

/// 原典の大域 RNG (実行時用)。
///
/// 624 ワードの状態を持ち、種まきは state[i] = state[i-1] * 69069 の
/// 線形合同列、生成は tempering を行わない素のねじり生成で、生の状態
/// ワードをそのまま返す。標準 MT19937 とは種まきも出力も異なる。
/// コンストラクタは index を 625 に置き、最初の引きでティックカウント
/// から再種まきする (遅延種まき)。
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

    /// 与えたティック値で種まきした生成器 (原典の遅延種まきで
    /// ティックカウントが果たす役割を、決定論的に差し替えたもの)。
    pub fn from_tick_count(tick_ms: u32) -> Self {
        Self::seeded(tick_ms)
    }

    /// 原典の引きそのもの: 範囲規則まで含む 1 ワードの引き。
    fn bounded_draw(&mut self, maximum: u32) -> u32 {
        if maximum == 0 {
            return 0;
        }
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
        if maximum == u32::MAX || maximum == 0x7fff {
            result & maximum
        } else {
            result % maximum
        }
    }
}

impl UiRng for GlobalRng {
    fn next_u32(&mut self) -> u32 {
        self.bounded_draw(u32::MAX)
    }

    fn below(&mut self, n: u32) -> u32 {
        self.bounded_draw(n)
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
    fn seed_fill_is_linear_congruential() {
        let r = GlobalRng::seeded(1);
        assert_eq!(r.state[0], 1);
        assert_eq!(r.state[1], 0x10dcd);
        assert_eq!(r.state[2], 0x1c58_7629);
        assert_eq!(r.state[3], 0xa6ff_b3d5);
        // 種まき直後の index は 624 (ねじり生成待ち)。
        assert_eq!(r.index, 624);
    }

    #[test]
    fn raw_draws_match_original_sequence() {
        // 種 1 で種まき直後の生ワード列 (原典の生成手順どおり)。
        let mut r = GlobalRng::seeded(1);
        let expected = [
            0xff70_9c84, 0x4d2d_d992, 0xee89_1f70, 0xae5f_6fd6, 0x2f73_f25c, 0x6679_d12a,
            0x1da9_6d18, 0x2bbe_a71e,
        ];
        for want in expected {
            assert_eq!(r.next_u32(), want);
        }
    }

    #[test]
    fn below_applies_original_bound_rules() {
        let mut r = GlobalRng::seeded(42);
        assert_eq!(r.below(100), 75);
        assert_eq!(r.below(100), 7);
        // 0x7fff は剰余ではなく AND で範囲を付ける。
        let mut r = GlobalRng::seeded(42);
        assert_eq!(r.below(0x7fff), 0x22d3);
        // 0 は引かずに 0 を返し、状態を消費しない。
        let mut r = GlobalRng::seeded(42);
        assert_eq!(r.below(0), 0);
        assert_eq!(r.index, 624);
        assert_eq!(r.below(100), 75);
    }

    #[test]
    fn global_rng_is_deterministic() {
        let mut a = GlobalRng::seeded(42);
        let mut b = GlobalRng::seeded(42);
        for _ in 0..1300 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }
}
