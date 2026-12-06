//! B009 バンドル（衝突判定まわり第 1 群）の下書き移植。
//!
//! 平面方程式ユーティリティ、ボックス同士の辺同士接触テスト、
//! 凸型頂点接続テーブル、三角形形状の溶接情報の計算を収める。
//! いずれも原典の計算トレース（条件評価の順序、代入順序、定数）を
//! そのまま写したもので、未モデル化の呼び出し先はクロージャの
//! 継ぎ目として外から受け取る。

/// 3 平面の交点計算の結果。交点座標と、交点を作った 3 平面の番号を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneIntersectionPoint {
    /// 交点の 4 成分座標。
    pub point: [f32; 4],
    /// 1 番目の平面番号（2 番目より大きい場合は入れ替えた後の値）。
    pub first_index: i32,
    /// 2 番目の平面番号（1 番目より大きい場合は入れ替えた後の値）。
    pub second_index: i32,
    /// 3 番目の平面番号。
    pub third_index: i32,
}

/// 平面同士の外積（3 成分のみを使い、第 4 成分は 0）。
fn cross3(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// 3 平面の交点を計算する。
///
/// 列ベクトルは各平面ペアの外積、行列式は 1 番目の平面と 0 列目の
/// 3 成分内積。行列式の絶対値が許容誤差未満なら 1 を返して何も
/// 書き込まない。成功時は交点を逆行列式倍して返し、平面番号は
/// 1 番目と 2 番目を小さい順に並べ替えて記録する。
pub fn plane_triple_intersection(
    planes: &[[f32; 4]],
    first: usize,
    second: usize,
    third: usize,
    out: &mut PlaneIntersectionPoint,
) -> i32 {
    let plane_a = planes[first];
    let plane_b = planes[second];
    let plane_c = planes[third];
    let column0 = cross3(plane_b, plane_c);
    let column1 = cross3(plane_c, plane_a);
    let column2 = cross3(plane_a, plane_b);
    let determinant = plane_a[0] * column0[0] + plane_a[1] * column0[1] + plane_a[2] * column0[2];
    if determinant.abs() < 1.1920928955078125e-7 {
        return 1;
    }
    let inverse_determinant = 1.0 / determinant;
    let offsets = [-plane_a[3], -plane_b[3], -plane_c[3], 0.0];
    let mut point = [0.0f32; 4];
    for component in 0..4 {
        point[component] = offsets[1] * column1[component]
            + offsets[0] * column0[component]
            + offsets[2] * column2[component];
    }
    for component in 0..4 {
        out.point[component] = point[component] * inverse_determinant;
    }
    out.first_index = first as i32;
    out.second_index = second as i32;
    out.third_index = third as i32;
    if first > second {
        out.first_index = second as i32;
        out.second_index = first as i32;
    }
    0
}

/// 平面集合の中から、指定方向に最も離れた両端の交点を探す。
///
/// 2 平面を固定し、残りの平面との交点を順に調べる。最初の交点で
/// 両端を方向の正負 100000 倍だけずらした位置に初期化し、以後は
/// 各平面について端点との差分と平面係数の内積が許容誤差
/// （-1.1920928955078125e-7）を超えた場合にだけ端点を差し替える。
/// 端点の不足を補う処理は未モデル化のため継ぎ目として受け取る。
/// 両方向の補完が成功したら 0、そうでなければ 1 を返す。
pub fn plane_endpoint_search(
    planes: &[[f32; 4]],
    plane_count: usize,
    direction: [f32; 4],
    first: usize,
    second: usize,
    negative_end: &mut PlaneIntersectionPoint,
    positive_end: &mut PlaneIntersectionPoint,
    fill_missing_endpoint: &dyn Fn(&mut PlaneIntersectionPoint, &PlaneIntersectionPoint) -> bool,
) -> i32 {
    negative_end.first_index = -1;
    negative_end.second_index = -1;
    negative_end.third_index = -1;
    positive_end.first_index = -1;
    positive_end.second_index = -1;
    positive_end.third_index = -1;
    let tolerance = -1.1920928955078125e-7f32;
    let mut initialized = false;
    for index in 0..plane_count {
        if index == first || index == second {
            continue;
        }
        let mut point = PlaneIntersectionPoint::default();
        if plane_triple_intersection(planes, first, second, index, &mut point) != 0 {
            continue;
        }
        let (x, y, z, w) = (point.point[0], point.point[1], point.point[2], point.point[3]);
        if !initialized {
            initialized = true;
            let components = [x, y, z, w];
            for component in 0..4 {
                positive_end.point[component] = components[component] - direction[component] * 100000.0;
                negative_end.point[component] = -positive_end.point[component];
            }
        }
        let coefficients = planes[index];
        let positive_delta = [
            x - positive_end.point[0],
            y - positive_end.point[1],
            z - positive_end.point[2],
        ];
        let positive_dot = coefficients[0] * positive_delta[0]
            + positive_delta[1] * coefficients[1]
            + coefficients[2] * positive_delta[2];
        if positive_dot > tolerance {
            positive_end.point = [x, y, z, w];
            positive_end.first_index = point.first_index;
            positive_end.second_index = point.second_index;
            positive_end.third_index = point.third_index;
        }
        let negative_delta = [
            x - negative_end.point[0],
            y - negative_end.point[1],
            z - negative_end.point[2],
        ];
        let negative_dot = coefficients[0] * negative_delta[0]
            + negative_delta[1] * coefficients[1]
            + coefficients[2] * negative_delta[2];
        if negative_dot > tolerance {
            negative_end.point = [x, y, z, w];
            negative_end.first_index = point.first_index;
            negative_end.second_index = point.second_index;
            negative_end.third_index = point.third_index;
        }
    }
    if fill_missing_endpoint(negative_end, positive_end) && fill_missing_endpoint(positive_end, negative_end) {
        return 0;
    }
    1
}

/// フラグ付き値リスト。削除時にフラグを 0 に戻す性質を持つ。
#[derive(Clone, Debug, Default)]
pub struct FlaggedValueList<T> {
    /// 有効フラグ（削除操作で 0 にされる）。
    pub flag: u8,
    /// 値の並び。
    pub values: Vec<T>,
    /// 有効な値の個数。
    pub count: usize,
}

/// 値リストから指定位置の値を削除する。
///
/// フラグを 0 にし、末尾の値を削除位置へ移して個数を 1 減らす。
pub fn flagged_value_list_remove_at<T: Copy>(list: &mut FlaggedValueList<T>, index: usize) {
    list.flag = 0;
    list.values[index] = list.values[list.count - 1];
    list.count -= 1;
}

/// 辺同士接触の問い合わせ対象となる接触レコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeEdgeContact {
    /// 形状 A 側の特徴コード（下位 4 ビットが軸、上位が頂点符号選択）。
    pub feature_a: i32,
    /// 形状 B 側の特徴コード。
    pub feature_b: i32,
    /// 最も近い点の距離（原典はこの欄に距離そのものを書く）。
    pub closest_point_distance_squared: f32,
    /// 接触位置。
    pub contact_position: [f32; 4],
    /// 接触法線。
    pub hit_normal: [f32; 4],
}

/// ボックス同士判定の入力状態（基底ベクトル、回転、平行移動、閾値）。
#[derive(Clone, Copy, Debug)]
pub struct BoxBoxDetectionState {
    /// 形状 A の基底ベクトル（半分の辺の長さ）。
    pub box_basis: [f32; 4],
    /// 形状 B の基底ベクトル。
    pub third_basis: [f32; 4],
    /// 形状 B の回転行列の列。
    pub rotation: [[f32; 4]; 3],
    /// 形状 B の平行移動。
    pub translation: [f32; 4],
    /// 法線の最小長。
    pub min_normal_length: f32,
    /// 接触とみなす距離の上限。
    pub scalar: f32,
}

/// 4 成分の要素ごとの積。
fn component_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

/// 4 成分の要素ごとの和。
fn component_add(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// 3 成分内積。
fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 符号マスクとの排他的論理和で各成分の符号ビットを反転させる。
fn xor_components(value: [f32; 4], mask: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for component in 0..4 {
        out[component] = f32::from_bits(value[component].to_bits() ^ mask[component].to_bits());
    }
    out
}

/// ボックス同士の辺同士接触をテストする。
///
/// 2 本の辺の最近接パラメータを解き、範囲外なら接触なしとする。
/// 法線は辺同士の外積を、原典と同じ逆平方根の近似式
/// （0.5 * r * (3 - 長さ二乗 * r * r)、r は逆平方根近似）で
/// 正規化する。頂点符号テーブルと符号反転マスクは原典では
/// 外部データのため、継ぎ目として受け取る。
#[allow(clippy::too_many_arguments)]
pub fn box_box_test_edge_edge_contact(
    state: &BoxBoxDetectionState,
    contact: &mut EdgeEdgeContact,
    vertex_sign: &dyn Fn(u16) -> [f32; 4],
    negate_mask: [f32; 4],
) -> bool {
    let axis_a = (contact.feature_a & 0xf) as usize;
    let mut vertex_a = component_mul(
        state.box_basis,
        vertex_sign((contact.feature_a as u16) & 0x70),
    );
    let axis_b = (contact.feature_b & 0xf) as usize;
    let edge_len_b = state.third_basis[axis_b] + state.third_basis[axis_b];
    let vertex_b_local = component_mul(
        vertex_sign((contact.feature_b as u16) & 0x70),
        state.third_basis,
    );
    let mut edge_b = [0.0f32; 4];
    for component in 0..4 {
        edge_b[component] = edge_len_b * state.rotation[axis_b][component];
    }
    let edge_len_a = state.box_basis[axis_a] * -2.0;
    let mut vertex_b = [0.0f32; 4];
    for component in 0..4 {
        vertex_b[component] = vertex_b_local[1] * state.rotation[1][component]
            + vertex_b_local[0] * state.rotation[0][component]
            + (vertex_b_local[2] * state.rotation[2][component] + state.translation[component]);
    }
    let mut diff = [0.0f32; 4];
    for component in 0..4 {
        diff[component] = vertex_b[component] - vertex_a[component];
    }
    let ab = edge_b[axis_a] * edge_len_a;
    let bb = state.third_basis[axis_b] * state.third_basis[axis_b] * 4.0;
    let aa = edge_len_a * edge_len_a;
    let db = dot3(diff, edge_b);
    let denom = bb * aa - ab * ab;
    let abs_denom = denom.abs();
    let da = diff[axis_a] * edge_len_a;
    let mut t = da * bb - db * ab;
    if t <= abs_denom * 1.1920928955078125e-07 || t >= abs_denom * 0.99999988079071044921875 {
        return false;
    }
    t /= abs_denom;
    let u = t * ab - db;
    if u <= bb * 1.1920928955078125e-07 || u >= bb * 0.99999988079071044921875 {
        return false;
    }
    vertex_a[axis_a] = t * edge_len_a + vertex_a[axis_a];
    let mut edge_a = [0.0f32; 4];
    edge_a[axis_a] = edge_len_a * 0.5;
    let cross = cross3(edge_a, edge_b);
    let length_squared = cross[2] * cross[2] + (cross[1] * cross[1] + cross[0] * cross[0]);
    let rsqrt = 1.0 / length_squared.sqrt();
    let newton = 0.5 * rsqrt * (3.0 - length_squared * rsqrt * rsqrt);
    let inverse_length = if length_squared == 0.0 { 0.0 } else { newton };
    let mut normal = [0.0f32; 4];
    for component in 0..4 {
        normal[component] = inverse_length * cross[component];
    }
    let length = (cross[2] * cross[2] + (cross[1] * cross[1] + cross[0] * cross[0])) * inverse_length;
    if length < state.min_normal_length {
        return false;
    }
    if dot3(vertex_sign((contact.feature_a as u16) & 0x70), normal) < 0.0 {
        normal = xor_components(normal, negate_mask);
    }
    let distance = dot3(normal, diff);
    if distance > state.scalar {
        return false;
    }
    contact.contact_position = vertex_a;
    contact.hit_normal = xor_components(normal, negate_mask);
    contact.closest_point_distance_squared = distance;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_intersection_of_axis_planes() {
        // x=1, y=2, z=3 の 3 平面の交点は (1, 2, 3)。
        let planes = [
            [1.0, 0.0, 0.0, -1.0],
            [0.0, 1.0, 0.0, -2.0],
            [0.0, 0.0, 1.0, -3.0],
        ];
        let mut out = PlaneIntersectionPoint::default();
        assert_eq!(plane_triple_intersection(&planes, 0, 1, 2, &mut out), 0);
        assert_eq!(out.point, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!((out.first_index, out.second_index, out.third_index), (0, 1, 2));
    }

    #[test]
    fn plane_intersection_swaps_first_two_indices() {
        let planes = [
            [1.0, 0.0, 0.0, -1.0],
            [0.0, 1.0, 0.0, -2.0],
            [0.0, 0.0, 1.0, -3.0],
        ];
        let mut out = PlaneIntersectionPoint::default();
        assert_eq!(plane_triple_intersection(&planes, 2, 0, 1, &mut out), 0);
        assert_eq!((out.first_index, out.second_index, out.third_index), (0, 2, 1));
    }

    #[test]
    fn plane_endpoint_search_finds_point() {
        let planes = [
            [1.0, 0.0, 0.0, -1.0],
            [0.0, 1.0, 0.0, -2.0],
            [0.0, 0.0, 1.0, -3.0],
        ];
        let mut negative = PlaneIntersectionPoint::default();
        let mut positive = PlaneIntersectionPoint::default();
        let result = plane_endpoint_search(
            &planes,
            3,
            [0.0, 0.0, 0.0, 0.0],
            0,
            1,
            &mut negative,
            &mut positive,
            &|_target, _other| true,
        );
        assert_eq!(result, 0);
        assert_eq!(positive.point, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(negative.point, [1.0, 2.0, 3.0, 0.0]);
    }

    #[test]
    fn flagged_list_remove_at_swaps_last() {
        let mut list = FlaggedValueList { flag: 1, values: vec![10, 20, 30], count: 3 };
        flagged_value_list_remove_at(&mut list, 0);
        assert_eq!(list.flag, 0);
        assert_eq!(list.count, 2);
        assert_eq!(list.values[0], 30);
    }

}
