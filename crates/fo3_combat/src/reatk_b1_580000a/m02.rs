//! Formulas and state updates, second group (addresses in MAPPING.md).

/// 005845b0 settings seam, body order.
pub struct ResistSettings {
    pub level_cap: f32, pub mult_sum1: f32, pub mult_sum2: f32, pub av_coeff: f64,
    pub ratio_lo: f32, pub level_coeff: f32, pub ratio_boost: f32,
    pub level_boost: f32, pub ratio_default: f32, pub flag_a_mult: f32,
}
/// 005845b0: callees are seams (resistance query, perk query, actor value).
#[allow(clippy::too_many_arguments)]
pub fn resist_formula(level: f32, flag_a: bool, flag_b: bool, flag_c: bool, skip: bool, s: &ResistSettings, mut resist: impl FnMut(i32) -> f32, mut has_perk: impl FnMut(i32) -> bool, mut get_av: impl FnMut(i32) -> f32) -> f32 {
    let mut level = if level > s.level_cap { s.level_cap } else { level };
    let sum = (1.0 - resist(30)) + (1.0 - resist(29));
    let mut mult = 1.0f32;
    if sum == 1.0 { mult = s.mult_sum1; } else if sum == 2.0 { mult = s.mult_sum2; }
    if !skip && has_perk(0x48) { mult = 1.0; }
    let value = (get_av(0x15) as f64 * s.av_coeff) as f32;
    let mut ratio = (s.ratio_lo + level) / (s.level_cap - s.ratio_lo);
    level = s.level_coeff * value * mult;
    if flag_c && flag_b {
        ratio *= s.ratio_boost;
        level *= s.level_boost;
    } else {
        ratio *= s.ratio_default;
    }
    level = (1.0 - ratio) * level;
    if flag_a { level *= s.flag_a_mult; }
    if level < 0.0 { return 0.0; }
    level
}

/// 00584860 settings seam.
pub struct SkillSettings { pub bonus_hi: f32, pub bonus_lo: f32, pub extra_coeff: f32, pub cap_hi: f32, pub cap_lo: f32 }
/// 00584860: output written only when the rounded new value does not exceed
/// the rounded old value. Rounding callee is a seam closure.
pub fn skill_value(skill: i32, a: f32, b: f32, output: Option<&mut i32>, s: &SkillSettings, mut round: impl FnMut(f32, f32) -> f32) -> f32 {
    let a = (a as f64 / 10.0) as f32;
    let b = (b as f64 / 10.0) as f32;
    let skill_value = skill as f32;
    let bonus = ((s.bonus_hi - s.bonus_lo) * skill_value) as f64 / 100.0;
    let bonus = bonus as f32;
    let extra = (if a < b { a } else { b }) * s.extra_coeff;
    // Canon: double range = (float)(cap_hi - cap_lo) — the subtraction is
    // performed in float, then widened.
    let range = (s.cap_hi - s.cap_lo) as f64;
    let cap = (range * skill_value as f64 / 100.0 + s.cap_lo as f64) as f32;
    let high = if a > b { a } else { b };
    let total = high + s.bonus_lo + bonus + extra;
    let result = if total < cap { total } else { cap };
    if let Some(target) = output {
        let old_value = round(high * 100.0, 1.0) as i32;
        let new_value = round(result * 100.0, 1.0) as i32;
        if new_value <= old_value {
            *target = ((high as f64 + 0.10000000149011612 - s.cap_lo as f64) * 100.0 / range) as i32;
        }
    }
    (result as f64 * 10.0) as f32
}

/// 00584aa0 settings seam (setting reads are passed as values).
pub struct DualSettings {
    pub base_coeff: f32, pub exp_base: f32, pub second_divisor: f32,
    pub mod_a: f32, pub mod_b: f32, pub alt_first: f32, pub alt_second: f32,
    pub mod_c: f32, pub mod_d: f32, pub mod_e: f32, pub shared: f32,
}
/// 00584aa0: two outputs; mode 5 falls through into the mode-3 adjustment.
/// Mode 4's first output is computed from the *second* output, as in the canon.
#[allow(clippy::too_many_arguments)]
pub fn dual_adjust(first: &mut f32, second: &mut f32, divisor: f32, numerator: f32, mode: i32, alternate: bool, primary: f32, secondary: f32, tertiary: f32, skip: bool, s: &DualSettings) {
    let base = s.base_coeff * numerator / divisor;
    let exponent = 1.0f32 / (s.exp_base + 1.0);
    let scaled = (base as f64).powf(exponent as f64) as f32;
    *first = scaled;
    *second = scaled / s.base_coeff / s.second_divisor;
    match mode {
        1 => {
            if alternate {
                if !skip {
                    *first += s.alt_first * secondary * *first;
                    *second += s.alt_second * secondary * *second;
                }
                return;
            }
            if !skip {
                *first += s.mod_a * primary * *first;
                *second += s.mod_b * primary * *second;
            }
        }
        2 => {
            if !alternate { return; }
            if !skip {
                *first += s.alt_first * secondary * *first;
                *second += s.alt_second * secondary * *second;
            }
        }
        5 => {
            if alternate && !skip {
                let extra = s.mod_c as f64 * tertiary as f64 * *first as f64;
                *first = (s.mod_d as f64 * secondary as f64 * *first as f64 + extra + *first as f64) as f32;
                let extra2 = s.mod_c as f64 * tertiary as f64 * *second as f64;
                *second = (s.mod_e as f64 * secondary as f64 * *second as f64 + extra2 + *second as f64) as f32;
            } else {
                *first += s.shared * tertiary * *first;
                *second += s.shared * tertiary * *second;
            }
            *first += s.shared * tertiary * *first;
            *second += s.shared * tertiary * *second;
        }
        3 => {
            *first += s.shared * tertiary * *first;
            *second += s.shared * tertiary * *second;
        }
        4 => {
            if !alternate && !skip {
                let extra = s.mod_a as f64 * (*first as f64 * primary as f64);
                *first = (*second as f64 * tertiary as f64 * s.mod_c as f64 + extra + *first as f64) as f32;
                let extra2 = s.mod_b as f64 * (*second as f64 * primary as f64);
                *second = (*second as f64 * tertiary as f64 * s.mod_c as f64 + extra2 + *second as f64) as f32;
            } else {
                *first += s.shared * tertiary * *first;
                *second += s.shared * tertiary * *second;
            }
        }
        _ => {}
    }
}

/// 00584d20 settings seam.
pub struct SingleSettings { pub divisor: f32, pub plain_c8: f32, pub plain_bc: f32, pub mod_ac: f32, pub mod_c4: f32, pub mod_b8: f32 }
/// 00584d20: single-output sibling of the dual adjuster; mode 1 with the
/// alternate flag and mode 2 share the alternate branch, as in the canon.
#[allow(clippy::too_many_arguments)]
pub fn single_adjust(out: &mut f32, a: f32, b: f32, ty: i32, alternate: bool, primary: f32, secondary: f32, tertiary: f32, skip: bool, s: &SingleSettings) {
    let t = b / a / s.divisor;
    *out = t;
    match ty {
        1 => {
            if alternate {
                if !skip { *out = t * secondary * s.plain_c8 + t; }
                return;
            }
            if !skip { *out += *out * primary * s.mod_ac; }
        }
        2 => {
            if !alternate { return; }
            if !skip { *out = t * secondary * s.plain_c8 + t; }
        }
        3 => { *out = t * tertiary * s.plain_bc + t; }
        5 => {
            if alternate && !skip {
                let extra = s.mod_c4 as f64 * (*out as f64 * secondary as f64);
                *out = (*out as f64 * tertiary as f64 * s.mod_b8 as f64 + extra + *out as f64) as f32;
            } else {
                *out = t * tertiary * s.plain_bc + t;
            }
        }
        4 => {
            if !alternate && !skip {
                let extra = s.mod_ac as f64 * (*out as f64 * primary as f64);
                *out = (*out as f64 * tertiary as f64 * s.mod_b8 as f64 + extra + *out as f64) as f32;
            } else {
                *out = t * tertiary * s.plain_bc + t;
            }
        }
        _ => {}
    }
}

/// 00584e70 settings seam.
pub struct PowSettings { pub divisor: f32, pub recip: f32, pub plain_ec: f32, pub plain_e0: f32, pub mod_d0: f32, pub mod_e8: f32, pub mod_dc: f32 }
/// 00584e70: power-based sibling; mode 1 falls through into mode 2 when the
/// first flag is set, and modes 4/5 fall into their trailing adjustment.
#[allow(clippy::too_many_arguments)]
pub fn pow_adjust(out: &mut f32, a2: f32, a3: f32, ty: i32, b5: bool, f6: f32, f7: f32, f8: f32, b9: bool, s: &PowSettings) {
    let x = a3 / a2 / s.divisor;
    let y = 1.0f32 / s.recip;
    let r = (x as f64).powf(y as f64) as f32;
    *out = r;
    match ty {
        1 => {
            if !b5 {
                if !b9 { *out += *out * f6 * s.mod_d0; }
            } else if b5 && !b9 {
                *out += *out * f7 * s.plain_ec;
            }
        }
        2 => {
            if b5 && !b9 { *out += *out * f7 * s.plain_ec; }
        }
        3 => { *out += *out * f8 * s.plain_e0; }
        5 => {
            if b5 && !b9 {
                *out += *out * f7 * s.mod_e8 * f8 * s.mod_dc;
            } else {
                *out += *out * f8 * s.plain_e0;
            }
        }
        4 => {
            if !b5 && !b9 {
                *out += *out * f6 * s.mod_d0 * f8 * s.mod_dc;
            } else {
                *out += *out * f8 * s.plain_e0;
            }
        }
        _ => {}
    }
}

/// 00585650: an absent setting writes 0.0 into the shared fallback slot
/// (`fallback`) and reads it back.
pub fn scale_setting(scale: f32, setting: Option<f32>, fallback: &mut f32) -> f32 {
    let value = match setting {
        Some(v) => v,
        None => {
            *fallback = 0.0;
            *fallback
        }
    };
    scale * value
}

/// 00585e00 settings seam.
pub struct RotationSettings { pub sentinel: f64, pub lo: f64, pub hi: f64, pub identity: [f32; 4] }
fn rotation_get(values: &[f32], i: usize) -> f32 {
    if values.len() > i { values[i] } else { 0.0 }
}
fn rotation_limit(mut value: f32, s: &RotationSettings) -> f32 {
    if (value as f64) == s.sentinel { value = 0.0; }
    (if (value as f64) > s.lo { if (value as f64) < s.hi { value as f64 } else { s.hi } } else { s.lo }) as f32
}
/// 00585e00: reads slots 16, 15, 14 in that order; returns 1 when the built
/// quaternion differs from the identity seam in any component.
pub fn rotation_from_values(values: &[f32], s: &RotationSettings, mut build: impl FnMut(f32, f32, f32) -> [f32; 4]) -> i32 {
    let mut a = [0.0f32; 3];
    a[1] = rotation_get(values, 16);
    a[0] = rotation_get(values, 15);
    a[2] = rotation_get(values, 14);
    a[1] = rotation_limit(a[1], s);
    a[0] = rotation_limit(a[0], s);
    a[2] = rotation_limit(a[2], s);
    let q = build(a[1], a[0], a[2]);
    if q[0] != s.identity[0] || q[1] != s.identity[1] || q[2] != s.identity[2] || q[3] != s.identity[3] { return 1; }
    0
}

/// 00586470 state: six flag bytes in body order.
#[derive(Default)]
pub struct FadeState { pub f189: bool, pub f18a: bool, pub f18b: bool, pub f18c: bool, pub f18d: bool, pub f18e: bool }
/// 00586470
pub fn fade_toggle(st: &mut FadeState, on: bool, instant: bool, mut fade: impl FnMut(f32, bool, bool, bool, bool, bool)) {
    if on {
        if !st.f18e {
            let v = if instant { 0.0 } else { 1.0 };
            fade(v, true, true, true, true, true);
            st.f18e = on;
            st.f18b = true;
        }
    } else if st.f18e {
        st.f18e = false;
        let v = if instant { 0.0 } else { 1.0 };
        fade(v, true, true, true, true, false);
        st.f189 = true;
        st.f18b = true;
    }
}

/// 00586c30: two table calls in order with identical arguments.
pub fn dispatch_pair(a: i32, b: i32, c: i32, d: i32, mut first: impl FnMut(i32, i32, i32, i32), mut second: impl FnMut(i32, i32, i32, i32)) {
    first(a, b, c, d);
    second(a, b, c, d);
}

/// 00587100: scans indices -1..14, keeping the largest value in (0, 1].
pub fn best_fraction_index(mut get: impl FnMut(i32) -> f32) -> i32 {
    let mut best = 0.0f32;
    let mut index = -1i32;
    for i in -1..15 {
        let v = get(i);
        if v > 0.0 && v <= 1.0 && best < v {
            best = v;
            index = i;
        }
    }
    index
}

/// 00587660 settings seam for the two range helpers.
pub struct StickSettings { pub gx: f32, pub gy: f32, pub scale_const: f64, pub hi: f64, pub sat: f32, pub ratio: f64 }
pub struct StickState { pub values: Vec<f32>, pub x: f32, pub y: f32 }
fn stick_range(g: f32, s: &StickSettings) -> (f32, f32) {
    let tmp = (g as f64 * s.scale_const) as f32;
    let mut max = tmp;
    if tmp < 0.0 { max = 0.0; }
    if (max as f64) > s.hi { max = s.sat; }
    let min = (max as f64 * s.ratio) as f32;
    (min, max)
}
fn stick_set(st: &mut StickState, index: usize, value: f32) {
    if index < st.values.len() && st.values[index] != value {
        st.values[index] = value;
    }
}
/// 00587660
pub fn stick_normalize(st: &mut StickState, enabled: bool, mut new_x: f32, mut new_y: f32, s: &StickSettings) {
    if enabled {
        let (min_x, max_x) = stick_range(s.gx, s);
        let (min_y, max_y) = stick_range(s.gy, s);
        if new_x > max_x { new_x = max_x; } else if new_x < min_x { new_x = min_x; }
        if new_y > max_y { new_y = max_y; } else if new_y < min_y { new_y = min_y; }
        if new_x >= 0.0 {
            stick_set(st, 10, new_x / max_x);
            stick_set(st, 9, 0.0);
        } else {
            stick_set(st, 10, 0.0);
            stick_set(st, 9, new_x / min_x);
        }
        if new_y >= 0.0 {
            stick_set(st, 11, new_y / max_y);
            stick_set(st, 8, 0.0);
        } else {
            stick_set(st, 11, 0.0);
            stick_set(st, 8, new_y / min_y);
        }
        st.x = new_x;
        st.y = new_y;
    }
}

/// 00587eb0: index must be < 15 and (as unsigned) below the count.
pub fn bounded_get_15(values: &[f32], index: i32) -> f32 {
    if index < 15 && index >= 0 && (index as usize) < values.len() {
        values[index as usize]
    } else {
        0.0
    }
}
