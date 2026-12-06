//! GSK 基底エージェントの下書き: 期待値つき値設定、生成、最近接判定の
//! 結果処理、接点処理、キャッシュ状態のリセット、分離法線の確定、
//! 1接点の確定（部分）。

/// 期待値つき値設定: 現在値が期待値と一致すれば新しい値を入れ、
/// 一致しなければ既定値（シーム: 原典の共有既定値）を入れ、
/// 付随する4成分を全て 0 にする。
pub fn set_value_if_expected(
    current: f32,
    expected: f32,
    value: f32,
    default_value: f32,
    components: &mut [f32; 4],
) -> f32 {
    if current == expected {
        value
    } else {
        *components = [0.0; 4];
        default_value
    }
}

/// GSK エージェント生成時のフィールド初期値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GskAgentInit {
    /// 有効フラグ（1）
    pub flag06: u8,
    /// 引数として渡された値
    pub arg08: i32,
    /// キャッシュ距離（-1.0）
    pub cached_distance: f32,
    /// 分離法線の w（-1.0 初期化の後段で入る）
    pub normal_w: f32,
    /// その他4つの float フィールド（全て 0 の後に w 系へ -1.0）
    pub zeros: [f32; 3],
    /// 2つのルート形状の半径のうち小さい方
    pub min_radius: f32,
    /// 形状 A 側の初期化種別（ルート種別が 4 なら詳細版、それ以外は通常版）
    pub init_variant_a_is_detailed: bool,
}

/// 生成の中核: フラグと引数を置き、一時設定（シーム相当の種別分岐）で
/// 形状ペアを初期化し、法線系を 0 → -1.0 の順で置き、両形状の
/// ルートまでの半径の小さい方を保持する。
/// 引数 radii は (形状Aのルート半径, 形状Bのルート半径)。
pub fn init_gsk_agent(arg: i32, node_b_root_type: i32, radii: (f32, f32)) -> GskAgentInit {
    GskAgentInit {
        flag06: 1,
        arg08: arg,
        cached_distance: -1.0,
        normal_w: -1.0,
        zeros: [0.0; 3],
        min_radius: if radii.0 < radii.1 { radii.0 } else { radii.1 },
        init_variant_a_is_detailed: node_b_root_type == 4,
    }
}

/// 最近接判定の結果処理: 判定（シーム）が成功（0）なら
/// 距離 = 法線 w − 半径A − 半径B とし、分離法線へ回転済み法線（シーム）を入れ、
/// 距離が負の場合のみ出力コールバック（シーム）を呼ぶ。
/// 失敗なら分離法線を全て 0 にして常に出力コールバックを呼ぶ。
/// 戻り値は (分離法線, 出力コールバックを呼んだか)。
pub fn handle_gsk_result(
    result: i32,
    normal: [f32; 4],
    radius_a: f32,
    radius_b: f32,
    rotate: impl Fn([f32; 4]) -> [f32; 4],
) -> ([f32; 4], bool) {
    if result == 0 {
        let distance = normal[3] - radius_a - radius_b;
        let mut sep = rotate(normal);
        sep[3] = distance;
        (sep, distance < 0.0)
    } else {
        ([0.0; 4], true)
    }
}

/// ペア登録判定の中核: 判定（シーム）が成功（0）なら距離が負の場合のみ登録し、
/// 失敗なら常に登録する。
pub fn should_add_pair(result: i32, out_w: f32, radius_a: f32, radius_b: f32) -> bool {
    if result == 0 {
        let d = out_w - radius_a - radius_b;
        d < 0.0
    } else {
        true
    }
}

/// 接点処理の中核: 照会（シーム）が成功（0）なら接点
/// （位置・本体A・本体B・分離法線）をコレクタへ追加する。
pub fn process_gsk_contact(
    query_result: i32,
    hit_normal: [f32; 4],
    hit_pos: [f32; 3],
) -> Option<([f32; 3], [f32; 4])> {
    if query_result == 0 {
        Some((hit_pos, hit_normal))
    } else {
        None
    }
}

/// キャッシュ状態のリセット: 距離フィールドへ既定値（シーム: 共有定数）を入れ、
/// 続く4成分を全て 0 にする。
pub fn reset_gsk_state(default_value: f32) -> (f32, [f32; 4]) {
    (default_value, [0.0; 4])
}

/// 分離法線の確定: 相対変換（シーム）で法線（シームの解法結果）を求め、
/// 本体Aの回転で回した方向へ置き、w には 法線 w − 半径A − 半径B を入れる。
pub fn finalize_separating_normal(
    solver_normal: [f32; 4],
    radius_a: f32,
    radius_b: f32,
    rotate_dir: impl Fn([f32; 4]) -> [f32; 4],
) -> [f32; 4] {
    let mut out = rotate_dir(solver_normal);
    out[3] = solver_normal[3] - radius_a - radius_b;
    out
}

/// キャッシュ展開の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnpackedCache {
    /// 形状Aの頂点インデックス列の開始位置
    pub index_start: usize,
    /// 次元A
    pub dim_a: u8,
    /// 次元B
    pub dim_b: u8,
    /// 特徴A（パック値の下位4ビット）
    pub feature_a: u32,
    /// 特徴B（パック値の上位4ビット）
    pub feature_b: u32,
}

/// パック済み特徴値の展開: 下位が特徴A、上位が特徴B。
pub fn unpack_features(packed: u32) -> (u32, u32) {
    (packed & 0x0f, packed >> 4)
}

/// 1接点確定の前半中核（部分着地）: 解法（シーム）の結果から
/// ヒット法線を本体Aの回転行列で回した値を接点データへ入れ、
/// 距離 = 既存の距離二乗フィールド − 半径A − 半径B を計算する。
/// 戻り値は (回転済み法線, 距離)。距離が入力スカラー未満の場合の
/// 接点位置の調整は名前つきシームとして残す（後段フェーズ）。
pub fn closest_point_distance(
    hit_normal: [f32; 3],
    rotation_columns: &[[f32; 3]; 3],
    closest_distance_squared_field: f32,
    radius_a: f32,
    radius_b: f32,
) -> ([f32; 3], f32) {
    let rotated = [
        hit_normal[0] * rotation_columns[0][0] + hit_normal[1] * rotation_columns[1][0] + hit_normal[2] * rotation_columns[2][0],
        hit_normal[0] * rotation_columns[0][1] + hit_normal[1] * rotation_columns[1][1] + hit_normal[2] * rotation_columns[2][1],
        hit_normal[0] * rotation_columns[0][2] + hit_normal[1] * rotation_columns[1][2] + hit_normal[2] * rotation_columns[2][2],
    ];
    (rotated, closest_distance_squared_field - radius_a - radius_b)
}

/// 接点が確定するかの判定: 距離が入力スカラー未満なら真。
pub fn closest_point_accepted(distance: f32, input_scalar: f32) -> bool {
    distance < input_scalar
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_value_rules() {
        let mut comp = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(set_value_if_expected(2.0, 2.0, 9.0, -1.0, &mut comp), 9.0);
        assert_eq!(comp, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(set_value_if_expected(2.0, 3.0, 9.0, -1.0, &mut comp), -1.0);
        assert_eq!(comp, [0.0; 4]);
    }

    #[test]
    fn init_rules() {
        let a = init_gsk_agent(42, 4, (3.0, 1.5));
        assert_eq!((a.flag06, a.arg08), (1, 42));
        assert_eq!((a.cached_distance, a.normal_w), (-1.0, -1.0));
        assert_eq!(a.min_radius, 1.5);
        assert!(a.init_variant_a_is_detailed);
        assert!(!init_gsk_agent(0, 3, (1.0, 2.0)).init_variant_a_is_detailed);
    }

    #[test]
    fn result_handling() {
        let (sep, call) = handle_gsk_result(0, [0.0, 0.0, 1.0, 0.5], 0.25, 0.5, |n| n);
        assert_eq!(sep[3], -0.25);
        assert!(call);
        let (sep2, call2) = handle_gsk_result(0, [0.0, 0.0, 1.0, 2.0], 0.25, 0.5, |n| n);
        assert_eq!(sep2[3], 1.25);
        assert!(!call2);
        let (sep3, call3) = handle_gsk_result(1, [9.0; 4], 0.0, 0.0, |n| n);
        assert_eq!(sep3, [0.0; 4]);
        assert!(call3);
        assert!(should_add_pair(0, 0.5, 0.25, 0.5));
        assert!(!should_add_pair(0, 2.0, 0.25, 0.5));
        assert!(should_add_pair(7, 2.0, 0.25, 0.5));
    }

    #[test]
    fn contact_and_reset() {
        assert_eq!(process_gsk_contact(0, [0.0, 1.0, 0.0, 0.0], [1.0, 2.0, 3.0]), Some(([1.0, 2.0, 3.0], [0.0, 1.0, 0.0, 0.0])));
        assert_eq!(process_gsk_contact(3, [0.0; 4], [0.0; 3]), None);
        assert_eq!(reset_gsk_state(-1.0), (-1.0, [0.0; 4]));
    }

    #[test]
    fn separating_normal_and_unpack() {
        let out = finalize_separating_normal([0.0, 0.0, 1.0, 0.75], 0.25, 0.5, |n| n);
        assert_eq!(out[3], 0.0);
        assert_eq!(unpack_features(0x24), (4, 2));
        let cols = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let (rot, d) = closest_point_distance([0.0, 3.0, 0.0], &cols, 2.0, 0.5, 0.25);
        assert_eq!(rot, [0.0, 3.0, 0.0]);
        assert_eq!(d, 1.25);
        assert!(closest_point_accepted(1.25, 2.0));
        assert!(!closest_point_accepted(1.25, 1.0));
    }
}
