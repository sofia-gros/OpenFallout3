//! ダメージ計算。原典のアドレス 0x00583a40 の関数 (紙面ダメージ) と
//! アドレス 0x00583cb0 の関数 (期待ダメージ評価) の合成を再現する。
//! 係数は全て `factor = Base + Mult * x` の形で、GMST 名は
//! [`CombatSettings`] のキーをそのまま使う。

use crate::rng::CombatRng;
use crate::settings::CombatSettings;
use crate::state::{av, ActorValues, BodyPartTarget, WeaponAttack};

/// 腕の使用可否。
///
/// 種別 {0,2,5,6,7,8,9} は両腕: 左は 100 で頭打ちにしてから二値化し、
/// ((左>0)+(右>0)) * 0.5。右は (右>100) でも (右>0) でも 1 の二値化のみ。
/// それ以外は右腕のみの二値化。
/// コンディション AV は 0 で使用不能、>0 で使用可という二値で扱われる。
pub fn arm_usability(weapon_type: u8, actor: &dyn ActorValues) -> f32 {
    match weapon_type {
        0 | 2 | 5 | 6 | 7 | 8 | 9 => {
            let left_raw = actor.av(av::LEFT_ATTACK_CONDITION);
            let left_capped = if left_raw > 100.0 { 100.0 } else { left_raw };
            let left = if left_capped > 0.0 { 1.0 } else { 0.0 };
            let right_raw = actor.av(av::RIGHT_ATTACK_CONDITION);
            let right = if right_raw > 100.0 {
                1.0
            } else if right_raw > 0.0 {
                1.0
            } else {
                0.0
            };
            (left + right) * 0.5
        }
        _ => {
            let right_raw = actor.av(av::RIGHT_ATTACK_CONDITION);
            if right_raw > 100.0 {
                1.0
            } else if right_raw > 0.0 {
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

/// コンディション係数 (原典 0x00583a40 の分岐)。
///
/// - 近接 (1,2): `cond * fDamageMeleeWeapCondMult + fDamageMeleeWeapCondBase`
/// - 投擲 (10,11): 1.0
/// - 素手系 (-1,0): 現在武器そのものなら 1.0、それ以外は設定ペア
///   `unarmed_base + unarmed_mult * (double)cond` を double で合成して float 化
/// - それ以外: `cond * fDamageGunWeapCondMult + fDamageGunWeapCondBase`
pub fn condition_factor(
    weapon_type: u8,
    condition: f32,
    is_current_weapon: bool,
    unarmed_base: f32,
    unarmed_mult: f32,
    s: &CombatSettings,
) -> f32 {
    match weapon_type {
        1 | 2 => condition * s.get("fDamageMeleeWeapCondMult") + s.get("fDamageMeleeWeapCondBase"),
        10 | 11 => 1.0,
        0 | 0xff => {
            if is_current_weapon {
                1.0
            } else {
                (unarmed_base as f64 + unarmed_mult as f64 * condition as f64) as f32
            }
        }
        _ => condition * s.get("fDamageGunWeapCondMult") + s.get("fDamageGunWeapCondBase"),
    }
}

/// 効果オフセット (原典 0x005838a0):
/// `(cond * fDamageGunWeapCondMult + fDamageGunWeapCondBase) * effect_scale`。
/// 効果オブジェクトが無い場合は呼び出し側で 0.0 とする (原典は scale 0)。
pub fn ammo_bonus(condition: f32, effect_scale: f32, s: &CombatSettings) -> f32 {
    (condition * s.get("fDamageGunWeapCondMult") + s.get("fDamageGunWeapCondBase")) * effect_scale
}

/// 腕係数 (近接・素手の スキル合成に使う):
/// `fDamageArmConditionBase + fDamageArmConditionMult * usability`。
pub fn arm_factor(weapon_type: u8, actor: &dyn ActorValues, s: &CombatSettings) -> f32 {
    s.get("fDamageArmConditionBase")
        + s.get("fDamageArmConditionMult") * arm_usability(weapon_type, actor)
}

/// 紙面ダメージの入力。
pub struct PaperDamageInput<'a> {
    /// 攻撃者 (原典の owner)。None は owner 無し
    pub attacker: Option<&'a dyn ActorValues>,
    /// None は武器なし (素手攻撃そのもの)
    pub weapon: Option<&'a WeaponAttack>,
    /// 外部倍率 (難易度・効果等。原典の第4引数)
    pub external_mult: f32,
    /// 効果オフセットを抑止するか (原典の第6引数。第5引数は原典でも未使用)
    pub skip_effect: bool,
    /// 種別 -1/0 のコンディション係数の基準側設定値
    /// (ポインタ-or-zero ヘルパー経由で読まれる設定)
    pub unarmed_cond_base: f32,
    /// 種別 -1/0 のコンディション係数の傾き側設定値 (同上)
    pub unarmed_cond_mult: f32,
    /// bonus へ加える double 定数 (シーム)
    pub bonus_add: f64,
    /// adjustedFactor の double 係数 (シーム)
    pub skill_scale: f64,
    /// owner 無しの場合の skill 既定グローバル値 (シーム)
    pub default_skill: f32,
    /// finalScale に使うグローバル値 (シーム)
    pub final_scale_value: f32,
    /// finalScale を抑止するグローバル条件オブジェクトの有無
    pub final_scale_blocked: bool,
}

/// 紙面ダメージ (原典 0x00583a40)。
/// 合成: `((offset + base) * factor + bonus) * finalScale`。
/// - base = GetRating() * fDamageWeaponMult (武器なしは rating 1.0)
/// - factor は腕使用可否ヘルパー経由 (種別 0/1/2 か武器なしのときだけ)、
///   種別 != 0 の武器では skill の double チェーンで調整される
/// - bonus は AV[17] (種別 1/2) / AV[56] (種別 -1/0 と武器なし) に
///   double 定数を加えて float 化したもの
pub fn paper_damage(input: &PaperDamageInput, s: &CombatSettings) -> f32 {
    let owner = input.attacker;
    let weapon = input.weapon;
    // 支配スキル AV と rating: 武器なしは AV 45 (素手スキル) と rating 1.0
    let (actor_value, rating) = match weapon {
        Some(w) => (w.skill_av, w.rating),
        None => (av::SKILL_UNARMED, 1.0),
    };
    let base = rating * s.get("fDamageWeaponMult");
    let mut bonus = 0.0f32;
    let mut cond_factor = 1.0f32;
    if let Some(w) = weapon {
        match w.weapon_type {
            1 | 2 => {
                cond_factor = condition_factor(
                    w.weapon_type,
                    w.condition,
                    w.is_current_weapon,
                    input.unarmed_cond_base,
                    input.unarmed_cond_mult,
                    s,
                );
                if let Some(o) = owner {
                    bonus = (o.av(av::MELEE_DAMAGE) as f64 + input.bonus_add) as f32;
                }
            }
            0 | 0xff => {
                if let Some(o) = owner {
                    bonus = (o.av(av::UNARMED_DAMAGE) as f64 + input.bonus_add) as f32;
                }
                if !w.is_current_weapon {
                    cond_factor = condition_factor(
                        w.weapon_type,
                        w.condition,
                        w.is_current_weapon,
                        input.unarmed_cond_base,
                        input.unarmed_cond_mult,
                        s,
                    );
                }
            }
            10 | 11 => {
                cond_factor = 1.0;
            }
            _ => {
                cond_factor = condition_factor(
                    w.weapon_type,
                    w.condition,
                    w.is_current_weapon,
                    input.unarmed_cond_base,
                    input.unarmed_cond_mult,
                    s,
                );
            }
        }
    } else if let Some(o) = owner {
        bonus = (o.av(av::UNARMED_DAMAGE) as f64 + input.bonus_add) as f32;
    }

    let mut factor = 1.0f32;
    let skill;
    if let Some(o) = owner {
        if weapon.is_none() || weapon.unwrap().weapon_type <= 2 {
            factor = arm_factor(weapon.map(|w| w.weapon_type).unwrap_or(0), o, s);
        }
        skill = o.av(actor_value);
    } else {
        skill = input.default_skill;
    }
    let mut adjusted_factor = factor;
    if let Some(w) = weapon {
        if w.weapon_type != 0 {
            adjusted_factor = (skill as f64
                * input.skill_scale
                * s.get("fDamageSkillMult") as f64
                * factor as f64
                + s.get("fDamageSkillBase") as f64) as f32;
        }
    }
    factor = adjusted_factor * cond_factor * input.external_mult;

    let mut offset = 0.0f32;
    if !input.skip_effect {
        if let Some(w) = weapon {
            if let Some(scale) = w.effect_scale {
                offset = ammo_bonus(w.condition, scale, s);
            }
        }
    }

    let mut final_scale = 1.0f32;
    if let Some(w) = weapon {
        if w.flags & 2 != 0 && matches!(w.weapon_type, 0 | 1 | 2) && !input.final_scale_blocked {
            final_scale = input.final_scale_value;
        }
    }
    ((offset + base) * factor + bonus) * final_scale
}

/// 値をステップ幅の倍数へ四捨五入する (原典の丸めヘルパ)。
/// `value / step` の小数部が 0.5 未満なら切り捨て、以上なら切り上げる。
pub fn round_to_step(value: f32, step: f32) -> f32 {
    let divided = value / step;
    let truncated = divided as i32;
    let add = if divided - truncated as f32 >= 0.5 { 1 } else { 0 };
    (truncated + add) as f32 * step
}

/// 武器コンディション段階 (0..=9) ごとの発射レート係数。
/// 段階外は 1.0。段階は GMST `fWeaponConditionRateOfFire1` 〜 `10`。
pub fn condition_rate_of_fire_factor(index: i32, s: &CombatSettings) -> f32 {
    if (0..=9).contains(&index) {
        s.get(&format!("fWeaponConditionRateOfFire{}", index + 1))
    } else {
        1.0
    }
}

/// 武器コンディション段階 (0..=9) ごとのジャム係数。
/// 段階外は 0.0。段階は GMST `fWeaponConditionJam1` 〜 `10`。
pub fn condition_jam_factor(index: i32, s: &CombatSettings) -> f32 {
    if (0..=9).contains(&index) {
        s.get(&format!("fWeaponConditionJam{}", index + 1))
    } else {
        0.0
    }
}

/// 期待ダメージ評価が読む武器フィールド (原典の武器オブジェクト相当)。
#[derive(Clone, Copy, Debug)]
pub struct ExpectedDamageWeapon {
    /// 基礎ダメージ
    pub base_damage: f32,
    /// 追加データのダメージ float。None は追加データなし
    pub extra_damage: Option<f32>,
    /// 武器種別 (符号付き: -1 は種別なし)
    pub weapon_type: i8,
    /// 1 射撃あたりの発射体数
    pub projectiles: u32,
    /// 支配スキル AV
    pub skill_av: u32,
    /// 発射レート
    pub rate: f32,
    /// リロード時間
    pub reload: f32,
    /// 攻撃ディレイ (発射体数が上限以下のときに加算される)
    pub delay: f32,
    /// 単発武器のディレイ範囲 (下側)
    pub min_delay: f32,
    /// 単発武器のディレイ範囲 (上側)
    pub max_delay: f32,
    /// 武器フラグ (bit1 = オートマチック。クリティカル項の割算条件も同じビット)
    pub flags: u8,
    /// 武器フラグ 2 (bit9 が自動武器係数の適用条件の片方)
    pub alt_flags: u32,
    /// クリティカルダメージ
    pub crit_damage: f32,
    /// クリティカル倍率 (整数フィールドの float 化)
    pub crit_multiplier: f32,
}

impl ExpectedDamageWeapon {
    /// オートマチック武器か (フラグ bit1)。
    pub fn is_automatic(&self) -> bool {
        (self.flags >> 1) & 1 == 1
    }

    /// フラグ 2 の bit9。
    pub fn alt_flag_bit9(&self) -> bool {
        (self.alt_flags >> 9) & 1 == 1
    }
}

/// パークの武器ダメージエントリポイント適用フック。
/// 引数は対象武器と、原典が参照渡しで書き換えるダメージ値。
/// パーク実行時そのものは後続フェーズの担当で、ここでは原典の
/// 呼び出し位置と引数だけを再現する (呼び出し側が捕捉した
/// アクター文脈で適用すること)。
pub type WeaponDamagePerkHook<'a> = dyn Fn(&ExpectedDamageWeapon, &mut f32) + 'a;

/// 期待ダメージ評価の入力。
pub struct ExpectedDamageInput<'a> {
    pub attacker: &'a dyn ActorValues,
    /// None は武器なし (素手攻撃そのもの)
    pub weapon: Option<&'a ExpectedDamageWeapon>,
    /// 武器コンディション (割合)。原典の第 3 引数で、条件係数を
    /// 適用した後は攻撃時間の入れ物として再利用される
    pub condition: f32,
    /// パーク修正を適用するか
    pub apply_perks: bool,
    /// パークフック (apply_perks が真で Some のときに呼ばれる)
    pub perk_hook: Option<&'a WeaponDamagePerkHook<'a>>,
    /// 攻撃者がクリーチャーか (素手分岐でクリーチャーダメージを使う)
    pub is_creature: bool,
    /// クリーチャーダメージ (整数)
    pub creature_damage: i32,
    /// 攻撃者がプレイヤーか (プレイヤーには単発/自動のディレイ調整が掛からない)
    pub is_player: bool,
}

/// 期待ダメージ評価 (原典の DPS 評価関数)。
///
/// 合成: 基礎ダメージへ種別ごとのコンディション係数とスキル係数を掛け、
/// パーク修正 (任意) を挟み、攻撃時間 (発射レート係数・ジャム係数・
/// リロード・ディレイ・単発/自動調整) を組み立て、最後に
/// `(クリティカル倍率 * クリティカル期待項 + ダメージ) * 発射体数 / 攻撃時間`。
/// 乱数は使わない。
pub fn expected_damage(input: &ExpectedDamageInput, s: &CombatSettings) -> f32 {
    let attacker = input.attacker;
    let mut condition = input.condition;
    if condition <= 0.0 {
        return 0.0;
    }
    let mut result = 0.0f32;
    let mut damage = 0.0f32;
    let mut bonus = 0.0f32;
    let mut count: i32 = 1;
    let mut multiplier = condition;
    let mut index = round_to_step(condition * 10.0, 1.0) as i32;
    if let Some(w) = input.weapon {
        damage = w.base_damage * s.get("fDamageWeaponMult");
        if let Some(extra) = w.extra_damage {
            damage += extra;
        }
        match w.weapon_type {
            -1 | 0 => {}
            1 | 2 => {
                damage = (s.get("fDamageMeleeWeapCondMult") * condition
                    + s.get("fDamageMeleeWeapCondBase"))
                    * damage;
            }
            10 | 11 => {
                if let Some(extra) = w.extra_damage {
                    condition = extra;
                    damage = s.get("fDamageWeaponMult") * condition;
                }
                multiplier = 1.0;
                index = 10;
            }
            _ => {
                count = w.projectiles as i32;
                damage = (s.get("fDamageGunWeapCondMult") * condition
                    + s.get("fDamageGunWeapCondBase"))
                    * damage;
            }
        }
        damage = ((attacker.av(w.skill_av) / 100.0) * s.get("fDamageSkillMult")
            + s.get("fDamageSkillBase"))
            * damage;
        if input.apply_perks {
            if let Some(hook) = input.perk_hook {
                hook(w, &mut damage);
            }
        }
        // 攻撃時間の組み立て (原典では condition の入れ物を再利用する)
        condition = w.rate;
        condition = condition_rate_of_fire_factor(index, s) * condition;
        if w.weapon_type != 10 && w.weapon_type != 11 {
            let reload = w.reload;
            condition += condition_jam_factor(index, s) * count as f32 * reload;
        }
        let projectiles = count as f32;
        condition = projectiles / condition;
        if count <= s.get_int("iMinClipSizeToAddReloadDelay") {
            condition += w.delay;
        }
        if !input.is_player {
            match w.weapon_type {
                3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => {
                    if !w.is_automatic() {
                        let mut average = (w.max_delay + w.min_delay) * 0.5;
                        let inverse = 1.0 / w.rate;
                        if average > inverse {
                            average -= inverse;
                            condition += projectiles * average;
                        }
                    }
                    if w.is_automatic() || w.alt_flag_bit9() {
                        let base = s.get("fAutomaticWeaponBurstCooldownTime");
                        condition = ((base + s.get("fAutomaticWeaponBurstFireTime")) / base)
                            * condition;
                    }
                }
                _ => {}
            }
        }
        let chance = attacker.av(av::CRIT_CHANCE);
        bonus = multiplier * chance * w.crit_damage * 0.01;
        if (w.flags & 2) != 0 && w.rate != 0.0 {
            bonus /= w.rate;
        }
    } else {
        let mut use_unarmed_skill = true;
        if input.is_creature {
            damage = input.creature_damage as f32;
            use_unarmed_skill = false;
        }
        if use_unarmed_skill {
            damage = attacker.av(av::UNARMED_DAMAGE) * s.get("fUnarmedDamageMult");
            damage += (attacker.av(av::SKILL_UNARMED) / 100.0) * s.get("fDamageSkillMult");
        } else {
            condition = s.get("fUnarmedCreatureDPSMult");
        }
        if use_unarmed_skill {
            condition = s.get("fUnarmedNPCDPSMult");
        }
    }
    let critical_multiplier = input.weapon.map(|w| w.crit_multiplier).unwrap_or(0.0);
    if condition != 0.0 {
        let numerator = (critical_multiplier * bonus + damage) * count as f32;
        result = numerator / condition;
    }
    result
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
    let mut damage = paper_damage(input, s);
    // クリティカル: 確率% = AV[14] * CRDT 倍率 (seam S-crit-comp)
    let critical = if let Some(w) = input.weapon {
        let chance_pct = input.attacker.map(|a| a.av(av::CRIT_CHANCE)).unwrap_or(0.0) * w.crit_chance_mult;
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
            rating: 9.0,
            flags: 0,
            is_current_weapon: false,
            effect_scale: None,
        }
    }

    /// 紙面ダメージ入力のシーム既定値 (double 定数 0.01 はテスト側の入力)。
    fn paper_input<'a>(
        attacker: Option<&'a dyn ActorValues>,
        weapon: Option<&'a WeaponAttack>,
    ) -> PaperDamageInput<'a> {
        PaperDamageInput {
            attacker,
            weapon,
            external_mult: 1.0,
            skip_effect: false,
            unarmed_cond_base: 0.0,
            unarmed_cond_mult: 0.0,
            bonus_add: 0.0,
            skill_scale: 0.01,
            default_skill: 0.0,
            final_scale_value: 1.0,
            final_scale_blocked: false,
        }
    }

    #[test]
    fn gun_condition_factor_endpoints() {
        let s = esm_settings();
        // 満コンディションで 0.34 * 1 + 0.66 = 1.0、最低で 0.66
        assert_eq!(condition_factor(3, 1.0, false, 0.0, 0.0, &s), 1.0);
        assert_eq!(condition_factor(3, 0.0, false, 0.0, 0.0, &s), 0.66);
        // 近接は 0.5c + 0.5
        assert_eq!(condition_factor(1, 1.0, false, 0.0, 0.0, &s), 1.0);
        assert_eq!(condition_factor(2, 0.0, false, 0.0, 0.0, &s), 0.5);
        // 投擲は 1.0 固定
        assert_eq!(condition_factor(10, 0.3, false, 0.0, 0.0, &s), 1.0);
        // 素手系: 現在武器なら 1.0、それ以外は設定ペアの線形合成
        assert_eq!(condition_factor(0, 0.5, true, 0.2, 0.5, &s), 1.0);
        assert_eq!(condition_factor(0, 0.5, false, 0.2, 0.5, &s), 0.45);
        assert_eq!(condition_factor(0xff, 0.5, false, 0.2, 0.5, &s), 0.45);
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
        let input = paper_input(Some(&atk), Some(&w));
        // 正典合成: base = rating 9.0 * 1.0; factor は種別 3 では腕係数なしで
        // adjusted = 100 * 0.01 * 0.5 * 1 + 0.5 = 1.0; cond = 1.0
        // ((0 + 9.0) * 1.0 + 0) * 1.0 = 9.0
        let d = paper_damage(&input, &s);
        assert!((d - 9.0).abs() < 1e-6, "got {d}");
    }

    #[test]
    fn paper_damage_pistol_zero_skill_and_condition() {
        let s = esm_settings();
        let atk = gun_attacker(0.0);
        let mut w = pistol();
        w.condition = 0.0;
        let input = paper_input(Some(&atk), Some(&w));
        // cond = 0.66; adjusted = 0 * ... + 0.5 = 0.5; factor = 0.5 * 0.66 = 0.33
        // (0 + 9.0) * 0.33 = 2.97
        let d = paper_damage(&input, &s);
        assert!((d - 2.97).abs() < 1e-4, "got {d}");
    }

    #[test]
    fn paper_damage_melee_final_scale() {
        let s = esm_settings();
        let atk = AvSet::new()
            .set(av::SKILL_MELEE_WEAPONS, 50.0)
            .set(av::MELEE_DAMAGE, 3.0)
            .set(av::LEFT_ATTACK_CONDITION, 100.0)
            .set(av::RIGHT_ATTACK_CONDITION, 100.0);
        let mut w = pistol();
        w.weapon_type = 1;
        w.skill_av = av::SKILL_MELEE_WEAPONS;
        w.rating = 10.0;
        w.flags = 2;
        let mut input = paper_input(Some(&atk), Some(&w));
        input.final_scale_value = 2.0;
        // base 10; cond 1.0; bonus 3; arm factor 0.2 + 0.8 * 1 = 1.0;
        // adjusted = 50 * 0.01 * 0.5 * 1 + 0.5 = 0.75
        // ((10 * 0.75) + 3) * 2.0 = 21.0
        let d = paper_damage(&input, &s);
        assert!((d - 21.0).abs() < 1e-6, "got {d}");
        // finalScale がグローバル条件で抑止されると 1.0 のまま
        input.final_scale_blocked = true;
        let d = paper_damage(&input, &s);
        assert!((d - 10.5).abs() < 1e-6, "got {d}");
    }

    #[test]
    fn paper_damage_unarmed_and_kind_minus_one() {
        let s = esm_settings();
        let atk = AvSet::new()
            .set(av::SKILL_UNARMED, 60.0)
            .set(av::SKILL_SMALL_GUNS, 30.0)
            .set(av::UNARMED_DAMAGE, 2.0)
            .set(av::LEFT_ATTACK_CONDITION, 100.0)
            .set(av::RIGHT_ATTACK_CONDITION, 100.0);
        // 種別 0 (現在武器でない): cond は設定ペア 0.2 + 0.5 * 0.5 = 0.45、
        // 種別 0 では adjustedFactor の調整なし
        let mut w = pistol();
        w.weapon_type = 0;
        w.skill_av = av::SKILL_UNARMED;
        w.rating = 4.0;
        w.condition = 0.5;
        let mut input = paper_input(Some(&atk), Some(&w));
        input.unarmed_cond_base = 0.2;
        input.unarmed_cond_mult = 0.5;
        // (4.0 * (1.0 * 0.45) + 2.0) = 3.8
        let d = paper_damage(&input, &s);
        assert!((d - 3.8).abs() < 1e-6, "got {d}");
        // 種別 -1: 腕係数は使われず (符号なし比較で範囲外)、調整は入る
        w.weapon_type = 0xff;
        w.skill_av = av::SKILL_SMALL_GUNS;
        w.rating = 8.0;
        let mut input = paper_input(Some(&atk), Some(&w));
        input.unarmed_cond_base = 0.2;
        input.unarmed_cond_mult = 0.5;
        // adjusted = 30 * 0.01 * 0.5 * 1 + 0.5 = 0.65; factor = 0.65 * 0.45
        // 8.0 * 0.2925 + 2.0 = 4.34
        let d = paper_damage(&input, &s);
        assert!((d - 4.34).abs() < 1e-4, "got {d}");
        // 武器なし: rating 1.0、bonus は AV[56]
        let input = paper_input(Some(&atk), None);
        let d = paper_damage(&input, &s);
        assert!((d - 3.0).abs() < 1e-6, "got {d}");
        // owner 無し: skill は既定グローバル値、bonus なし
        let w2 = pistol();
        let mut input = paper_input(None, Some(&w2));
        input.default_skill = 40.0;
        // adjusted = 40 * 0.01 * 0.5 + 0.5 = 0.7; 9.0 * 0.7 = 6.3
        let d = paper_damage(&input, &s);
        assert!((d - 6.3).abs() < 1e-4, "got {d}");
    }

    #[test]
    fn dr_caps_at_max_armor_rating() {
        let s = esm_settings();
        assert!((apply_damage_resistance(100.0, 90.0, &s) - 15.0).abs() < 1e-4);
        assert!((apply_damage_resistance(100.0, 24.0, &s) - 76.0).abs() < 1e-4);
    }

    fn damage_weapon() -> ExpectedDamageWeapon {
        ExpectedDamageWeapon {
            base_damage: 9.0,
            extra_damage: None,
            weapon_type: 3,
            projectiles: 1,
            skill_av: av::SKILL_SMALL_GUNS,
            rate: 2.0,
            reload: 1.5,
            delay: 0.5,
            min_delay: 0.2,
            max_delay: 0.4,
            flags: 0,
            alt_flags: 0,
            crit_damage: 9.0,
            crit_multiplier: 1.0,
        }
    }

    #[test]
    fn expected_damage_gun_full_condition() {
        let s = CombatSettings::with_static_defaults();
        let atk = gun_attacker(100.0);
        let w = damage_weapon();
        let input = ExpectedDamageInput {
            attacker: &atk,
            weapon: Some(&w),
            condition: 1.0,
            apply_perks: false,
            perk_hook: None,
            is_creature: false,
            creature_damage: 0,
            is_player: false,
        };
        // damage = 9 * (1*1+0) = 9; skill (100/100)*1.8+0.2 = 2.0 -> 18
        // index 10 -> rate factor 1.0, jam 0.0; time = 1/2 + delay 0.5 = 1.0
        // bonus = 1.0 * 5 * 9 * 0.01 = 0.45; result = (1*0.45+18)*1/1.0
        let d = expected_damage(&input, &s);
        assert!((d - 18.45).abs() < 1e-5, "got {d}");
    }

    #[test]
    fn expected_damage_unarmed_uses_npc_dps_divisor() {
        let s = CombatSettings::with_static_defaults();
        let atk = AvSet::new()
            .set(av::UNARMED_DAMAGE, 4.0)
            .set(av::SKILL_UNARMED, 50.0);
        let input = ExpectedDamageInput {
            attacker: &atk,
            weapon: None,
            condition: 1.0,
            apply_perks: false,
            perk_hook: None,
            is_creature: false,
            creature_damage: 0,
            is_player: false,
        };
        // damage = 4*0.5 + (50/100)*1.8 = 2.9; divisor = fUnarmedNPCDPSMult 1.57
        let d = expected_damage(&input, &s);
        assert!((d - 2.9 / 1.57).abs() < 1e-5, "got {d}");
    }

    #[test]
    fn expected_damage_zero_condition_is_zero() {
        let s = CombatSettings::with_static_defaults();
        let atk = gun_attacker(100.0);
        let w = damage_weapon();
        let input = ExpectedDamageInput {
            attacker: &atk,
            weapon: Some(&w),
            condition: 0.0,
            apply_perks: false,
            perk_hook: None,
            is_creature: false,
            creature_damage: 0,
            is_player: false,
        };
        assert_eq!(expected_damage(&input, &s), 0.0);
    }
}
