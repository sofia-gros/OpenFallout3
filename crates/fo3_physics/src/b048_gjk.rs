//! GJK 系の近接判定部品の下書き（対象クレート: fo3_physics）。
//!
//! 単体（シンプレックス）の辺・面テスト、三角形法線距離、接触点選択、
//! 2 点単体の縮約などを再現する。大きな衝突ループ本体（レイキャスト・
//! クリッピング・ギャップ解法）は中核計算のみを着地させ、残部は名前つき
//! シームとして明示する。

/// 4 成分ベクトル。
pub type V4 = [f32; 4];

fn sub(a: V4, b: V4) -> V4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn mul(a: V4, b: V4) -> V4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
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
fn hadd3(a: V4) -> f32 {
    a[0] + a[1] + a[2]
}

/// ソート済みパック書き出し: 2 組のエントリ列をそれぞれ降順（最大 3 件）に並べ、
/// 交換回数が 1 のときだけ中間要素を入れ替えてから、連続領域へ書き出す。
/// 値列 words への書き出し位置は第 1 組の件数に依存する。
pub fn pack_sorted_entries(entries1: &[f32], entries2: &[f32]) -> (u8, u8, Vec<f32>) {
    fn sort3(vals: &[f32]) -> Vec<f32> {
        if vals.is_empty() {
            return Vec::new();
        }
        let mut v0 = vals[0];
        let mut out = vec![v0];
        if vals.len() >= 2 {
            let mut v1 = vals[1];
            let mut swaps = 0i32;
            if v1 > v0 {
                std::mem::swap(&mut v1, &mut v0);
                swaps = 1;
            }
            if vals.len() > 2 {
                let mut v2 = vals[2];
                if v2 > v0 {
                    std::mem::swap(&mut v2, &mut v0);
                    swaps += 1;
                }
                if swaps == 1 {
                    std::mem::swap(&mut v2, &mut v1);
                }
                out = vec![v0, v1, v2];
            } else {
                out = vec![v0, v1];
            }
        }
        out
    }
    let s1 = sort3(entries1);
    let s2 = sort3(entries2);
    let mut words = Vec::new();
    words.extend_from_slice(&s1);
    words.extend_from_slice(&s2);
    (entries1.len() as u8, entries2.len() as u8, words)
}

/// 四面体の面側テスト: 添字表 [2,3,0, 3,1,0 …] 相当の巡回で、各面について
/// 符号が逆転する側の距離を -1 に潰し、最後に残った正の距離の添字を返す。
pub fn tetrahedron_face_tests(vertices: &[V4; 4], point: V4, distances: &mut [f32; 4]) -> i32 {
    // 巡回表: i に対して a = table[i+2], b = table[i]（table = [2,0,1,2,0] 相当の巡回）
    let table: [usize; 5] = [0, 1, 2, 0, 1];
    for i in 0..3 {
        let a = table[i + 2];
        let b = table[i];
        if distances[a] >= 0.0 && distances[b] >= 0.0 {
            let ea = sub(vertices[a], vertices[i]);
            let eb = sub(vertices[b], vertices[i]);
            let d = sub(point, vertices[i]);
            let n = sub(vertices[3], vertices[i]);
            let da = hadd3(mul(d, ea));
            let db = hadd3(mul(d, eb));
            let na = hadd3(mul(n, ea));
            let nb = hadd3(mul(n, eb));
            let s = da * nb - db * na;
            if s < 0.0 {
                distances[b] = -1.0;
            } else {
                distances[a] = -1.0;
            }
        }
    }
    if distances[0] > 0.0 {
        return 0;
    }
    if distances[1] > 0.0 {
        return 1;
    }
    if distances[2] > 0.0 {
        return 2;
    }
    -1
}

/// 三角形の法線と符号付き距離: 辺ベクトルの外積を法線とし、参照方向と
/// 向きを合わせて正規化し、点との距離を返す。
pub fn triangle_normal_and_distance(tri: &[V4; 3], reference: V4, point: V4) -> (V4, f32) {
    let e0 = sub(tri[2], tri[1]);
    let e1 = sub(tri[0], tri[2]);
    let mut normal = cross3(e0, e1);
    let inv_len = 1.0 / dot3(normal, normal).sqrt();
    if dot3(normal, reference) < 0.0 {
        normal = [-normal[0], -normal[1], -normal[2], normal[3]];
    }
    normal = [normal[0] * inv_len, normal[1] * inv_len, normal[2] * inv_len, normal[3]];
    let d = sub(point, tri[0]);
    (normal, dot3(d, normal))
}

/// 辺同士の接触面: 最接近点シームの結果から面法線を作り、長さ条件で
/// 旧法線へフォールバックし、符号を旧法線に合わせて距離を w へ書く。
pub fn edge_edge_plane(
    edge_a: &[V4; 2],
    edge_b: &[V4; 2],
    old_normal: V4,
    closest: &dyn Fn(V4, V4, V4, V4) -> (V4, V4),
) -> (V4, V4) {
    let da = sub(edge_a[1], edge_a[0]);
    let db = sub(edge_b[1], edge_b[0]);
    let (first, _second) = closest(edge_a[0], da, edge_b[0], db);
    let mut plane = cross3(da, db);
    let len_sq_a = hadd3(mul(da, da));
    let len_sq_b = hadd3(mul(db, db));
    let len_sq = len_sq_a + len_sq_b;
    let cross_len_sq = dot3(plane, plane);
    if cross_len_sq * 0.001 > len_sq * len_sq {
        if dot3(plane, old_normal) < 0.0 {
            plane = [-plane[0], -plane[1], -plane[2], plane[3]];
        }
        let l = dot3(plane, plane).sqrt();
        plane = [plane[0] / l, plane[1] / l, plane[2] / l, plane[3]];
    } else {
        plane = old_normal;
    }
    let d = sub(edge_a[0], edge_b[0]);
    let dist = dot3(d, plane);
    let mut point_out = first;
    point_out[3] = dist;
    plane[3] = dist;
    (point_out, plane)
}

/// 接触点選択: (件数A<<3)|件数B の組で分岐する。
/// 9=点対点、10/17=点対辺、11/25=点対三角形、18=辺対辺。各補助計算はシーム。
pub struct ContactSolvers<'a> {
    /// 点対辺の距離と方向。
    pub point_to_edge: &'a dyn Fn(&[V4], &[V4], V4, &mut V4) -> f32,
    /// 点対三角形の距離と方向。
    pub point_to_triangle: &'a dyn Fn(V4, &[V4], V4, &mut V4) -> f32,
    /// 辺対辺。
    pub edge_to_edge: &'a dyn Fn(&[V4], &[V4], V4, &mut V4, &mut V4),
}

/// 接触点と方向を求める。戻り値は (点, 方向(w=距離))。
pub fn select_contact_point(
    first_in: &[V4],
    second_in: &[V4],
    count_a: i32,
    count_b: i32,
    axis: V4,
    solvers: &ContactSolvers,
) -> (V4, V4) {
    let pair = (count_a << 3) | count_b;
    let mut first = first_in;
    let mut second = second_in;
    let mut point = [0.0; 4];
    let mut out = [0.0; 4];
    match pair {
        9 => {
            out = sub(first[0], second[0]);
            let alignment = dot3(axis, out);
            let squared = dot3(out, out);
            let distance;
            if alignment * 1000.0 < squared {
                distance = dot3(out, axis);
                out = axis;
            } else {
                let l = dot3(out, out).sqrt();
                distance = l;
                out = [out[0] / l, out[1] / l, out[2] / l, out[3]];
            }
            out[3] = distance;
            point = first[0];
        }
        10 => {
            let distance = (solvers.point_to_edge)(first, second, axis, &mut out);
            out[3] = distance;
            point = first[0];
        }
        17 => {
            let distance = (solvers.point_to_edge)(second, first, axis, &mut out);
            point = second[0];
            point = [
                point[0] - distance * out[0],
                point[1] - distance * out[1],
                point[2] - distance * out[2],
                point[3] - distance * out[3],
            ];
            out[3] = -distance;
        }
        25 => {
            std::mem::swap(&mut first, &mut second);
            let distance = (solvers.point_to_triangle)(first[0], second, axis, &mut out);
            point = first[0];
            point = [
                point[0] - distance * out[0],
                point[1] - distance * out[1],
                point[2] - distance * out[2],
                point[3] - distance * out[3],
            ];
            out[3] = -distance;
        }
        11 => {
            let distance = (solvers.point_to_triangle)(first[0], second, axis, &mut out);
            point = first[0];
            out[3] = distance;
        }
        18 => {
            (solvers.edge_to_edge)(first, second, axis, &mut point, &mut out);
        }
        _ => {}
    }
    (point, out)
}

/// 2 点単体の縮約: 点が区間の両端で符号を分ける場合は外積方向を返し、
/// そうでなければ近い端点を残して件数を減らす。
pub fn reduce_two_point_simplex(
    points_a: &mut [V4],
    points_b: &mut [V4],
    count: &mut i32,
    flag: i32,
    point: V4,
) -> V4 {
    let v_dir = sub(points_a[1], points_a[0]);
    let v_a = sub(points_a[1], point);
    let v_b = sub(points_a[0], point);
    let d1 = dot3(v_a, v_dir);
    let d2 = dot3(v_b, v_dir);
    let sg1 = d1 < 0.0;
    let sg2 = d2 < 0.0;
    if sg1 != sg2 {
        let inv_len = 1.0 / dot3(v_dir, v_dir).sqrt();
        let v_norm = [v_dir[0] * inv_len, v_dir[1] * inv_len, v_dir[2] * inv_len, v_dir[3] * inv_len];
        let v_cross = cross3(v_a, v_b);
        return if flag == 1 {
            cross3(v_norm, v_cross)
        } else {
            cross3(v_cross, v_norm)
        };
    }
    if sg1 {
        points_a[0] = points_a[1];
        points_b[0] = points_b[1];
    }
    *count -= 1;
    if flag == 1 {
        sub(point, points_a[0])
    } else {
        sub(points_a[0], point)
    }
}

/// 生成データのコピー: スカラを移し、種別フラグで第 2 ベクトルを選ぶ。
/// フラグ 1 なら保持ベクトル、フラグ列が 1 なら w を全成分へ広げて
/// 乗算加算したもの、それ以外はもう一つの保持ベクトル。
pub fn copy_spawned(
    src_v: V4,
    src_scalar_at_12: f32,
    mode0: i32,
    mode1: i32,
    held_a: V4,
    held_b: V4,
    addend: V4,
) -> (V4, V4, f32) {
    let v00 = src_v;
    let v10;
    if mode0 == 1 {
        v10 = held_a;
    } else if mode1 == 1 {
        let w = src_v[3];
        let vb = [w, w, w, w];
        v10 = [
            vb[0] * v00[0] + addend[0],
            vb[1] * v00[1] + addend[1],
            vb[2] * v00[2] + addend[2],
            vb[3] * v00[3] + addend[3],
        ];
    } else {
        v10 = held_b;
    }
    (v00, v10, src_scalar_at_12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_sorts_descending() {
        let (c1, c2, w) = pack_sorted_entries(&[1.0, 3.0, 2.0], &[5.0]);
        assert_eq!((c1, c2), (3, 1));
        assert_eq!(w, vec![3.0, 2.0, 1.0, 5.0]);
    }

    #[test]
    fn triangle_normal_distance() {
        let tri = [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
        let (n, d) = triangle_normal_and_distance(&tri, [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 2.0, 0.0]);
        assert!((d - 2.0).abs() < 1e-6 || (d + 2.0).abs() < 1e-6);
        assert!(n[2].abs() > 0.99);
    }

    #[test]
    fn contact_point_to_point() {
        let solvers = ContactSolvers {
            point_to_edge: &|_, _, _, _| 0.0,
            point_to_triangle: &|_, _, _, _| 0.0,
            edge_to_edge: &|_, _, _, _, _| {},
        };
        let (p, o) = select_contact_point(
            &[[1.0, 0.0, 0.0, 0.0]],
            &[[0.0, 0.0, 0.0, 0.0]],
            1,
            1,
            [1.0, 0.0, 0.0, 0.0],
            &solvers,
        );
        assert_eq!(p, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(o[3], 1.0);
    }

    #[test]
    fn spawned_copy_modes() {
        let (v00, v10, s) = copy_spawned([1.0, 2.0, 3.0, 4.0], 9.0, 1, 0, [7.0; 4], [8.0; 4], [0.0; 4]);
        assert_eq!(v00, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(v10, [7.0; 4]);
        assert_eq!(s, 9.0);
        let (_, v10b, _) = copy_spawned([1.0, 1.0, 1.0, 2.0], 0.0, 0, 1, [7.0; 4], [8.0; 4], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(v10b, [3.0, 2.0, 2.0, 4.0]);
    }

    #[test]
    fn reduce_simplex_opposite_signs() {
        let mut a = vec![[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]];
        let mut b = vec![[0.0; 4], [0.0; 4]];
        let mut count = 2;
        let out = reduce_two_point_simplex(&mut a, &mut b, &mut count, 1, [0.5, 1.0, 0.0, 0.0]);
        assert_eq!(count, 2);
        assert!(out[1].abs() > 0.0);
    }
}
