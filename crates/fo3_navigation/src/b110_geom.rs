//! B110 幾何ユーティリティ群（ナビメッシュ探索で使う純粋計算）。
//! 各関数は正典トレースの計算順序・分岐・定数をそのまま写した下書き。
//! 検証は後段フェーズで行う（本モジュールは下書き）。

/// 3次元点（f32）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pt3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub(crate) fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub(crate) fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub(crate) fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    pub(crate) fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub(crate) fn len_sq(self) -> f32 {
        self.dot(self)
    }
}

/// 2次元点（f32）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt2 {
    pub x: f32,
    pub y: f32,
}

impl Pt2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// 台帳 G013:309 — 三角形に対する重心座標（XY 平面）。
/// determinant が 0.0 のとき false。weights は trace の順に 0,1,2 を書く。
pub fn barycentric_weights_2d(a: &[f32], b: &[f32], c: &[f32], pos: &[f32], w: &mut [f32; 3]) -> bool {
    let determinant = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if determinant == 0.0 {
        return false;
    }
    let inverse = 1.0f32 / determinant;
    w[0] = ((b[0] - pos[0]) * (c[1] - pos[1]) - (c[0] - pos[0]) * (b[1] - pos[1])) * inverse;
    w[1] = ((c[0] - pos[0]) * (a[1] - pos[1]) - (a[0] - pos[0]) * (c[1] - pos[1])) * inverse;
    w[2] = ((a[0] - pos[0]) * (b[1] - pos[1]) - (b[0] - pos[0]) * (a[1] - pos[1])) * inverse;
    true
}

/// 台帳 G013:330 — 4点版ラッパ。三頂点と第4点を重心座標関数へ渡す。
pub fn barycentric_weights_2d4(a: &Pt2, b: &Pt2, c: &Pt2, d: &Pt2, out: &mut [f32; 3]) -> bool {
    barycentric_weights_2d(
        &[a.x, a.y],
        &[b.x, b.y],
        &[c.x, c.y],
        &[d.x, d.y],
        out,
    )
}

/// 台帳 G013:310 — 点と直線（origin→second）の距離。射影パラメータは無制限。
pub fn point_line_distance(point: Pt3, origin: Pt3, second: Pt3) -> f32 {
    let direction = second.sub(origin);
    let offset = point.sub(origin);
    let t = offset.dot(direction) / direction.len_sq();
    let closest = origin.add(direction.scale(t));
    let difference = point.sub(closest);
    difference.len_sq().sqrt()
}

/// 台帳 G013:311 — 線分 p1→p2 と平面（法線 n、p3 経由）の交点。
/// 戻り値: -1=平行かつ面上, 0=交点なし, 1=交点あり（out に書く）。
pub fn segment_plane_intersect(p1: Pt3, p2: Pt3, p3: Pt3, n: Pt3, out: &mut Pt3) -> i32 {
    let a = p2.sub(p1);
    let b = p1.sub(p3);
    let d = n.dot(a);
    let mut t = -n.dot(b);
    let ad = d.abs();
    if ad < 1.0000000116860974e-07f32 {
        if t == 0.0 {
            return -1;
        }
        return 0;
    }
    t /= d;
    if t < 0.0f32 || t > 1.0f32 {
        return 0;
    }
    let s = a.scale(t);
    out.x = p1.x + s.x;
    out.y = p1.y + s.y;
    out.z = p1.z + s.z;
    1
}

/// 台帳 G013:312 — 点と線分の距離。端点側なら on_segment=false。
pub fn point_segment_distance(point: Pt3, start: Pt3, end: Pt3, on_segment: Option<&mut bool>) -> f32 {
    let v = end.sub(start);
    let w = point.sub(start);
    let c1 = w.dot(v);
    if c1 <= 0.0 {
        if let Some(f) = on_segment {
            *f = false;
        }
        return point.sub(start).len_sq().sqrt();
    }
    let c2 = v.dot(v);
    if c2 <= c1 {
        if let Some(f) = on_segment {
            *f = false;
        }
        return point.sub(end).len_sq().sqrt();
    }
    let b = c1 / c2;
    let closest = start.add(v.scale(b));
    if let Some(f) = on_segment {
        *f = true;
    }
    point.sub(closest).len_sq().sqrt()
}

/// 台帳 G013:313 — 線分上の最近点。内積 t の加算順序は trace 通り (y,x,z)。
pub fn closest_point_on_segment(p: Pt3, a: Pt3, b: Pt3) -> Pt3 {
    let ab = b.sub(a);
    let ap = p.sub(a);
    let t = ab.y * ap.y + ab.x * ap.x + ab.z * ap.z;
    if t <= 0.0 {
        return a;
    }
    let d = ab.dot(ab);
    if t >= d {
        return b;
    }
    let s = t / d;
    a.add(ab.scale(s))
}

/// 台帳 G013:314 — 三角形の補間高さと点の高さ差。
/// bary のいずれかが負、または denom 0、差が above/below を超えると false。
pub fn triangle_height_diff(
    p0: Pt3,
    p1: Pt3,
    p2: Pt3,
    point: Pt3,
    height_diff: &mut f32,
    above: f32,
    below: f32,
) -> bool {
    let denom = (p1.x - p0.x) * (p2.y - p0.y) - (p2.x - p0.x) * (p1.y - p0.y);
    if denom == 0.0 {
        return false;
    }
    let x1 = p1.x - point.x;
    let x2off = p2.x - point.x;
    let y1 = p1.y - point.y;
    let y2 = p2.y - point.y;
    let inv_denom = 1.0f32 / denom;
    let bary0 = (x1 * y2 - x2off * y1) * inv_denom;
    if bary0 < 0.0 {
        return false;
    }
    let delta_x0 = p0.x - point.x;
    let delta_y0 = p0.y - point.y;
    let fv = (x2off * delta_y0 - delta_x0 * y2) * inv_denom;
    if fv < 0.0 {
        return false;
    }
    let fw = (delta_x0 * y1 - x1 * delta_y0) * inv_denom;
    if fw < 0.0 {
        return false;
    }
    let interpolated = bary0 * p0.z + fv * p1.z + fw * p2.z;
    let difference = interpolated - point.z;
    if difference > above {
        return false;
    } else if difference < -below {
        return false;
    }
    *height_diff = difference;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn barycentric_basic() {
        let mut w = [0.0; 3];
        assert!(barycentric_weights_2d(&[0.0, 0.0], &[4.0, 0.0], &[0.0, 4.0], &[1.0, 1.0], &mut w));
        assert!(close(w[0], 0.5) && close(w[1], 0.25) && close(w[2], 0.25));
        let mut w2 = [0.0; 3];
        assert!(!barycentric_weights_2d(&[1.0, 1.0], &[1.0, 1.0], &[0.0, 4.0], &[1.0, 1.0], &mut w2));
    }

    #[test]
    fn line_and_segment_distance() {
        assert!(close(point_line_distance(Pt3::new(0.0, 3.0, 0.0), Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0)), 3.0));
        let mut on = true;
        let d = point_segment_distance(Pt3::new(5.0, 0.0, 0.0), Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Some(&mut on));
        assert!(close(d, 1.0) && !on);
        let mut on2 = false;
        let d2 = point_segment_distance(Pt3::new(2.0, 3.0, 0.0), Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Some(&mut on2));
        assert!(close(d2, 3.0) && on2);
    }

    #[test]
    fn closest_point_cases() {
        assert_eq!(closest_point_on_segment(Pt3::new(2.0, 1.0, 0.0), Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0)), Pt3::new(2.0, 0.0, 0.0));
        assert_eq!(closest_point_on_segment(Pt3::new(-1.0, 0.0, 0.0), Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0)), Pt3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn triangle_height_cases() {
        let mut diff = 99.0;
        assert!(triangle_height_diff(Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Pt3::new(0.0, 4.0, 8.0), Pt3::new(1.0, 1.0, 2.0), &mut diff, 180.0, 180.0));
        assert!(close(diff, 0.0));
        let mut diff2 = 0.0;
        assert!(!triangle_height_diff(Pt3::new(0.0, 0.0, 0.0), Pt3::new(4.0, 0.0, 0.0), Pt3::new(0.0, 4.0, 8.0), Pt3::new(3.0, 3.0, 0.0), &mut diff2, 180.0, 180.0));
    }




    #[test]
    fn plane_intersect_cases() {
        let mut out = Pt3::default();
        // 線分 (0,0,0)->(0,0,4), 平面は法線 (0,0,1) で p3=(0,0,2) を通る -> t=0.5
        let r = segment_plane_intersect(Pt3::new(0.0, 0.0, 0.0), Pt3::new(0.0, 0.0, 4.0), Pt3::new(0.0, 0.0, 2.0), Pt3::new(0.0, 0.0, 1.0), &mut out);
        assert_eq!(r, 1);
        assert!(close(out.z, 2.0));
    }
}
