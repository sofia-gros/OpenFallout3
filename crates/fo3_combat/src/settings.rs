//! GMST (ゲーム設定) の解決。
//!
//! 原典の設定テーブルは {f32 値, 名前, 説明} の 12 バイト要素で、
//! 値スロットは名前ポインタの 4 バイト前にある (実測で確定)。
//! 実行時の値はプラグインの GMST レコードが優先され、存在しない設定は
//! exe の静的デフォルトが生きる。本構造はその二層を再現する:
//! `from_gmst_map` で渡されたマップが優先、無ければ下表の静的デフォルト。
//!
//! 静的デフォルトは Fallout3.exe の `.data` テーブル実測値。
//! ただし AP 系など静的値を未実測の設定は Fallout3.esm の値を既定として
//! 併記する (コメントで区別する)。

use std::collections::HashMap;

use fo3_esm::GmstValue;

/// 戦闘系 GMST の解決済みビュー。
#[derive(Clone, Debug, Default)]
pub struct CombatSettings {
    floats: HashMap<String, f32>,
    ints: HashMap<String, i32>,
}

/// exe 静的デフォルト (実測)。Fallout3.esm に同名 GMST があればそちらが優先される。
const STATIC_FLOAT_DEFAULTS: &[(&str, f32)] = &[
    // ダメージ (FUN_00583a40 / FUN_00583cb0 / FUN_005838a0)
    ("fDamageWeaponMult", 1.0),
    ("fDamageSkillBase", 0.2),
    ("fDamageSkillMult", 1.8),
    ("fDamageGunWeapCondBase", 0.0),
    ("fDamageGunWeapCondMult", 1.0),
    ("fDamageMeleeWeapCondBase", 0.0),
    ("fDamageMeleeWeapCondMult", 1.0),
    ("fDamageArmConditionBase", 0.2),
    ("fDamageArmConditionMult", 0.8),
    ("fUnarmedDamageMult", 0.5),
    ("fUnarmedNPCDPSMult", 1.57),
    ("fUnarmedCreatureDPSMult", 1.0),
    // 期待ダメージの攻撃時間テーブル (exe 静的デフォルト実測)
    ("fWeaponConditionRateOfFire1", 0.5),
    ("fWeaponConditionRateOfFire2", 0.55),
    ("fWeaponConditionRateOfFire3", 0.6),
    ("fWeaponConditionRateOfFire4", 0.65),
    ("fWeaponConditionRateOfFire5", 0.7),
    ("fWeaponConditionRateOfFire6", 0.75),
    ("fWeaponConditionRateOfFire7", 0.8),
    ("fWeaponConditionRateOfFire8", 0.85),
    ("fWeaponConditionRateOfFire9", 0.9),
    ("fWeaponConditionRateOfFire10", 1.0),
    ("fWeaponConditionJam1", 0.4),
    ("fWeaponConditionJam2", 0.2),
    ("fWeaponConditionJam3", 0.1),
    ("fWeaponConditionJam4", 0.05),
    ("fWeaponConditionJam5", 0.0),
    ("fWeaponConditionJam6", 0.0),
    ("fWeaponConditionJam7", 0.0),
    ("fWeaponConditionJam8", 0.0),
    ("fWeaponConditionJam9", 0.0),
    ("fWeaponConditionJam10", 0.0),
    ("fAutomaticWeaponBurstCooldownTime", 1.0),
    ("fAutomaticWeaponBurstFireTime", 1.0),
    // 拡散 (exe 静的デフォルト実測)
    ("fGunSpreadSkillBase", 1.0),
    ("fGunSpreadSkillMult", -0.01),
    ("fGunSpreadCondBase", 1.0),
    ("fGunSpreadCondMult", -1.0),
    ("fGunSpreadArmBase", 1.0),
    ("fGunSpreadArmMult", -1.0),
    ("fGunSpreadNPCArmBase", 0.5),
    ("fGunSpreadNPCArmMult", 1.0),
    ("fGunSpreadHeadBase", 1.0),
    ("fGunSpreadHeadMult", -1.0),
    ("fGunSpreadDriftBase", 0.0),
    ("fGunSpreadDriftMult", 0.1),
    ("fGunSpreadIronSightsBase", 1.0),
    ("fGunSpreadIronSightsMult", -0.65),
    ("fGunSpreadCrouchBase", 1.0),
    ("fGunSpreadCrouchMult", -0.4),
    ("fGunSpreadWalkBase", 1.0),
    ("fGunSpreadWalkMult", 0.0),
    ("fGunSpreadRunBase", 1.0),
    ("fGunSpreadRunMult", 1.0),
    // V.A.T.S. (FUN_005830a0)
    ("fVATSMeleeMaxDistance", 300.0),
    ("fVATSThrownWeaponRangeMult", 2.0),
    ("fVATSGrenadeRangeMult", 2.0),
    ("fVATSGrenadeRangeMin", 128.0),
    ("fVATSGrenadeSkillFactor", 0.4),
    ("fVATSGrenadeChanceMult", 1.0),
    ("fVATSMeleeArmConditionBase", 0.2),
    ("fVATSMeleeArmConditionMult", 0.8),
    ("fVATSSkillFactor", 1.0),
    ("fVATSMeleeChanceMult", 1.0),
    ("fVATSStealthMult", 0.5),
    ("fVATSMaxChance", 95.0),
    ("fVATSRangeSpreadMax", 2.0),
    ("fVATSHitChanceMult", 1.0),
    ("fVATSDistanceFactor", 2.0),
    ("fVATSSpreadMult", 1.0),
    ("fVATSRangeSpreadUncertainty", 0.2),
    ("fVATSScreenPercentFactor", 1.0),
    ("fVATSGrenadeTargetArea", 25.0),
    ("fVATSGrenadeTargetMelee", 0.75),
    ("fVATSDestructibleMult", 1.25),
    ("fVATSPlayerDamageMult", 1.0),
    ("fVATSDamageToWeaponMult", 2.0),
    // 以下は静的値未実測のため Fallout3.esm の値を既定として記す
    ("fAVDActionPointsBase", 65.0),
    ("fAVDActionPointsMult", 2.0),
    ("fActionPointsAttackPistol", 20.0),
    ("fActionPointsAttackRifle", 25.0),
    ("fActionPointsAttackLauncher", 40.0),
    ("fActionPointsAttackGrenade", 35.0),
    ("fActionPointsAttackMine", 10.0),
    ("fActionPointsAttackOneHandMelee", 15.0),
    ("fActionPointsAttackTwoHandMelee", 30.0),
    ("fActionPointsAttackUnarmed", 22.0),
    ("fActionPointsAttackHandle", 20.0),
    ("fActionPointsPowerAttackMult", 1.5),
    ("fMaxArmorRating", 85.0),
    // Fallout3.exe v1.7.0.3 .data 静的デフォルト実測 (Fallout3.esm で上書きされる)
    ("fArmorRatingBase", 0.35), // VA 0x00F60DE0 (ESM: 0.2)
    ("fArmorRatingMax", 1.0),   // VA 0x00F60DD4
    ("fRepairMin", 0.5),        // VA 0x00F618FC
    ("fRepairMax", 2.0),        // VA 0x00F61908
    ("fRepairScavengeMult", 0.05), // VA 0x00F61914
    ("fRepairSkillBase", 4.0),  // VA 0x00F61920
    ("fRepairSkillMax", 9.0),   // VA 0x00F6192C (ESM: 10.0)
    ("fDamageToArmorPercentage", 0.35),
    ("fDamageToWeaponGunMult", 0.03),
    ("fDamageToWeaponEnergyMult", 0.04),
    ("fDamageToWeaponMeleeMult", 0.05),
    ("fDamageToWeaponLauncherMult", 0.06),
    ("fDamagePowerAttackBonus", 2.0),
    ("fDamagePowerAttackStandBonus", 3.0),
    ("fDamagePowerAttackForwardBonus", 2.0),
    ("fDamagePowerAttackBackBonus", 2.0),
    ("fDamagePowerAttackSideBonus", 2.0),
    ("fCombatPlayerLimbDamageMult", 0.5),
    ("fCombatDamageBonusSneakingMult", 2.0),
    ("fBlockMax", 0.7),
    ("fBlockSkillMult", 2.0),
    ("fBlockAmountWeaponMult", 1.0),
    ("fAVDMeleeDamageStrengthMult", 0.5),
    ("fAVDMeleeDamageStrengthOffset", 0.0),
    ("fAVDUnarmedDamageBase", 0.5),
    ("fAVDUnarmedDamageMult", 0.05),
    ("fAVDCritLuckBase", 0.0),
];

/// exe 静的デフォルト (整数 GMST、実測)。
const STATIC_INT_DEFAULTS: &[(&str, i32)] = &[
    ("iCombatDismemberPartChance", 25),
    ("iCombatExplodePartChance", 5),
    ("iMinClipSizeToAddReloadDelay", 2),
];

impl CombatSettings {
    /// GMST マップ (EDID -> 値) から構築する。マップに無い設定は静的デフォルト。
    pub fn from_gmst_map(map: &HashMap<String, GmstValue>) -> Self {
        let mut floats = HashMap::new();
        let mut ints = HashMap::new();
        for (name, value) in map {
            // EDID キーは大文字正規化して保持する (統合ラウンド3:
            // reader の GMST マップが大文字キーで一本化されたため、
            // 参照側も大文字に揃えてケース差異を吸収する)。
            let key = name.to_ascii_uppercase();
            match value {
                GmstValue::Float(f) => {
                    floats.insert(key, *f);
                }
                GmstValue::Int(i) => {
                    ints.insert(key.clone(), *i);
                    floats.insert(key, *i as f32);
                }
                GmstValue::Bool(b) => {
                    floats.insert(key.clone(), if *b { 1.0 } else { 0.0 });
                    ints.insert(key, if *b { 1 } else { 0 });
                }
                GmstValue::String(_) => {}
            }
        }
        Self { floats, ints }
    }

    /// 空マップ = 静的デフォルトのみで構築する (原典の ESM 未読込状態に相当)。
    pub fn with_static_defaults() -> Self {
        Self::default()
    }

    /// 浮動小数点設定を取得する (マップ優先、無ければ静的デフォルト、最後は 0.0)。
    pub fn get(&self, name: &str) -> f32 {
        let key = name.to_ascii_uppercase();
        if let Some(v) = self.floats.get(&key) {
            return *v;
        }
        STATIC_FLOAT_DEFAULTS
            .iter()
            .find(|(n, _)| n.to_ascii_uppercase() == key)
            .map(|(_, v)| *v)
            .unwrap_or(0.0)
    }

    /// 整数設定を取得する。
    pub fn get_int(&self, name: &str) -> i32 {
        let key = name.to_ascii_uppercase();
        if let Some(v) = self.ints.get(&key) {
            return *v;
        }
        STATIC_INT_DEFAULTS
            .iter()
            .find(|(n, _)| n.to_ascii_uppercase() == key)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }

    /// テスト用: 値を直接上書きする。
    pub fn set(&mut self, name: &str, value: f32) {
        self.floats.insert(name.to_ascii_uppercase(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_defaults_match_exe_measurements() {
        let s = CombatSettings::with_static_defaults();
        // .data テーブル実測 (名前ポインタ -4 のスロット)
        assert_eq!(s.get("fVATSMaxChance"), 95.0);
        assert_eq!(s.get("fVATSDistanceFactor"), 2.0);
        assert_eq!(s.get("fVATSMeleeMaxDistance"), 300.0);
        assert_eq!(s.get("fDamageWeaponMult"), 1.0);
        assert_eq!(s.get_int("iCombatDismemberPartChance"), 25);
    }

    #[test]
    fn esm_value_overrides_static_default() {
        let mut map = HashMap::new();
        map.insert("fDamageSkillBase".to_string(), GmstValue::Float(0.5));
        map.insert("iCombatExplodePartChance".to_string(), GmstValue::Int(75));
        let s = CombatSettings::from_gmst_map(&map);
        assert_eq!(s.get("fDamageSkillBase"), 0.5);
        assert_eq!(s.get_int("iCombatExplodePartChance"), 75);
        // マップに無い設定は静的デフォルトのまま
        assert_eq!(s.get("fVATSMaxChance"), 95.0);
    }
}
