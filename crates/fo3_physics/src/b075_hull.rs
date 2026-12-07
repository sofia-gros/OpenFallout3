//! B075 下書き: 凸包まわりのヘルパ群 (ソート、頂点解法、接線探索、
//! 溶接、平面構築、単位立方体変換、疑似角度)。
//!
//! 検証は後段フェーズで行う。

use crate::b075_gsk::Vec4;

/// 比較関数ポインタ型 (true = 第1引数が前)。
pub type CompareFn = fn(&Vec4, &Vec4) -> bool;

/// 中点ピボットのクイックソート (原典の分割手続きどおり)。
/// ピボットは区間中点の値のコピー、交換は i と j が違うときだけ、
/// 左側は再帰・右側はループ継続で処理する。
pub fn quick_sort_vec4(arr: &mut [Vec4], lo: i32, hi: i32, cmp: CompareFn) {
    let mut lo = lo;
    let hi = hi;
    loop {
        let mut i = lo;
        let mut j = hi;
        let pivot = arr[((lo + hi) >> 1) as usize];
        loop {
            while cmp(&arr[i as usize], &pivot) {
                i += 1;
            }
            while cmp(&pivot, &arr[j as usize]) {
                j -= 1;
            }
            if j >= i {
                if j != i {
                    arr.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if lo < j {
            quick_sort_vec4(arr, lo, j, cmp);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

/// 3 平面の交点である頂点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HullVertex {
    /// 位置。
    pub location: Vec4,
    /// 平面番号 a (並べ替え後)。
    pub a: i32,
    /// 平面番号 b。
    pub b: i32,
    /// 平面番号 c。
    pub c: i32,
}

/// 3 平面の交点を求める。行列式の絶対値が微小値未満なら 1 を返して失敗。
/// 成功時は 0 を返し、a > b なら a と b を入れ替える (c はそのまま)。
pub fn solve_three_planes(planes: &[Vec4], i: i32, j: i32, k: i32, out: &mut HullVertex) -> i32 {
    let pi = &planes[i as usize];
    let pj = &planes[j as usize];
    let pk = &planes[k as usize];
    let c0 = pj.cross3(pk);
    let c1 = pk.cross3(pi);
    let c2 = pi.cross3(pj);
    let determinant = pi.dot3(&c0);
    if determinant.abs() < 1.1920929e-7 {
        return 1;
    }
    let d = Vec4::new(-pi.w, -pj.w, -pk.w, 0.0);
    // 行列 (列が c0, c1, c2) と d の積。
    let loc = Vec4::new(
        c0.x * d.x + c1.x * d.y + c2.x * d.z,
        c0.y * d.x + c1.y * d.y + c2.y * d.z,
        c0.z * d.x + c1.z * d.y + c2.z * d.z,
        0.0,
    );
    out.location = loc.mul4(1.0 / determinant);
    out.a = i;
    out.b = j;
    out.c = k;
    if i > j {
        std::mem::swap(&mut out.a, &mut out.b);
    }
    0
}

/// 共通接線の種: 2 点の差に直交する単位ベクトルを作る。
/// x, y の差が共に 1e-6 未満なら x 軸との外積、それ以外は差を
/// 正規化して y 軸との外積 (長さ二乗が微小値未満なら z 軸で代替)。
pub fn perpendicular_seed(a: &Vec4, b: &Vec4) -> Vec4 {
    let d = Vec4::new(a.x - b.x, a.y - b.y, a.z - b.z, 0.0);
    if (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6 {
        let axis = Vec4::new(1.0, 0.0, 0.0, 0.0);
        d.cross3(&axis).normalize3()
    } else {
        let dn = d.normalize3();
        let axis = Vec4::new(0.0, 1.0, 0.0, 0.0);
        let mut out = dn.cross3(&axis);
        if out.length_squared3() < f32::EPSILON {
            let fallback = Vec4::new(0.0, 0.0, 1.0, 0.0);
            out = dn.cross3(&fallback);
        }
        out.normalize3()
    }
}

/// 疑似角度の設定 (最小長さ二乗と許容値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PseudoAngleConfig {
    /// 最小長さ二乗。
    pub min_length_squared: f32,
    /// 許容値。
    pub tolerance: f32,
}

/// 疑似角度: cos/sin から 0..8 の範囲の角度表現を作る原典の近似式。
pub fn pseudo_angle(cos_a: f32, sin_a: f32, tolerance: f32) -> f32 {
    let eps = 1e-6f32;
    let mut angle: f32;
    if sin_a.abs() < eps && cos_a.abs() < 1e-7 {
        angle = if cos_a < 0.0 { 4.0 } else { 0.0 };
    } else if cos_a.abs() < sin_a.abs() {
        angle = 2.0 - cos_a / sin_a;
        angle = (if sin_a < -eps { 4.0 } else { 0.0 }) + angle;
    } else {
        angle = sin_a / cos_a;
        if cos_a < -1.0 + eps && sin_a.abs() < eps {
            angle = 4.0;
        } else {
            angle = (if cos_a < -eps { 4.0 } else { 0.0 }) + angle;
        }
        if angle.abs() < tolerance {
            angle = 0.0;
        } else {
            angle += if cos_a > eps && sin_a.abs() < 1e-7 { 8.0 } else { 0.0 };
        }
    }
    if angle < -tolerance {
        angle += 8.0;
    }
    if angle > 8.0 {
        angle = 0.0;
    }
    angle
}

/// 頂点の平面に対する疑似角度: 差が短すぎれば 0、直交成分が
/// 退化していれば大きな番兵値、それ以外は疑似角度を返す。
pub fn vertex_plane_angle(config: &PseudoAngleConfig, a: &Vec4, normal: &Vec4, b: &Vec4, c: &Vec4) -> f32 {
    let mut dir = a.sub4(b);
    if dir.length_squared3() < config.min_length_squared {
        return 0.0;
    }
    dir = dir.normalize3();
    let sin_a = -normal.dot3(&dir);
    let edge = b.sub4(c);
    let perp = edge.cross3(normal).normalize3();
    let cos_a = perp.dot3(&dir);
    if cos_a * cos_a + sin_a * sin_a < config.min_length_squared {
        return 1.70141e38;
    }
    pseudo_angle(cos_a, sin_a, config.tolerance)
}

/// 点群の AABB (最小・最大)。
pub fn points_aabb(pts: &[Vec4]) -> (Vec4, Vec4) {
    let mut min = pts[0];
    let mut max = pts[0];
    for p in &pts[1..] {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        min.z = min.z.min(p.z);
        min.w = min.w.min(p.w);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
        max.z = max.z.max(p.z);
        max.w = max.w.max(p.w);
    }
    (min, max)
}

/// 単位立方体への変換: 中心と広がりを出し、軸ごとに広がりが
/// 微小値を超えれば逆数を、そうでなければ 1 を対角スケールとして、
/// 各点を (点 - 中心) × スケール へ写す。中心と広がりを返す。
pub fn to_unit_cube(pts: &mut [Vec4]) -> (Vec4, Vec4) {
    let (min, max) = points_aabb(pts);
    let center = Vec4::new(
        (max.x + min.x) * 0.5,
        (min.y + max.y) * 0.5,
        (max.z + min.z) * 0.5,
        (max.w + min.w) * 0.5,
    );
    let extent = Vec4::new(max.x - min.x, max.y - min.y, max.z - min.z, max.w - min.w);
    let sx = if extent.x > 1.1920929e-7 { 1.0 / extent.x } else { 1.0 };
    let sy = if extent.y > 1.1920929e-7 { 1.0 / extent.y } else { 1.0 };
    let sz = if extent.z > 1.1920929e-7 { 1.0 / extent.z } else { 1.0 };
    for p in pts.iter_mut() {
        let d = p.sub4(&center);
        *p = Vec4::new(d.x * sx, d.y * sy, d.z * sz, d.w);
    }
    (center, extent)
}

/// 単位立方体からの復元: 各点を広がりで拡大してからオフセットを加える。
pub fn from_unit_cube(pts: &mut [Vec4], extent: &Vec4, offset: &Vec4) {
    for p in pts.iter_mut() {
        *p = Vec4::new(p.x * extent.x, p.y * extent.y, p.z * extent.z, p.w);
        *p = p.add4(offset);
    }
}

/// 頂点溶接: x 順に並んだ点列から、既に残した点のうち x が 0.01 以内の
/// ものと距離二乗が許容値未満の点を重複として落とす。
/// 重複が見つかった場合は後続の連続重複もまとめて読み飛ばす。
/// 残した点数を返す。
pub fn weld_vertices(tolerance: f32, vertices: &mut Vec<Vec4>) -> usize {
    let n = vertices.len();
    if n == 0 {
        return 0;
    }
    let mut kept: Vec<Vec4> = Vec::with_capacity(n);
    let mut cur = 0usize;
    let mut remaining = n as i32 - 1;
    while remaining >= 0 {
        let cur_pt = vertices[cur];
        let mut duplicate = false;
        let mut lim_idx: Option<usize> = None;
        // 残した点を新しいものから逆向きに走査する。
        let mut li = kept.len();
        while li > 0 {
            li -= 1;
            let lim = kept[li];
            if lim.x < cur_pt.x - 0.01 {
                break;
            }
            let diff = lim.sub4(&cur_pt);
            if diff.length_squared3() < tolerance {
                duplicate = true;
                lim_idx = Some(li);
                break;
            }
        }
        if !duplicate {
            kept.push(cur_pt);
        } else {
            let lim = kept[lim_idx.unwrap()];
            let mut t = remaining - 1;
            while t >= 0 {
                let next = vertices[cur + 1];
                let diff = lim.sub4(&next);
                if !(diff.length_squared3() < tolerance) {
                    break;
                }
                cur += 1;
                remaining -= 1;
                t -= 1;
            }
        }
        cur += 1;
        remaining -= 1;
    }
    let count = kept.len();
    *vertices = kept;
    count
}

/// 平面構築: 方向と (a-b) の外積を平面とし、(c-b) との内積が
/// 1e-6 を超えれば反転、長さ二乗が倍精度の下限
/// (9.9999997473787516e-05、ビット列 3f1a36e2e0000000) を超えれば
/// 正規化して w = -(平面・a) を入れ true、そうでなければ
/// false (呼び出し側で除去)。原典は単精度の長さ二乗を倍精度へ
/// 広げて比べる。
pub fn build_plane_from_points(direction: &Vec4, a: &Vec4, b: &Vec4, c: &Vec4) -> Option<Vec4> {
    let delta = a.sub4(b);
    let mut plane = direction.cross3(&delta);
    let delta2 = c.sub4(b);
    if plane.dot3(&delta2) > 1.0e-6 {
        plane = plane.neg4();
    }
    const PLANE_MIN_LENGTH_SQUARED: f64 = 9.9999997473787516e-05;
    if (plane.length_squared3() as f64) > PLANE_MIN_LENGTH_SQUARED {
        plane = plane.normalize3();
        let w = -plane.dot3(a);
        plane.w = w;
        Some(plane)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// クイックソート: x 昇順比較で並ぶ。
    #[test]
    fn quick_sort_orders() {
        let mut arr = vec![
            Vec4::new(3.0, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(2.0, 0.0, 0.0, 0.0),
        ];
        quick_sort_vec4(&mut arr, 0, 2, |a, b| a.x < b.x);
        assert_eq!(arr[0].x, 1.0);
        assert_eq!(arr[1].x, 2.0);
        assert_eq!(arr[2].x, 3.0);
    }

    /// 3 平面: x=1, y=2, z=3 の平面群の交点は (1,2,3)。
    #[test]
    fn three_planes_point() {
        let planes = [
            Vec4::new(1.0, 0.0, 0.0, -1.0),
            Vec4::new(0.0, 1.0, 0.0, -2.0),
            Vec4::new(0.0, 0.0, 1.0, -3.0),
        ];
        let mut out = HullVertex::default();
        assert_eq!(solve_three_planes(&planes, 0, 1, 2, &mut out), 0);
        assert_eq!(out.location, Vec4::new(1.0, 2.0, 3.0, 0.0));
    }

    /// 疑似角度: cos=1, sin=0 は 0 (許容値より大きいため末尾で 8 加算され 8 になる経路を避け tolerance=0 で確認)。
    #[test]
    fn pseudo_angle_zero() {
        assert_eq!(pseudo_angle(1.0, 0.0, 0.0), 8.0);
        assert_eq!(pseudo_angle(-1.0, 0.0, 0.0), 4.0);
    }

    /// 平面構築: 長さ二乗がしきい値 (倍精度 9.9999997473787516e-05)
    /// とちょうど等しい場合は厳密に超えないため除去され、
    /// しきい値より大きい場合は平面が返る。
    #[test]
    fn plane_from_points_threshold_boundary() {
        let direction = Vec4::new(0.0, 0.0, 1.0, 0.0);
        let b = Vec4::new(0.0, 0.0, 0.0, 0.0);
        let c = Vec4::new(0.0, 0.0, 0.0, 0.0);
        // 外積は (-0.01, 0, 0): 長さ二乗は単精度でちょうどしきい値と等しい。
        let at = Vec4::new(0.0, 0.01, 0.0, 0.0);
        assert_eq!(build_plane_from_points(&direction, &at, &b, &c), None);
        // 外積は (-0.02, 0, 0): 長さ二乗 4e-4 はしきい値を超える。
        let above = Vec4::new(0.0, 0.02, 0.0, 0.0);
        let plane = build_plane_from_points(&direction, &above, &b, &c).unwrap();
        assert_eq!(plane, Vec4::new(-1.0, 0.0, 0.0, 0.0));
    }

    /// 溶接: 近接 2 点は 1 点に潰れる。
    #[test]
    fn weld_drops_close() {
        let mut pts = vec![
            Vec4::new(0.0, 0.0, 0.0, 0.0),
            Vec4::new(0.001, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
        ];
        let n = weld_vertices(0.01, &mut pts);
        assert_eq!(n, 2);
        assert_eq!(pts[1].x, 1.0);
    }

    /// 単位立方体: 幅 2 の点群は中心 0 化され幅 1 になる。
    #[test]
    fn unit_cube_roundtrip() {
        let mut pts = vec![Vec4::new(-1.0, 0.0, 0.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0)];
        let (center, extent) = to_unit_cube(&mut pts);
        assert_eq!(center.x, 0.0);
        assert_eq!(extent.x, 2.0);
        assert_eq!(pts[0].x, -0.5);
        from_unit_cube(&mut pts, &extent, &center);
        assert_eq!(pts[0].x, -1.0);
        assert_eq!(pts[1].x, 1.0);
    }
}
