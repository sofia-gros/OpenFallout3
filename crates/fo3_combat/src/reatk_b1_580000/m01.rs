//! Pure formulas (addresses in MAPPING.md). Globals are seam parameters.

/// 005813f0: base*(1+growth*level), randomised between (1-spread) and (1+spread) of base.
/// An absent setting writes 0.0 into the shared fallback slot (`fallback`)
/// and reads it back, as the canon setting helper does.
pub fn growth_random(level: i32, base_setting: Option<f32>, growth_setting: Option<f32>, mult1: f32, mult2: f32, spread: f32, fallback: &mut f32, mut rand: impl FnMut(u32) -> u32) -> f32 {
    fn read(setting: Option<f32>, fallback: &mut f32) -> f32 {
        match setting {
            Some(v) => v,
            None => {
                *fallback = 0.0;
                *fallback
            }
        }
    }
    let flevel = level as f32;
    let mut base = read(base_setting, fallback) * mult1;
    let growth = read(growth_setting, fallback) * mult2;
    base = base * (1.0 + growth * flevel);
    let low = (1.0 - spread) * base;
    let high = (1.0 + spread) * base;
    let random = rand(0xffffffff);
    (low + (high - low) * random as f32 * (1.0 / 4294967296.0)) as f32
}
/// 005850b0
pub fn normalize_value(value: f32, adjust: bool, divisor: f64, coeff: f32, offset: f32) -> f32 {
    let mut v = (value as f64 / divisor) as f32;
    // Canon: coeff * v stays float, offset / divisor is double; the sum is
    // formed in double and rounded to float once.
    if adjust { v = ((coeff * v) as f64 + offset as f64 / divisor) as f32; }
    v
}
/// 00585ab0
pub fn quad_not_equal(a: [f32; 4], b: [f32; 4]) -> i32 {
    if a[0] != b[0] || a[1] != b[1] || a[2] != b[2] || a[3] != b[3] { return 1; }
    0
}
/// 00589ea0: true iff some v with !(v<0) && !(v>1) && v>0.
pub fn any_in_open_unit(values: &[f32]) -> bool {
    for &v in values { if !(v < 0.0) && !(v > 1.0) && v > 0.0 { return true; } }
    false
}
/// 005816c0
pub fn level_floor(mut av: impl FnMut(u32) -> f32, kind: i32, add: f32, mult: f32) -> f32 {
    let mut result = 0.0f32;
    if kind == 0x11 {
        let t = (av(5) + add) * mult;
        let v = t.floor();
        if v > 0.0 { result = v + 0.0; }
    }
    result
}
/// 00585620
pub fn av_rank_formula(mut av: impl FnMut(i32) -> i32, per: i32, base: i32) -> i32 {
    let v = av(9) - 1;
    (if v >= 10 { 10 } else { v }) * per + base
}
/// 005856a0: note the original's x branch is x stays when x>1, else x=1.
pub fn power_formula(a: f32, b: i32, c: i32, d: i32, e: bool, coeff_b: f32, coeff_a: f32, exp: f32, coeff_e: f32) -> f32 {
    let x0 = b as f32 * coeff_b;
    let x = if x0 > 1.0 { x0 } else { 1.0 };
    let y = if c == 0 { 1.0 } else { c as f32 };
    let s = coeff_a * a * y;
    // Canon: z = (float)pow((float)d, exp) — pow は double 演算で
    // 結果を float へ丸める (f32 powf とは精度チェーンが違う)。
    let z = if d == 0 { 1.0 } else { ((d as f64).powf(exp as f64)) as f32 };
    let r = s * x * z;
    let m = if e { coeff_e } else { 1.0 };
    m * r
}
/// 00585c20: returns via (a,b) out params.
pub fn clamp_pair(g1: f32, d1: f64, limit_d: f64, limit_f: f32, d2: f64, a: &mut f32, b: &mut f32) {
    let tmp = (g1 as f64 * d1) as f32;
    *b = tmp;
    if tmp < 0.0 { *b = 0.0; }
    if (*b as f64) > limit_d { *b = limit_f; }
    *a = (*b as f64 * d2) as f32;
}
/// 00585870
pub fn scaled_level(level: i32, count: i32, value: f32, penalty: i32, c1: f32, c2: f32, c3: f32) -> f32 {
    let scale = if count > 0 { let s = value / count as f32; let s = s * s; 1.0 - s } else { 1.0 };
    let result = c1 * scale * level as f32 + c2;
    result - penalty as f32 * c3
}
/// 005847e0
pub fn actor_clamp_value(mut av: impl FnMut(i32) -> f32, arg2: f32, mult_d: f64, lo: f32, hi: f32, coeff: f32) -> f32 {
    let mut val = (av(0x15) as f64 * mult_d) as f32;
    val = (hi - lo) * val + lo;
    val = (1.0 - arg2 * coeff) * val;
    if val < 0.0 { return 0.0; }
    val
}
/// 005858d0: globals in order (threshold, base, s_const, u_const, mix).
pub fn ranged_pow_value(arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: bool, arg6: f32, arg7: bool, threshold: f32, base: f32, s_const: f32, u_const: f32, mix: f32) -> f32 {
    if arg2 < arg3 || arg2 > arg4 { return 0.0; }
    let x: f64 = if threshold < arg2 { arg4 as f64 } else { arg3 as f64 };
    let q = (12.0 - arg2 as f64) / (12.0 - x);
    let powered = 1.0f32 - q.powf(4.0) as f32;
    let m = (1.0 - mix) * arg6 + mix;
    let u = if !arg5 { u_const } else { 1.0 };
    let s = if arg7 { s_const } else { 1.0 };
    base * arg1 * powered * m * s * u
}
/// 00585790
pub fn band_index(value_in: f32, coeff: f32, offset: f32, t1: f32, t2: f32, t3: f32, t4: f32) -> i32 {
    let value = value_in * coeff + offset;
    if value < t1 { return 0; }
    if value < t2 { return 1; }
    if value < t3 { return 2; }
    if value < t4 { return 3; }
    4
}
/// 00585c80: returns (a1,a2).
pub fn angle_pair(first_g: f32, second_g: f32) -> (f32, f32) {
    const K: f64 = 0.01745329238474369;
    let v = (first_g as f64 * K) as f32;
    let mut a2 = v;
    if v < 0.0 { a2 = 0.0; }
    if (a2 as f64) > 1.5707963267948966 { a2 = 1.5707964; }
    let mut limit = (second_g as f64 * K) as f32;
    if limit < 0.0 { limit = 0.0; }
    if (limit as f64) > 1.5707963267948966 { limit = 1.5707964; }
    if a2 > limit { a2 = limit; }
    let a1 = a2 * -1.0;
    (a1, a2)
}
/// 00585150: an absent entry writes 0.0 into the shared fallback slot
/// (`fallback`) and reads it back; other kinds read nothing.
pub fn entry_select(_index: usize, kind: i32, a: Option<f32>, b: Option<f32>, c: Option<f32>, flag: bool, fallback: &mut f32) -> f32 {
    fn read(entry: Option<f32>, fallback: &mut f32) -> f32 {
        match entry {
            Some(v) => v,
            None => {
                *fallback = 0.0;
                *fallback
            }
        }
    }
    let mut r = 1.0f32;
    match kind {
        0x18 => r = read(c, fallback),
        0x10 => { if flag { r = read(a, fallback); } else { r = read(b, fallback); } }
        _ => {}
    }
    r
}
/// 005850f0
pub fn series_sum(count: i32, first: i32, step: i32) -> i32 {
    if count <= 1 { return 0; }
    let mut total = first;
    let mut cur = total;
    let mut i = 1;
    while i < count - 1 { cur += step; total += cur; i += 1; }
    total
}
/// 00585400: generator seam called twice, once per output.
pub fn random_range_pair(level: i32, flag: u8, scale: f32, mut rand: impl FnMut() -> u32) -> (f32, f32) {
    let value = level as f32;
    let half = 0.5 * flag as f64;
    let r1 = rand();
    // Canon: the high bounds are double chains narrowed to float; each
    // output is high * (float)r formed in float, then scaled by the
    // double constant.
    let high = (value as f64 * 100.0 / 100.0 * (1.0 + half)) as f32;
    let first = ((high * (r1 as f32)) as f64 * 2.3283064365386963e-10) as f32;
    let r2 = rand();
    let high2 = (((value as f64 - 100.0) / 100.0) * ((scale as f64 - 100.0) / 100.0) * 100.0 * (1.0 - half)) as f32;
    let second = ((high2 * (r2 as f32)) as f64 * 2.3283064365386963e-10) as f32;
    (first, second)
}
/// 005839b0
pub fn random_count(t: f32, a_c: f32, b_c: f32, a2_c: f32, spread: f32, _unused: f32, mut rand: impl FnMut(f32, f32) -> f32) -> i32 {
    let a = a_c;
    let b = b_c * t + a2_c;
    let n = (rand(-spread, spread) + (b + a)) as i32;
    if n < 0 { 0 } else { n }
}
/// 00584a00
pub fn round_count(percent: i32, value: f32, divisor: f64, lo: f32, hi: f32, coeff: f32, mut round: impl FnMut(f32, f32) -> i32) -> i32 {
    let mut count = 0;
    // Canon: (hi - lo) * percent is a float product, the division by 100.0
    // and the addition of lo are double, rounded to float once.
    let t = (lo as f64 + ((hi - lo) * percent as f32) as f64 / 100.0) as f32;
    let p = (value as f64 / divisor) as f32;
    let u = (t - p) as f64 / divisor * (coeff * 1.0) as f64;
    let u = u as f32;
    // scale is folded into coeff by caller (body: flt*scale)
    if u > 0.5 { count = round(u, 1.0); if count <= 1 { count = 1; } }
    count
}
/// 00582150: fields (c58, b4, b8, bc, c0, c4, c8)
pub fn field_weighted(n: i32, c58: i8, f: f32, flag: bool, b4: f32, b8: f32, bc: f32, c0: f32, c4: f32, c8: f32) -> f32 {
    let v = bc + c0 * n as f32;
    let w = b8 + (1.0 - f) * b4;
    let v = v + c58 as f32 + w;
    let t = if flag { c4 } else { c8 };
    t * v
}
/// 00580c80
pub fn total_score(a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32, b: bool, g1: f32, g2: f32, g3: f32, g4: f32, g5: f32, g6: f32, g7: f32, g8: f32, g9: f32, g10: f32, g11: f32) -> i32 {
    // g order: 3d4,3e0,3ec,3f8,404,410,41c,428,440,44c,458
    let chr = ((a1 as f32 - g11) * g2 + g1) as i32;
    let mut resp = 0;
    if !b { resp = ((a2 as f32 * g5 + g4) * (a3 as f32 * g3)) as i32; }
    let race = g6 as i32 * a4;
    let faction = ((a6 as f32 * g7 + g8) * (g7 * a5 as f32)) as i32;
    let mut weapon = 0;
    if !b { weapon = g9 as i32 * a7; }
    g10 as i32 * a8 + weapon + faction + race + resp + chr + a0 + a9
}
