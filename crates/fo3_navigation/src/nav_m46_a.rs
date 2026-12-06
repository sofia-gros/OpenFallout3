//! ナビメッシュ系の 2D/3D 幾何計算の下書き群。
//! 各関数は正典本文の計算順序・分岐・定数をそのまま写す。

/// 2 次元点。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

/// 3 次元点。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    fn sub(self, o: Point3) -> Point3 {
        Point3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    fn add(self, o: Point3) -> Point3 {
        Point3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
    fn scale(self, s: f32) -> Point3 {
        Point3 { x: self.x * s, y: self.y * s, z: self.z * s }
    }
    fn dot(self, o: Point3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
}

/// 三角形に対する重心座標（2 次元成分のみ使用）。行列式が 0 なら false。
pub fn barycentric_weights(a: &Point2, b: &Point2, c: &Point2, position: &Point2, weights: &mut [f32; 3]) -> bool {
    let determinant = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if determinant == 0.0 {
        return false;
    }
    let inverse = 1.0 / determinant;
    weights[0] = ((b.x - position.x) * (c.y - position.y) - (c.x - position.x) * (b.y - position.y)) * inverse;
    weights[1] = ((c.x - position.x) * (a.y - position.y) - (a.x - position.x) * (c.y - position.y)) * inverse;
    weights[2] = ((a.x - position.x) * (b.y - position.y) - (b.x - position.x) * (a.y - position.y)) * inverse;
    true
}

/// 頂点をコピーして順序を入れ替え、重心座標計算へ渡す委譲。
pub fn barycentric_weights_reordered<F: FnMut(&Point2, &Point2, &Point2, &Point2, &mut [f32; 3]) -> bool>(
    a: &Point2,
    b: &Point2,
    c: &Point2,
    d: &Point2,
    weights: &mut [f32; 3],
    mut call: F,
) -> bool {
    let vd = *d;
    let vc = *c;
    let vb = *b;
    let va = *a;
    call(&va, &vb, &vc, &vd, weights)
}

/// 点と線分（始点・終点）の最短距離。
pub fn point_segment_distance(point: &Point3, origin: &Point3, second: &Point3) -> f32 {
    let direction = second.sub(*origin);
    let offset = point.sub(*origin);
    let t = offset.dot(direction) / direction.length_squared();
    let closest = origin.add(direction.scale(t));
    let difference = point.sub(closest);
    difference.length_squared().sqrt()
}

/// 線分への最近点（3 次元、媒介変数は倍精度で評価する正典の形）。
pub fn closest_point_on_segment(p: &Point3, a: &Point3, b: &Point3) -> Point3 {
    let ab = b.sub(*a);
    let ap = p.sub(*a);
    let t = (ab.y * ap.y + ab.x * ap.x + ab.z * ap.z) as f64;
    if t <= 0.0 {
        return *a;
    }
    let d = ab.dot(ab) as f64;
    if t >= d {
        return *b;
    }
    let s = (t / d) as f32;
    a.add(ab.scale(s))
}

/// 2 本の線分（2 次元）の交差判定と交点出力。
pub fn segments_intersect_2d(p1: &Point2, p2: &Point2, q1: &Point2, q2: &Point2, out: &mut Point2) -> bool {
    let d1 = (p1.x - q2.x) * (p2.y - q2.y) - (p1.y - q2.y) * (p2.x - q2.x);
    let d2 = (p2.y - q1.y) * (p1.x - q1.x) - (p1.y - q1.y) * (p2.x - q1.x);
    if d1 * d2 < 0.0 {
        let d3 = (q1.x - p1.x) * (q2.y - p1.y) - (q1.y - p1.y) * (q2.x - p1.x);
        let mut d = d3 + d2 - d1;
        let ad = d.abs();
        if ad < 0.001 {
            d = (q1.x - p2.x) * (q2.y - p2.y) - (q1.y - p2.y) * (q2.x - p2.x);
        }
        if d * d3 < 0.0 {
            let t = d3 / (d3 - d);
            *out = p1.add2(p2.sub2(*p1).scale2(t));
            return true;
        }
    }
    false
}

impl Point2 {
    fn sub2(self, o: Point2) -> Point2 {
        Point2 { x: self.x - o.x, y: self.y - o.y }
    }
    fn add2(self, o: Point2) -> Point2 {
        Point2 { x: self.x + o.x, y: self.y + o.y }
    }
    fn scale2(self, s: f32) -> Point2 {
        Point2 { x: self.x * s, y: self.y * s }
    }
}

/// 三角形の辺に対する点の内外判定補助（符号積による判定）。
pub fn point_triangle_edge_test(a: &Point3, b: &Point3, c: &Point3, p: &Point3) -> bool {
    let d1 = (a.x - p.x) * (b.y - p.y) - (a.y - p.y) * (b.x - p.x);
    let d2 = (b.y - c.y) * (a.x - c.x) - (b.x - c.x) * (a.y - c.y);
    if 0.0 >= d1 * d2 {
        let d3 = (p.y - a.y) * (c.x - a.x) - (c.y - a.y) * (p.x - a.x);
        let e = d2 + d3 - d1;
        if 0.0 > d3 * e {
            return true;
        }
    }
    false
}

/// 線分同士の交点（片側の符号条件だけを見る版）。
pub fn segment_intersection_partial(a: &Point3, b: &Point3, c: &Point3, d: &Point3, out: &mut Point3) -> bool {
    let t1 = (a.x - d.x) * (b.y - d.y) - (a.y - d.y) * (b.x - d.x);
    let t4 = (a.x - c.x) * (b.y - c.y) - (a.y - c.y) * (b.x - c.x);
    if t1 * t4 <= 0.0 {
        let t2 = (c.x - a.x) * (d.y - a.y) - (c.y - a.y) * (d.x - a.x);
        let t3 = t2 + t4 - t1;
        if t2 * t3 < 0.0 {
            let ratio = t2 / (t2 - t3);
            let ray = Point3 { x: b.x - a.x, y: b.y - a.y, z: b.z - a.z };
            let scaled = Point3 { x: ratio * ray.x, y: ratio * ray.y, z: ratio * ray.z };
            *out = Point3 { x: a.x + scaled.x, y: a.y + scaled.y, z: a.z + scaled.z };
            return true;
        }
    }
    false
}

/// 線分同士の交点（両側の符号条件と非零条件を見る版）。
pub fn segment_intersection_full(a: &Point3, b: &Point3, c: &Point3, d: &Point3, out: &mut Point3) -> bool {
    let t1 = (a.x - d.x) * (b.y - d.y) - (a.y - d.y) * (b.x - d.x);
    let t2 = (c.x - a.x) * (d.y - a.y) - (c.y - a.y) * (d.x - a.x);
    let t3 = (c.x - b.x) * (d.y - b.y) - (c.y - b.y) * (d.x - b.x);
    let t4 = (a.x - c.x) * (b.y - c.y) - (a.y - c.y) * (b.x - c.x);
    if t1 * t4 <= 0.0 && t2 * t3 <= 0.0 && t1 != 0.0 && t3 != 0.0 {
        let ratio = t2 / (t2 - t3);
        let ray = Point3 { x: b.x - a.x, y: b.y - a.y, z: b.z - a.z };
        let scaled = Point3 { x: ratio * ray.x, y: ratio * ray.y, z: ratio * ray.z };
        *out = Point3 { x: a.x + scaled.x, y: a.y + scaled.y, z: a.z + scaled.z };
        return true;
    }
    false
}

/// 線分の交点を、符号が同方向なら近い方の端点で返す版。
pub fn segment_intersection_or_endpoint(a: &Point3, b: &Point3, c: &Point3, d: &Point3) -> Point3 {
    if a.x == b.x && a.y == b.y && a.z == b.z {
        return *a;
    }
    let first = (c.x - b.x) * (d.y - b.y) - (c.y - b.y) * (d.x - b.x);
    let second = (d.y - a.y) * (c.x - a.x) - (c.y - a.y) * (d.x - a.x);
    let ratio = second / (second - first);
    let delta = Point3 { x: b.x - a.x, y: b.y - a.y, z: b.z - a.z };
    let scale = Point3 { x: delta.x * ratio, y: delta.y * ratio, z: delta.z * ratio };
    let point = Point3 { x: a.x + scale.x, y: a.y + scale.y, z: a.z + scale.z };
    if first * second > 0.0 {
        let diff_a = Point3 { x: point.x - a.x, y: point.y - a.y, z: point.z - a.z };
        let diff_b = Point3 { x: point.x - b.x, y: point.y - b.y, z: point.z - b.z };
        let distance_a = diff_a.x * diff_a.x + diff_a.y * diff_a.y + diff_a.z * diff_a.z;
        let distance_b = diff_b.x * diff_b.x + diff_b.y * diff_b.y + diff_b.z * diff_b.z;
        if distance_a < distance_b {
            return *a;
        }
        return *b;
    }
    point
}

/// 2 次元外積による線分交差（媒介変数の範囲条件付き）。
pub fn segment_cross_2d(a: &Point3, b: &Point3, c: &Point3, d: &Point3, out: Option<&mut Point3>) -> bool {
    let u = b.sub(*a);
    let v = d.sub(*c);
    let det = u.x * v.y - u.y * v.x;
    if det == 0.0 {
        return false;
    }
    let delta = c.sub(*a);
    let cross = |p: Point3, q: Point3| p.x * q.y - p.y * q.x;
    let t = cross(delta, u) / det;
    if t < 0.0 || t > 1.0 {
        return false;
    }
    let s = cross(delta, v) / det;
    if let Some(o) = out {
        *o = a.add(u.scale(s));
    }
    true
}

/// 直線と線分の交点（z 成分は直線側だけを使う形）。
pub fn line_segment_intersection(a: &Point3, b: &Point3, c: &Point3, d: &Point3, out: Option<&mut Point3>) -> bool {
    let cross = Point3 { x: d.x - c.x, y: d.y - c.y, z: 0.0 };
    let ray = Point3 { x: b.x - a.x, y: b.y - a.y, z: b.z - a.z };
    let dx = cross.x;
    let dy = cross.y;
    let vx = ray.x;
    let vy = ray.y;
    let vz = ray.z;
    let determinant = dx * vy - vx * dy;
    if determinant == 0.0 {
        return false;
    }
    let offset = Point3 { x: a.x - c.x, y: a.y - c.y, z: 0.0 };
    let numerator = offset.x * dy - offset.y * dx;
    let line_ratio = numerator / determinant;
    if line_ratio < 0.0 || line_ratio > 1.0 {
        return false;
    }
    if let Some(o) = out {
        let scaled = Point3 { x: line_ratio * vx, y: line_ratio * vy, z: line_ratio * vz };
        *o = Point3 { x: a.x + scaled.x, y: a.y + scaled.y, z: a.z + scaled.z };
    }
    true
}

/// 円に対する外部点からの接点 2 件（2 次元）。
pub fn circle_tangent_points(a: &Point3, r: f32, b: &Point3, o1: &mut Point3, o2: &mut Point3) -> bool {
    let idx = b.sub(*a);
    let s = idx.x * idx.x + idx.y * idx.y;
    let d2 = r * r;
    if s >= d2 {
        let inv = 1.0 / s;
        let x = (s - d2).sqrt();
        *o1 = *a;
        *o2 = *a;
        o1.x += (idx.x * r - x * idx.y) * r * inv;
        o1.y += (idx.y * r + idx.x * x) * r * inv;
        o2.x += (idx.x * r + x * idx.y) * r * inv;
        o2.y += (idx.y * r - x * idx.x) * r * inv;
        return true;
    }
    false
}

/// 点と線分の距離が半径未満かどうか。
pub fn point_segment_within_radius(p: &Point3, r: f32, a: &Point3, b: &Point3) -> i32 {
    let ab = b.sub(*a);
    let ap = p.sub(*a);
    let mut t = ab.dot(ap);
    let c: Point3;
    if t <= 0.0 {
        c = *a;
    } else {
        let len2 = ab.length_squared();
        if t >= len2 {
            c = *b;
        } else {
            t /= len2;
            c = a.add(ab.scale(t));
        }
    }
    let d = p.sub(c);
    let d2 = d.dot(d);
    if d2 < r * r {
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_basics() {
        let a = Point2 { x: 0.0, y: 0.0 };
        let b = Point2 { x: 1.0, y: 0.0 };
        let c = Point2 { x: 0.0, y: 1.0 };
        let mut w = [0.0; 3];
        assert!(barycentric_weights(&a, &b, &c, &Point2 { x: 0.0, y: 0.0 }, &mut w));
        assert_eq!(w, [1.0, 0.0, 0.0]);
        let p = Point3 { x: 0.0, y: 1.0, z: 0.0 };
        let o = Point3::default();
        let s = Point3 { x: 2.0, y: 0.0, z: 0.0 };
        assert_eq!(point_segment_distance(&p, &o, &s), 1.0);
        assert_eq!(closest_point_on_segment(&p, &o, &s), Point3 { x: 0.0, y: 0.0, z: 0.0 });
        let mut out = Point3::default();
        let a3 = Point3 { x: 0.0, y: 0.0, z: 0.0 };
        let b3 = Point3 { x: 2.0, y: 2.0, z: 0.0 };
        let c3 = Point3 { x: 0.0, y: 2.0, z: 0.0 };
        let d3 = Point3 { x: 2.0, y: 0.0, z: 0.0 };
        assert!(segment_intersection_full(&a3, &b3, &c3, &d3, &mut out));
        assert_eq!(out, Point3 { x: 1.0, y: 1.0, z: 0.0 });
        assert_eq!(point_segment_within_radius(&p, 2.0, &o, &s), 1);
        assert_eq!(point_segment_within_radius(&p, 0.5, &o, &s), 0);
    }
}
