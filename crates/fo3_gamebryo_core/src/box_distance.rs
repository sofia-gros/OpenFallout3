//! 点と軸平行ボックス (中心原点、半分サイズで表現) の間の
//! 2乗距離。原典の面・辺・頂点ケースの判定と計算順序を
//! そのまま再現する。入力点は原典の呼び出し側と同じく
//! 書き換えられ、ボックス上の最近点になる。

/// 半分サイズで表す軸平行ボックス。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedBox {
    pub extents: [f32; 3],
}

#[allow(clippy::too_many_arguments)]
fn box_point_core(
    extents: &[f32; 3],
    i0: usize,
    i1: usize,
    i2: usize,
    point: &mut [f32; 3],
    direction: &[f32; 3],
    point_minus_extents: &[f32; 3],
    line_parameter: &mut f32,
    squared_distance: &mut f32,
) {
    let mut point_plus_extents = [0.0f32; 3];
    point_plus_extents[i1] = point[i1] + extents[i1];
    point_plus_extents[i2] = point[i2] + extents[i2];
    let component0 = direction[i0];
    let tangent2 = direction[i2];
    if direction[i0] * point_plus_extents[i1] >= direction[i1] * point_minus_extents[i0] {
        if direction[i0] * point_plus_extents[i2] >= direction[i2] * point_minus_extents[i0] {
            point[i0] = extents[i0];
            let inverse = 1.0 / direction[i0];
            point[i1] -= direction[i1] * point_minus_extents[i0] * inverse;
            point[i2] -= direction[i2] * point_minus_extents[i0] * inverse;
            *line_parameter = -point_minus_extents[i0] * inverse;
        } else {
            let mut length_squared = direction[i0] * direction[i0] + direction[i2] * direction[i2];
            let mut tmp = length_squared * point_plus_extents[i1]
                - direction[i1] * (component0 * point_minus_extents[i0] + direction[i2] * point_plus_extents[i2]);
            if tmp <= 2.0 * length_squared * extents[i1] {
                let t = tmp / length_squared;
                length_squared += direction[i1] * direction[i1];
                tmp = point_plus_extents[i1] - t;
                let delta = component0 * point_minus_extents[i0] + direction[i1] * tmp + tangent2 * point_plus_extents[i2];
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + tmp * tmp
                    + point_plus_extents[i2] * point_plus_extents[i2]
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = t - extents[i1];
                point[i2] = -extents[i2];
            } else {
                length_squared += direction[i1] * direction[i1];
                let delta = component0 * point_minus_extents[i0]
                    + direction[i1] * point_minus_extents[i1]
                    + tangent2 * point_plus_extents[i2];
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + point_minus_extents[i1] * point_minus_extents[i1]
                    + point_plus_extents[i2] * point_plus_extents[i2]
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = extents[i1];
                point[i2] = -extents[i2];
            }
        }
    } else if component0 * point_plus_extents[i2] >= direction[i2] * point_minus_extents[i0] {
        let mut length_squared = component0 * component0 + direction[i1] * direction[i1];
        let mut tmp = length_squared * point_plus_extents[i2]
            - direction[i2] * (component0 * point_minus_extents[i0] + direction[i1] * point_plus_extents[i1]);
        if tmp <= 2.0 * length_squared * extents[i2] {
            let t = tmp / length_squared;
            length_squared += direction[i2] * direction[i2];
            tmp = point_plus_extents[i2] - t;
            let delta = component0 * point_minus_extents[i0] + direction[i1] * point_plus_extents[i1] + tangent2 * tmp;
            let parameter = -delta / length_squared;
            *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                + point_plus_extents[i1] * point_plus_extents[i1]
                + tmp * tmp
                + delta * parameter;
            *line_parameter = parameter;
            point[i0] = extents[i0];
            point[i1] = -extents[i1];
            point[i2] = t - extents[i2];
        } else {
            length_squared += direction[i2] * direction[i2];
            let delta = component0 * point_minus_extents[i0]
                + direction[i1] * point_plus_extents[i1]
                + tangent2 * point_minus_extents[i2];
            let parameter = -delta / length_squared;
            *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                + point_plus_extents[i1] * point_plus_extents[i1]
                + point_minus_extents[i2] * point_minus_extents[i2]
                + delta * parameter;
            *line_parameter = parameter;
            point[i0] = extents[i0];
            point[i1] = -extents[i1];
            point[i2] = extents[i2];
        }
    } else {
        let mut length_squared = component0 * component0 + direction[i2] * direction[i2];
        let mut tmp = length_squared * point_plus_extents[i1]
            - direction[i1] * (component0 * point_minus_extents[i0] + direction[i2] * point_plus_extents[i2]);
        if tmp >= 0.0 {
            if tmp <= 2.0 * length_squared * extents[i1] {
                let t = tmp / length_squared;
                length_squared += direction[i1] * direction[i1];
                tmp = point_plus_extents[i1] - t;
                let delta = component0 * point_minus_extents[i0] + direction[i1] * tmp + tangent2 * point_plus_extents[i2];
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + tmp * tmp
                    + point_plus_extents[i2] * point_plus_extents[i2]
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = t - extents[i1];
                point[i2] = -extents[i2];
            } else {
                length_squared += direction[i1] * direction[i1];
                let delta = component0 * point_minus_extents[i0]
                    + direction[i1] * point_minus_extents[i1]
                    + tangent2 * point_plus_extents[i2];
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + point_minus_extents[i1] * point_minus_extents[i1]
                    + point_plus_extents[i2] * point_plus_extents[i2]
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = extents[i1];
                point[i2] = -extents[i2];
            }
            return;
        }
        let mut length_squared = component0 * component0 + direction[i1] * direction[i1];
        let mut tmp = length_squared * point_plus_extents[i2]
            - direction[i2] * (component0 * point_minus_extents[i0] + direction[i1] * point_plus_extents[i1]);
        if tmp >= 0.0 {
            if tmp <= 2.0 * length_squared * extents[i2] {
                let t = tmp / length_squared;
                length_squared += direction[i2] * direction[i2];
                tmp = point_plus_extents[i2] - t;
                let delta = component0 * point_minus_extents[i0] + direction[i1] * point_plus_extents[i1] + tangent2 * tmp;
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + point_plus_extents[i1] * point_plus_extents[i1]
                    + tmp * tmp
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = -extents[i1];
                point[i2] = t - extents[i2];
            } else {
                length_squared += direction[i2] * direction[i2];
                let delta = component0 * point_minus_extents[i0]
                    + direction[i1] * point_plus_extents[i1]
                    + tangent2 * point_minus_extents[i2];
                let parameter = -delta / length_squared;
                *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
                    + point_plus_extents[i1] * point_plus_extents[i1]
                    + point_minus_extents[i2] * point_minus_extents[i2]
                    + delta * parameter;
                *line_parameter = parameter;
                point[i0] = extents[i0];
                point[i1] = -extents[i1];
                point[i2] = extents[i2];
            }
            return;
        }
        length_squared += direction[i2] * direction[i2];
        let delta = component0 * point_minus_extents[i0]
            + direction[i1] * point_plus_extents[i1]
            + tangent2 * point_plus_extents[i2];
        let parameter = -delta / length_squared;
        *squared_distance += point_minus_extents[i0] * point_minus_extents[i0]
            + point_plus_extents[i1] * point_plus_extents[i1]
            + point_plus_extents[i2] * point_plus_extents[i2]
            + delta * parameter;
        *line_parameter = parameter;
        point[i0] = extents[i0];
        point[i1] = -extents[i1];
        point[i2] = -extents[i2];
    }
}

/// 直線 (点 `point`、方向 `direction`) とボックスの2乗距離。
/// 方向成分の積の比較で軸の順序を決め、コア計算へ渡す。
/// `point` はボックス上の最近点に書き換えられ、`line_parameter`
/// と `squared_distance` は原典通り加算・代入される。
pub fn line_box_squared_distance(
    oriented_box: &OrientedBox,
    point: &mut [f32; 3],
    direction: &[f32; 3],
    line_parameter: &mut f32,
    squared_distance: &mut f32,
) {
    let point_minus_extents = [
        point[0] - oriented_box.extents[0],
        point[1] - oriented_box.extents[1],
        point[2] - oriented_box.extents[2],
    ];
    let product_dx_py = direction[0] * point_minus_extents[1];
    let product_dy_px = direction[1] * point_minus_extents[0];
    if product_dy_px >= product_dx_py {
        let product_dz_px = direction[2] * point_minus_extents[0];
        let product_dx_pz = direction[0] * point_minus_extents[2];
        if product_dz_px >= product_dx_pz {
            box_point_core(&oriented_box.extents, 0, 1, 2, point, direction, &point_minus_extents, line_parameter, squared_distance);
        } else {
            box_point_core(&oriented_box.extents, 2, 0, 1, point, direction, &point_minus_extents, line_parameter, squared_distance);
        }
    } else {
        let product_dz_py = direction[2] * point_minus_extents[1];
        let product_dy_pz = direction[1] * point_minus_extents[2];
        if product_dz_py >= product_dy_pz {
            box_point_core(&oriented_box.extents, 1, 2, 0, point, direction, &point_minus_extents, line_parameter, squared_distance);
        } else {
            box_point_core(&oriented_box.extents, 2, 0, 1, point, direction, &point_minus_extents, line_parameter, squared_distance);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_case_with_permuted_axes() {
        // Hand-computed from the canon formulas: extents (1,1,1),
        // point (3, 0.5, 0.5), direction (-1, 0, 0). pmE = (2, -0.5, -0.5);
        // dispatcher: DyPx (0) >= DxPy (0.5) fails, DzPy (0) >= DyPz (0)
        // holds -> core(1, 2, 0). There ppE = (-, -, 1.5, 4) per axis,
        // LSqr = 1, tmp = 1.5 <= 2*1*1, t = 1.5, delta = -4,
        // parameter = 4, distance += 0.25 + 0 + 16 - 16 = 0.25, and the
        // point clamps to (-extents[0], extents[1], t - extents[2]).
        let b = OrientedBox { extents: [1.0, 1.0, 1.0] };
        let mut point = [3.0, 0.5, 0.5];
        let mut parameter = 0.0;
        let mut distance = 0.0;
        line_box_squared_distance(&b, &mut point, &[-1.0, 0.0, 0.0], &mut parameter, &mut distance);
        assert_eq!(point, [-1.0, 1.0, 0.5]);
        assert_eq!(parameter, 4.0);
        assert_eq!(distance, 0.25);
    }

    #[test]
    fn edge_case_accumulates_squared_distance() {
        // Hand-computed from the canon formulas: extents (1,1,1),
        // point (3,3,3), direction (0,0,-1) -> dispatcher picks the
        // (2,0,1) permutation; the core takes the first tmp>=0 /
        // tmp>2*LSqr*extent branch with LSqr 1, delta -2, so
        // parameter = 2 and distance += 4 + 4 + 16 - 4 = 20, and the
        // point clamps to (extents[0], -extents[1], extents[2]).
        let b = OrientedBox { extents: [1.0, 1.0, 1.0] };
        let mut point = [3.0, 3.0, 3.0];
        let mut parameter = 0.0;
        let mut distance = 0.0;
        line_box_squared_distance(&b, &mut point, &[0.0, 0.0, -1.0], &mut parameter, &mut distance);
        assert_eq!(point, [1.0, -1.0, 1.0]);
        assert_eq!(parameter, 2.0);
        assert_eq!(distance, 20.0);
    }
}
