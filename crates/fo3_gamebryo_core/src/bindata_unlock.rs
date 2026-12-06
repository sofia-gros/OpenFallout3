/// 抽出済み定数表に基づく種別値・状態名・衝突距離の計算。
/// 値はバイナリ抽出器の出力から生成器が機械生成したもので、手入力ではない。

/// 記録種別 (1..=5) に対応するセル先頭値。
pub const TYPED_RECORD_VALUES: [u32; 5] = [0, 25, 50, 75, 100];

/// 記録種別から値を引く。範囲外は -1。
pub fn typed_record_value(record_type: u32) -> i32 {
    match record_type {
        1..=5 => TYPED_RECORD_VALUES[(record_type - 1) as usize] as i32,
        _ => -1,
    }
}

/// 経路状態の種類 (符号付きバイト) に対応する名前 (8件)。
pub const PATH_STATE_NAMES: [&str; 8] = ["Invalid", "Fixed", "Keyframed", "Debris", "Moving", "Critical", "Bullet", "User"];

/// 経路状態の種類から名前を引く。0..=7 の範囲外は None (元の実装は NULL を返す)。
pub fn path_state_name(kind: i8) -> Option<&'static str> {
    if (0..=7).contains(&kind) {
        Some(PATH_STATE_NAMES[kind as usize])
    } else {
        None
    }
}

/// 球と三角形の交差判定で、距離の二乗に拡大率を掛けた後で引く定数。
pub const SPHERE_TRI_SUBTRACT: f64 = 1.0f64;

/// 球の移動を加味した三角形までの距離の二乗から、拡大と定数減算を行う。
/// 三角形までの距離の二乗そのものは呼出側 (未モデル化の幾何計算) が供給する。
pub fn sphere_tri_scaled_distance(squared_distance: f32, scaling: f32) -> f32 {
    (squared_distance as f64 * scaling as f64 - SPHERE_TRI_SUBTRACT) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_record_match_extracted_literals() {
        assert_eq!(typed_record_value(1), 0);
        assert_eq!(typed_record_value(2), 25);
        assert_eq!(typed_record_value(3), 50);
        assert_eq!(typed_record_value(4), 75);
        assert_eq!(typed_record_value(5), 100);
        assert_eq!(typed_record_value(0), -1);
        assert_eq!(typed_record_value(6), -1);
    }

    #[test]
    fn path_state_match_extracted_literals() {
        assert_eq!(path_state_name(0), Some("Invalid"));
        assert_eq!(path_state_name(1), Some("Fixed"));
        assert_eq!(path_state_name(2), Some("Keyframed"));
        assert_eq!(path_state_name(3), Some("Debris"));
        assert_eq!(path_state_name(4), Some("Moving"));
        assert_eq!(path_state_name(5), Some("Critical"));
        assert_eq!(path_state_name(6), Some("Bullet"));
        assert_eq!(path_state_name(7), Some("User"));
        assert_eq!(path_state_name(8), None);
        assert_eq!(path_state_name(-1), None);
    }
}

