//! 原典の float -> int 変換規則 (3 種類を区別する)。
//!
//! 原典コードは FPU スタック経由の変換を多用し、呼び出し箇所ごとに規則が違う。
//! ここでは実測した 3 規則をそのまま実装する。

/// `FUN_00c00690` の高速路: 0 方向への切り捨て (C キャスト相当)。
pub fn ftol_trunc(x: f32) -> i32 {
    x as i32
}

/// `FUN_0047ca30(x, y)` の丸め: `i = trunc(x)` とし、`x - i < 0.5` なら `i`、
/// そうでなければ `i + 1` を返す (y 倍版の下地)。ハッキングの単語数計算
/// (`FUN_00642440`) とコンディション曲線 (`FUN_005844d0`) が使う。
pub fn round_half_up(x: f32) -> i32 {
    let i = ftol_trunc(x);
    if x - (i as f32) < 0.5 {
        i
    } else {
        i + 1
    }
}

/// `FUN_0047ca30(x, y)` そのもの: 丸めた整数に `y` を掛ける。
pub fn round_mul(x: f32, y: f32) -> f32 {
    round_half_up(x) as f32 * y
}

/// f64 版の round_half_up。原典は FPU の float10 (80 ビット) で計算する
/// ため、境界値 (積がちょうど x.5 付近) では f32 演算だと結果が
/// 変わる。単語数計算 (`FUN_00642440`) のように入力が 10 進で
/// 境界に乗りやすい箇所ではこちらを使う。
pub fn round_half_up_f64(x: f64) -> i32 {
    let i = x.trunc();
    if x - i < 0.5 {
        i as i32
    } else {
        i as i32 + 1
    }
}

/// FPU 既定制御ワードの fistp (最寄りへの丸め、同点は偶数)。
/// 端末難易度の leveled 上乗せ (`FUN_004a8bb0` の ROUND) が使う。
pub fn round_fpu(x: f32) -> i32 {
    // f32 の丸めで同点偶数を再現する: f64 経由で banker's rounding。
    (x as f64).round_ties_even() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunc_rule() {
        assert_eq!(ftol_trunc(2.9), 2);
        assert_eq!(ftol_trunc(-2.9), -2);
        assert_eq!(ftol_trunc(10.0), 10);
    }

    #[test]
    fn half_up_rule() {
        assert_eq!(round_half_up(2.4), 2);
        assert_eq!(round_half_up(2.5), 3);
        assert_eq!(round_half_up(2.6), 3);
        assert_eq!(round_half_up(0.5), 1);
        assert_eq!(round_half_up(-0.4), 0);
    }

    #[test]
    fn fpu_rule() {
        assert_eq!(round_fpu(0.5), 0);
        assert_eq!(round_fpu(1.5), 2);
        assert_eq!(round_fpu(2.5), 2);
        assert_eq!(round_fpu(0.25 * 65535.0), 16384);
    }
}
