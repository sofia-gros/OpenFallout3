//! スポットライト群の下書き: 等価判定、生成時初期値、破棄、
//! ワールド方向の同期、複製、保存（2系統）、閲覧用文字列。

/// スポットライトの角度3値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotAngles {
    /// 外側角度 (+0x108)
    pub outer: f32,
    /// 内側角度 (+0x10c)
    pub inner: f32,
    /// 指数 (+0x110)
    pub exponent: f32,
}

/// 等価判定の中核: 基底（点光源）等価が真で、3値が
/// 外側・指数・内側の順に全て等しければ真。
pub fn spot_light_equal(base_equal: bool, a: SpotAngles, b: SpotAngles) -> bool {
    if base_equal && a.outer == b.outer && a.exponent == b.exponent && a.inner == b.inner {
        return true;
    }
    false
}

/// 生成時初期値: 種別バイト 4、指数 1.0、外側 0.0、内側 0.0。
pub fn spot_light_defaults() -> (u8, SpotAngles) {
    (4, SpotAngles { outer: 0.0, inner: 0.0, exponent: 1.0 })
}

/// スカラー削除デストラクタの中核: 基底破棄（シーム）の後、
/// フラグ bit0 が立っていれば 0x114 バイトで解放する。
pub fn scalar_deleting_destructor(flags: u32) -> Option<usize> {
    if flags & 1 != 0 {
        Some(0x114)
    } else {
        None
    }
}

/// ワールド同期の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotWorldSync {
    /// ワールド方向へコピーされる3成分（元オフセット 0x68/0x74/0x80 由来）
    pub world_values: [f32; 3],
    /// 更新カウンタ（+1 後）
    pub counter: i32,
}

/// ワールド更新の中核: 基底更新（シーム）の後、3成分をワールド側へ
/// コピーし、カウンタを 1 増やす。
pub fn update_spot_world(source_values: [f32; 3], counter: i32) -> SpotWorldSync {
    SpotWorldSync { world_values: source_values, counter: counter + 1 }
}

/// 複製の中核: 新規生成（シーム）の後、メンバ複製（シーム）を行う。
pub fn clone_spot_light() -> bool {
    true
}

/// 保存（第1系統）の中核順序: 基底保存（シーム）の後、外側を書き、
/// 版数が 0x14020005 以上なら内側を書き、最後に指数を書く。
/// 戻り値は書いた値の列。
pub fn save_spot_angles(a: SpotAngles, version: u32) -> Vec<f32> {
    let mut out = vec![a.outer];
    if version >= 0x1402_0005 {
        out.push(a.inner);
    }
    out.push(a.exponent);
    out
}

/// 保存（第2系統）の中核順序: 点光源保存（シーム）の後、
/// 外側・内側・指数の順に書く（第1系統と内側/指数の条件が違う）。
pub fn write_spot_angles(a: SpotAngles) -> [f32; 3] {
    [a.outer, a.inner, a.exponent]
}

/// 閲覧用文字列の中核: 基底文字列（シーム）の後、見出し、ワールド方向、
/// 外側・内側・指数の名前付き文字列を順に追加する。
pub fn spot_viewer_string_labels(a: SpotAngles) -> Vec<String> {
    vec![
        "m_kWorldDir".to_string(),
        format!("m_fOuterSpotAngle: {}", a.outer),
        format!("m_fInnerSpotAngle: {}", a.inner),
        format!("m_fSpotExponent: {}", a.exponent),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equal_and_defaults() {
        let a = SpotAngles { outer: 1.0, inner: 0.5, exponent: 2.0 };
        assert!(spot_light_equal(true, a, a));
        assert!(!spot_light_equal(false, a, a));
        let (kind, d) = spot_light_defaults();
        assert_eq!(kind, 4);
        assert_eq!(d, SpotAngles { outer: 0.0, inner: 0.0, exponent: 1.0 });
    }
    #[test]
    fn save_orders() {
        let a = SpotAngles { outer: 1.0, inner: 0.5, exponent: 2.0 };
        assert_eq!(save_spot_angles(a, 0x1402_0004), vec![1.0, 2.0]);
        assert_eq!(save_spot_angles(a, 0x1402_0005), vec![1.0, 0.5, 2.0]);
        assert_eq!(write_spot_angles(a), [1.0, 0.5, 2.0]);
        assert_eq!(scalar_deleting_destructor(1), Some(0x114));
        assert_eq!(scalar_deleting_destructor(0), None);
        assert_eq!(update_spot_world([3.0, 4.0, 5.0], 9).counter, 10);
    }
}
