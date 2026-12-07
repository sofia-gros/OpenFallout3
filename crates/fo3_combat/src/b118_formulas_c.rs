//! B118 下書き: 0x00580000 台ブロックの数値公式群 (その2)。
//!
//! 根拠: 正典 staging ファイルの各関数本体トレース。未特定の定数は
//! 名前つきシーム引数として分離し、計算順序はトレースどおり。
//! 下書き段階であり検証は後段。

/// 原典 0x00581ea0 の入力一式 (Data 側フィールドと定数シーム)。
pub struct Va00581ea0Input {
    /// Data.scale
    pub scale: f32,
    /// Data.offset
    pub offset: f32,
    /// Data.bias (signed char)
    pub bias: i8,
    /// Data.yes (option=true 側の係数)
    pub yes: f32,
    /// Data.no (option=false 側の係数)
    pub no: f32,
    /// 正規化の除数 (double 定数シーム)
    pub divisor: f64,
    /// 非 direct 時に先頭へ掛かる定数シーム
    pub head_factor: f32,
    /// 非 direct かつ option=false 時に末尾へ掛かる定数シーム
    pub tail_factor: f32,
}

/// 原典 0x00581ea0: 正規化→線形→係数→direct 分岐の順。
pub fn va_00581ea0_compute(input: &Va00581ea0Input, amount: i32, direct: bool, option: bool) -> f32 {
    let normalized = (amount as f64 / input.divisor) as f32;
    let mut value = normalized * input.scale + (input.offset + input.bias as f32);
    let factor = if option { input.yes } else { input.no };
    value *= factor;
    if direct {
        value
    } else {
        input.head_factor * value * if option { 1.0 } else { input.tail_factor }
    }
}

/// 原典 0x00580ec0: 閾値超のときだけ商の整数化、それ以外は 1。
pub fn va_00580ec0_ratio_int(value: f32, threshold: f32) -> i32 {
    let mut result = 1i32;
    if value > threshold {
        result = (value / threshold) as i32;
    }
    result
}

/// 原典 0x005815d0: 対象の index 0xa を線形変換する。
pub fn va_005815d0_actor10(getter: &dyn Fn(u32) -> f32, k1: f32, k2: f32) -> f32 {
    getter(0xa) * k1 + k2
}

/// 原典 0x005816a0: 対象の index 0xb を線形変換する。
pub fn va_005816a0_obj11(getter: &dyn Fn(i32) -> f32, k1: f32, k2: f32) -> f32 {
    getter(0xb) * k1 + k2
}

/// 原典 0x00585a00: index 0x25 を百分率化して線形変換する。
pub fn va_00585a00_percent(getter: &dyn Fn(u32) -> f32, k1: f32, k2: f32) -> f32 {
    let ratio = (getter(0x25) as f64 / 100.0) as f32;
    k1 * ratio + k2
}

/// 原典 0x005838d0: index 0x23 の補数百分率で区間を補間する。
pub fn va_005838d0_complement_lerp(getter: &dyn Fn(u32) -> f32, lo: f32, hi: f32) -> f32 {
    let ratio = (1.0 - getter(0x23) as f64 / 100.0) as f32;
    let diff = hi - lo;
    lo + diff * ratio
}

/// 原典 0x005812e0: `t = value * k_ec + k_e0; (k_f8 - t) * d`。
pub fn va_005812e0_reverse_affine(value: i32, k_ec: f32, k_e0: f32, k_f8: f32, d: f64) -> f32 {
    let t = value as f32 * k_ec + k_e0;
    ((k_f8 - t) as f64 * d) as f32
}

/// 原典 0x00584fe0: 固定小数値を世界単位へ写す線形変換。
pub fn va_00584fe0_fixed_scale(value: i32, k1: f32, k2: f32) -> f32 {
    value as f32 * k1 + k2
}

/// 原典 0x00585000: 整数を f32 化して定数倍する。
pub fn va_00585000_int_scale(a: i32, k: f32) -> f32 {
    let x = a as f32;
    x * k
}

/// 原典 0x005859c0: scale を定数倍し、閾値以上なら無条件 true、
/// そうでなければ value との比較で決める。比較は float 化して行う。
pub fn va_005859c0_threshold(value: i32, scale: f32, k: f32, threshold: i32) -> bool {
    let scale = k * scale;
    if scale >= threshold as f32 {
        return true;
    }
    (value as f32) <= scale
}

/// 原典 0x00583800: a>=b のときだけ `1 - (b/a)^2`、それ以外は 0。
pub fn va_00583800_ratio_square(a: f32, b: f32) -> f32 {
    let mut result = 0.0f32;
    if a >= b {
        result = b / a;
        let squared = result * result;
        result = 1.0 - squared;
    }
    result
}

/// 原典 0x00585810: 双方 100 未満のときだけ合成し、それ以外は 0。
pub fn va_00585810_combine(a: f32, b: f32) -> f32 {
    if a >= 100.0 {
        return 0.0;
    }
    if !(b >= 100.0) {
        let x = a / 100.0;
        let y = b / 100.0;
        return 1.0 - (x + (1.0 - x) * y);
    }
    0.0
}

/// 原典 0x00581aa0: [1]/[2] 成分による 3 値比較 (z 優先、次に y)。
pub fn va_00581aa0_compare(a: &[f32; 3], b: &[f32; 3]) -> i32 {
    let a_first = if a[2] == b[2] { a[1] > b[1] } else { a[2] > b[2] };
    if a_first {
        return 1;
    }
    let b_first = if b[2] == a[2] { b[1] > a[1] } else { b[2] > a[2] };
    if b_first {
        return -1;
    }
    0
}

/// 原典 0x00582980: getter(10) の 10 倍を係数にした二重線形変換。
pub fn va_00582980_scaled_amount(
    getter: &dyn Fn(u32) -> f32,
    input: i32,
    k_e8: f32,
    k_dc: f32,
    k_d0: f32,
    k_c4: f32,
) -> f32 {
    let factor = (getter(10) as f64 * 10.0) as f32;
    let amount = input as f32 * k_e8 + k_dc;
    let scale = k_d0 * factor + k_c4;
    amount * scale
}

/// 原典 0x00582b30: index 25..=31 の値だけを 100 で頭打ちにし、
/// fractional でなければ正負の 0/1 化する。それ以外は 1。
pub fn va_00582b30_clamp_fraction(
    getter: &dyn Fn(i32) -> f32,
    index: i32,
    fractional: bool,
) -> f32 {
    let mut result = 1.0f32;
    match index {
        25..=31 => {
            let value = getter(index);
            result = if value > 100.0 { 100.0 } else { value };
            if !fractional {
                result = if result > 0.0 { 1.0 } else { 0.0 };
            }
        }
        _ => {}
    }
    result
}

/// 原典 0x00585750: 割合の補数で補間して a を掛ける。
pub fn va_00585750_percent_lerp(a: f32, b: i32, divisor: f64, k_a8: f32, k_9c: f32) -> f32 {
    let f = (b as f64 / divisor) as f32;
    let f = (1.0 - f) * k_a8 + k_9c;
    f * a
}

/// 原典 0x005852d0: 比率を [下限, 上限] 相当にクランプして a を掛ける。
/// 下限未満は 0、上限超は 1 に寄せる (境界値そのものは素通し)。
pub fn va_005852d0_clamp_ratio(a: f32, b: f32, c: f32, lo: f64, hi: f64) -> f32 {
    let r = (b - c) / b;
    let s = if (r as f64) < lo { 0.0 } else { r };
    let t = if (s as f64) > hi { 1.0 } else { s };
    t * a
}

/// 原典 0x00581240 の定数シーム一式。
pub struct Va00581240Consts {
    /// second 項の係数/定数
    pub second_mul: f32,
    /// second 項の定数
    pub second_add: f32,
    /// first 項の係数
    pub first_mul: f32,
    /// first 項の定数
    pub first_add: f32,
    /// third 項の係数
    pub third_mul: f32,
    /// third 項の定数
    pub third_add: f32,
    /// 下限クランプ値
    pub clamp_lo: f32,
    /// 上限クランプ値
    pub clamp_hi: f32,
}

/// 原典 0x00581240: 3 項を double 累算し、整数化してから範囲クランプする。
/// クランプ比較は整数化後の値を float 化して行う点が要点。
pub fn va_00581240_clamped_total(first: i32, second: i32, third: f32, c: &Va00581240Consts) -> i32 {
    let mut total = (second as f32 * c.second_mul + c.second_add) as f64;
    total += (first as f32 * c.first_mul + c.first_add) as f64;
    total += (c.third_mul * third + c.third_add) as f64;
    let result = total as i32;
    if (result as f32) < c.clamp_lo {
        return c.clamp_lo as i32;
    }
    if c.clamp_hi < result as f32 {
        return c.clamp_hi as i32;
    }
    result
}

/// 原典 0x005829d0: [lo, hi] の一様乱数。rng は u32 一様乱数のシーム。
/// lo==hi なら乱数を引かず lo を返す。
pub fn va_005829d0_random_range(a: f32, b: f32, rng: &dyn Fn(u32) -> u32) -> f32 {
    let lo = if a < b { a } else { b };
    let hi = if b < a { a } else { b };
    if lo == hi {
        return lo;
    }
    let r = rng(0xffffffff);
    // 原典: (float)r * (hi - lo) を f32 で丸めてから double 定数を掛ける。
    let mid = r as f32 * (hi - lo);
    (lo as f64 + mid as f64 * 2.3283064365386963e-10) as f32
}

/// 原典 0x00580be0 の折り返し補助: 24 を引いて負でなければそれを返す。
fn va_00580be0_wrap(value: f32) -> f32 {
    let wrapped = value - 24.0;
    if wrapped >= 0.0 {
        return wrapped;
    }
    value
}

/// 原典 0x00580be0: 上限は first>second のときだけ second+24。
/// 乱数で補間した後、24 以上なら折り返し補助を適用する。
pub fn va_00580be0_random_wrap(first: f32, second: f32, rng: &dyn Fn(i32) -> u32) -> f32 {
    let upper: f64 = if first > second {
        second as f64 + 24.0
    } else {
        second as f64
    };
    let random = rng(-1);
    // 原典: (float)random * ((float)upper - first) を f32 で丸めてから
    // double 定数を掛ける。
    let mid = random as f32 * (upper as f32 - first);
    let value = (first as f64 + mid as f64 * 2.3283064365386963e-10) as f32;
    if value - 24.0 >= 0.0 {
        return va_00580be0_wrap(value);
    }
    value
}

/// 原典 0x00585bc0: 積を上限処理してから最小値を導く一対の出力。
/// 戻り値は (min, max)。
pub fn va_00585bc0_min_max(global_value: f32, k_prod: f64, limit: f64, over_value: f32, k_min: f64) -> (f32, f32) {
    let tmp = (global_value as f64 * k_prod) as f32;
    let mut max_value = tmp;
    if tmp < 0.0 {
        max_value = 0.0;
    }
    if max_value as f64 > limit {
        max_value = over_value;
    }
    let min_value = (max_value as f64 * k_min) as f32;
    (min_value, max_value)
}

/// 原典 0x00585d40: 度→ラジアン換算 (定数 0.01745329238474369) と
/// [0, 1.5707963267948966] へのクランプを 2 値へ適用し、
/// 第2値の上限で第1値をさらに絞る。戻り値は (left, right)。
pub fn va_00585d40_angle_pair(global_first: f32, global_second: f32) -> (f32, f32) {
    let mut right = (global_first as f64 * 0.01745329238474369) as f32;
    if right < 0.0 {
        right = 0.0;
    }
    if 1.5707963267948966 < right as f64 {
        right = 1.5707963705062866f32;
    }
    let mut bound = (global_second as f64 * 0.01745329238474369) as f32;
    if bound < 0.0 {
        bound = 0.0;
    }
    if 1.5707963267948966 < bound as f64 {
        bound = 1.5707963705062866f32;
    }
    if right > bound {
        right = bound;
    }
    let left = right * -1.0;
    (left, right)
}

/// 原典 0x00581e60: reverse で係数を切り替える単純な倍率。
pub fn va_00581e60_directional(value: f32, reverse: bool, k_reverse: f32, k_forward: f32) -> f32 {
    if reverse {
        k_reverse * value
    } else {
        k_forward * value
    }
}

/// 原典 0x00584330: owner の有無で extra と factor が変わる二出力計算。
/// query は owner の値照会シーム (0x38 の照会と 0x2d の破棄される照会)、
/// arm_factor は別関数の結果シーム。戻り値は (first, second) で、
/// skip_secondary のとき second は None (原典は書き込まない)。
#[allow(clippy::too_many_arguments)]
pub fn va_00584330_pair(
    query: Option<&dyn Fn(i32) -> f32>,
    arm_factor: Option<&dyn Fn() -> f32>,
    skip_secondary: bool,
    base: f32,
    k_factor_mul: f32,
    k_factor_add: f32,
    second_scale: f64,
) -> (f32, Option<f32>) {
    let mut extra = 0.0f32;
    if let Some(q) = query {
        // 原典: extra = (float)(query(0x38) + 0.0) — 0.0 は double
        // リテラルのため加算は double で行われ float へ戻される。
        extra = ((q(0x38) as f64) + 0.0) as f32;
    }
    let mut factor = 1.0f32;
    if let (Some(_q), Some(arm)) = (query, arm_factor) {
        factor = arm() * k_factor_mul + k_factor_add;
        let _ = _q(0x2d);
    }
    // 原典: value = (float)((base + 0.0) * factor + extra) — 0.0 が
    // double リテラルのため乗算・加算の全段が double 演算になり、
    // 最後に float へ丸められる (中間丸めは f32 では入らない)。
    let value = ((base as f64) * (factor as f64) + (extra as f64)) as f32;
    let second = if !skip_secondary {
        Some((value as f64 * second_scale) as f32)
    } else {
        None
    };
    (value, second)
}

/// 原典 0x00584710: 内部計算へ引数を並べ替えて渡し、double 定数を足して倍率を掛ける。
/// inner の引数順は (a, b, e, c, d, f)。
pub fn va_00584710_forward_adjusted(
    inner: &dyn Fn(i32, f32, i32, i32, i32, i32) -> f32,
    a: i32,
    b: f32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    add: f64,
    mul: f32,
) -> f32 {
    let result = (inner(a, b, e, c, d, f) as f64 + add) as f32;
    mul * result
}

/// 原典 0x00584790: 内部計算へ 0 を差し込んで渡し、+0.0 の後に倍率を掛ける。
pub fn va_00584790_forward_adjusted(
    inner: &dyn Fn(f32, i32, i32, i32, i32) -> f32,
    input: f32,
    third: i32,
    fourth: i32,
    fifth: i32,
    mul: f32,
) -> f32 {
    let adjusted = inner(input, 0, third, fourth, fifth) + 0.0;
    mul * adjusted
}
