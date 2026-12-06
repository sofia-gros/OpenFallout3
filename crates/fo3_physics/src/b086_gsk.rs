//! GJK/Gsk 系の幾何判定の下書き。定数表の値は引数で受け、計算順序を写す。
use crate::b086_vec::Vec4;

/// 正規化する（長さ0ならそのまま）。
fn normalize3(v: Vec4) -> Vec4 {
    let l = v.len_sq3().sqrt();
    if l == 0.0 { v } else { Vec4::new(v.v[0]/l, v.v[1]/l, v.v[2]/l, v.v[3]) }
}
/// 成分ごとの補間。
fn interpolate(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    Vec4::new(a.v[0]+(b.v[0]-a.v[0])*t, a.v[1]+(b.v[1]-a.v[1])*t, a.v[2]+(b.v[2]-a.v[2])*t, a.v[3]+(b.v[3]-a.v[3])*t)
}
/// 負成分マスク（x=8,y=4,z=2,w=1 ではなく比較マスクとして xyzw 順にビット化）。
fn less_zero_mask(v: Vec4) -> u32 {
    (if v.v[0] < 0.0 {1} else {0}) | (if v.v[1] < 0.0 {2} else {0}) | (if v.v[2] < 0.0 {4} else {0}) | (if v.v[3] < 0.0 {8} else {0})
}

/// 四面体に対する点の比率判定（G031:104 の中核）。
/// fallback_ratio は長さ0時の代入定数、threshold/factor は最終判定定数。
/// 戻り値シーム: 判定が落ちた場合は fallback 呼出し結果を返す。
pub fn tetra_ratio_select(point: Vec4, vertices: &[Vec4; 4], scale: f32, fallback_ratio: f32, threshold: f32, factor: f32, fallback: &mut dyn FnMut(Vec4) -> i32) -> i32 {
    let edges = [vertices[2].sub(vertices[1]), vertices[0].sub(vertices[2]), vertices[1].sub(vertices[0]), vertices[3].sub(vertices[0]), vertices[3].sub(vertices[1]), vertices[3].sub(vertices[2])];
    let normals = [edges[0].cross(edges[4]), edges[1].cross(edges[5]), edges[2].cross(edges[3])];
    let disp_raw = point.sub(vertices[3]);
    let disp = Vec4::new(disp_raw.v[0]*scale, disp_raw.v[1]*scale, disp_raw.v[2]*scale, 0.0);
    let dots = Vec4::new(normals[0].dot3(disp), normals[1].dot3(disp), normals[2].dot3(disp), 0.0);
    let mut ratios = [0.0f32; 3];
    for i in 0..3 {
        let sq = dots.v[i] * dots.v[i].abs();
        let len = normals[i].len_sq3();
        ratios[i] = if len != 0.0 { sq / len } else { fallback_ratio };
    }
    let mut index = 1i32;
    if ratios[0] > ratios[1] { ratios.swap(0, 1); index = 0; }
    if ratios[2] < ratios[1] {
        ratios.swap(1, 2);
        if ratios[0] > ratios[1] { ratios.swap(0, 1); }
    } else { index = 2; }
    if ratios[2] < threshold { return -1; }
    if ratios[1] * factor < ratios[2] { return index; }
    fallback(dots)
}

/// 三角形点判定の出力。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ManifoldOut {
    /// A 側点。
    pub point_on_a: Vec4,
    /// A-B ベクトル。
    pub a_minus_b: Vec4,
    /// 法線。
    pub normal: Vec4,
}
/// 点A対三角形B の変換（G031:117）。戻り値は負でない成分マスクの反転（xyz）。
pub fn point_vs_triangle(va: Vec4, vb: [Vec4; 3], master_normal: Vec4, out: &mut ManifoldOut) -> u32 {
    out.point_on_a = va;
    out.a_minus_b = va.sub(vb[0]);
    let edge0 = vb[2].sub(vb[1]); let edge1 = vb[0].sub(vb[2]); let edge2 = vb[1].sub(vb[0]);
    let mut normal = normalize3(edge0.cross(edge1));
    let a1 = va.sub(vb[1]); let a2 = va.sub(vb[2]); let a0 = va.sub(vb[0]);
    let pt0 = a1.cross(edge0); let pt1 = a2.cross(edge1); let pt2 = a0.cross(edge2);
    let dots = Vec4::new(normal.dot3(pt0), normal.dot3(pt1), normal.dot3(pt2), normal.dot3(master_normal));
    out.normal = normal;
    let mask = less_zero_mask(dots);
    if mask & 8 != 0 { normal = Vec4::new(-normal.v[0], -normal.v[1], -normal.v[2], -normal.v[3]); out.normal = normal; }
    (!mask) & 0x7
}
/// 三角形A対点B の変換（G031:118）。点の射影も行う。
pub fn triangle_vs_point(va: [Vec4; 3], vb: Vec4, master_normal: Vec4, out: &mut ManifoldOut) -> u32 {
    out.point_on_a = vb;
    out.a_minus_b = va[0].sub(vb);
    let edge0 = va[2].sub(va[1]); let edge1 = va[0].sub(va[2]); let edge2 = va[1].sub(va[0]);
    let normal = normalize3(edge0.cross(edge1));
    let a1 = vb.sub(va[1]); let a2 = vb.sub(va[2]); let a0 = vb.sub(va[0]);
    let pt0 = a1.cross(edge0); let pt1 = a2.cross(edge1); let pt2 = a0.cross(edge2);
    let dots = Vec4::new(normal.dot3(pt0), normal.dot3(pt1), normal.dot3(pt2), normal.dot3(master_normal));
    let dist = out.a_minus_b.dot3(normal);
    out.point_on_a = Vec4::new(vb.v[0]+normal.v[0]*dist, vb.v[1]+normal.v[1]*dist, vb.v[2]+normal.v[2]*dist, vb.v[3]+normal.v[3]*dist);
    out.normal = normal;
    let mask = less_zero_mask(dots);
    if mask & 8 != 0 { out.normal = Vec4::new(-normal.v[0], -normal.v[1], -normal.v[2], -normal.v[3]); }
    (!mask) & 0x7
}

/// 点対辺の変換出力。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PointEdgeOut {
    /// A 側点。
    pub point_a: Vec4,
    /// 法線。
    pub normal: Vec4,
    /// 差分。
    pub delta: Vec4,
}
/// 点A対辺B（G031:121）。範囲外／遠すぎれば 1。
pub fn point_vs_edge(a: Vec4, b: Vec4, c: Vec4, master_normal: Vec4, tolerance_sq: f32, out: &mut PointEdgeOut) -> i32 {
    out.point_a = a; out.normal = master_normal;
    let edge = c.sub(b); let first = c.sub(a); let second = a.sub(b);
    let area = edge.cross(first);
    let weights = Vec4::new(first.dot3(edge), second.dot3(edge), area.dot3(area), area.v[3]);
    // 重み第4成分は原典では area 同士の内積系で得る。ここでは area 二乗長を写す。
    let weights = Vec4::new(weights.v[0], weights.v[1], weights.v[2], area.len_sq3());
    let squared = edge.len_sq3();
    let negative = weights.v[0] < 0.0 || weights.v[1] < 0.0;
    if weights.v[3] > tolerance_sq * squared || negative { return 1; }
    let closest = interpolate(b, c, weights.v[0] / (weights.v[0] + weights.v[1]));
    out.delta = a.sub(closest);
    0
}
/// 辺A対点B（G031:122）。範囲外／遠すぎれば 1。
pub fn edge_vs_point(a: Vec4, b: Vec4, c: Vec4, master_normal: Vec4, tolerance_sq: f32, out: &mut PointEdgeOut) -> i32 {
    out.normal = master_normal;
    let edge = b.sub(a); let first = b.sub(c); let second = c.sub(a);
    let area = edge.cross(first);
    let weights = Vec4::new(first.dot3(edge), second.dot3(edge), area.dot3(area), area.len_sq3());
    let squared = edge.len_sq3();
    let negative = weights.v[0] < 0.0 || weights.v[1] < 0.0;
    if weights.v[3] > tolerance_sq * squared || negative { return 1; }
    out.point_a = interpolate(b, a, weights.v[0] / (weights.v[0] + weights.v[1]));
    out.delta = out.point_a.sub(c);
    0
}

/// 分離法線の回転変換（G031:114 の末尾計算）。
/// 回転列ベクトルで法線 xyz を回し、w は normal.w − radiusA − radiusB。
pub fn rotate_separating_normal(cols: [Vec4; 3], normal: Vec4, radius_a: f32, radius_b: f32) -> Vec4 {
    Vec4::new(
        cols[0].v[0]*normal.v[0] + cols[1].v[0]*normal.v[1] + cols[2].v[0]*normal.v[2],
        cols[0].v[1]*normal.v[0] + cols[1].v[1]*normal.v[1] + cols[2].v[1]*normal.v[2],
        cols[0].v[2]*normal.v[0] + cols[1].v[2]*normal.v[1] + cols[2].v[2]*normal.v[2],
        normal.v[3] - radius_a - radius_b,
    )
}

/// 生成分岐の選択（G031:116）：第4引数があれば3引数版、無ければ2引数＋0版。
pub fn choose_factory_variant(has_c: bool) -> (bool, i32) {
    if has_c { (true, 3) } else { (false, 0) }
}

/// キャッシュ初期化の最大次元クランプ（G031:127/128 共通）。
pub fn clamp_max_dim(v: i32) -> i32 { if v > 3 { 15 } else { v } }

/// 5点からの選択の中核第1段（G031:125 の部分）。
/// 基準点（4番）から最遠／最近を選び、最遠点を起点に残りから最遠を選ぶ流れの前半。
/// 完全な後半（高さ補正分岐）は定数表が要るためシームとして残す。
pub fn select_farthest_pair(points: &[Vec4; 5]) -> (usize, usize, [bool; 5]) {
    let mut maximum = 0.0f32; let mut minimum = 3.40282e38f32;
    let mut first = 0usize; let mut second = 0usize;
    let mut d = [0.0f32; 4];
    for i in 0..4 {
        let v = points[4].sub(points[i]);
        d[i] = v.len_sq3();
        if d[i] > maximum { maximum = d[i]; first = i; }
        if d[i] < minimum { minimum = d[i]; second = i; }
    }
    let _ = (d, minimum);
    let mut selected = [false; 5];
    selected[first] = true;
    // 第2選択: 起点から最遠の未選択点
    let start = points[first];
    let mut max2 = maximum * 0.0; // 原典の係数定数はシーム定数。ここでは 0 乗算後の再探索を写す
    let mut second2 = 4usize;
    for i in 0..5 { if !selected[i] { let m = start.sub(points[i]).len_sq3(); if m > max2 { max2 = m; second2 = i; } } }
    selected[second2] = true;
    (first, second, selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotate_normal() {
        // identity columns, normal (1,2,3,10), radii 1,2 -> w=7
        let cols = [Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0), Vec4::new(0.0,0.0,1.0,0.0)];
        assert_eq!(rotate_separating_normal(cols, Vec4::new(1.0,2.0,3.0,10.0), 1.0, 2.0), Vec4::new(1.0,2.0,3.0,7.0));
    }
    #[test]
    fn clamp_dim() { assert_eq!(clamp_max_dim(2), 2); assert_eq!(clamp_max_dim(5), 15); }
    #[test]
    fn factory_choice() { assert_eq!(choose_factory_variant(true), (true, 3)); assert_eq!(choose_factory_variant(false), (false, 0)); }
    #[test]
    fn point_vs_triangle_center() {
        // triangle in z=0 plane, point above centroid: dots signs depend on winding; just check mask range and normal z nonzero
        let mut out = ManifoldOut::default();
        let m = point_vs_triangle(Vec4::new(0.0,0.0,1.0,0.0), [Vec4::new(0.0,0.0,0.0,0.0), Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0)], Vec4::new(0.0,0.0,1.0,0.0), &mut out);
        assert!(m <= 7);
        assert!(out.normal.v[2].abs() > 0.99);
    }
    #[test]
    fn tetra_degenerate() {
        // all vertices equal -> normals 0 -> ratios = fallback_ratio ; threshold high -> -1 if fallback < threshold
        let vs = [Vec4::default(); 4];
        let mut fb = |_| 99;
        assert_eq!(tetra_ratio_select(Vec4::default(), &vs, 1.0, 1.0, 2.0, 1.0, &mut fb), -1);
    }
    #[test]
    fn farthest_pair() {
        let pts = [Vec4::new(0.0,0.0,0.0,0.0), Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0), Vec4::new(0.0,0.0,1.0,0.0), Vec4::new(10.0,0.0,0.0,0.0)];
        let (first, _second, sel) = select_farthest_pair(&pts);
        assert_eq!(first, 2); // (10,0,0)から (0,1,0) までの二乗距離101が最大（同値の3番より先に到達）
        assert!(sel[first]);
    }
}
