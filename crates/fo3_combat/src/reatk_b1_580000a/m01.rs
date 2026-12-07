//! Formulas and small evaluators, first group (addresses in MAPPING.md).
//! Unidentified globals are seam parameters; nothing is invented.

/// 00580d50 settings seam, in body order.
pub struct DistanceSettings {
    pub base: f32, pub base_scale: f64, pub boost_mult: f64, pub pow_exp: f32,
    pub no_dir_coeff: f32, pub count_coeff: f32, pub first_coeff: f32,
    pub skill_offset: f32, pub skill_coeff: f32,
}
/// 00580d50
pub fn distance_formula(kind: i32, distance: f32, percent: i32, skill: i32, scale_count: i32, contribution: f32, boosted: bool, s: &DistanceSettings) -> i32 {
    let mut base = s.base;
    let direction = kind > 0;
    let mut base_scale = s.base_scale;
    if boosted { base_scale *= s.boost_mult; }
    let scale = base_scale as f32;
    let mut normalized = (scale - distance) / scale;
    normalized = if normalized > 0.0 { normalized } else { 0.0 };
    // Canon: double power = (float)pow(normalized, exp) — the pow result is
    // rounded to float before any further use.
    let power = ((normalized as f64).powf(s.pow_exp as f64) as f32) as f64;
    let mut scaled_power = power as f32;
    if !direction { scaled_power = (s.no_dir_coeff as f64 * power) as f32; }
    let count = s.count_coeff as i32 * scale_count;
    let mut first = count as f32;
    first *= s.first_coeff * scaled_power;
    first = if first > 0.0 { first } else { 0.0 };
    let factor = (skill as f32 + s.skill_offset) * s.skill_coeff;
    let mut second = (power * contribution as f64 * factor as f64 * ((100 - percent) / 100) as f64) as f32;
    second = if second > 0.0 { second } else { 0.0 };
    base = first + base + second;
    if base < 1.0 && base > 0.0 { return 1; }
    base as i32
}

/// 00580ef0 settings seam (24 values, body order).
pub struct HitSettings {
    pub base_result: f32, pub range_init: f32, pub weapon_base: f32, pub weapon_stat: f32,
    pub third_coeff: f32, pub range_mult: f32, pub sight_mult: f32, pub cond_coeff: f32,
    pub extra_coeff: f32, pub bonus_base: f32, pub spread_add: f32, pub factor_other: f32,
    pub factor_sight: f32, pub rate_a: f32, pub rate_b: f32, pub scale_lo: f32,
    pub scale_hi: f32, pub range_boost: f32, pub pow_exp: f32, pub auto_mult: f32,
    pub status1: f32, pub status2: f32, pub rate_status: f32, pub multi_coeff: f32,
}
/// 00580ef0: outputs via (out1, out2, out3). The divisor 10.0 is the annotated
/// value of the shared double constant in the canon bodies.
#[allow(clippy::too_many_arguments)]
pub fn hit_formula(skill: i32, penalty: i32, limb: i32, damage: i32, distance: f32, spread: i32, resistance: i32, automatic: bool, stat: i32, flag10: bool, flag11: bool, flag12: bool, flag13: bool, flag14: bool, bonus: i32, count: i32, flag17: bool, flag18: bool, ty: i32, s: &HitSettings, out1: &mut f32, out2: &mut f32, out3: &mut f32) -> i32 {
    let mut result = s.base_result;
    let i13: i32 = if flag14 { 1 } else { 0 };
    let i14: i32 = if flag13 { 1 } else { 0 };
    let i18: i32 = if flag18 { 1 } else { 0 };
    let mut status = 0.0f32;
    if ty == 1 { status = s.status1; } else if ty == 2 { status = s.status2; }
    let rate_sum: f64 = 1.0 + i13 as f64 * s.rate_a as f64 + i14 as f64 * s.rate_b as f64 + i18 as f64 * s.rate_status as f64 + status as f64;
    let scale = (s.scale_lo as f64 + (s.scale_hi - s.scale_lo) as f64 * (skill as f64 / 10.0)) as f32;
    let rate = (rate_sum * scale as f64) as f32;
    let dmg = if automatic { 0 } else { damage };
    let limb_flag: i32 = if limb > 0 { 1 } else { 0 };
    let penalty_flag: i32 = if flag11 { 1 } else { 0 };
    let sight_flag: i32 = if flag12 { 1 } else { 0 };
    let other_flag: i32 = if flag10 { 1 } else { 0 };
    let mut range_init = s.range_init as f64;
    if flag17 { range_init *= s.range_boost as f64; }
    let mut range = range_init as f32;
    range = (range - distance) / range;
    let clamped = if range > 0.0 { range } else { 0.0 };
    let range_squared = (clamped as f64).powf(s.pow_exp as f64) as f32;
    let mut range_bonus = range_squared;
    if limb_flag == 0 && ty != 1 { range_bonus = s.range_mult * range_squared; }
    let weapon = other_flag as f32 * (stat as f32 * s.weapon_stat + s.weapon_base);
    let mut mult = 1.0f32;
    if sight_flag != 0 { mult = s.sight_mult; }
    mult *= weapon;
    // Canon: (int)setting * bonus is an integer product, converted to float
    // only when added to mult.
    let extra = (mult + (s.bonus_base as i32 * bonus) as f32) * (s.extra_coeff * range_bonus);
    let e2 = if extra > 0.0 { extra } else { 0.0 };
    *out1 = e2;
    // Canon factor: 1.0 + other*coeff + (double)(sight*coeff), summed in
    // double and rounded to float once.
    let factor = (1.0f64 + (other_flag as f32 * s.factor_other) as f64 + (sight_flag as f32 * s.factor_sight) as f64) as f32;
    let condition = (spread as f32 + s.spread_add) * s.cond_coeff;
    let resist = ((100 - resistance) / 100) as f32;
    let multiple: f64 = if count > 1 { 1.0 + (count - 1) as f64 * s.multi_coeff as f64 } else { 1.0 };
    // Canon base: skill(int) * rangeSquared(double) * factor * condition *
    // resist * (float)multiple, the whole chain in double, rounded to float.
    let base = (dmg as f64 * range_squared as f64 * factor as f64 * condition as f64 * resist as f64 * (multiple as f32) as f64) as f32;
    let mut b2 = if base > 0.0 { base } else { 0.0 };
    if automatic { b2 = s.auto_mult * b2; }
    *out2 = b2;
    let mut third = range_squared * rate;
    third = (third - penalty_flag as f32 * penalty as f32) * s.third_coeff;
    *out3 = third;
    result = result + e2 + b2 + third;
    if result < 1.0 && result > 0.0 { return 1; }
    result as i32
}

/// 00581310: entry settings default to 0.0 when absent; an absent setting
/// writes 0.0 into the shared fallback slot (`fallback`) and reads it back.
/// Read order: slot1, slot0, combine, slot3, slot2.
pub fn entry_pair(entry: [Option<f32>; 4], fallback: &mut f32, mut combine: impl FnMut(f32, f32) -> f32, mut rand: impl FnMut() -> u32) -> (f32, f32) {
    fn read(slot: Option<f32>, fallback: &mut f32) -> f32 {
        match slot {
            Some(v) => v,
            None => {
                *fallback = 0.0;
                *fallback
            }
        }
    }
    let r1 = read(entry[1], fallback);
    let r0 = read(entry[0], fallback);
    let out_a = combine(r0, r1);
    let r3 = read(entry[3], fallback);
    let r2 = read(entry[2], fallback);
    let a = r2;
    let b = r3;
    let i = rand();
    // Canon: (b - a) * (float)(unsigned)i is a float product, then the
    // double constant is applied and the sum formed in double.
    let mid = (b - a) * (i as f32);
    let out_b = (a as f64 + mid as f64 * 2.3283064365386963e-10) as f32;
    (out_a, out_b)
}

/// 00581f40 fields seam.
pub struct NumericParts {
    pub signed_byte: i32, pub f80: f32, pub f84: f32, pub f88: f32,
    pub base_coeff: f32, pub base_add: f32, pub mult_first: f32,
    pub mult_second: f32, pub mult_final: f32,
}
/// 00581f40
pub fn numeric_total(d: &NumericParts, percent: i32, use_first: bool, include88: bool, include80: bool, include84: bool, include_final: bool) -> f32 {
    let scale = (percent as f64 / 100.0) as f32;
    let value80 = if include80 { d.f80 } else { 0.0 };
    let value84 = if include84 { d.f84 } else { 0.0 };
    let value88 = if include88 { d.f88 } else { 0.0 };
    let base = d.base_coeff * scale + d.base_add;
    let mut result = base + (d.signed_byte as f32 + value80 + value84 + value88);
    let multiplier = if use_first { d.mult_first } else { d.mult_second };
    result *= multiplier;
    let final_multiplier = if include_final { d.mult_final } else { 1.0 };
    result *= final_multiplier;
    result
}

/// 00582040 fields seam.
pub struct ChanceObj { pub chance: i8, pub f90: f32, pub f94: f32, pub f100: f32, pub f104: f32 }
/// 00582040: the second bonus slot overwrites the first in the canon (a
/// reference reused as scratch); the sum uses both read values in order.
pub fn chance_roll(obj: &ChanceObj, scale: f32, use90: bool, use94: bool, disabled: bool, threshold: f32, mut rand: impl FnMut() -> u32) -> bool {
    if disabled { return false; }
    let chance = obj.chance as f32;
    if chance == 0.0 { return false; }
    if chance >= threshold { return true; }
    let a = if use90 { obj.f90 } else { 0.0 };
    let bonus = if use94 { obj.f94 } else { 0.0 };
    let c = obj.f100;
    let d = obj.f104;
    let roll = rand() % 100;
    let val = (1.0 - scale) * d + c;
    let total = val + (bonus + a) + chance;
    (roll as f32) <= total
}

/// 005821e0 weights and settings seams.
pub struct ChoiceWeights { pub first_alt: f32, pub first_default: f32, pub second_alt: f32, pub second_default: f32 }
pub struct ChoiceSettings { pub weight_scale: f32, pub third_weight: f32, pub ref_lo: f64, pub ref_hi: f64 }
fn random_weight(weight: f32, scale: f32, rand: &mut impl FnMut() -> u32) -> f32 {
    let value = rand();
    let roll = value - (value / 5) * 5 + 1;
    weight * scale * roll as f32
}
/// 005821e0: generator seam called in body order (first, second, third,
/// then up to two fallback rolls).
#[allow(clippy::too_many_arguments)]
pub fn weighted_choice(w: &ChoiceWeights, second_alt: bool, first_alt: bool, current: f32, reference: f32, double_third: bool, suppress_first: bool, input_mask: u32, fallback_chance: i8, s: &ChoiceSettings, mut rand: impl FnMut() -> u32) -> u16 {
    let mut choice: u16 = 0;
    let mut first = random_weight(if first_alt { w.first_alt } else { w.first_default }, s.weight_scale, &mut rand);
    let mut second = random_weight(if second_alt { w.second_alt } else { w.second_default }, s.weight_scale, &mut rand);
    let mask = input_mask as u8;
    if (mask & 2) != 0 || suppress_first { first = 0.0; }
    if (mask & 1) != 0 { second = 0.0; }
    let third = random_weight(if double_third { s.third_weight } else { 1.0 }, s.weight_scale, &mut rand);
    if (first >= second && first > third) || (current as f64) < (reference as f64) * s.ref_lo {
        choice = 2;
    } else if second > first && second > third && (current as f64) > (reference as f64) * s.ref_hi {
        choice = 1;
    } else {
        let mut roll = (rand() % 100) as f32;
        if roll <= fallback_chance as f32 {
            roll = (rand() % 100) as f32;
            if roll <= 49.0 {
                if (mask & 4) == 0 { choice = 4; }
            } else if (mask & 8) == 0 { choice = 8; }
        }
    }
    choice
}

/// 00582640 settings seam.
pub struct AmmoSettings { pub melee_mult: f32, pub gun_a: f32, pub gun_b: f32, pub gun_default: f32 }
/// 00582640
pub fn ammo_value(flag7: bool, value148: f32, weapon_type: u8, ammo_count: u16, s: &AmmoSettings) -> f32 {
    let mut mult = 1.0f32;
    if flag7 {
        mult = value148;
    } else if weapon_type <= 2 {
        mult = s.melee_mult;
    } else if (3..=9).contains(&weapon_type) {
        match weapon_type {
            8 | 9 => mult = s.gun_a,
            4 | 7 => mult = s.gun_b,
            _ => mult = s.gun_default,
        }
    }
    ammo_count as f32 * mult
}

/// 00582750 settings seam.
pub struct CapSettings { pub scale_const: f64, pub mult_a: f32, pub add_b: f32, pub mult_first: f32, pub mult_second: f32, pub cap: f32 }
/// 00582750
pub fn scaled_cap(value: i32, first: bool, second: bool, s: &CapSettings) -> f32 {
    let temp = value as f64 * s.scale_const;
    let base = (temp * s.mult_a as f64 + s.add_b as f64) as f32;
    let multiplier = if first { s.mult_first } else if second { s.mult_second } else { 1.0 };
    let result = base * multiplier;
    if result < s.cap { result } else { s.cap }
}

/// 00582a60 settings seam: hi/lo are (a, b, c, d) per flag branch.
pub struct CurveSettings { pub hi: [f32; 4], pub lo: [f32; 4], pub clamp_hi: f64 }
/// 00582a60
pub fn lerp_curve(x: f32, flag: bool, s: &CurveSettings) -> f32 {
    let (a, b, c, d) = if flag {
        (s.hi[0], s.hi[1], s.hi[2], s.hi[3])
    } else {
        (s.lo[0], s.lo[1], s.lo[2], s.lo[3])
    };
    let t = (x.abs() - d) / (c - d);
    let u = if t > 0.0 { t } else { 0.0 };
    let v = if (u as f64) > s.clamp_hi { 1.0 } else { u };
    b + (a - b) * v
}

/// 005838a0: absent source reads scale 0.0.
pub fn source_scale(source_scale: Option<f32>, value: f32, coeff: f32, add: f32) -> f32 {
    let scale = source_scale.unwrap_or(0.0);
    (coeff * value + add) * scale
}

/// 00583920: input is (actor-value result is via closure; percent byte).
pub fn actor_amount(data: Option<(f32, u8)>, amount: f32, mut get_av: impl FnMut(i32) -> f32) -> f32 {
    let mut result = 0.0f32;
    if let Some((_, byte)) = data {
        let scale = byte as f32 * 0.01;
        let value = get_av(0x10);
        if value <= 0.0 { result = amount; }
        else if scale > 0.0 { result = amount / (value * scale) * 100.0; }
    }
    result
}

/// 005844d0: constants annotated in the canon body (10.0 / 0.03162 / 1.5 /
/// 0.25). The rounding callee is a seam closure.
pub fn round_scale(value: f32, level: f32, mut round: impl FnMut(f32, f32) -> f32) -> f32 {
    let mut result = value;
    let mut scale = (level as f64 / 10.0) as f32;
    if scale < 0.0 { scale = 10.0; }
    if value > 0.0 {
        scale = (scale as f64).powf(1.5) as f32;
        result = value * 0.25 + value * (1.0 - 0.25) * 0.03162 * scale;
    }
    let r = result.abs();
    if r >= 1.0 { round(result, 1.0) } else { result }
}
