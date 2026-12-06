//! B110 幾何ユーティリティ群（線分交差まわり）。
//! 正典トレースの計算順序をそのまま写した下書き。検証は後段フェーズ。

use crate::b110_geom::{Pt2, Pt3};

/// 台帳 G013:315 — 2次元線分同士の交点。交点があれば out に書いて true。
pub fn segments_intersect_2d(p1: Pt2, p2: Pt2, q1: Pt2, q2: Pt2, out: &mut Pt2) -> bool {
    let d1 = (p1.x - q2.x) * (p2.y - q2.y) - (p1.y - q2.y) * (p2.x - q2.x);
    let d2 = (p2.y - q1.y) * (p1.x - q1.x) - (p1.y - q1.y) * (p2.x - q1.x);
    if d1 * d2 < 0.0f32 {
        let d3 = (q1.x - p1.x) * (q2.y - p1.y) - (q1.y - p1.y) * (q2.x - p1.x);
        let mut d = d3 + d2 - d1;
        if d.abs() < 0.001f32 {
            d = (q1.x - p2.x) * (q2.y - p2.y) - (q1.y - p2.y) * (q2.x - p2.x);
        }
        if d * d3 < 0.0f32 {
            let t = d3 / (d3 - d);
            out.x = p1.x + (p2.x - p1.x) * t;
            out.y = p1.y + (p2.y - p1.y) * t;
            return true;
        }
    }
    false
}

/// 台帳 G013:316 — 線分交差の述語（符号判定のみ、交点は書かない）。
pub fn segments_cross_predicate(a: Pt2, b: Pt2, c: Pt2, p: Pt2) -> bool {
    let d1 = (a.x - p.x) * (b.y - p.y) - (a.y - p.y) * (b.x - p.x);
    let d2 = (b.y - c.y) * (a.x - c.x) - (b.x - c.x) * (a.y - c.y);
    if 0.0f32 >= d1 * d2 {
        let d3 = (p.y - a.y) * (c.x - a.x) - (c.y - a.y) * (p.x - a.x);
        let e = d2 + d3 - d1;
        if 0.0f32 > d3 * e {
            return true;
        }
    }
    false
}

/// 台帳 G013:317 — 3次元線分同士の交点（XY 判定、Z は補間）。
pub fn segments_intersect_3d(a: Pt3, b: Pt3, c: Pt3, d: Pt3, out: &mut Pt3) -> bool {
    let t1 = (a.x - d.x) * (b.y - d.y) - (a.y - d.y) * (b.x - d.x);
    let t4 = (a.x - c.x) * (b.y - c.y) - (a.y - c.y) * (b.x - c.x);
    if t1 * t4 <= 0.0f32 {
        let t2 = (c.x - a.x) * (d.y - a.y) - (c.y - a.y) * (d.x - a.x);
        let t3 = t2 + t4 - t1;
        if t2 * t3 < 0.0f32 {
            let ratio = t2 / (t2 - t3);
            out.x = a.x + (b.x - a.x) * ratio;
            out.y = a.y + (b.y - a.y) * ratio;
            out.z = a.z + (b.z - a.z) * ratio;
            return true;
        }
    }
    false
}

/// 台帳 G013:318 — 3次元線分交点の厳密版（全符号条件と非ゼロ条件）。
pub fn segments_intersect_3d_strict(a: Pt3, b: Pt3, c: Pt3, d: Pt3, out: &mut Pt3) -> bool {
    let t1 = (a.x - d.x) * (b.y - d.y) - (a.y - d.y) * (b.x - d.x);
    let t2 = (c.x - a.x) * (d.y - a.y) - (c.y - a.y) * (d.x - a.x);
    let t3 = (c.x - b.x) * (d.y - b.y) - (c.y - b.y) * (d.x - b.x);
    let t4 = (a.x - c.x) * (b.y - c.y) - (a.y - c.y) * (b.x - c.x);
    if t1 * t4 <= 0.0f32 && t2 * t3 <= 0.0f32 && t1 != 0.0f32 && t3 != 0.0f32 {
        let ratio = t2 / (t2 - t3);
        out.x = a.x + (b.x - a.x) * ratio;
        out.y = a.y + (b.y - a.y) * ratio;
        out.z = a.z + (b.z - a.z) * ratio;
        return true;
    }
    false
}

/// 台帳 G013:321 — 2次元外積による線分交点（t は範囲判定のみ、書き込みは s）。
pub fn segments_intersect_cross(a: Pt3, b: Pt3, c: Pt3, d: Pt3, out: Option<&mut Pt3>) -> bool {
    fn cross2(u: Pt3, v: Pt3) -> f32 {
        u.x * v.y - u.y * v.x
    }
    let u = b.sub(a);
    let v = d.sub(c);
    let det = u.x * v.y - u.y * v.x;
    if det == 0.0f32 {
        return false;
    }
    let delta = c.sub(a);
    let t = cross2(delta, u) / det;
    if !(0.0f32..=1.0f32).contains(&t) {
        return false;
    }
    let s = cross2(delta, v) / det;
    if let Some(o) = out {
        *o = a.add(u.scale(s));
    }
    true
}

/// 台帳 G013:322 — 線分と水平化した線分の交点（Z 成分を 0 として判定）。
pub fn segments_intersect_flat(a: Pt3, b: Pt3, c: Pt3, d: Pt3, out: Option<&mut Pt3>) -> bool {
    let dx = d.x - c.x;
    let dy = d.y - c.y;
    let vx = b.x - a.x;
    let vy = b.y - a.y;
    let vz = b.z - a.z;
    let determinant = dx * vy - vx * dy;
    if determinant == 0.0f32 {
        return false;
    }
    let numerator = (a.x - c.x) * dy - (a.y - c.y) * dx;
    let line_ratio = numerator / determinant;
    if !(0.0f32..=1.0f32).contains(&line_ratio) {
        return false;
    }
    if let Some(o) = out {
        o.x = a.x + vx * line_ratio;
        o.y = a.y + vy * line_ratio;
        o.z = a.z + vz * line_ratio;
    }
    true
}

/// 台帳 G013:323 — 点 a から半径 r の円への接点2つ（2次元）。
pub fn circle_tangent_points(a: Pt2, r: f32, b: Pt2, o1: &mut Pt2, o2: &mut Pt2) -> bool {
    let idx = Pt2::new(b.x - a.x, b.y - a.y);
    let s = idx.x * idx.x + idx.y * idx.y;
    let d2 = r * r;
    if s >= d2 {
        let inv = 1.0f32 / s;
        let x = (s - d2).sqrt();
        o1.x = a.x;
        o1.y = a.y;
        o2.x = a.x;
        o2.y = a.y;
        o1.x += (idx.x * r - x * idx.y) * r * inv;
        o1.y += (idx.y * r + idx.x * x) * r * inv;
        o2.x += (idx.x * r + x * idx.y) * r * inv;
        o2.y += (idx.y * r - x * idx.x) * r * inv;
        return true;
    }
    false
}

/// 台帳 G013:324 — 点 third が線分 origin→second の半径 radius 内にあるか。
pub fn point_segment_within_radius(origin: Pt3, second: Pt3, third: Pt3, radius: f32) -> bool {
    let direction = second.sub(origin);
    let offset = third.sub(origin);
    let projection = offset.dot(direction);
    let closest = if projection <= 0.0f32 {
        origin
    } else {
        let length_squared = direction.len_sq();
        if length_squared <= projection {
            second
        } else {
            origin.add(direction.scale(projection / length_squared))
        }
    };
    let difference = third.sub(closest);
    difference.len_sq() < radius * radius
}

/// 台帳 G013:325 — 同上の int 版（1/0）。
pub fn point_segment_within_radius_int(p: Pt3, r: f32, a: Pt3, b: Pt3) -> i32 {
    let closest = crate::b110_geom::closest_point_on_segment(p, a, b);
    let d = p.sub(closest);
    if d.dot(d) < r * r {
        1
    } else {
        0
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn segment_intersect_cases() {
        let mut out = Pt2::default();
        assert!(segments_intersect_2d(Pt2::new(0.0, 0.0), Pt2::new(4.0, 0.0), Pt2::new(2.0, -2.0), Pt2::new(2.0, 2.0), &mut out));
        assert!(close(out.x, 2.0) && close(out.y, 0.0));
        let mut out2 = Pt2::default();
        assert!(!segments_intersect_2d(Pt2::new(0.0, 0.0), Pt2::new(4.0, 0.0), Pt2::new(0.0, 1.0), Pt2::new(4.0, 1.0), &mut out2));
    }

    #[test]
    fn tangent_cases() {
        let mut o1 = Pt2::default();
        let mut o2 = Pt2::default();
        assert!(circle_tangent_points(Pt2::new(0.0, 0.0), 6.0, Pt2::new(10.0, 0.0), &mut o1, &mut o2));
        assert!(close(o1.x, 3.6) && close(o1.y, 4.8) && close(o2.x, 3.6) && close(o2.y, -4.8));
        assert!(!circle_tangent_points(Pt2::new(0.0, 0.0), 20.0, Pt2::new(10.0, 0.0), &mut o1, &mut o2));
    }

    #[test]
    fn within_radius_cases() {
        assert!(point_segment_within_radius(Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Pt3::new(2.0, 1.0, 0.0), 2.0));
        assert!(!point_segment_within_radius(Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Pt3::new(2.0, 3.0, 0.0), 2.0));
        assert_eq!(point_segment_within_radius_int(Pt3::new(2.0, 1.0, 0.0), 2.0, Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0)), 1);
        assert_eq!(point_segment_within_radius_int(Pt3::new(2.0, 3.0, 0.0), 2.0, Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0)), 0);
    }
}
