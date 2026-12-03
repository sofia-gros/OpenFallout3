//! 命中判定: 銃器拡散の係数合成と V.A.T.S. 命中率 (原典 `FUN_005830a0`)。
//!
//! V.A.T.S. 命中率は原典のデバッグ文字列が中間量を名指ししており
//! ("bound size / base chance / spread factor / radius / area / target area /
//! range spread / final chance")、合成順序まで確定している。

use crate::damage::arm_usability;
use crate::rng::CombatRng;
use crate::settings::CombatSettings;
use crate::state::{av, ActorValues, WeaponAttack};

/// 射撃姿勢 (拡散係数の入力)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Posture {
    pub iron_sights: bool,
    pub crouched: bool,
    pub walking: bool,
    pub running: bool,
    /// 移動ドリフト量 (0.0..=1.0)。係数ペアは確定しているが適用形が
    /// 未確定のため現状は未適用 (seam S-spread-assembly)
    pub drift: f32,
}

/// 拡散のスキル係数: `fGunSpreadSkillBase + fGunSpreadSkillMult * skill`。
pub fn spread_skill_factor(skill: f32, s: &CombatSettings) -> f32 {
    s.get("fGunSpreadSkillBase") + s.get("fGunSpreadSkillMult") * skill
}

/// 拡散の腕係数: プレイヤー用と NPC 用で GMST ペアが異なる。
pub fn spread_arm_factor(usability: f32, is_npc: bool, s: &CombatSettings) -> f32 {
    if is_npc {
        s.get("fGunSpreadNPCArmBase") + s.get("fGunSpreadNPCArmMult") * usability
    } else {
        s.get("fGunSpreadArmBase") + s.get("fGunSpreadArmMult") * usability
    }
}

/// 頭部ペナルティ: 知覚コンディションが 0 (使用不能) のとき 1、健全なら 0。
/// `fGunSpreadHeadBase + fGunSpreadHeadMult * (AV[25] > 0)`。
pub fn head_penalty(actor: &dyn ActorValues, s: &CombatSettings) -> f32 {
    let healthy = if actor.av(av::PERCEPTION_CONDITION) > 0.0 {
        1.0
    } else {
        0.0
    };
    s.get("fGunSpreadHeadBase") + s.get("fGunSpreadHeadMult") * healthy
}

/// 姿勢係数: 適用される (Base + Mult * flag) ペアの積。
pub fn posture_factor(p: &Posture, s: &CombatSettings) -> f32 {
    let mut f = 1.0;
    if p.iron_sights {
        f *= s.get("fGunSpreadIronSightsBase") + s.get("fGunSpreadIronSightsMult");
    }
    if p.crouched {
        f *= s.get("fGunSpreadCrouchBase") + s.get("fGunSpreadCrouchMult");
    }
    if p.walking {
        f *= s.get("fGunSpreadWalkBase") + s.get("fGunSpreadWalkMult");
    }
    if p.running {
        f *= s.get("fGunSpreadRunBase") + s.get("fGunSpreadRunMult");
    }
    f
}

/// 銃器拡散 (度) の組み立て (seam S-spread-assembly: 係数は原典確定、
/// 最終合成はモデル)。
///
/// ```text
/// base   = min + (max - min) * (skill_f / fGunSpreadSkillBase)
/// spread = base * arm_f * posture_f + head_penalty   (>= 0 にクランプ)
/// ```
pub fn gun_spread_deg(
    weapon: &WeaponAttack,
    attacker: &dyn ActorValues,
    posture: &Posture,
    is_npc: bool,
    s: &CombatSettings,
) -> f32 {
    let skill = attacker.av(weapon.skill_av);
    let skill_f = spread_skill_factor(skill, s);
    let base_skill = s.get("fGunSpreadSkillBase");
    let t = if base_skill != 0.0 {
        (skill_f / base_skill).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let base = weapon.min_spread + (weapon.max_spread - weapon.min_spread) * t;
    let arm = spread_arm_factor(arm_usability(weapon.weapon_type, attacker), is_npc, s);
    let spread = base * arm * posture_factor(posture, s) + head_penalty(attacker, s);
    spread.max(0.0)
}

/// 拡散角と距離から、目標位置での拡散円の半径を求める。
pub fn cone_radius(spread_deg: f32, distance: f32) -> f32 {
    (spread_deg * std::f32::consts::PI / 180.0).tan() * distance
}

/// V.A.T.S. 命中率の入力 (原典 `FUN_005830a0` の引数に対応)。
#[derive(Clone, Copy, Debug)]
pub struct VatsChanceInput {
    /// DNAM アニメーション種別
    pub weapon_type: u8,
    /// 狙う部位の基礎命中率 (%)。None は破壊可能オブジェクト扱い (基礎 1.0)
    pub part_to_hit: Option<u8>,
    /// 目標までの距離 (ゲームユニット)
    pub distance: f32,
    /// 目標のバウンドサイズ (原典の "bound size")
    pub target_bound_size: f32,
    /// 呼び出し側が供給する拡散由来の命中確率 0..1 (原典の param_9)
    pub spread_hit_prob: f32,
    /// 目標位置での拡散円半径 (seam S-vats-input)
    pub spread_radius: f32,
    /// 攻撃者の武器スキル値
    pub attacker_skill: f32,
    /// 腕の使用可否 (0 / 0.5 / 1)
    pub arm_usability: f32,
    /// ステルス補正の対象か (原典は攻撃者・目標双方のステルス状態を見る)
    pub stealth_flag: bool,
    /// 手榴弾ターゲット扱いか (目標面積に乱数係数が掛かる)
    pub grenade_target: bool,
    /// 武器発射体の爆発半径 (0 でなし)。距離がこれを超えると命中率 0
    pub explosion_radius: f32,
    /// 投擲射程の基礎 (DNAM @44 の候補 — seam S-vats-input)
    pub thrown_range_base: f32,
}

/// V.A.T.S. 命中率 (0..1)。原典 `FUN_005830a0` の再現。
pub fn vats_hit_chance(input: &VatsChanceInput, s: &CombatSettings, rng: &mut dyn CombatRng) -> f32 {
    let destructible = input.part_to_hit.is_none();
    // 近接・素手: 射程内なら 100%
    if input.weapon_type < 3 {
        if input.distance > s.get("fVATSMeleeMaxDistance") {
            return finish(0.0, input, s);
        }
        return finish(100.0, input, s);
    }
    // 爆発発射体: 爆発半径外は 0
    if input.explosion_radius != 0.0 && input.distance > input.explosion_radius {
        return 0.0;
    }
    let chance_pct = if matches!(input.weapon_type, 10 | 11) {
        thrown_chance(input, s)
    } else {
        let c = gun_chance(input, s, rng);
        if destructible && c != 0.0 {
            // 破壊可能ターゲット経路では基礎が割合 (1.0) 基準のため 100 倍される
            let c = c * 100.0;
            if c > 0.0 && c < 1.0 {
                1.0
            } else {
                c
            }
        } else {
            c
        }
    };
    finish(chance_pct, input, s)
}

/// 投擲経路 (種別 10/11)。
fn thrown_chance(input: &VatsChanceInput, s: &CombatSettings) -> f32 {
    let max_range = input.thrown_range_base * s.get("fVATSThrownWeaponRangeMult");
    if max_range < input.distance {
        return 0.0;
    }
    let mod_max = input.thrown_range_base * s.get("fVATSGrenadeRangeMult");
    let range_min = s.get("fVATSGrenadeRangeMin");
    let gap = mod_max - range_min;
    let range_odds = if gap != 0.0 {
        1.0 - ((input.distance - range_min) / gap).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let arm = s.get("fVATSMeleeArmConditionBase")
        + s.get("fVATSMeleeArmConditionMult") * input.arm_usability;
    let skill_calc = arm
        * ((1.0 - s.get("fVATSSkillFactor"))
            + input.attacker_skill * s.get("fVATSGrenadeSkillFactor") / 100.0);
    s.get("fVATSGrenadeChanceMult") * (range_odds + skill_calc) * 100.0
}

/// 銃器経路 (種別 3..9)。
fn gun_chance(input: &VatsChanceInput, s: &CombatSettings, rng: &mut dyn CombatRng) -> f32 {
    let base_chance = input.part_to_hit.map(|v| v as f32).unwrap_or(1.0);
    // 拡散ブレンド: min(fVATSScreenPercentFactor, 1) で param_9 を 1 へ寄せる
    let m = s.get("fVATSScreenPercentFactor").min(1.0);
    let blend = m * input.spread_hit_prob + (1.0 - m);
    // 距離スケーリング (seam S-vats-input: FUN_00c046e0 は未同定、
    // fVATSDistanceFactor を充てる)
    let scaled_distance = input.distance * s.get("fVATSDistanceFactor");
    let target_area = if input.part_to_hit.is_none() {
        s.get("fVATSGrenadeTargetArea")
    } else {
        let bound = input.target_bound_size;
        let mut area = (bound / 3.0) * bound;
        if scaled_distance * 2.0 < bound {
            area *= (scaled_distance * 2.0) / bound;
        }
        if input.grenade_target {
            area *= rng.next_f32();
        }
        area
    };
    let range_spread = if input.spread_radius > 0.0 {
        (target_area / (input.spread_radius * std::f32::consts::PI))
            .min(s.get("fVATSRangeSpreadMax"))
    } else {
        s.get("fVATSRangeSpreadMax")
    };
    base_chance * s.get("fVATSHitChanceMult") * blend * range_spread
}

/// 共通尾部: ステルス倍率 → 上限 → 割合化。
fn finish(chance_pct: f32, input: &VatsChanceInput, s: &CombatSettings) -> f32 {
    let mut c = chance_pct;
    if input.stealth_flag {
        c *= s.get("fVATSStealthMult");
    }
    c.min(s.get("fVATSMaxChance")) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;
    use crate::state::AvSet;

    fn esm_settings() -> CombatSettings {
        let mut s = CombatSettings::with_static_defaults();
        for (k, v) in [
            ("fGunSpreadSkillBase", 0.5),
            ("fGunSpreadSkillMult", -0.005),
            ("fGunSpreadArmBase", 0.5),
            ("fGunSpreadArmMult", -0.5),
            ("fGunSpreadCrouchMult", -0.4),
            ("fGunSpreadRunMult", 0.0),
            ("fVATSRangeSpreadMax", 3.0),
            ("fVATSGrenadeTargetArea", 1640.0),
        ] {
            s.set(k, v);
        }
        s
    }

    fn base_input() -> VatsChanceInput {
        VatsChanceInput {
            weapon_type: 3,
            part_to_hit: Some(75),
            distance: 1000.0,
            target_bound_size: 120.0,
            spread_hit_prob: 0.8,
            spread_radius: 30.0,
            attacker_skill: 50.0,
            arm_usability: 1.0,
            stealth_flag: false,
            grenade_target: false,
            explosion_radius: 0.0,
            thrown_range_base: 500.0,
        }
    }

    #[test]
    fn melee_in_range_is_certain() {
        let s = esm_settings();
        let mut rng = ScriptedRng::new(vec![0.5]);
        let mut i = base_input();
        i.weapon_type = 1;
        i.distance = 100.0;
        assert_eq!(vats_hit_chance(&i, &s, &mut rng), 0.95); // 100% -> 上限 95%
        i.distance = 400.0; // fVATSMeleeMaxDistance = 300 を超過
        assert_eq!(vats_hit_chance(&i, &s, &mut rng), 0.0);
    }

    #[test]
    fn thrown_chance_falls_with_distance() {
        let s = esm_settings();
        let mut rng = ScriptedRng::new(vec![0.5]);
        let mut i = base_input();
        i.weapon_type = 10;
        i.distance = 128.0; // range_min: odds = 1
        let near = vats_hit_chance(&i, &s, &mut rng);
        i.distance = 900.0; // mod_max = 1000, gap = 872 -> odds 小
        let far = vats_hit_chance(&i, &s, &mut rng);
        assert!(near > far, "near {near} far {far}");
        i.distance = 1100.0; // 2.0 倍射程 (1000) を超過
        assert_eq!(vats_hit_chance(&i, &s, &mut rng), 0.0);
    }

    #[test]
    fn gun_chance_capped_and_positive() {
        let s = esm_settings();
        let mut rng = ScriptedRng::new(vec![0.5]);
        let i = base_input();
        let c = vats_hit_chance(&i, &s, &mut rng);
        assert!(c > 0.0 && c <= 0.95, "got {c}");
    }

    #[test]
    fn spread_skill_factor_endpoints() {
        let s = esm_settings();
        assert_eq!(spread_skill_factor(0.0, &s), 0.5);
        assert!((spread_skill_factor(100.0, &s) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn head_penalty_only_when_crippled() {
        let s = esm_settings();
        let healthy = AvSet::new().set(av::PERCEPTION_CONDITION, 80.0);
        assert_eq!(head_penalty(&healthy, &s), 0.0);
        let crippled = AvSet::new().set(av::PERCEPTION_CONDITION, 0.0);
        assert_eq!(head_penalty(&crippled, &s), 1.0);
    }
}
