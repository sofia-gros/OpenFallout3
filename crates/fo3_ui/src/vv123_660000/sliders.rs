//! スライダ同期群 (REATK 系の不一致 9 行)。正典根拠: f3blk_00660000_o2.cpp
//! 00679cb0, 00679dd0, 00679f10, 0067a050, 0067a190, 0067a2b0,
//! 0067b400, 0067b530, 0067b660。
//! 共通の要点: 無効時の逆変換は「double range = hi - lo」を作り、
//! (値 - lo) / range を double で計算してから float 化し、それから
//! float の件数-1 を乗算する。乗算まで倍精度で運ぶのは正典と違う。
//! 有効時は float の比から値を書き戻す。

/// 刻み丸めヘルパ (float, float) -> float のシーム。
pub type RoundStep = dyn FnMut(f32, f32) -> f32;

/// 同期対象レコード (主値・副値・件数)。
#[derive(Default)]
pub struct SliderRecord {
    /// 主インデックス。
    pub primary: i32,
    /// 副インデックス。
    pub secondary: i32,
    /// 件数。
    pub count: i32,
}

/// 大域値の組 (下限・上限・現在値・副値・出力先)。
#[derive(Default)]
pub struct SliderGlobals {
    /// 下限。
    pub lo: f32,
    /// 上限。
    pub hi: f32,
    /// 現在値。
    pub current: f32,
    /// 副値。
    pub secondary: f32,
    /// 出力 1。
    pub out1: f32,
    /// 出力 2。
    pub out2: f32,
    /// 出力 3 への加算分。
    pub add: f32,
}

fn inverse(value: f32, lo: f32, range: f64, last: f32, round: &mut RoundStep) -> i32 {
    // (float)((値 - lo) / range) を作ってから float 乗算する。
    let scaled = ((value - lo) as f64 / range) as f32 * last;
    round(scaled, 1.0) as i32
}

fn forward(record: &SliderRecord, lo: f32, hi: f32) -> f32 {
    let ratio = record.primary as f32 / (record.count - 1) as f32;
    lo + (hi - lo) * ratio
}

/// 正典 00679cb0: 有効時は比から現在値だけを書く。無効時は主・副を逆変換。
pub fn sync_value_only(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    let (lo, hi) = (g.lo, g.hi);
    if active {
        let ratio = r.primary as f32 / ((r.count - 1) as u32) as f32;
        g.current = lo + (hi - lo) * ratio;
    } else {
        let range = hi as f64 - lo as f64;
        let last = ((r.count - 1) as u32) as f32;
        r.primary = inverse(g.current, lo, range, last, round);
        r.secondary = inverse(g.secondary, lo, range, last, round);
    }
}

/// 正典 00679dd0: 有効時は値を 3 出力へ (3 つ目は加算付き)。
pub fn sync_triple_output(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    let (lo, hi) = (g.lo, g.hi);
    if active {
        let t = r.primary as f32 / (r.count - 1) as f32;
        let v = (hi - lo) * t + lo;
        g.current = v;
        g.out1 = v;
        g.out2 = v + g.add;
        return;
    }
    let range = hi as f64 - lo as f64;
    let cnt = (r.count - 1) as f32;
    r.primary = inverse(g.current, lo, range, cnt, round);
    r.secondary = inverse(g.secondary, lo, range, cnt, round);
}

/// 正典 00679f10: 有効時は (max-min)*frac+min を 3 出力へ。
/// 無効時の式は (float)((値-min)/range) * n の形 (float 化が乗算より前)。
pub fn sync_triple_output_b(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    let (lo, hi) = (g.lo, g.hi);
    if active {
        let frac = r.primary as f32 / (r.count - 1) as f32;
        let v = (hi - lo) * frac + lo;
        g.current = v;
        g.out1 = v;
        g.out2 = v + g.add;
        return;
    }
    let range = hi as f64 - lo as f64;
    let n = (r.count - 1) as f32;
    r.primary = inverse(g.current, lo, range, n, round);
    r.secondary = inverse(g.secondary, lo, range, n, round);
}

/// 正典 0067a050: 有効時は low + (high-low)*fraction を 3 出力へ。
/// 無効時はクランプ呼出の後に変換呼出で読み戻す (2 回繰り返す)。
pub fn sync_with_readback(
    active: bool,
    g: &mut SliderGlobals,
    r: &mut SliderRecord,
    clamp: &mut dyn FnMut(f32, f32),
    convert: &mut dyn FnMut() -> i32,
) {
    let (lo, hi) = (g.lo, g.hi);
    if active {
        let fraction = r.primary as f32 / (r.count - 1) as f32;
        let value = lo + (hi - lo) * fraction;
        g.current = value;
        g.out1 = value;
        g.out2 = value + g.add;
        return;
    }
    let range = hi as f64 - lo as f64;
    let count = (r.count - 1) as f32;
    clamp((((g.current - lo) as f64 / range) as f32) * count, 1.0);
    r.primary = convert();
    clamp((((g.secondary - lo) as f64 / range) as f32) * count, 1.0);
    r.secondary = convert();
}

/// 正典 0067a190: 有効時は a + (b-a)*t を 1 出力へ。無効時は丸め呼出の
/// 後に読み戻し呼出で主・副を得る。
pub fn sync_with_readback_b(
    active: bool,
    g: &mut SliderGlobals,
    r: &mut SliderRecord,
    round: &mut RoundStep,
    readback: &mut dyn FnMut() -> i32,
) {
    let (a, b) = (g.lo, g.hi);
    if active {
        let t = r.primary as f32 / (r.count - 1) as f32;
        g.current = a + (b - a) * t;
        return;
    }
    let diff = b as f64 - a as f64;
    let cnt = (r.count - 1) as f32;
    round((((g.current - a) as f64 / diff) as f32) * cnt, 1.0);
    r.primary = readback();
    round((((g.secondary - a) as f64 / diff) as f32) * cnt, 1.0);
    r.secondary = readback();
}

/// 正典 0067a2b0: 有効時は lo + (hi-lo)*fraction を 1 出力へ。
pub fn sync_single_output(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    if active {
        g.current = forward(r, g.lo, g.hi);
        return;
    }
    let range = g.hi as f64 - g.lo as f64;
    let steps = (r.count - 1) as f32;
    r.primary = inverse(g.current, g.lo, range, steps, round);
    r.secondary = inverse(g.secondary, g.lo, range, steps, round);
}

/// 正典 0067b400: 有効時は値を 2 出力へ書く変種。
pub fn sync_double_output(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    if active {
        let v = forward(r, g.lo, g.hi);
        g.current = v;
        g.out1 = v;
        return;
    }
    let range = g.hi as f64 - g.lo as f64;
    let n = (r.count - 1) as f32;
    r.primary = inverse(g.current, g.lo, range, n, round);
    r.secondary = inverse(g.secondary, g.lo, range, n, round);
}

/// 正典 0067b530: 0067b400 と同型 (有効時は 2 出力)。
pub fn sync_double_output_b(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    sync_double_output(active, g, r, round)
}

/// 正典 0067b660: 0067b400 と同型 (有効時は 2 出力)。
pub fn sync_double_output_c(active: bool, g: &mut SliderGlobals, r: &mut SliderRecord, round: &mut RoundStep) {
    sync_double_output(active, g, r, round)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_position_is_float_before_multiply() {
        // (float)((current-lo)/range) * last と、f64 のまま乗算してから
        // float 化する形で結果が変わる入力を使う。
        let mut g = SliderGlobals { lo: 0.0, hi: 1.0, current: 0.1, secondary: 0.2, ..Default::default() };
        let mut r = SliderRecord { primary: 0, secondary: 0, count: 1_000_001 };
        let mut round = |v: f32, _s: f32| v;
        sync_value_only(false, &mut g, &mut r, &mut round);
        let expected = (((0.1f32 as f64) / 1.0f64) as f32 * 1_000_000.0f32) as i32;
        assert_eq!(r.primary, expected);
    }

    #[test]
    fn forward_writes_triple() {
        let mut g = SliderGlobals { lo: 10.0, hi: 20.0, add: 5.0, ..Default::default() };
        let mut r = SliderRecord { primary: 1, secondary: 0, count: 3 };
        let mut round = |v: f32, _s: f32| v;
        sync_triple_output(true, &mut g, &mut r, &mut round);
        assert_eq!(g.current, 15.0);
        assert_eq!(g.out1, 15.0);
        assert_eq!(g.out2, 20.0);
    }
}
