//! B118 下書き: 0x00580000 台ブロックの数値公式群 (その1)。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。未特定の定数 (原典のグローバル float/double) は
//! 発明せず、名前つきシーム引数として分離してある。計算の順序・条件・
//! 丸め位置はトレースどおりに再現する。下書き段階であり検証は後段。

/// 原典 0x00582700: `a * b * k` (k は未特定の定数シーム)。
pub fn va_00582700_scale(a: f32, b: f32, k: f32) -> f32 {
    a * b * k
}

/// 原典 0x00585210: 3 出力の重み配分。double で計算してから f32 化する。
/// 第1出力と第3出力は同一値になる。
pub fn va_00585210_weights(x: f32, y: f32, n: i32) -> (f32, f32, f32) {
    let value = n as f64;
    let first = ((value / 100.0) * 0.69999998807907104
        + (1.0 - x as f64) * 0.20000000298023224
        + (1.0 - y as f64) * 0.10000000149011612) as f32;
    let second = (((100.0 - value) / 100.0) * 0.69999998807907104
        + x as f64 * 0.20000000298023224
        + y as f64 * 0.10000000149011612) as f32;
    (first, second, first)
}

/// 原典 0x00581950: type 19/20 のみ非ゼロ。getter は対象の値取得シーム、
/// c170/c164/c188/c17c は未特定定数シーム。
pub fn va_00581950_by_type(
    getter: &dyn Fn(i32) -> f32,
    kind: i32,
    c170: f32,
    c164: f32,
    c188: f32,
    c17c: f32,
) -> f32 {
    let mut result = 0.0f32;
    match kind {
        19 => result = (getter(7) + c170) * c164,
        20 => result = (getter(7) + c188) * c17c,
        _ => {}
    }
    result
}

/// 原典 0x00582720: `count * (hi + (lo - hi) * t)`。
pub fn va_00582720_lerp_count(count: u16, t: f32, lo: f32, hi: f32) -> f32 {
    count as f32 * (hi + (lo - hi) * t)
}

/// 原典 0x00583840: 距離/半径が 1 超で 0、残りを sqrt して振幅を掛ける。
pub fn va_00583840_falloff(amplitude: f32, radius: f32, distance: f32) -> f32 {
    let mut factor = distance / radius;
    if factor > 1.0 {
        return 0.0;
    }
    factor = 1.0 - factor;
    if factor < 0.0 {
        factor = 0.0;
    } else {
        factor = factor.sqrt() * amplitude;
    }
    factor
}

/// 原典 0x00584840: `(float)(value * d * k1 + k2)`。double 演算が先。
pub fn va_00584840_affine(value: f32, d: f64, k1: f32, k2: f32) -> f32 {
    (value as f64 * d * k1 as f64 + k2 as f64) as f32
}

/// 原典 0x00585060: 上限超で 0、そうでなければ反転補間。
pub fn va_00585060_inverted_lerp(value: f32, cap: f32, low: f32, high: f32) -> f32 {
    if value > cap {
        return 0.0;
    }
    let t = 1.0f32 - value / cap;
    low + (high - low) * t
}

/// 原典 0x005899a0: グローバル値の正クランプ (シームはそのグローバル値)。
pub fn va_005899a0_positive(global_value: f32) -> f32 {
    if global_value > 0.0 {
        global_value
    } else {
        0.0
    }
}

/// 原典 0x005899d0: 別グローバルに対する同形の正クランプ。
pub fn va_005899d0_positive(global_value: f32) -> f32 {
    if global_value > 0.0 {
        global_value
    } else {
        0.0
    }
}

/// 原典 0x0058a940: `a = a * k + b` し、符号で左右へ振り分ける。
/// 右側の負分岐では変換後の a に再度 k を掛ける点がトレースの要点。
pub fn va_0058a940_split(a: f32, b: f32, k: f64) -> (f32, f32) {
    let a = (a as f64 * k + b as f64) as f32;
    if a >= 0.0 {
        (0.0, a)
    } else {
        ((a as f64 * k) as f32, 0.0)
    }
}

/// 原典 0x005815f0: 値源の index 5 を線形変換する。
pub fn va_005815f0_source5(getter: &dyn Fn(i32) -> f32, k1: f32, k2: f32) -> f32 {
    getter(5) * k1 + k2
}

/// 原典 0x005819e0: `max(x * k1, x - k2)`。
pub fn va_005819e0_max_branch(x: f32, k1: f32, k2: f32) -> f32 {
    let scaled = x * k1;
    let shifted = x - k2;
    if scaled > shifted {
        scaled
    } else {
        shifted
    }
}

/// 原典 0x00581a30: 定数倍。
pub fn va_00581a30_mul(a: f32, k: f32) -> f32 {
    k * a
}

/// 原典 0x00581a80: 定数を加える。
pub fn va_00581a80_add(a: f32, k: f32) -> f32 {
    a + k
}

/// 原典 0x00581a60: `(float)(k * d + x)`。double 演算が先。
pub fn va_00581a60_add_scaled(x: f32, k: f32, d: f64) -> f32 {
    (k as f64 * d + x as f64) as f32
}

/// 原典 0x005827d0: 定数倍 (代入して返す形)。
pub fn va_005827d0_mul(x: f32, k: f32) -> f32 {
    k * x
}

/// 原典 0x00585130: 整数の線形変換。
pub fn va_00585130_int_affine(a: i32, k1: i32, k2: i32) -> i32 {
    k1.wrapping_mul(a).wrapping_add(k2)
}

/// 原典 0x00585290: 60.0 (double リテラル相当) を掛ける。
pub fn va_00585290_times60(a: f32) -> f32 {
    (a as f64 * 60.0) as f32
}

/// 原典 0x00584590: 符号なし整数の f32 化。
pub fn va_00584590_uint_to_float(value: u32) -> f32 {
    value as f32
}

/// 原典 0x005852b0: 半分にする。
pub fn va_005852b0_half(a: f32) -> f32 {
    a * 0.5
}

/// 原典 0x00585020: a が 0 でなければ `a + k1 * b + k2 * c`、そうでなければ 0。
pub fn va_00585020_weighted(a: f32, b: f32, c: f32, k1: f32, k2: f32) -> f32 {
    let mut result = 0.0f32;
    if a != 0.0 {
        result = a + k1 * b + k2 * c;
    }
    result
}

