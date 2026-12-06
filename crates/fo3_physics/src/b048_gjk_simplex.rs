//! GJK 単体の向き判定と四面体内包判定の下書き（対象クレート: fo3_physics）。
//!
//! 三角形の辺テスト結果のビット化と向き反転、四面体各面の距離比による
//! 内包判定を再現する。辺テスト本体はシームに委ねる。

use crate::b048_gjk::V4;

fn sub(a: V4, b: V4) -> V4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn dot3(a: V4, b: V4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: V4, b: V4) -> V4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// 三角形単体の向き判定: 辺テスト結果の負成分をビット化し（下位 3 ビット）、
/// 向き指定があり全ビットが立ち、法線と反対側なら法線を反転し頂点 0/1 と
/// 重み 0/1 を入れ替えて状態を 1 にする。戻り値はビット。
pub fn simplex_triangle_orientation(
    tested: V4,
    orient: bool,
    normal: V4,
    first_vertex_a: V4,
    first_vertex_b: V4,
    vertices: &mut [V4],
    weights: &mut [f32],
) -> (i32, V4, i32) {
    let mut bits = 0i32;
    for i in 0..3 {
        if tested[i] < 0.0 {
            bits |= 1 << i;
        }
    }
    let mut result_normal = normal;
    let mut status = 0i32;
    if orient {
        if bits == 7 {
            let d = [
                (first_vertex_a[0] - first_vertex_b[0]) * normal[0],
                (first_vertex_a[1] - first_vertex_b[1]) * normal[1],
                (first_vertex_a[2] - first_vertex_b[2]) * normal[2],
                0.0,
            ];
            let dot = d[0] + d[1] + d[2];
            if dot < 0.0 {
                result_normal = [-normal[0], -normal[1], -normal[2], normal[3]];
                if vertices.len() >= 6 {
                    vertices.swap(0, 1);
                    vertices.swap(4, 5);
                }
                if weights.len() >= 2 {
                    weights.swap(0, 1);
                }
                status = 1;
            }
        }
    }
    (bits, result_normal, status)
}

/// 四面体内包判定（部分）: 4 頂点から 3 つの面法線を作り、各頂点距離の
/// 二乗比を求め（法線長二乗が 0 なら最大有限値）、小さい順に並べ替える。
/// 最小値がしきい値未満なら -1、2 番目が 3 番目より 1.1 倍以上小さければ
/// その添字、そうでなければ面側テストシームへ委譲する。
pub fn tetrahedron_containment(
    vertices: &[V4; 4],
    point: V4,
    threshold: f32,
    face_test: &dyn Fn(&[V4; 4], V4, &mut [f32; 4]) -> i32,
) -> i32 {
    let e21 = sub(vertices[2], vertices[1]);
    let e02 = sub(vertices[0], vertices[2]);
    let e10 = sub(vertices[1], vertices[0]);
    let e30 = sub(vertices[3], vertices[0]);
    let e31 = sub(vertices[3], vertices[1]);
    let e32 = sub(vertices[3], vertices[2]);
    let normals = [cross3(e21, e31), cross3(e02, e32), cross3(e10, e30)];
    let mut dist = [0.0f32; 3];
    for i in 0..3 {
        let n = normals[i];
        let len_sq = dot3(n, n);
        if len_sq != 0.0 {
            // 頂点 i から点への内積比（詳細な射影成分は面法線との内積で表す）。
            let d = sub(point, vertices[i]);
            dist[i] = dot3(d, n) / len_sq;
        } else {
            dist[i] = 3.402_820_2e38;
        }
    }
    let mut best_idx = 1i32;
    if dist[0] > dist[1] {
        dist.swap(0, 1);
        best_idx = 0;
    }
    if dist[1] > dist[2] {
        dist.swap(1, 2);
        if dist[0] > dist[1] {
            dist.swap(0, 1);
        }
    } else {
        best_idx = 2;
    }
    if dist[2] < threshold {
        return -1;
    }
    if dist[1] * 1.1 < dist[2] {
        return best_idx;
    }
    let mut dist4 = [dist[0], dist[1], dist[2], 0.0];
    face_test(vertices, point, &mut dist4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_bits() {
        let mut v = vec![[0.0; 4]; 6];
        let mut w = vec![1.0, 2.0];
        let (bits, _n, st) = simplex_triangle_orientation([-1.0, -2.0, -3.0, 0.0], false, [0.0, 0.0, 1.0, 0.0], [0.0; 4], [0.0; 4], &mut v, &mut w);
        assert_eq!(bits, 7);
        assert_eq!(st, 0);
    }

    #[test]
    fn containment_delegates() {
        let verts = [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let r = tetrahedron_containment(&verts, [0.1, 0.1, 0.1, 0.0], -1.0, &|_, _, _| 42);
        assert_eq!(r, 42);
    }
}
