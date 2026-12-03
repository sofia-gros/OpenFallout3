//! 戦闘スタイル (CSTY) の意思決定入力。
//!
//! AI の行動決定そのものは Phase 8 の担当。本モジュールは CSTY レコードの
//! データを「決定に使う確率・倍率」として取り出す面を提供する。
//! バイト列と行動名の対応はレイアウト水準 (seam S-csty-semantics)。

use fo3_esm::CombatStyleData;

use crate::rng::CombatRng;

/// CSTY から取り出した決定プロファイル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombatStyleProfile {
    /// CSTD 先頭の確率バイト群 (百分率)。実測の既定スタイル: [75, 50, 0, 0]
    pub chance_bytes_a: [u8; 4],
    /// 攻撃倍率の (min, max) ペア x4。実測: (0.5,1.5), (0.5,1.0), (0.25,0.75), (0.5,1.5)
    pub attack_mult_pairs: [(f32, f32); 4],
    /// 第 2 の確率バイト群。実測: [30, 40, 0, 0]
    pub chance_bytes_b: [u8; 4],
    /// 距離群 A (実測: [5, 5, 5])
    pub ranges_a: [f32; 3],
    /// 第 3 の確率バイト群。実測: [20, 20, 20, 20]
    pub chance_bytes_c: [u8; 4],
    /// 距離群 C (実測: [0.5, 1.5])
    pub ranges_c: [f32; 2],
    /// 末尾の行動距離上限候補 (実測の既定スタイルで 6400)
    pub slot_84: u32,
}

impl From<&CombatStyleData> for CombatStyleProfile {
    fn from(d: &CombatStyleData) -> Self {
        Self {
            chance_bytes_a: d.chance_bytes_a,
            attack_mult_pairs: [
                (d.attack_mults[0], d.attack_mults[1]),
                (d.attack_mults[2], d.attack_mults[3]),
                (d.attack_mults[4], d.attack_mults[5]),
                (d.attack_mults[6], d.attack_mults[7]),
            ],
            chance_bytes_b: d.chance_bytes_b,
            ranges_a: d.ranges_a,
            chance_bytes_c: d.chance_bytes_c,
            ranges_c: d.ranges_c,
            slot_84: d.slot_84,
        }
    }
}

/// 百分率バイトに対する確率判定。
pub fn chance_roll(percent: u8, rng: &mut dyn CombatRng) -> bool {
    rng.next_f32() * 100.0 < percent as f32
}

/// (min, max) ペアから一様に倍率を引く。
pub fn mult_in_range(pair: (f32, f32), rng: &mut dyn CombatRng) -> f32 {
    pair.0 + (pair.1 - pair.0) * rng.next_f32()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;

    #[test]
    fn chance_roll_bounds() {
        let mut rng = ScriptedRng::new(vec![0.5]);
        assert!(chance_roll(75, &mut rng));
        assert!(!chance_roll(50, &mut rng));
        assert!(!chance_roll(0, &mut rng));
        assert!(chance_roll(100, &mut rng));
    }

    #[test]
    fn mult_in_range_midpoint() {
        let mut rng = ScriptedRng::new(vec![0.5]);
        assert_eq!(mult_in_range((0.5, 1.5), &mut rng), 1.0);
    }
}
