//! 凸包（ジオメトリハル）まわりの下書き。
//! ソート・マージ等の外部手続きは名前つきシームで受ける。

use crate::Vec4;

/// 三角形が退化しているかの判定：2 組の法線長二乗のどちらかが許容未満なら真。
/// 両方とも十分でも、辺ベクトルのコサイン関係で退化とみなす分岐を含む。
pub fn triangle_is_degenerate(a: Vec4, b: Vec4, c: Vec4, tolerance: f32) -> bool {
    let e1 = a.sub3(&b);
    let e2 = a.sub3(&c);
    let n = e1.cross(&e2);
    let f1 = b.sub3(&a);
    let f2 = b.sub3(&c);
    let m = f1.cross(&f2);
    if n.length_squared3() < tolerance || m.length_squared3() < tolerance {
        return true;
    }
    let g1 = a.sub3(&b);
    let g2 = c.sub3(&b);
    let d = g2.dot3(&g1);
    let prod = g1.length_squared3() * g2.length_squared3();
    let diff = prod - d * d;
    diff == 0.0
}

/// 相対角度計算への委譲シーム（中核は委譲先）。
pub fn calc_relative_angle(
    twist_a: Vec4,
    twist_b: Vec4,
    plane_a: Vec4,
    plane_b: Vec4,
    delegate: impl Fn(Vec4, Vec4, Vec4, Vec4) -> (Vec4, f32, f32),
) -> (Vec4, f32, f32) {
    delegate(twist_a, twist_b, plane_a, plane_b)
}

/// 共線点の除去（第 1 段）：w を 0 に初期化し、三つ組ごとに共線の中間点へ w=1 を立てる。
/// 最後に除去シーム（フラグ付き点を詰める）を呼ぶ。
pub fn remove_collinear_vertices(points: &mut Vec<Vec4>, tolerance: f32, compact: impl FnOnce(&mut Vec<Vec4>)) {
    for p in points.iter_mut() {
        p.w = 0.0;
    }
    let n = points.len();
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                if points[i].w == 1.0 || points[j].w == 1.0 || points[k].w == 1.0 {
                    continue;
                }
                let (pi, pj, pk) = (points[i], points[j], points[k]);
                let mut ab = pi.sub3(&pj);
                ab.normalize3();
                let ba = ab.neg4();
                let mut ac = pi.sub3(&pk);
                ac.normalize3();
                let ca = ac.neg4();
                let mut cb = pk.sub3(&pj);
                cb.normalize3();
                let bc = cb.neg4();
                let mut normal = ab.cross(&ac);
                if normal.length_squared3() < tolerance && ab.dot3(&ac) < 0.0 {
                    points[i].w = 1.0;
                    continue;
                }
                normal = cb.cross(&ca);
                if normal.length_squared3() < tolerance && cb.dot3(&ca) < 0.0 {
                    points[k].w = 1.0;
                    continue;
                }
                normal = ba.cross(&bc);
                if normal.length_squared3() < tolerance && ba.dot3(&bc) < 0.0 {
                    points[j].w = 1.0;
                }
            }
        }
    }
    compact(points);
}

/// 平面方程式から頂点集合を作る手続きの中核後段：
/// 全平面に対し距離 eps 超の頂点を落とす（内側判定）。
pub fn filter_vertices_inside_planes(verts: &mut Vec<Vec4>, planes: &[Vec4]) {
    let eps = 1e-5f32;
    verts.retain(|v| {
        for p in planes {
            let distance = p.x * v.x + p.y * v.y + p.z * v.z + p.w;
            if distance > eps {
                return false;
            }
        }
        true
    });
}

/// ベベル平面生成の歩行：支持方向→開始頂点→擬似角最小の頂点を辿り、平面方程式列を積む。
/// 擬似角はシーム。戻り値は使った頂点列。
pub fn build_bevel_planes_walk(
    plane_eqn: Vec4,
    vertices: &[Vec4],
    pseudo_angle: impl Fn(f32, f32) -> f32,
    plane_equations_out: &mut Vec<Vec4>,
) -> Vec<Vec4> {
    plane_equations_out.clear();
    plane_equations_out.push(plane_eqn);
    plane_equations_out.push(plane_eqn.neg4());
    let mut support_dir = if (1.0f32 - plane_eqn.z.abs()).abs() < 1e-6 {
        Vec4::new(1.0, 0.0, 0.0, 0.0).cross(&plane_eqn)
    } else {
        plane_eqn.cross(&Vec4::new(0.0, 0.0, 1.0, 0.0))
    };
    let mut max_dot = -3.40282e38f32;
    let mut start = 0usize;
    for (i, v) in vertices.iter().enumerate() {
        let d = v.dot3(&support_dir);
        if d > max_dot {
            max_dot = d;
            start = i;
        }
    }
    let mut visited = vec![false; vertices.len()];
    visited[start] = true;
    let mut used = vec![vertices[start]];
    let mut current_dir = support_dir.cross(&plane_eqn);
    current_dir = Vec4::new(
        current_dir.x + support_dir.x,
        current_dir.y + support_dir.y,
        current_dir.z + support_dir.z,
        0.0,
    );
    let mut current = start;
    let mut previous = start;
    let mut first = usize::MAX;
    let mut closest = start;
    let mut finished = false;
    while !finished {
        let mut current_sine = -2.0f32;
        current_dir.normalize3();
        let mut min_angle = 3.40282e38f32;
        for (v, vert) in vertices.iter().enumerate() {
            if v == current {
                continue;
            }
            let to_v = vert.sub3(&vertices[current]);
            let cross = current_dir.cross(&to_v);
            let dot = current_dir.dot3(&to_v);
            let len_to = to_v.length3();
            let (mut sin_t, cos_t) = (cross.length3() / len_to, dot / len_to);
            if cross.dot3(&plane_eqn) > 0.0 {
                sin_t *= -1.0;
            }
            let angle = pseudo_angle(cos_t, sin_t);
            if angle < min_angle {
                min_angle = angle;
                closest = v;
                current_sine = sin_t;
            }
        }
        if current != start {
            let edge = vertices[current].sub3(&vertices[previous]);
            let away = vertices[current].sub3(&vertices[closest]);
            let planar = if previous != closest { edge.cross(&away) } else { plane_eqn };
            let mut bevel = edge.cross(&planar);
            let dir_sign = if bevel.dot3(&away) < 1e-6 { -1.0 } else { 1.0 };
            bevel = Vec4::new(bevel.x * dir_sign, bevel.y * dir_sign, bevel.z * dir_sign, bevel.w * dir_sign);
            bevel.normalize3();
            bevel.w = -bevel.dot3(&vertices[current]);
            plane_equations_out.push(bevel);
        } else {
            first = closest;
        }
        if visited[closest] {
            finished = true;
        } else {
            visited[closest] = true;
            used.push(vertices[closest]);
            let mut to_closest = vertices[closest].sub3(&vertices[current]);
            to_closest.normalize3();
            if current_sine >= 1e-4 {
                current_dir = Vec4::new(
                    to_closest.x + current_dir.x,
                    to_closest.y + current_dir.y,
                    to_closest.z + current_dir.z,
                    0.0,
                );
            } else {
                current_dir = to_closest;
            }
            previous = current;
            current = closest;
        }
        let _ = &mut support_dir;
    }
    // 閉じ平面
    let edge = vertices[closest].sub3(&vertices[current]);
    let away = vertices[closest].sub3(&vertices[first]);
    let mut bevel = edge.cross(&plane_equations_out[0]);
    let dir_sign = if bevel.dot3(&away) < 1e-6 { -1.0 } else { 1.0 };
    bevel = Vec4::new(bevel.x * dir_sign, bevel.y * dir_sign, bevel.z * dir_sign, bevel.w * dir_sign);
    bevel.normalize3();
    bevel.w = -bevel.dot3(&vertices[closest]);
    plane_equations_out.push(bevel);
    used
}

/// 溶接判定の AABB 問い合わせ歩行：中心 ±1e-4 の箱で引き、他形状が三角で順序一致数 4 ならビットコードへ反映する。
pub fn weld_bitcode_walk(
    hits: &[u32],
    own_key: u32,
    edge_index: usize,
    mut child_is_triangle_with_order4: impl FnMut(u32) -> Option<i32>,
    test_consistency: bool,
    bitcode: &mut u16,
    mut encode: impl FnMut(u16, usize, i32) -> u16,
) -> bool {
    let mut result = true;
    for &other in hits.iter().rev() {
        if other == own_key {
            continue;
        }
        let Some(vertices_value) = child_is_triangle_with_order4(other) else { continue };
        if test_consistency {
            result = false;
        }
        *bitcode = encode(*bitcode, edge_index, vertices_value);
    }
    result
}

/// ハル構築エントリの再試行ラダー：許容パラメータを段階的に変えながら検証シームが真になるまで再構築する。
pub fn build_hull_retry_ladder(
    accurate_but_slow: bool,
    mut build: impl FnMut(u32) -> bool,
) -> bool {
    // 段階 0: 既定（post_filter=false, degenerate=4e-6）
    let mut valid = build(0);
    if !valid && accurate_but_slow {
        // 平面経路はシーム側。ここでは再試行せず戻る前提の分岐を保持
    }
    if accurate_but_slow {
        return valid;
    }
    if !valid {
        valid = build(1); // convert_to_unit_cube=true, post_filter=true
        if !valid {
            valid = build(2); // degenerate=2e-7
            if !valid {
                valid = build(3); // tol3=1e-6
            }
        }
    }
    valid
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degenerate_collinear() {
        let a = Vec4::new(0.0, 0.0, 0.0, 0.0);
        let b = Vec4::new(1.0, 0.0, 0.0, 0.0);
        let c = Vec4::new(2.0, 0.0, 0.0, 0.0);
        assert!(triangle_is_degenerate(a, b, c, 1e-6));
        let d = Vec4::new(0.0, 1.0, 0.0, 0.0);
        assert!(!triangle_is_degenerate(a, b, d, 1e-6));
    }
    #[test]
    fn collinear_middle_flagged() {
        let mut pts = vec![
            Vec4::new(0.0, 0.0, 0.0, 9.0),
            Vec4::new(1.0, 0.0, 0.0, 9.0),
            Vec4::new(2.0, 0.0, 0.0, 9.0),
        ];
        remove_collinear_vertices(&mut pts, 1e-6, |v| v.retain(|p| p.w != 1.0));
        assert_eq!(pts.len(), 2);
    }
    #[test]
    fn inside_filter() {
        let mut v = vec![Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(5.0, 0.0, 0.0, 0.0)];
        filter_vertices_inside_planes(&mut v, &[Vec4::new(1.0, 0.0, 0.0, -1.0)]);
        assert_eq!(v.len(), 1);
    }
    #[test]
    fn retry_ladder_order() {
        let mut stages = Vec::new();
        let ok = build_hull_retry_ladder(false, |s| {
            stages.push(s);
            s == 2
        });
        assert!(ok);
        assert_eq!(stages, vec![0, 1, 2]);
    }
}

/// チェーンスキーマ初期化の統括：初期化→ヤコビアン取得→LU 分解シーム→出力オフセット加算の順序。
pub fn build_ball_socket_chain(
    num_constraints: i32,
    tau: f32,
    damping: f32,
    cfm: f32,
    mut steps: impl FnMut(&str),
    build_lu: impl FnOnce(i32, f32),
    schema_size: usize,
    out_offset: &mut usize,
) {
    steps("init_schema");
    let _ = (tau, damping);
    steps("get_jacobians");
    steps("get_accumulator_offsets");
    steps("get_matrix_buffer");
    build_lu(num_constraints, cfm);
    *out_offset += schema_size;
}

/// 長距離レイ仮想マシンの開始：コレクション／ボディ／コレクタを保持して開始シームを呼ぶ。
pub fn long_ray_vm_start(
    state: &mut [usize; 3],
    collection: usize,
    body: usize,
    collector: usize,
    start_query: impl FnOnce(),
) {
    state[0] = collection;
    state[1] = body;
    state[2] = collector;
    start_query();
}

/// AABB 収集の高速経路：子 AABB 配列をコピー（連続物理時は展開シーム）しキー付与、256 未満かつ非連続ならソート省略。
pub fn collect_child_aabbs_fast(
    child_aabbs: &[(u32, u32)],
    keys: &[u32],
    use_continuous: bool,
    uncompress: impl Fn(u32) -> u32,
    sort: impl FnOnce(&mut Vec<(u32, u32)>),
) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, &key) in keys.iter().enumerate() {
        if key == 0xffff_ffff {
            break;
        }
        let dest_index = if (out.len()) < 256 { child_aabbs[i].0 } else { out.len() as u32 };
        let _ = dest_index;
        let val = if use_continuous { uncompress(child_aabbs[i].1) } else { child_aabbs[i].1 };
        out.push((val, key));
    }
    if !(out.len() < 256 && !use_continuous) {
        sort(&mut out);
    }
    out
}

/// ハル後段フィルタ第 1 段：辺情報を未訪問へ戻し、各辺と鏡辺を訪問済みにして
/// 退化した投影範囲外の候補頂点を収集する中核（候補収集はシーム）。
pub fn post_filter_mark_edges(edge_infos: &mut [u8]) {
    for info in edge_infos.iter_mut() {
        *info = 0; // NOT_VISITED
    }
}

/// 接平面方程式の生成：三つ組ごとに接方向×他辺を正規化し、w = -dot(法線, v0) とする。
pub fn tangent_plane_equation(v0: Vec4, v1: Vec4, v2: Vec4, degenerate_tolerance: f32) -> Option<Vec4> {
    let mut tangent_dir = v0.sub3(&v1);
    tangent_dir.normalize3();
    let mut other = v2.sub3(&v1);
    other.normalize3();
    let mut plane = tangent_dir.cross(&other);
    if plane.length_squared3() < degenerate_tolerance {
        return None;
    }
    plane.normalize3();
    plane.w = -plane.dot3(&v0);
    Some(plane)
}
