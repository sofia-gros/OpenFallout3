//! Havok 系の幾何ユーティリティ。表示平面の隅点、方向付き
//! バウンディングボックスの半分サイズ積、三角形の頂点溶接、
//! 線分上の最近点、ベクトル配列の近似一致、衝突ペアの優先度
//! 順序、球集合からの方向別エクステント。
//!
//! いずれも原典の計算トレース (条件評価と順序、反復回数と順序、
//! 代入と呼び出しの順序、定数) をそのまま再現する。

use crate::havok_vector_math::Vector4;

/// 表示平面の4つの隅点。中心に、エクステントでスケールした
/// 直交方向と、エクステントでスケールした法線直交方向を
/// 原典の順序 (+ +, + -, - +, - -) で加減したもの。
pub fn display_plane_corners(
    center: &Vector4,
    normal: &Vector4,
    perpendicular_to_normal: &Vector4,
    extent: &Vector4,
) -> [Vector4; 4] {
    let cross = normal.cross(perpendicular_to_normal);
    let mut corners = [*center; 4];
    let extent_cross = extent.multiplied_components(&cross);
    let extent_perpendicular = extent.multiplied_components(perpendicular_to_normal);
    corners[0] = corners[0].added(&extent_cross);
    corners[0] = corners[0].added(&extent_perpendicular);
    corners[1] = corners[1].added(&extent_cross);
    corners[1] = corners[1].subtracted(&extent_perpendicular);
    corners[2] = corners[2].subtracted(&extent_cross);
    corners[2] = corners[2].added(&extent_perpendicular);
    corners[3] = corners[3].subtracted(&extent_cross);
    corners[3] = corners[3].subtracted(&extent_perpendicular);
    corners
}

/// ストライド付き頂点バッファを3軸へ射影した境界を集計し、
/// 半分サイズと中心を導く。頂点は連続する3つの float として
/// `stride_bytes` 間隔で読み、3頂点1組で `vertex_count / 3` 組。
fn projected_bounds(
    vertex_bytes: &[u8],
    vertex_count: usize,
    stride_bytes: usize,
    axes: &[Vector4; 3],
) -> (Vector4, Vector4) {
    let mut minimum = Vector4::new(f32::MAX, f32::MAX, f32::MAX, 0.0);
    let mut maximum = Vector4::new(-f32::MAX, -f32::MAX, -f32::MAX, 0.0);
    let mut offset = 0usize;
    for _group in 0..vertex_count / 3 {
        for _vertex in 0..3 {
            let vertex = Vector4::new(
                f32::from_le_bytes(vertex_bytes[offset..offset + 4].try_into().unwrap()),
                f32::from_le_bytes(vertex_bytes[offset + 4..offset + 8].try_into().unwrap()),
                f32::from_le_bytes(vertex_bytes[offset + 8..offset + 12].try_into().unwrap()),
                0.0,
            );
            offset += stride_bytes;
            for axis_index in 0..3 {
                let projected = axes[axis_index].dot3(&vertex);
                if projected < minimum.component(axis_index) {
                    minimum.set_component(axis_index, projected);
                }
                if projected > maximum.component(axis_index) {
                    maximum.set_component(axis_index, projected);
                }
            }
        }
    }
    let mut middle = minimum.added(&maximum);
    middle.scale_all(0.5);
    let mut half_extents = maximum.subtracted(&minimum);
    half_extents.scale_all(0.5);
    let mut center = Vector4::new(
        middle.x * axes[0].x,
        middle.x * axes[0].y,
        middle.x * axes[0].z,
        middle.x * axes[0].w,
    );
    center.add_scalar_multiple(middle.y, &axes[1]);
    center.add_scalar_multiple(middle.z, &axes[2]);
    (half_extents, center)
}

/// 頂点集合の方向付きバウンディングボックスの半分サイズ積。
/// 2本の入力軸を正規直交化し (第1軸を正規化、第2軸は *元の*
/// 第1軸に対して直交化して正規化、第3軸はその外積を正規化)、
/// 射影した半分サイズを測り、3つの半分サイズの積を返す。
pub fn oriented_box_half_extent_product(
    vertex_bytes: &[u8],
    vertex_count: usize,
    stride_bytes: usize,
    axes_in: &[Vector4; 3],
) -> f32 {
    let mut axes = [axes_in[0], axes_in[1], axes_in[2]];
    axes[0].normalize3();
    let projection = axes_in[1].dot3(&axes_in[0]);
    axes[1].subtract_scalar_multiple(projection, &axes_in[0]);
    axes[1].normalize3();
    axes[2] = axes_in[0].cross(&axes_in[1]);
    axes[2].normalize3();
    let (half_extents, _center) = projected_bounds(vertex_bytes, vertex_count, stride_bytes, &axes);
    half_extents.x * half_extents.y * half_extents.z
}

/// 辺を共有する2つの三角形の溶接。第1の三角形の3頂点を
/// `edge_index` から (3で割った余りで回して) `vertices` へ書き、
/// 第2の三角形の頂点のうち、書き込んだ最初の2頂点のいずれとも
/// 完全には一致しない (3成分距離の2乗が 0 でない) ものを追加する。
/// 一致したものは `ordered` へ位置を記録する。書いた頂点数を返す。
pub fn weld_triangle_vertices(
    triangle: &[Vector4; 3],
    other: &[Vector4; 3],
    edge_index: i32,
    vertices: &mut [Vector4; 6],
    ordered: &mut [i32; 2],
) -> i32 {
    vertices[0] = triangle[(edge_index % 3) as usize];
    let vertex_total = 3i32;
    vertices[1] = triangle[((edge_index + 1) % vertex_total) as usize];
    vertices[2] = triangle[((edge_index + 2) % vertex_total) as usize];
    let mut count = vertex_total;
    'next_vertex: for i in 0..3usize {
        for j in 0..2usize {
            let difference = vertices[j].subtracted(&other[i]);
            if difference.length_squared3() == 0.0 {
                ordered[j] = i as i32;
                continue 'next_vertex;
            }
        }
        vertices[count as usize] = other[i];
        count += 1;
    }
    count
}

/// 線分 `b` から `c` の上で、基準点 `a` に対する最近点。
/// 射影が線分の始点より手前なら `b`、終端より先なら `c`、
/// それ以外は補間した点を返す。端点の全4成分が結果に残る。
pub fn closest_point_on_segment(a: &[f32; 4], b: &[f32; 4], c: &[f32; 4]) -> [f32; 4] {
    let from_a = [b[0] - a[0], b[1] - a[1], b[2] - a[2], 0.0];
    let segment = [c[0] - b[0], c[1] - b[1], c[2] - b[2], c[3] - b[3]];
    let length_squared = segment[0] * segment[0] + segment[1] * segment[1] + segment[2] * segment[2];
    let product_x = (segment[0] * from_a[0]) as f64;
    let dot = (product_x + (segment[1] * from_a[1]) as f64 + (segment[2] * from_a[2]) as f64) as f32;
    let numerator = -dot;
    if numerator <= 0.0 {
        return *b;
    }
    if length_squared <= numerator {
        return *c;
    }
    let fraction = numerator / length_squared;
    [
        fraction * segment[0] + b[0],
        fraction * segment[1] + b[1],
        segment[2] * fraction + b[2],
        segment[3] * fraction + b[3],
    ]
}

/// 2つの4成分ベクトルの成分ごとの近似一致。
/// 全成分の絶対差が 0.001 以下でなければならない。
pub fn vector4_nearly_equal(a: &Vector4, b: &Vector4) -> bool {
    let difference = a.subtracted(b);
    difference.x.abs() <= 0.001
        && difference.y.abs() <= 0.001
        && difference.z.abs() <= 0.001
        && difference.w.abs() <= 0.001
}

/// 保持カウントを持つ4成分ベクトルの配列。
#[derive(Debug, Clone, PartialEq)]
pub struct VectorArray {
    pub values: Vec<Vector4>,
    pub count: i32,
}

/// 2つのベクトル配列が等しいか。保持カウントが一致し、
/// 各ベクトルの組 (要素ごとに4 float、順序通り) が近似一致
/// しなければならない。最初の不一致で止まる。
pub fn vector_arrays_equal(left: &VectorArray, right: &VectorArray) -> bool {
    let count = left.count;
    let mut equal = count == right.count;
    if equal {
        let mut index = 0;
        while index < count && equal {
            equal = vector4_nearly_equal(&left.values[index as usize], &right.values[index as usize]);
            index += 1;
        }
    }
    equal
}

/// 優先度を持つ衝突品質レコード。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionQuality {
    pub priority: u32,
}

/// 衝突ペアの一方。衝突品質を通じてボディを参照する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PairSide {
    pub quality: CollisionQuality,
}

/// 2つの側からなる衝突ペア。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionPair {
    pub first: PairSide,
    pub second: PairSide,
}

/// 優先度によるペアの順序。第1の側の品質優先度で決め、
/// 同点なら第2の側の品質優先度で決める。
pub fn collision_pair_less(a: &CollisionPair, b: &CollisionPair) -> bool {
    let priority_a = a.first.quality.priority;
    let priority_b = b.first.quality.priority;
    priority_a < priority_b
        || (priority_a == priority_b && a.second.quality.priority < b.second.quality.priority)
}

/// 衝突球。中心と半径。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionSphere {
    pub position: Vector4,
    pub radius: f32,
}

/// 形状のエクステントを測る方向。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplittingDirection {
    pub direction: Vector4,
}

/// 方向別エクステントのレコード。キーと、分割方向ごとに
/// 形状の球の射影の最小・最大を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionalExtents {
    pub key: u32,
    pub extents: Vec<[f32; 2]>,
}

/// 衝突球で与えられる形状の方向別エクステントレコードを作る。
/// 方向ごとに、全ての球の射影中心から半径を引いた値と
/// 加えた値の最小・最大を取る。球が無ければ両端とも 0。
pub fn directional_extents_for_spheres(
    key: u32,
    spheres: &[CollisionSphere],
    directions: &[SplittingDirection],
) -> DirectionalExtents {
    let mut entry = DirectionalExtents {
        key,
        extents: Vec::new(),
    };
    for splitting in directions {
        let (minimum, maximum) = if !spheres.is_empty() {
            let direction = splitting.direction;
            let first_radius = spheres[0].radius;
            let first_distance = spheres[0].position.dot3(&direction);
            let mut min_value = first_distance - first_radius;
            let mut max_value = first_distance + first_radius;
            for sphere in &spheres[1..] {
                let distance = sphere.position.dot3(&direction);
                let radius = sphere.radius;
                let low = distance - radius;
                let high = distance + radius;
                if low < min_value {
                    min_value = low;
                }
                if high > max_value {
                    max_value = high;
                }
            }
            (min_value, max_value)
        } else {
            (0.0, 0.0)
        };
        entry.extents.push([minimum, maximum]);
    }
    entry
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32, z: f32, w: f32) -> Vector4 {
        Vector4::new(x, y, z, w)
    }

    #[test]
    fn display_plane_corners_offsets() {
        let corners = display_plane_corners(
            &v(1.0, 2.0, 3.0, 0.0),
            &v(0.0, 0.0, 1.0, 0.0),
            &v(1.0, 0.0, 0.0, 0.0),
            &v(2.0, 2.0, 2.0, 2.0),
        );
        assert_eq!(corners[0], v(3.0, 4.0, 3.0, 0.0));
        assert_eq!(corners[1], v(-1.0, 4.0, 3.0, 0.0));
        assert_eq!(corners[2], v(3.0, 0.0, 3.0, 0.0));
        assert_eq!(corners[3], v(-1.0, 0.0, 3.0, 0.0));
    }

    #[test]
    fn segment_closest_point_branches() {
        let out = closest_point_on_segment(&[10.0, 0.0, 0.0, 0.0], &[0.0, 0.0, 0.0, 5.0], &[1.0, 0.0, 0.0, 7.0]);
        assert_eq!(out, [1.0, 0.0, 0.0, 7.0]);
        let out = closest_point_on_segment(&[-10.0, 0.0, 0.0, 0.0], &[0.0, 0.0, 0.0, 5.0], &[1.0, 0.0, 0.0, 7.0]);
        assert_eq!(out, [0.0, 0.0, 0.0, 5.0]);
        let out = closest_point_on_segment(&[0.5, 1.0, 0.0, 0.0], &[0.0, 0.0, 0.0, 2.0], &[1.0, 0.0, 0.0, 4.0]);
        assert_eq!(out, [0.5, 0.0, 0.0, 3.0]);
    }

    #[test]
    fn weld_shared_edge_appends_only_unmatched() {
        let triangle = [v(0.0, 0.0, 0.0, 0.0), v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0)];
        let other = [v(1.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 0.0, 0.0), v(0.0, 0.0, 1.0, 0.0)];
        let mut vertices = [v(9.0, 9.0, 9.0, 9.0); 6];
        let mut ordered = [-7, -7];
        let count = weld_triangle_vertices(&triangle, &other, 0, &mut vertices, &mut ordered);
        assert_eq!(count, 4);
        assert_eq!(vertices[0], triangle[0]);
        assert_eq!(vertices[1], triangle[1]);
        assert_eq!(vertices[2], triangle[2]);
        assert_eq!(vertices[3], v(0.0, 0.0, 1.0, 0.0));
        assert_eq!(ordered, [1, 0]);
    }

    #[test]
    fn vector_arrays_equal_with_epsilon() {
        let left = VectorArray {
            values: vec![v(1.0, 2.0, 3.0, 4.0), v(0.0, 0.0, 0.0, 0.0)],
            count: 2,
        };
        let right_far = VectorArray {
            values: vec![v(1.0005, 2.0, 3.0, 4.0), v(0.0, 0.0, 0.0, 0.002)],
            count: 2,
        };
        assert!(!vector_arrays_equal(&left, &right_far));
        let right_close = VectorArray {
            values: vec![v(1.0005, 2.0, 3.0, 4.0), v(0.0, 0.0, 0.0, 0.0009)],
            count: 2,
        };
        assert!(vector_arrays_equal(&left, &right_close));
        let wrong_count = VectorArray {
            values: vec![v(1.0, 2.0, 3.0, 4.0)],
            count: 1,
        };
        assert!(!vector_arrays_equal(&left, &wrong_count));
    }

    #[test]
    fn collision_pair_less_orders_by_first_then_second() {
        let pair = |f: u32, s: u32| CollisionPair {
            first: PairSide {
                quality: CollisionQuality { priority: f },
            },
            second: PairSide {
                quality: CollisionQuality { priority: s },
            },
        };
        assert!(collision_pair_less(&pair(1, 9), &pair(2, 0)));
        assert!(collision_pair_less(&pair(1, 3), &pair(1, 4)));
        assert!(!collision_pair_less(&pair(1, 4), &pair(1, 4)));
        assert!(!collision_pair_less(&pair(2, 0), &pair(1, 9)));
    }

    #[test]
    fn directional_extents_cover_all_spheres() {
        let spheres = [
            CollisionSphere {
                position: v(1.0, 0.0, 0.0, 0.0),
                radius: 0.5,
            },
            CollisionSphere {
                position: v(3.0, 0.0, 0.0, 0.0),
                radius: 1.0,
            },
        ];
        let directions = [SplittingDirection {
            direction: v(1.0, 0.0, 0.0, 0.0),
        }];
        let entry = directional_extents_for_spheres(42, &spheres, &directions);
        assert_eq!(entry.key, 42);
        assert_eq!(entry.extents, vec![[0.5, 4.0]]);
        let empty = directional_extents_for_spheres(1, &[], &directions);
        assert_eq!(empty.extents, vec![[0.0, 0.0]]);
    }

    #[test]
    fn oriented_box_product_for_cube_extreme_vertices() {
        let verts: [[f32; 3]; 6] = [
            [-0.5, -0.5, -0.5],
            [0.5, 0.5, 0.5],
            [0.5, -0.5, 0.5],
            [-0.5, 0.5, -0.5],
            [0.5, 0.5, -0.5],
            [-0.5, -0.5, 0.5],
        ];
        let mut bytes = Vec::new();
        for vertex in verts {
            for component in vertex {
                bytes.extend_from_slice(&component.to_le_bytes());
            }
        }
        let axes = [v(1.0, 0.0, 0.0, 0.0), v(0.0, 1.0, 0.0, 0.0), v(0.0, 0.0, 1.0, 0.0)];
        let product = oriented_box_half_extent_product(&bytes, 6, 12, &axes);
        assert!((product - 0.125).abs() < 1e-6, "product = {product}");
    }
}
