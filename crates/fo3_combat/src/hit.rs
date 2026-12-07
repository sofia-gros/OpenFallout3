//! 命中判定: 銃器拡散と V.A.T.S. 命中率。
//!
//! 拡散は係数ペア (Base + Mult * x) の加算合成で、姿勢係数が積として
//! 掛かり、[0,1] にクランプした後に腕項を加え、最後に NPC 腕ペアの
//! 上書きスケールが条件付きで掛かる。
//!
//! V.A.T.S. 命中率は原典のデバッグ文字列が中間量を名指ししており
//! ("bound size / base chance / spread factor / radius / area / target area /
//! range spread / final chance")、合成順序まで確定している。

use crate::damage::arm_usability;
use crate::settings::CombatSettings;
use crate::state::{av, ActorValues, WeaponAttack};

/// 拡散の上書きを無効化する判定に使う AV (IgnoreCrippledLimbs)。
const AV_IGNORE_CRIPPLED_LIMBS: u32 = 72;
/// V.A.T.S. ステルス補正で攻撃者側が読む AV (Invisibility)。
const AV_INVISIBILITY: u32 = 48;
/// V.A.T.S. ステルス補正で目標側が読む AV (Chameleon)。
const AV_CHAMELEON: u32 = 49;

/// 射撃姿勢 (拡散係数の入力)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Posture {
    pub iron_sights: bool,
    pub crouched: bool,
    pub walking: bool,
    pub running: bool,
    /// 移動ドリフト角 (ラジアン)。拡散の角度項の入力
    pub drift: f32,
}

/// 拡散のスキル項: `fGunSpreadSkillBase + fGunSpreadSkillMult * skill`。
/// 原典はスキルを整数で読むため、呼び出し側で整数化した値を渡すこと。
pub fn spread_skill_factor(skill: f32, s: &CombatSettings) -> f32 {
    s.get("fGunSpreadSkillBase") + s.get("fGunSpreadSkillMult") * skill
}

/// 頭部項: 知覚コンディションを二値化して
/// `fGunSpreadHeadBase + fGunSpreadHeadMult * (AV[25] > 0)`。
/// AV[25] が 100 超でも二値化の結果は同じ。
pub fn head_penalty(actor: &dyn ActorValues, s: &CombatSettings) -> f32 {
    let perception = actor.av(av::PERCEPTION_CONDITION);
    let healthy = if perception > 100.0 || perception > 0.0 {
        1.0
    } else {
        0.0
    };
    s.get("fGunSpreadHeadBase") + s.get("fGunSpreadHeadMult") * healthy
}

/// 銃器拡散の組み立て。
///
/// ```text
/// spread = skill項 + コンディション項 + 頭部項 + 角度項
/// spread *= アイアンサイト係数
/// spread *= しゃがみ係数
/// spread *= (running なら走行係数、否なら歩行係数)
/// spread = clamp(spread, 0, 1) + 腕項
/// if (拡散上書き有効 && 腕使用可否 < 1) spread = NPC腕Mult * spread + NPC腕Base
/// ```
///
/// `ignore_spread_override` は原典のアクター側判定 (拡散上書きを
/// 無視するアクターか) を呼び出し側が解決した結果。
/// IgnoreCrippledLimbs (AV 72) が立っていると腕項と頭部項は 0 になり、
/// その場合も頭部項だけは上書き判定で再度 0 にされる。
pub fn gun_spread_deg(
    weapon: &WeaponAttack,
    attacker: &dyn ActorValues,
    posture: &Posture,
    ignore_spread_override: bool,
    s: &CombatSettings,
) -> f32 {
    let skill_value = attacker.av(weapon.skill_av) as i32 as f32;
    let condition_term =
        s.get("fGunSpreadCondMult") * weapon.condition + s.get("fGunSpreadCondBase");
    let skill_term = spread_skill_factor(skill_value, s);
    let category = arm_usability(weapon.weapon_type, attacker);
    let mut category_term = s.get("fGunSpreadArmMult") * category + s.get("fGunSpreadArmBase");
    let mut head_term = head_penalty(attacker, s);
    let angle_term = posture.drift.abs() * s.get("fGunSpreadDriftMult") * 57.295_776
        + s.get("fGunSpreadDriftBase");
    let iron_sights_factor = s.get("fGunSpreadIronSightsMult") * posture.iron_sights as u8 as f32
        + s.get("fGunSpreadIronSightsBase");
    let crouch_factor =
        s.get("fGunSpreadCrouchMult") * posture.crouched as u8 as f32 + s.get("fGunSpreadCrouchBase");
    let walk_factor =
        s.get("fGunSpreadWalkMult") * posture.walking as u8 as f32 + s.get("fGunSpreadWalkBase");
    let run_factor =
        s.get("fGunSpreadRunMult") * posture.running as u8 as f32 + s.get("fGunSpreadRunBase");
    if attacker.av(AV_IGNORE_CRIPPLED_LIMBS) as i32 != 0 {
        category_term = 0.0;
        head_term = 0.0;
    }
    let mut spread_override = true;
    if ignore_spread_override {
        head_term = 0.0;
        spread_override = false;
    }
    let mut spread = skill_term + condition_term + head_term + angle_term;
    spread *= iron_sights_factor;
    spread *= crouch_factor;
    if posture.running {
        spread *= run_factor;
    } else {
        spread *= walk_factor;
    }
    if spread < 0.0 {
        spread = 0.0;
    } else if spread > 1.0 {
        spread = 1.0;
    }
    spread += category_term;
    if spread_override && category < 1.0 {
        spread = s.get("fGunSpreadNPCArmMult") * spread + s.get("fGunSpreadNPCArmBase");
    }
    spread
}

/// 拡散角と距離から、目標位置での拡散円の半径を求める。
pub fn cone_radius(spread_deg: f32, distance: f32) -> f32 {
    (spread_deg * std::f32::consts::PI / 180.0).tan() * distance
}

/// 2 値の大きい方 (原典の浮動小数ヘルパ)。
fn float_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// 2 値の小さい方 (原典の浮動小数ヘルパ)。
fn float_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

/// V.A.T.S. 命中率が読む武器フィールド (原典の武器オブジェクト相当)。
#[derive(Clone, Copy, Debug)]
pub struct VatsWeapon {
    /// 武器種別 (符号付き: 3..9 銃器、10..12 投擲系)
    pub weapon_type: i8,
    /// 爆発コンポーネントの近接値。None は爆発コンポーネントなし。
    /// 原典はこれが 0 でない場合に命中率 0 を返す
    pub explosion_proximity: Option<f32>,
    /// 武器の射程
    pub range: f32,
    /// 武器の拡散値 (拡散ボーナスは別引数で加わる)
    pub spread: f32,
    /// 射程制限フラグ (銃器で距離が射程を超えると命中率 0)
    pub limited_range: bool,
    /// 支配スキル AV
    pub skill_av: u32,
}

/// V.A.T.S. の目標 (原典の参照オブジェクト相当)。
#[derive(Clone, Copy)]
pub struct VatsTarget<'a> {
    /// 目標がアクターか
    pub is_actor: bool,
    /// 破壊可能フラグ (アクターでない場合のみ命中率に効く)
    pub destructible: bool,
    /// 投擲物 (手榴弾) である目標か
    pub thrown: bool,
    /// 目標の AV 読み取り面 (アクターの場合)
    pub values: Option<&'a dyn ActorValues>,
}

/// V.A.T.S. 命中率の入力 (原典の引数に対応)。
pub struct VatsChanceInput<'a> {
    /// 攻撃者の AV 読み取り面
    pub attacker: &'a dyn ActorValues,
    /// 目標。None は目標なし
    pub target: Option<&'a VatsTarget<'a>>,
    /// 武器。None は武器なし
    pub weapon: Option<&'a VatsWeapon>,
    /// 拡散ボーナス (武器の拡散値へ加算される)
    pub spread_bonus: f32,
    /// 装填中の弾薬オブジェクトの個数 (優先)
    pub ammo_count: Option<u8>,
    /// 改造武器側の弾薬個数 (弾薬オブジェクトがない場合)
    pub mod_ammo_count: Option<u8>,
    /// 武器コンディション (原典の damage 引数。画面割合係数で
    /// 1.0 へブレンドされる)
    pub weapon_condition: f32,
    /// 目標までの距離 (ゲームユニット)
    pub distance: f32,
    /// 目標のバウンドサイズ (原典の "bound size")
    pub target_bound_size: f32,
    /// デバッグログの出力先 (原典のログ引数)。None で無効
    pub chance_log: Option<&'a dyn Fn(&str)>,
}

/// V.A.T.S. 命中率 (0..1)。
pub fn vats_hit_chance(input: &VatsChanceInput, s: &CombatSettings) -> f32 {
    let log = |msg: &str| {
        if let Some(sink) = input.chance_log {
            sink(msg);
        }
    };
    let mut odds = 0.0f32;
    let destructible = input
        .target
        .map(|t| t.destructible && !t.is_actor)
        .unwrap_or(false);
    let thrown = input.target.map(|t| t.thrown).unwrap_or(false);
    let target_av = input
        .target
        .and_then(|t| if t.is_actor { t.values } else { None });
    let mut ammo_chance = 0.0f32;
    if let Some(count) = input.ammo_count {
        ammo_chance = count as f32;
    } else if let Some(count) = input.mod_ammo_count {
        ammo_chance = count as f32;
    } else {
        ammo_chance = 1.0;
    }
    if thrown {
        ammo_chance = 1.0;
    }
    if input.chance_log.is_some() && (destructible || thrown) {
        log(&format!(
            "{}{}",
            if destructible { "Destructible Target " } else { "" },
            if thrown { "Grenade Target" } else { "" }
        ));
    }
    let weight = float_min(s.get("fVATSScreenPercentFactor"), 1.0);
    let condition = weight * input.weapon_condition + (1.0 - weight);
    let weapon = input.weapon;
    if let Some(w) = weapon.filter(|w| (w.weapon_type as u8) > 2) {
        if let Some(proximity) = w.explosion_proximity {
            if proximity != 0.0 {
                log("Target out of explosion range");
                return 0.0;
            }
        }
        let kind = w.weapon_type as u8;
        let is_gun = (3..=9).contains(&kind);
        let is_ranged = (kind.wrapping_sub(3)) <= 9;
        if is_ranged && !is_gun {
            // 投擲経路
            let max_range = w.range;
            if input.distance > max_range * s.get("fVATSThrownWeaponRangeMult") {
                log("Target out of thrown weapon range");
                return 0.0;
            }
            let mod_range = max_range * s.get("fVATSGrenadeRangeMult");
            let gap = mod_range - s.get("fVATSGrenadeRangeMin");
            let falloff = 1.0
                - float_max(input.distance - s.get("fVATSGrenadeRangeMin"), 0.0) / gap;
            let arm = arm_usability(kind, input.attacker) * s.get("fVATSMeleeArmConditionMult")
                + s.get("fVATSMeleeArmConditionBase");
            let skill = (input.attacker.av(w.skill_av) * s.get("fVATSGrenadeSkillFactor") / 100.0
                + (1.0 - s.get("fVATSSkillFactor")))
                * arm;
            odds = s.get("fVATSGrenadeChanceMult") * (falloff + skill) * 100.0;
            if input.chance_log.is_some() {
                log(&format!(
                    "mod max range: {:.2}, range gap: {:.2}, range odds: {:.2}",
                    mod_range, gap, falloff
                ));
                log(&format!(
                    "arm condition: {:.2}, skill calc {:.2}, final chance {:.2}",
                    arm, skill, odds
                ));
            }
        } else {
            // 銃器経路 (種別 3..9 と、それ以外の種別 >2)
            if is_gun && w.limited_range && input.distance > w.range {
                return 0.0;
            }
            let mut spread = 1.0f32;
            if is_gun {
                spread = w.spread + input.spread_bonus;
            }
            let angle = ((spread * s.get("fVATSSpreadMult")
                + s.get("fVATSRangeSpreadUncertainty")) as f64
                * 0.017_453_292_384_743_69) as f32;
            let radius = (angle as f64).tan() as f32 * input.distance;
            let area = (((radius as f64).powf(s.get("fVATSDistanceFactor") as f64) as f32)
                as f64
                * 3.141_592_741_012_573_2) as f32;
            let bound = input.target_bound_size;
            let mut target_area = bound / 3.0 * bound;
            if thrown {
                target_area = s.get("fVATSGrenadeTargetArea");
            } else {
                if radius * 2.0 < bound {
                    target_area = (radius * 2.0) / bound * target_area;
                }
                if destructible {
                    target_area *= s.get("fVATSDestructibleMult");
                }
            }
            let ratio = float_min(target_area / area, s.get("fVATSRangeSpreadMax"));
            odds = s.get("fVATSHitChanceMult") * condition * ratio * ammo_chance;
            if input.chance_log.is_some() {
                log(&format!(
                    "bound size: {:.2}, base chance: {:.2}",
                    bound, ammo_chance
                ));
                log(&format!(
                    "spread factor: {:.2}, radius {:.2}, area {:.2}",
                    spread, radius, area
                ));
                log(&format!(
                    "target area: {:.2}, range spread: {:.2}, final chance: {:.2}",
                    target_area, ratio, odds
                ));
            }
        }
        if destructible || thrown {
            odds *= 100.0;
            if odds > 0.0 && odds < 1.0 {
                odds = 1.0;
            }
            if input.chance_log.is_some() {
                log(&format!(
                    "destructible/grenade target chance: {:.2}",
                    odds
                ));
            }
        }
    } else {
        if input.distance <= s.get("fVATSMeleeMaxDistance") {
            log("Melee weapon or unarmed assume 100%");
            odds = 100.0;
        } else {
            log("Melee weapon or unarmed -- out of range");
        }
    }
    if let Some(target_values) = target_av {
        if target_values.av(AV_CHAMELEON) > 0.0 || input.attacker.av(AV_INVISIBILITY) > 0.0 {
            if input.chance_log.is_some() {
                log(&format!(
                    "Stealth bonus: {:.6} becomes {:.6}",
                    odds,
                    odds * s.get("fVATSStealthMult")
                ));
            }
            odds *= s.get("fVATSStealthMult");
        }
    }
    let final_value = float_min(odds, s.get("fVATSMaxChance"));
    final_value / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AvSet;

    fn attacker(skill: f32) -> AvSet {
        AvSet::new()
            .set(av::SKILL_EXPLOSIVES, skill)
            .set(av::SKILL_SMALL_GUNS, skill)
            .set(av::PERCEPTION_CONDITION, 100.0)
            .set(av::LEFT_ATTACK_CONDITION, 100.0)
            .set(av::RIGHT_ATTACK_CONDITION, 100.0)
    }

    fn weapon(kind: i8) -> VatsWeapon {
        VatsWeapon {
            weapon_type: kind,
            explosion_proximity: None,
            range: 500.0,
            spread: 0.0,
            limited_range: false,
            skill_av: av::SKILL_SMALL_GUNS,
        }
    }

    fn base_input<'a>(
        attacker: &'a dyn ActorValues,
        weapon: Option<&'a VatsWeapon>,
    ) -> VatsChanceInput<'a> {
        VatsChanceInput {
            attacker,
            target: None,
            weapon,
            spread_bonus: 0.0,
            ammo_count: None,
            mod_ammo_count: None,
            weapon_condition: 1.0,
            distance: 1000.0,
            target_bound_size: 120.0,
            chance_log: None,
        }
    }

    fn spread_weapon() -> WeaponAttack {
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
            rating: 0.0,
            flags: 0,
            is_current_weapon: false,
            effect_scale: None,
        }
    }

    #[test]
    fn spread_additive_composition() {
        let s = CombatSettings::with_static_defaults();
        let atk = attacker(50.0);
        let w = spread_weapon();
        let posture = Posture::default();
        // skill項 = 1.0 + (-0.01)*50 = 0.5; 条件項 = -1*1+1 = 0;
        // 頭部項 = 1 + (-1)*1 = 0; 角度項 = 0; 姿勢係数は全て 1
        // 腕項 = -1*1+1 = 0 (右腕のみ種別3、使用可否 1) -> 上書き尾部なし
        assert_eq!(gun_spread_deg(&w, &atk, &posture, false, &s), 0.5);
        // アイアンサイト: 係数 1 + (-0.65) = 0.35
        let sighted = Posture {
            iron_sights: true,
            ..Posture::default()
        };
        let v = gun_spread_deg(&w, &atk, &sighted, false, &s);
        assert!((v - 0.175).abs() < 1e-6, "got {v}");
    }

    #[test]
    fn spread_npc_override_tail() {
        let s = CombatSettings::with_static_defaults();
        // 種別2 (両腕): 左 100 / 右 0 -> 使用可否 0.5
        let atk = AvSet::new()
            .set(av::SKILL_MELEE_WEAPONS, 50.0)
            .set(av::PERCEPTION_CONDITION, 100.0)
            .set(av::LEFT_ATTACK_CONDITION, 100.0)
            .set(av::RIGHT_ATTACK_CONDITION, 0.0);
        let mut w = spread_weapon();
        w.weapon_type = 2;
        w.skill_av = av::SKILL_MELEE_WEAPONS;
        // 腕項 = -1*0.5+1 = 0.5; 本体 0.5 -> 0.5+0.5 = 1.0
        // 上書き尾部: 1.0*1.0 + 0.5 = 1.5
        assert_eq!(gun_spread_deg(&w, &atk, &Posture::default(), false, &s), 1.5);
        // 上書き無視のアクターでは尾部が付かない
        assert_eq!(gun_spread_deg(&w, &atk, &Posture::default(), true, &s), 1.0);
    }

    #[test]
    fn head_penalty_only_when_crippled() {
        let s = CombatSettings::with_static_defaults();
        let healthy = AvSet::new().set(av::PERCEPTION_CONDITION, 80.0);
        assert_eq!(head_penalty(&healthy, &s), 0.0);
        let crippled = AvSet::new().set(av::PERCEPTION_CONDITION, 0.0);
        assert_eq!(head_penalty(&crippled, &s), 1.0);
    }

    #[test]
    fn melee_in_range_is_certain() {
        let s = CombatSettings::with_static_defaults();
        let atk = attacker(50.0);
        let w = weapon(1);
        let mut i = base_input(&atk, Some(&w));
        i.distance = 100.0;
        assert_eq!(vats_hit_chance(&i, &s), 0.95); // 100% -> 上限 95%
        i.distance = 400.0; // fVATSMeleeMaxDistance = 300 を超過
        assert_eq!(vats_hit_chance(&i, &s), 0.0);
    }

    #[test]
    fn thrown_chance_falls_with_distance() {
        let s = CombatSettings::with_static_defaults();
        let atk = attacker(50.0);
        let mut w = weapon(10);
        w.skill_av = av::SKILL_EXPLOSIVES;
        let mut i = base_input(&atk, Some(&w));
        i.distance = 128.0; // falloff 1; skill = (50*0.4/100 + 0) * 1.0 = 0.2
        let near = vats_hit_chance(&i, &s);
        assert!((near - 0.95).abs() < 1e-6, "near {near}"); // (1+0.2)*100 -> 上限 95
        i.distance = 564.0; // falloff = 1 - 436/872 = 0.5 -> (0.5+0.2)*100 = 70
        let far = vats_hit_chance(&i, &s);
        assert!((far - 0.70).abs() < 1e-5, "far {far}");
        i.distance = 1100.0; // 射程 500 * 2.0 = 1000 を超過
        assert_eq!(vats_hit_chance(&i, &s), 0.0);
    }

    #[test]
    fn gun_chance_uses_canon_geometry() {
        let s = CombatSettings::with_static_defaults();
        let atk = attacker(50.0);
        let w = weapon(3);
        let i = base_input(&atk, Some(&w));
        // angle = (0*1 + 0.2) * deg2rad; radius = tan(angle)*1000 ~= 3.4907
        // area = radius^2 * pi ~= 38.28; target_area = 4800 -> shrink で 279.25
        // ratio = min(279.25/38.28, 2.0) = 2.0; odds = 1*1*2*1 = 2 -> 0.02
        let c = vats_hit_chance(&i, &s);
        assert!((c - 0.02).abs() < 1e-6, "got {c}");
    }

    #[test]
    fn grenade_target_area_is_constant_not_random() {
        let s = CombatSettings::with_static_defaults();
        let atk = attacker(50.0);
        let w = weapon(3);
        let target = VatsTarget {
            is_actor: false,
            destructible: false,
            thrown: true,
            values: None,
        };
        let mut i = base_input(&atk, Some(&w));
        i.target = Some(&target);
        // target_area = fVATSGrenadeTargetArea 25.0 (乱数なし)
        // ratio = min(25/38.28, 2.0) ~= 0.6531; odds = 0.6531 -> *100 = 65.31 -> 0.6531
        let c = vats_hit_chance(&i, &s);
        assert!((c - 0.6531).abs() < 1e-3, "got {c}");
    }
}
