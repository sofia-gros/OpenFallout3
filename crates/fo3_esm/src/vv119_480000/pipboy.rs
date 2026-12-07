//! PipBoy 統計テキスト整形。正典根拠: vv-117/canon/0048b290.txt。
//! 対象関数の本体 (モード振り分け・丸め条件・書式選択) は全て本モジュール
//! に実装する。モード 1〜4 の指標計算メソッドと FloatRound は正典ブロック
//! 内では宣言のみで定義が無い外部ヘルパーのため、呼び出し側から渡す。
//! 比較対象の閾値 (正典の倍精度グローバル) は引数で受ける。

/// モード 1〜4 の指標計算 (対象オブジェクトのメソッド群)。
pub trait StatMetrics {
    /// 指標 1。
    fn m1(&self, a: i32, b: i32, c: i32) -> f32;
    /// 指標 2。
    fn m2(&self, a: i32, b: i32, c: i32) -> f32;
    /// 指標 3。
    fn m3(&self, a: i32, b: i32, c: i32) -> f32;
    /// 指標 4 (第 1 引数には整形関数の p2 が渡る)。
    fn m4(&self, a: i32, b: i32, c: i32, d: i32) -> f32;
}

/// 正典 0048b290: 統計表示文字列を整形して返す。
/// モード 0 は保持カウント unk04 を整形する: 999999 超は '%iM'
/// (1000000 で割る)、999 超は '%iK' (1000 で割る)、1 超は '%i',
/// それ以外は空白 1 文字。モード 1〜4 は指標値 v を使い、v >= 0 のとき
/// threshold < v < 1 の範囲で 0.1 刻み丸めを行い (条件判定は丸め前後で
/// 2 回行う正典の形)、丸め後も同範囲なら '%.1f'、そうでなければ '%d'
/// (整数への切り捨て変換)。v < 0 または未知モードは '0'。
/// 戻り文字列は正典では静的バッファへのポインタで、呼び出し毎に
/// バッファが解放・再確保される (本移植では所有文字列を返す)。
#[allow(clippy::too_many_arguments)]
pub fn format_stat_text(
    count_value: i32,
    mode: i32,
    p2: i32,
    a: i32,
    b: i32,
    c: i32,
    metrics: &dyn StatMetrics,
    float_round: &dyn Fn(f32, f32) -> f32,
    threshold: f64,
) -> String {
    if mode == 0 {
        let n = count_value;
        if n > 999_999 {
            return format!("{}M", n / 1_000_000);
        } else if n > 999 {
            return format!("{}K", n / 1_000);
        } else if n > 1 {
            return format!("{}", n);
        } else {
            return " ".to_string();
        }
    }
    let v: f32 = if mode == 1 {
        metrics.m1(a, b, c)
    } else if mode == 2 {
        metrics.m2(a, b, c)
    } else if mode == 3 {
        metrics.m3(a, b, c)
    } else if mode == 4 {
        metrics.m4(p2, a, b, c)
    } else {
        return "0".to_string();
    };
    if v >= 0.0 {
        let mut v = v;
        if (v as f64) > threshold && v < 1.0 {
            v = float_round(v, 0.1);
        }
        if (v as f64) > threshold && v < 1.0 {
            return format!("{:.1}", v as f64);
        }
        return format!("{}", v as i32);
    }
    "0".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct M;
    impl StatMetrics for M {
        fn m1(&self, _a: i32, _b: i32, _c: i32) -> f32 {
            0.25
        }
        fn m2(&self, _a: i32, _b: i32, _c: i32) -> f32 {
            3.7
        }
        fn m3(&self, _a: i32, _b: i32, _c: i32) -> f32 {
            -1.0
        }
        fn m4(&self, _a: i32, _b: i32, _c: i32, _d: i32) -> f32 {
            0.5
        }
    }

    fn round_step(v: f32, step: f32) -> f32 {
        (v / step).round() * step
    }

    #[test]
    fn mode0_buckets() {
        let f = |n: i32| format_stat_text(n, 0, 0, 0, 0, 0, &M, &round_step, 0.0);
        assert_eq!(f(2_500_000), "2M");
        assert_eq!(f(1_500), "1K");
        assert_eq!(f(42), "42");
        assert_eq!(f(1), " ");
        assert_eq!(f(0), " ");
        assert_eq!(f(-5), " ");
    }

    #[test]
    fn modes_and_fallback() {
        // モード 1: 0.25 は (0,1) 範囲 → 0.1 丸めで 0.3 → '%.1f' 形式
        let s = format_stat_text(0, 1, 0, 0, 0, 0, &M, &round_step, 0.0);
        assert_eq!(s, "0.3");
        // モード 2: 3.7 は範囲外 → '%d' で 3
        assert_eq!(format_stat_text(0, 2, 0, 0, 0, 0, &M, &round_step, 0.0), "3");
        // モード 3: 負値 → '0'
        assert_eq!(format_stat_text(0, 3, 0, 0, 0, 0, &M, &round_step, 0.0), "0");
        // 未知モード → '0'
        assert_eq!(format_stat_text(0, 9, 0, 0, 0, 0, &M, &round_step, 0.0), "0");
    }
}
