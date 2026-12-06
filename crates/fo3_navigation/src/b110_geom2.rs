//! B110 幾何ユーティリティ群その2（円・球・角度まわり）。
//! 正典トレースの計算順序をそのまま写した下書き。検証は後段フェーズ。

use crate::b110_geom::Pt2;

/// 台帳 G013:319 — 三角形への最近点（2次元、NiPoint2 版）。
/// 符号が同方向なら投影点、そうでなければ近い方の頂点を返す。
pub fn closest_point_triangle_2d(a: Pt2, b: Pt2, c: Pt2, p: Pt2) -> Pt2 {
    let t1 = (p.y - b.y) * (c.x - b.x) - (p.x - b.x) * (c.y - b.y);
    let t2 = (p.y - a.y) * (c.x - a.x) - (c.y - a.y) * (p.x - a.x);
    let t3 = (b.y - c.y) * (a.x - c.x) - (b.x - c.x) * (a.y - c.y);
    let total = t2 + t3 - t1;
    let u = t3 / (t3 - total);
    let mut r = Pt2::new(p.x - c.x, p.y - c.y);
    r = Pt2::new(r.x * u, r.y * u);
    r = Pt2::new(c.x + r.x, c.y + r.y);
    if t1 * t2 > 0.0f32 {
        let d1 = Pt2::new(r.x - a.x, r.y - a.y);
        let d2 = Pt2::new(r.x - b.x, r.y - b.y);
        let l1 = d1.x * d1.x + d1.y * d1.y;
        let l2 = d2.x * d2.x + d2.y * d2.y;
        if l1 < l2 {
            return a;
        }
        return b;
    }
    r
}

/// 球（中心は原点へ平行移動済みのモデル、半径は正規化前の値を持つ）。
#[derive(Clone, Copy, Debug)]
pub struct Sphere2 {
    pub center: Pt2,
    pub radius: f32,
}

/// 線分の1交点分の結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereHit {
    pub point: Pt2,
    pub parameter: f32,
    pub kind: i32,
}

/// 球と線分の交差結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereIntersection {
    pub kind: i32,
    pub first: SphereHit,
    pub second: SphereHit,
}

/// 台帳 G013:326 — 球と線分の交差（XY 平面での解法、トレース通りの分岐）。
/// sphere.center は線分始点・終点から差し引く中心、segment は (始点, 終点)。
pub fn sphere_segment_intersect(
    sphere_center: Pt2,
    sphere_radius: f32,
    seg_start: Pt2,
    seg_end: Pt2,
    result: &mut SphereIntersection,
) -> bool {
    let epsilon = 0.001f32;
    if sphere_radius <= 0.0 {
        return false;
    }
    // 正規化: 中心を原点へ、半径で割る
    let mut start = Pt2::new((seg_start.x - sphere_center.x) / sphere_radius, (seg_start.y - sphere_center.y) / sphere_radius);
    let mut end = Pt2::new((seg_end.x - sphere_center.x) / sphere_radius, (seg_end.y - sphere_center.y) / sphere_radius);
    let _ = (&mut start, &mut end);
    let dir = Pt2::new(end.x - start.x, end.y - start.y);
    let radius = 1.0f32;
    let radius_sq = radius * radius;
    let use_x = if dir.y == 0.0 && dir.x != 0.0 {
        true
    } else if dir.y != 0.0 && dir.x == 0.0 {
        false
    } else {
        dir.x.abs() > dir.y.abs()
    };
    if use_x {
        let inv_x = 1.0f32 / dir.x;
        let slope = dir.y * inv_x;
        let intercept = start.y - slope * start.x;
        let coeff = slope * slope + 1.0;
        let disc = (radius_sq * coeff - intercept * intercept) * radius_sq;
        if disc < -epsilon {
            result.kind = 0;
            return false;
        } else if disc < epsilon {
            result.kind = 3;
            let inv = 1.0f32 / (radius_sq * coeff);
            let off = intercept * radius;
            result.first.point = Pt2::new(-off * slope * inv, off * inv);
            result.first.parameter = (radius * result.first.point.x - start.x) * inv_x;
        } else {
            result.kind = 4;
            let inv = 1.0f32 / (radius_sq * coeff);
            let root = disc.sqrt();
            let off = intercept * radius;
            let pos = Pt2::new((-off * slope + root) * inv, (slope * root + off) * inv);
            let neg = Pt2::new((-off * slope - root) * inv, (off - slope * root) * inv);
            if dir.x < 0.0 {
                result.first.point = pos;
                result.second.point = neg;
            } else {
                result.first.point = neg;
                result.second.point = pos;
            }
            result.first.parameter = (radius * result.first.point.x - start.x) * inv_x;
            result.second.parameter = (radius * result.second.point.x - start.x) * inv_x;
        }
    } else {
        let inv_y = 1.0f32 / dir.y;
        let slope = dir.x * inv_y;
        let intercept = start.x - slope * start.y;
        let coeff = slope * slope + 1.0;
        let disc = (radius_sq * coeff - intercept * intercept) * radius_sq;
        if disc < -epsilon {
            result.kind = 0;
            return false;
        } else if disc < epsilon {
            result.kind = 3;
            let inv = 1.0f32 / (radius_sq * coeff);
            let off = intercept * radius;
            result.first.point = Pt2::new(off * inv, -off * slope * inv);
            result.first.parameter = (radius * result.first.point.y - start.y) * inv_y;
        } else {
            result.kind = 4;
            let inv = 1.0f32 / (radius_sq * coeff);
            let root = disc.sqrt();
            let off = intercept * radius;
            let pos = Pt2::new((slope * root + off) * inv, (-off * slope + root) * inv);
            let neg = Pt2::new((off - slope * root) * inv, (-off * slope - root) * inv);
            if dir.y < 0.0 {
                result.first.point = pos;
                result.second.point = neg;
            } else {
                result.first.point = neg;
                result.second.point = pos;
            }
            result.first.parameter = (radius * result.first.point.y - start.y) * inv_y;
            result.second.parameter = (radius * result.second.point.y - start.y) * inv_y;
        }
    }
    // 交点の有効範囲判定（トレース末尾の共通処理）
    fn classify(param: f32, eps: f32) -> i32 {
        if param < eps || param > 1.0 - eps {
            2
        } else {
            1
        }
    }
    if result.kind == 3 {
        let valid = result.first.parameter >= -epsilon && result.first.parameter <= 1.0 + epsilon;
        if valid {
            result.first.kind = classify(result.first.parameter, epsilon);
            return true;
        }
        result.kind = 0;
        return false;
    }
    let first_valid = result.first.parameter >= -epsilon && result.first.parameter <= 1.0 + epsilon;
    let second_valid = result.second.parameter >= -epsilon && result.second.parameter <= 1.0 + epsilon;
    if first_valid && second_valid {
        result.kind = 4;
        result.first.kind = classify(result.first.parameter, epsilon);
        result.second.kind = classify(result.second.parameter, epsilon);
        true
    } else if first_valid {
        result.kind = 2;
        result.first.kind = classify(result.first.parameter, epsilon);
        true
    } else if second_valid {
        result.kind = 1;
        result.first.point = result.second.point;
        result.first.parameter = result.second.parameter;
        result.first.kind = classify(result.first.parameter, epsilon);
        true
    } else if start.x * start.x + start.y * start.y < radius_sq {
        result.kind = 5;
        false
    } else {
        result.kind = 0;
        false
    }
}

/// 接線1本分の方向と始点・終点の cos/sin。
#[derive(Clone, Copy, Debug, Default)]
pub struct TangentEntry {
    pub direction: i32,
    pub start_cos: f32,
    pub start_sin: f32,
    pub end_cos: f32,
    pub end_sin: f32,
}

/// 台帳 G013:327 — 2球の共通接線。direction: 0=時計回り、他=反時計回り。
/// sqrt は正典の近似平方根ヘルパーのシーム（ここでは標準 sqrt で受ける）。
pub fn sphere_tangents(
    center_a: Pt2,
    radius_a: f32,
    center_b: Pt2,
    radius_b: f32,
    direction: i32,
    tangents: &mut [TangentEntry; 2],
) -> i32 {
    let mut count: i32;
    let mut delta: f32;
    let mut r1 = Pt2::new(center_b.x - center_a.x, center_b.y - center_a.y);
    delta = radius_a;
    count = radius_b as i32;
    let mut count_f = radius_b;
    if radius_b != 0.0 {
        count = 1;
        count_f = 1.0;
        delta = radius_a / radius_b;
        let inv = 1.0f32 / radius_b;
        r1 = Pt2::new(r1.x * inv, r1.y * inv);
    } else if radius_a != 0.0 {
        delta = 1.0;
        count_f = radius_b / radius_a;
        count = count_f as i32;
        let inv = 1.0f32 / radius_a;
        r1 = Pt2::new(r1.x * inv, r1.y * inv);
    }
    let _ = count;
    let r2 = r1.x * r1.x + r1.y * r1.y;
    if r2 == 0.0 {
        return 0;
    }
    let mut written: usize = 0;
    let difference = delta - count_f;
    let distance = difference * difference;
    if r2 >= distance {
        let tangent = 1.0f32 / r2;
        let inverse = (r2 - distance).sqrt();
        let e = &mut tangents[written];
        if direction == 0 {
            e.direction = 0;
            e.start_cos = (difference * r1.x + r1.y * inverse) * tangent;
            e.start_sin = (difference * r1.y - r1.x * inverse) * tangent;
        } else {
            e.direction = 1;
            e.start_cos = (difference * r1.x - r1.y * inverse) * tangent;
            e.start_sin = (difference * r1.y + r1.x * inverse) * tangent;
        }
        e.end_cos = e.start_cos;
        e.end_sin = e.start_sin;
        written += 1;
    }
    let sum = delta + count_f;
    let difference_squared = sum * sum;
    if r2 >= difference_squared {
        let inverse2 = 1.0f32 / r2;
        let tangent2 = (r2 - difference_squared).sqrt();
        let e = &mut tangents[written];
        if direction == 0 {
            e.direction = 1;
            e.start_cos = (sum * r1.x + r1.y * tangent2) * inverse2;
            e.start_sin = (sum * r1.y - r1.x * tangent2) * inverse2;
        } else {
            e.direction = 0;
            e.start_cos = (sum * r1.x - r1.y * tangent2) * inverse2;
            e.start_sin = (sum * r1.y + r1.x * tangent2) * inverse2;
        }
        e.end_cos = -e.start_cos;
        e.end_sin = -e.start_sin;
        written += 1;
    }
    written as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }




    #[test]
    fn sphere_segment_cases() {
        let mut res = SphereIntersection::default();
        // 中心原点・半径1の球に、左から右へ貫く線分
        let hit = sphere_segment_intersect(Pt2::new(0.0, 0.0), 1.0, Pt2::new(-2.0, 0.0), Pt2::new(2.0, 0.0), &mut res);
        assert!(hit);
        assert_eq!(res.kind, 4);
        // 遠く離れた線分は当たらない
        let mut res2 = SphereIntersection::default();
        let hit2 = sphere_segment_intersect(Pt2::new(0.0, 0.0), 1.0, Pt2::new(-2.0, 5.0), Pt2::new(2.0, 5.0), &mut res2);
        assert!(!hit2);
        assert_eq!(res2.kind, 0);
        // 半径0は即 false
        let mut res3 = SphereIntersection::default();
        assert!(!sphere_segment_intersect(Pt2::new(0.0, 0.0), 0.0, Pt2::new(-2.0, 0.0), Pt2::new(2.0, 0.0), &mut res3));
    }

    #[test]
    fn tangents_cases() {
        let mut t = [TangentEntry::default(); 2];
        // 同半径2球、中心距離10: 内接線・外接線とも存在
        let n = sphere_tangents(Pt2::new(0.0, 0.0), 1.0, Pt2::new(10.0, 0.0), 1.0, 0, &mut t);
        assert_eq!(n, 2);
        // 同一中心は0
        let mut t2 = [TangentEntry::default(); 2];
        assert_eq!(sphere_tangents(Pt2::new(0.0, 0.0), 1.0, Pt2::new(0.0, 0.0), 1.0, 0, &mut t2), 0);
    }

}
