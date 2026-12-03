//! ダメージ計算。原典 `FUN_00583a40` (紙面ダメージ) と
//! `FUN_00583cb0` (期待ダメージ評価) の合成を再現する。
//! 係数は全て `factor = Base + Mult * x` の形で、GMST 名は
//! [`CombatSettings`] のキーをそのまま使う。

use crate::rng::CombatRng;
use crate::settings::CombatSettings;
use crate::state::{av, ActorValues, BodyPartTarget, WeaponAttack};

/// 腕の使用可否 (原典 `FUN_00582b90`)。
///
/// 種別 {0,2,5,6,7,8,9} は両腕: ((左>0)+(右>0)) * 0.5。
/// それ以外は右腕のみ: (右>0) なら 1、否なら 0。
/// コンディション AV は 0 で使用不能、>0 で使用可という二値で扱われる。
pub fn arm_usability(weapon_type: u8, actor: &dyn ActorValues) -> f32 {
    let right = actor.av(av::RIGHT_ATTACK_CONDITION) > 0.0;
    match weapon_type {
        0 | 2 | 5 | 6 | 7 | 8 | 9 => {
            let left = actor.av(av::LEFT_ATTACK_CONDITION) > 0.0;
            (left as u32 + right as u32) as f32 * 0.5
        }
        _ => {
            if right {
                1.0
            } else {
                0.0
            }
        }
    }
}

/// スキル係数 (両評価関数で共通の核):
/// `fDamageSkillBase + fDamageSkillMult * (skill / 100)`。
pub fn skill_factor(skill: f32, s: &CombatSettings) -> f32 {
    s.get("fDamageSkillBase") + s.get("fDamageSkillMult") * (skill / 100.0)
}

/// コンディション係数 (原典 `FUN_00583a40` の分岐)。
///
/// - 近接 (1,2): `fDamageMeleeWeapCondBase + Mult * cond`
/// - 投擲 (10,11): 1.0
/// - 素手武器 (0): 拳フォームは 1.0、それ以外は `rng2 + rng1 * cond`
/// - 銃器: `fDamageGunWeapCondBase + Mult * cond`
pub fn condition_factor(
    weapon_type: u8,
    condition: f32,
    is_fists_form: bool,
    s: &CombatSettings,
    rng: &mut dyn CombatRng,
) -> f32 {
    match weapon_type {
        1 | 2 => s.get("fDamageMeleeWeapCondBase") + s.get("fDamageMeleeWeapCondMult") * condition,
        10 | 11 => 1.0,
        0 | 0xff => {
            if is_fists_form {
                1.0
            } else {
                let r1 = rng.next_f32();
                let r2 = rng.next_f32();
                r2 + r1 * condition
            }
        }
        _ => s.get("fDamageGunWeapCondBase") + s.get("fDamageGunWeapCondMult") * condition,
    }
}

/// 弾薬ボーナス (原典 `FUN_005838a0`):
/// `(fDamageGunWeapCondBase + Mult * cond) * ammo_field`。
/// 武器種別によらず銃器ペアを使うのが原典の実挙動。
pub fn ammo_bonus(condition: f32, ammo_field: f32, s: &CombatSettings) -> f32 {
    (s.get("fDamageGunWeapCondBase") + s.get("fDamageGunWeapCondMult") * condition) * ammo_field
}

/// 腕係数 (近接・素手の スキル合成に使う):
/// `fDamageArmConditionBase + fDamageArmConditionMult * usability`。
pub fn arm_factor(weapon_type: u8, actor: &dyn ActorValues, s: &CombatSettings) -> f32 {
    s.get("fDamageArmConditionBase")
        + s.get("fDamageArmConditionMult") * arm_usability(weapon_type, actor)
}

/// 紙面ダメージの入力。
pub struct PaperDamageInput<'a> {
    pub attacker: &'a dyn ActorValues,
    /// None は武器なし (素手攻撃そのもの)
    pub weapon: Option<&'a WeaponAttack>,
    /// 外部倍率 (難易度・効果等。原典の param_4)
    pub external_mult: f32,
}

/// 紙面ダメージ (原典 `FUN_00583a40`)。
/// 合成: `((ammo_bonus + base) * skill_factor * cond_factor * external + av_bonus)`。
/// パーク修正 (seam S-perk-hook) と自動武器係数は含まない。
pub fn paper_damage(input: &PaperDamageInput, s: &CombatSettings, rng: &mut dyn CombatRng) -> f32 {
    let attacker = input.attacker;
    let Some(w) = input.weapon else {
        // 武器なし: base = 1.0 * fDamageWeaponMult, cond = 1.0,
        // skill_factor は腕係数そのもの、av_bonus = AV[56]
        let base = s.get("fDamageWeaponMult");
        let factor = arm_factor(0, attacker, s);
        return base * factor * input.external_mult + attacker.av(av::UNARMED_DAMAGE);
    };

    let base = w.base_damage * s.get("fDamageWeaponMult");
    let ammo = if w.has_ammo {
        ammo_bonus(w.condition, w.ammo_bonus_field, s)
    } else {
        0.0
    };
    let cond = condition_factor(w.weapon_type, w.condition, w.is_fists_form, s, rng);
    let av_bonus = match w.weapon_type {
        1 | 2 => attacker.av(av::MELEE_DAMAGE),
        0 | 0xff => attacker.av(av::UNARMED_DAMAGE),
        _ => 0.0,
    };
    let factor = if w.weapon_type == 0 {
        arm_factor(0, attacker, s)
    } else {
        // 近接は腕係数を内側に掛ける。銃器は seam S-gun-arm-factor により 1.0
        let arm = if matches!(w.weapon_type, 1 | 2) {
            arm_factor(w.weapon_type, attacker, s)
        } else {
            1.0
        };
        s.get("fDamageSkillBase")
            + s.get("fDamageSkillMult") * 0.01 * attacker.av(w.skill_av) * arm
    };
    (ammo + base) * factor * cond * input.external_mult + av_bonus
}

/// 期待ダメージ評価の核 (原典 `FUN_00583cb0` の合成部)。
///
/// 雑誌 DPS の割算尾部 (seam S-dps-tail) を除いた 1 発あたり期待値。
/// 近接の乱数項は原典通り引く (期待値の標本として使う場合は
/// 乱数を固定して比較すること)。
pub fn expected_damage(input: &PaperDamageInput, s: &CombatSettings, rng: &mut dyn CombatRng) -> f32 {
    let attacker = input.attacker;
    let Some(w) = input.weapon else {
        // 素手分岐: AV[56] * fUnarmedDamageMult + AV[45]/100 * fDamageSkillMult
        // (原典はここから DPS 係数で割る — seam S-dps-tail)
        return attacker.av(av::UNARMED_DAMAGE) * s.get("fUnarmedDamageMult")
            + (attacker.av(av::SKILL_UNARMED) / 100.0) * s.get("fDamageSkillMult");
    };

    let mut base = w.base_damage * s.get("fDamageWeaponMult");
    if w.has_ammo {
        // 期待評価では弾薬 float を無条件で加算する (コンディション倍率なし)
        base += w.ammo_bonus_field;
    }
    let mut local10 = w.condition;
    match w.weapon_type {
        1 | 2 => {
            let r1 = rng.next_f32();
            let r2 = rng.next_f32();
            base *= r2 + r1 * w.condition;
        }
        10 | 11 => {
            if w.has_ammo {
                base = rng.next_f32() * w.ammo_bonus_field;
            }
            local10 = 1.0;
        }
        0 | 0xff => {}
        _ => {
            base *= s.get("fDamageGunWeapCondBase")
                + s.get("fDamageGunWeapCondMult") * w.condition;
        }
    }
    base *= skill_factor(attacker.av(w.skill_av), s);
    // クリティカル期待項: AV[14] * 0.01 * local10 * CRDT ダメージ
    let crit_expectation =
        attacker.av(av::CRIT_CHANCE) * 0.01 * local10 * w.crit_damage;
    (base + crit_expectation) * w.projectiles_per_shot as f32 * input.external_mult
}

/// ダメージ抵抗の適用: `damage * (1 - min(DR, fMaxArmorRating) / 100)`。
pub fn apply_damage_resistance(damage: f32, dr_percent: f32, s: &CombatSettings) -> f32 {
    let capped = dr_percent.min(s.get("fMaxArmorRating"));
    damage * (1.0 - capped / 100.0)
}

/// パワーアタックのダメージ倍率 (方向別 GMST)。
pub fn power_attack_mult(standing: bool, s: &CombatSettings) -> f32 {
    if standing {
        s.get("fDamagePowerAttackStandBonus")
    } else {
        s.get("fDamagePowerAttackBonus")
    }
}

/// 被弾側の状態 (部位解決に必要な最小限)。
#[derive(Clone, Copy, Debug)]
pub struct HitTargetState {
    /// ダメージ抵抗 (%)
    pub damage_resistance: f32,
    /// 最大体力 (部位プールの算出用)
    pub max_health: f32,
    /// 対象部位に蓄積済みのダメージ
    pub limb_damage_taken: f32,
    /// プレイヤーが対象か (部位ダメージ半減の判定)
    pub is_player: bool,
}

/// 1 ヒットの解決結果。
#[derive(Clone, Copy, Debug)]
pub struct HitResolution {
    /// 最終ダメージ (部位倍率・DR 適用後)
    pub damage: f32,
    /// クリティカルが発生したか
    pub critical: bool,
    /// 部位に蓄積されるダメージ量
    pub limb_damage: f32,
    /// このヒットで部位が使用不能になったか
    pub crippled_now: bool,
    /// 部位プール (最大体力 * 体力割合 / 100)
    pub limb_pool: f32,
}

/// 1 ヒットの解決: 紙面ダメージ → クリティカル判定 → 部位倍率 →
/// 部位ダメージ蓄積 → DR 適用。合成順序のうち部位倍率と DR の前後は
/// seam S-crit-comp / S-limb-pool と同じくモデル側の判断で、原典の最終適用順は未確定。
pub fn resolve_hit(
    input: &PaperDamageInput,
    part: Option<&BodyPartTarget>,
    target: &HitTargetState,
    s: &CombatSettings,
    rng: &mut dyn CombatRng,
) -> HitResolution {
    let mut damage = paper_damage(input, s, rng);
    // クリティカル: 確率% = AV[14] * CRDT 倍率 (seam S-crit-comp)
    let critical = if let Some(w) = input.weapon {
        let chance_pct = input.attacker.av(av::CRIT_CHANCE) * w.crit_chance_mult;
        let crit = rng.next_f32() * 100.0 < chance_pct;
        if crit {
            damage += w.crit_damage;
        }
        crit
    } else {
        false
    };
    let (part_mult, pool) = match part {
        Some(p) => (
            p.damage_multiplier,
            target.max_health * p.health_percent as f32 / 100.0,
        ),
        None => (1.0, f32::INFINITY),
    };
    let limb_raw = damage * part_mult;
    let limb_damage = if target.is_player {
        limb_raw * s.get("fCombatPlayerLimbDamageMult")
    } else {
        limb_raw
    };
    let crippled_now = part.is_some() && target.limb_damage_taken + limb_damage >= pool;
    let damage = apply_damage_resistance(limb_raw, target.damage_resistance, s);
    HitResolution {
        damage,
        critical,
        limb_damage,
        crippled_now,
        limb_pool: pool,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;
    use crate::state::AvSet;

    /// Fallout3.esm の GMST 値で設定を組む (実測値)。
    fn esm_settings() -> CombatSettings {
        let mut s = CombatSettings::with_static_defaults();
        for (k, v) in [
            ("fDamageSkillBase", 0.5),
            ("fDamageSkillMult", 0.5),
            ("fDamageGunWeapCondBase", 0.66),
            ("fDamageGunWeapCondMult", 0.34),
            ("fDamageMeleeWeapCondBase", 0.5),
            ("fDamageMeleeWeapCondMult", 0.5),
        ] {
            s.set(k, v);
        }
        s
    }

    fn gun_attacker(skill: f32) -> AvSet {
        AvSet::new()
            .set(av::SKILL_SMALL_GUNS, skill)
            .set(av::LEFT_ATTACK_CONDITION, 100.0)
            .set(av::RIGHT_ATTACK_CONDITION, 100.0)
            .set(av::CRIT_CHANCE, 5.0)
    }

    fn pistol() -> WeaponAttack {
        WeaponAttack {
            base_damage: 9.0,
            weapon_type: 3,
            condition: 1.0,
            skill_av: av::SKILL_SMALL_GUNS,
            ammo_bonus_field: 1.0,
            has_ammo: true,
            crit_damage: 9.0,
            crit_chance_mult: 1.0,
            projectiles_per_shot: 1,
            vats_ap_cost: 17.0,
            min_spread: 0.5,
            max_spread: 3.0,
            range_base: 256.0,
            range_max: 768.0,
            reach: 0.0,
            is_fists_form: false,
        }
    }

    #[test]
    fn gun_condition_factor_endpoints() {
        let s = esm_settings();
        let mut rng = ScriptedRng::new(vec![0.0]);
        // 満コンディションで 0.66 + 0.34 = 1.0、最低で 0.66
        assert_eq!(condition_factor(3, 1.0, false, &s, &mut rng), 1.0);
        assert_eq!(condition_factor(3, 0.0, false, &s, &mut rng), 0.66);
        // 近接は 0.5 + 0.5c
        assert_eq!(condition_factor(1, 1.0, false, &s, &mut rng), 1.0);
        assert_eq!(condition_factor(2, 0.0, false, &s, &mut rng), 0.5);
        // 投擲は 1.0 固定
        assert_eq!(condition_factor(10, 0.3, false, &s, &mut rng), 1.0);
    }

    #[test]
    fn skill_factor_endpoints() {
        let s = esm_settings();
        assert_eq!(skill_factor(0.0, &s), 0.5);
        assert_eq!(skill_factor(100.0, &s), 1.0);
        assert_eq!(skill_factor(50.0, &s), 0.75);
    }

    #[test]
    fn arm_usability_table() {
        let both = AvSet::new()
            .set(av::LEFT_ATTACK_CONDITION, 50.0)
            .set(av::RIGHT_ATTACK_CONDITION, 50.0);
        assert_eq!(arm_usability(2, &both), 1.0);
        assert_eq!(arm_usability(1, &both), 1.0);
        let left_only = AvSet::new()
            .set(av::LEFT_ATTACK_CONDITION, 50.0)
            .set(av::RIGHT_ATTACK_CONDITION, 0.0);
        assert_eq!(arm_usability(2, &left_only), 0.5);
        assert_eq!(arm_usability(1, &left_only), 0.0);
        let none = AvSet::new();
        assert_eq!(arm_usability(6, &none), 0.0);
    }

    #[test]
    fn paper_damage_pistol_full_condition() {
        let s = esm_settings();
        let atk = gun_attacker(100.0);
        let w = pistol();
        let input = PaperDamageInput {
            attacker: &atk,
            weapon: Some(&w),
            external_mult: 1.0,
        };
        let mut rng = ScriptedRng::new(vec![0.0]);
        // (ammo 1.0 + base 9.0) * skill 1.0 * cond 1.0 = 10.0
        let d = paper_damage(&input, &s, &mut rng);
        assert!((d - 10.0).abs() < 1e-6, "got {d}");
    }

    #[test]
    fn paper_damage_pistol_zero_skill_and_condition() {
        let s = esm_settings();
        let atk = gun_attacker(0.0);
        let mut w = pistol();
        w.condition = 0.0;
        let input = PaperDamageInput {
            attacker: &atk,
            weapon: Some(&w),
            external_mult: 1.0,
        };
        let mut rng = ScriptedRng::new(vec![0.0]);
        // ammo = 0.66 * 1.0 = 0.66; base 9.0; skill 0.5; cond 0.66
        // (0.66 + 9.0) * 0.5 * 0.66 = 3.1878
        let d = paper_damage(&input, &s, &mut rng);
        assert!((d - 3.1878).abs() < 1e-4, "got {d}");
    }

    #[test]
    fn dr_caps_at_max_armor_rating() {
        let s = esm_settings();
        assert!((apply_damage_resistance(100.0, 90.0, &s) - 15.0).abs() < 1e-4);
        assert!((apply_damage_resistance(100.0, 24.0, &s) - 76.0).abs() < 1e-4);
    }
}
