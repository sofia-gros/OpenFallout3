//! スプライン補間器シェルの下書き：時間範囲の取得、制御点あたりのバイト数、
//! 基底の制御点数取得、等価判定、ビューア文字列。

/// 時間範囲の番兵値（開始側）。
pub const TIME_SENTINEL_BEGIN: f32 = 1.0e30;
/// 時間範囲の番兵値（終了側）。
pub const TIME_SENTINEL_END: f32 = -1.0e30;

/// 時間範囲を取得する。入出力の双方が番兵値ペアなら双方を 0 にする。
/// そうでなければ保持している開始・終了時刻を書き出す。
pub fn get_time_range(
    begin: &mut f32,
    end: &mut f32,
    stored_start: f32,
    stored_end: f32,
    sentinel_begin: f32,
    sentinel_end: f32,
) {
    if *begin == sentinel_begin && *end == sentinel_end {
        *end = 0.0;
        *begin = 0.0;
    } else {
        *begin = stored_start;
        *end = stored_end;
    }
}

/// 制御点あたりのバイト数を返す。圧縮フラグシームが真なら
/// 次元シーム×成分シーム×2、偽なら ×4。
pub fn bytes_per_control_point(
    compressed: bool,
    dimension: impl FnOnce() -> i32,
    components: impl FnOnce() -> i32,
) -> i32 {
    if compressed {
        dimension() * components() * 2
    } else {
        dimension() * components() * 4
    }
}

/// 基底の制御点数を取得する。引数（u16として比較）がデータ数シーム未満で、
/// 変換データがあり、そのハンドルが 0xffff でなければ、基底シームの返す
/// 制御点数を返す。それ以外は 0。
pub fn basis_control_point_count(
    param: i32,
    data_count: impl FnOnce() -> i32,
    has_transform_data: bool,
    handle: impl FnOnce() -> u16,
    basis_count: impl FnOnce() -> i32,
) -> i32 {
    let count = data_count();
    if (param as u16) < (count as u16) && has_transform_data {
        if handle() != 0xffff {
            return basis_count();
        }
    }
    0
}

/// スプライン補間器の等価判定対象。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SplineInterpEquality {
    /// 下限値。
    pub low: f32,
    /// 上限値。
    pub high: f32,
    /// 子補間器Aがあるか。
    pub has_interp_a: bool,
    /// 子補間器Bがあるか。
    pub has_interp_b: bool,
    /// 子補間器Aの等価結果。
    pub interp_a_equal: bool,
    /// 子補間器Bの等価結果。
    pub interp_b_equal: bool,
}

/// 等価判定。基底判定が偽なら偽。下限・上限が双方一致すれば真。そうでなく
/// とも、子補間器の有無が双方で食い違えば偽、存在する子の等価判定が偽でも
/// 偽、最後は偽を返す（トレースの分岐順どおり）。
pub fn spline_interp_is_equal(a: &SplineInterpEquality, b: &SplineInterpEquality, base_equal: bool) -> bool {
    if !base_equal {
        return false;
    }
    if a.low == b.low && a.high == b.high {
        return true;
    }
    if a.has_interp_a != b.has_interp_a {
        return false;
    }
    if a.has_interp_a && !a.interp_a_equal {
        return false;
    }
    if a.has_interp_b != b.has_interp_b {
        return false;
    }
    if a.has_interp_b && !a.interp_b_equal {
        return false;
    }
    false
}

/// ビューア文字列。基底の後に見出し、開始時刻、終了時刻を追加し、子が
/// あればそれぞれのビューア文字列シームを順に呼ぶ。
pub fn viewer_strings(
    base: &[String],
    start_time: f32,
    end_time: f32,
    first_strings: Option<Vec<String>>,
    second_strings: Option<Vec<String>>,
) -> Vec<String> {
    let mut out = base.to_vec();
    out.push("NiBSplineInterpolator".to_string());
    out.push(format!("m_fStartTime: {start_time}"));
    out.push(format!("m_fEndTime: {end_time}"));
    if let Some(s) = first_strings {
        out.extend(s);
    }
    if let Some(s) = second_strings {
        out.extend(s);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_range_sentinel() {
        let mut b = TIME_SENTINEL_BEGIN;
        let mut e = TIME_SENTINEL_END;
        get_time_range(&mut b, &mut e, 5.0, 9.0, TIME_SENTINEL_BEGIN, TIME_SENTINEL_END);
        assert_eq!((b, e), (0.0, 0.0));
        let mut b2 = 1.0;
        let mut e2 = 2.0;
        get_time_range(&mut b2, &mut e2, 5.0, 9.0, TIME_SENTINEL_BEGIN, TIME_SENTINEL_END);
        assert_eq!((b2, e2), (5.0, 9.0));
    }

    #[test]
    fn bytes_per_point() {
        assert_eq!(bytes_per_control_point(true, || 3, || 4), 24);
        assert_eq!(bytes_per_control_point(false, || 3, || 4), 48);
    }

    #[test]
    fn basis_count_gates() {
        assert_eq!(basis_control_point_count(1, || 4, true, || 2, || 42), 42);
        assert_eq!(basis_control_point_count(1, || 4, true, || 0xffff, || 42), 0);
        assert_eq!(basis_control_point_count(9, || 4, true, || 2, || 42), 0);
        assert_eq!(basis_control_point_count(1, || 4, false, || 2, || 42), 0);
    }

    #[test]
    fn equality_paths() {
        let a = SplineInterpEquality {
            low: 1.0,
            high: 2.0,
            ..Default::default()
        };
        let b = a.clone();
        assert!(spline_interp_is_equal(&a, &b, true));
        assert!(!spline_interp_is_equal(&a, &b, false));
        let mut c = a.clone();
        c.low = 9.0;
        assert!(!spline_interp_is_equal(&a, &c, true));
    }
}
