//! V.A.T.S. のアクションポイント計算。

use crate::settings::CombatSettings;
use crate::state::WeaponAttack;

/// 最大 AP: `fAVDActionPointsBase + fAVDActionPointsMult * Agility`
/// (Fallout3.esm 値で 65 + 2 * AGI)。
pub fn max_action_points(agility: f32, s: &CombatSettings) -> f32 {
    s.get("fAVDActionPointsBase") + s.get("fAVDActionPointsMult") * agility
}

/// 攻撃 1 回の AP 消費。
///
/// 原典は武器オブジェクトが DNAM @68 の値を保持し、それが攻撃コストになる
/// (実測: 10mm ピストル 17, アサルトライフル 23, スナイパー 38,
/// ミサイルランチャー 55)。DNAM 値が 0 の場合は種別クラスの
/// `fActionPointsAttack*` にフォールバックする。
pub fn attack_ap_cost(weapon: &WeaponAttack, s: &CombatSettings) -> f32 {
    if weapon.vats_ap_cost > 0.0 {
        return weapon.vats_ap_cost;
    }
    class_ap_cost(weapon.weapon_type, s)
}

/// 種別クラスの AP 既定値 (フォールバック表)。
pub fn class_ap_cost(weapon_type: u8, s: &CombatSettings) -> f32 {
    match weapon_type {
        0 => s.get("fActionPointsAttackUnarmed"),
        1 => s.get("fActionPointsAttackOneHandMelee"),
        2 => s.get("fActionPointsAttackTwoHandMelee"),
        3 => s.get("fActionPointsAttackPistol"),
        5 | 6 | 8 => s.get("fActionPointsAttackRifle"),
        9 => s.get("fActionPointsAttackLauncher"),
        10 => s.get("fActionPointsAttackGrenade"),
        11 | 12 => s.get("fActionPointsAttackMine"),
        _ => s.get("fActionPointsAttackHandle"),
    }
}

/// パワーアタックの AP 消費 (近接): 通常コスト * fActionPointsPowerAttackMult。
pub fn power_attack_ap_cost(weapon: &WeaponAttack, s: &CombatSettings) -> f32 {
    attack_ap_cost(weapon, s) * s.get("fActionPointsPowerAttackMult")
}

/// V.A.T.S. 中にプレイヤーが受けるダメージの倍率 (fVATSPlayerDamageMult)。
pub fn player_damage_mult(s: &CombatSettings) -> f32 {
    s.get("fVATSPlayerDamageMult")
}

/// V.A.T.S. 攻撃で武器が受けるダメージの倍率 (fVATSDamageToWeaponMult)。
pub fn weapon_damage_mult(s: &CombatSettings) -> f32 {
    s.get("fVATSDamageToWeaponMult")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::av;

    fn settings() -> CombatSettings {
        CombatSettings::with_static_defaults()
    }

    fn weapon(anim: u8, ap: f32) -> WeaponAttack {
        WeaponAttack {
            base_damage: 10.0,
            weapon_type: anim,
            condition: 1.0,
            skill_av: av::SKILL_SMALL_GUNS,
            ammo_bonus_field: 0.0,
            has_ammo: false,
            crit_damage: 0.0,
            crit_chance_mult: 0.0,
            projectiles_per_shot: 1,
            vats_ap_cost: ap,
            min_spread: 0.0,
            max_spread: 0.0,
            range_base: 0.0,
            range_max: 0.0,
            reach: 0.0,
            is_fists_form: false,
            rating: 0.0,
            flags: 0,
            is_current_weapon: false,
            effect_scale: None,
        }
    }

    #[test]
    fn max_ap_formula() {
        let s = settings();
        assert_eq!(max_action_points(5.0, &s), 75.0);
        assert_eq!(max_action_points(10.0, &s), 85.0);
    }

    #[test]
    fn dnam_ap_cost_wins_over_class() {
        let s = settings();
        // スナイパーライフル実測 38 (クラス既定 25 ではない)
        assert_eq!(attack_ap_cost(&weapon(6, 38.0), &s), 38.0);
        // DNAM 0 の場合はクラス既定
        assert_eq!(attack_ap_cost(&weapon(3, 0.0), &s), 20.0);
        assert_eq!(attack_ap_cost(&weapon(10, 0.0), &s), 35.0);
        assert_eq!(attack_ap_cost(&weapon(2, 0.0), &s), 30.0);
    }
}
