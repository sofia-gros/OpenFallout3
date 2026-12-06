//! B080 曲線系: 折れ線の累積長・最近点・接線、垂直ベクトル、コレクション AABB。

use crate::b080_core::*;

/// 折れ線曲線。
#[derive(Clone, Debug, Default)]
pub struct PolylineCurve {
    /// 点列。
    pub points: Vec<Vec4>,
    /// 閉ループか。
    pub closed_loop: bool,
    /// 始点からの累積長。
    pub lengths: Vec<f32>,
}
impl PolylineCurve {
    /// 点を追加し累積長を更新する (G032:183)。
    pub fn add_point(&mut self, point: &Vec4) {
        self.points.push(*point);
        if self.points.len() == 1 {
            self.lengths.push(0.0);
        } else {
            let previous = self.points[self.points.len() - 2];
            let d = point.sub4(&previous);
            let length = d.length_squared3().sqrt() + self.lengths[self.lengths.len() - 1];
            self.lengths.push(length);
        }
    }
}

/// パラメータ t の区間添字 (切り捨て)。
pub fn curve_segment_index(t: f32) -> i32 { t as i32 }

/// 最近点を折れ線上で探す (G032:180)。閉ループ時は端の巻き戻しを再帰する。
pub fn nearest_point_on_polyline(curve: &PolylineCurve, t: f32, near: &Vec4, point_on_curve: &mut Vec4) -> f32 {
    nearest_inner(curve, t, near, point_on_curve, 0)
}

fn nearest_inner(curve: &PolylineCurve, mut t: f32, near: &Vec4, point_on_curve: &mut Vec4, depth: u32) -> f32 {
    if t < 0.0 { t = 0.0; }
    let n = curve.points.len() as i32;
    let mut ia = curve_segment_index(t);
    let mut ib = ia + 1;
    if ib >= n { ib = n - 1; ia = ib - 1; }
    let mut fraction: f32;
    loop {
        let dir = curve.points[ib as usize].sub4(&curve.points[ia as usize]);
        let a = near.sub4(&curve.points[ia as usize]);
        let num = a.dot3(&dir);
        let den = dir.dot3(&dir);
        fraction = num / den;
        if fraction < 0.0 {
            if ia == 0 { break; }
            ia -= 1; ib -= 1; continue;
        }
        let b = near.sub4(&curve.points[ib as usize]);
        let ic = ib + 1;
        if !(b.dot3(&dir) <= 0.0) && ic < n {
            let dir1 = curve.points[ic as usize].sub4(&curve.points[ib as usize]);
            if dir1.dot3(&b) > 0.0 { ia += 1; ib += 1; continue; }
            let dn = dir.normalize3();
            let dn1 = dir1.normalize3();
            let f0 = dn.dot3(&b);
            let f1 = dn1.dot3(&b);
            if -f1 > f0 { fraction = 0.99; } else { fraction = 0.01; ia += 1; ib += 1; }
        }
        break;
    }
    let mut result = ia as f32 + fraction;
    *point_on_curve = Vec4::interpolate4(&curve.points[ia as usize], &curve.points[ib as usize], fraction);
    if curve.closed_loop && depth == 0 {
        let end = (n - 1) as f32;
        // 巻き戻し閾値データ値はトレースの第1比較値 (小さい方) を使う。
        if 0.25 > result {
            result = nearest_inner(curve, end - (1.0 - result), near, point_on_curve, 1);
        } else if result > end - 0.25 {
            result = nearest_inner(curve, 1.0 - (end - result), near, point_on_curve, 1);
        }
    }
    result
}

/// 線形曲線の接線 (平滑化つき, G032:181)。
pub fn linear_curve_tangent(points: &[Vec4], smoothing: f32, t: f32) -> Vec4 {
    let smooth_inv = 1.0 / smoothing;
    let n = points.len() as i32;
    let mut ia = curve_segment_index(t);
    let mut ib = ia + 1;
    if ib >= n { ib = n - 1; ia = ib - 1; } else if ia < 0 { ia = 0; ib = 1; }
    let mut tangent = points[ib as usize].sub4(&points[ia as usize]).normalize3();
    let ptol = t - ia as f32;
    if ptol < smoothing && ia > 0 {
        ia -= 1; ib -= 1;
        let tangent2 = points[ib as usize].sub4(&points[ia as usize]).normalize3();
        let interp = (smoothing - ptol) * 0.5 * smooth_inv;
        tangent = Vec4::interpolate4(&tangent, &tangent2, interp).normalize3();
    }
    let ptol2 = ib as f32 - t;
    if ptol2 < smoothing && ib < n - 1 {
        let tangent2 = points[(ib + 1) as usize].sub4(&points[(ia + 1) as usize]).normalize3();
        let interp = (smoothing - ptol2) * 0.5 * smooth_inv;
        tangent = Vec4::interpolate4(&tangent, &tangent2, interp).normalize3();
    }
    tangent
}

/// 方向に対する垂直ベクトル (G032:182)。
///
/// 参照ベクトルとの内積が閾値未満なら軸との外積、そうでなければ最小成分法。
pub fn perpendicular_from_direction(dir: &Vec4, axis: &Vec4, ref_vec: &Vec4, threshold: f32) -> Vec4 {
    let dot = ref_vec.v[0]*dir.v[0] + ref_vec.v[1]*dir.v[1] + ref_vec.v[2]*dir.v[2];
    let mut out;
    if dot < threshold {
        out = dir.cross(axis);
    } else {
        let ax = dir.v[0].abs(); let ay = dir.v[1].abs(); let az = dir.v[2].abs();
        let (mut i, mut j, mut k) = (0usize, 1usize, 2usize);
        let mut smallest = ax;
        if ay < smallest { smallest = ay; j = 0; i = 1; }
        if az < smallest { k = i; }
        let _ = smallest;
        out = Vec4::zero();
        out.v[j] = dir.v[k];
        out.v[k] = -dir.v[j];
    }
    let len = out.v[0]*out.v[0] + out.v[1]*out.v[1] + out.v[2]*out.v[2];
    let inv = if len != 0.0 { 1.0 / len.sqrt() } else { 0.0 };
    for c in out.v.iter_mut() { *c *= inv; }
    out
}

/// 子形状 AABB の合成 (G032:198)。
pub fn collection_aabb(child_aabbs: &[Aabb]) -> Aabb {
    let mut out = Aabb { min: Vec4::new(3.40282e38, 3.40282e38, 3.40282e38, 0.0), max: Vec4::new(-3.40282e38, -3.40282e38, -3.40282e38, 0.0) };
    // setAll3 は xyz のみ: w は min=FLT_MAX 相当の扱いを避け xyz 比較に合わせ w を子から伝播させる。
    for c in child_aabbs {
        out.min = out.min.min4(&c.min);
        out.max = out.max.max4(&c.max);
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_lengths() {
        let mut c = PolylineCurve::default();
        c.add_point(&Vec4::new(0.0,0.0,0.0,0.0));
        c.add_point(&Vec4::new(3.0,4.0,0.0,0.0));
        assert_eq!(c.lengths, vec![0.0, 5.0]);
    }
    #[test]
    fn nearest_mid() {
        let mut c = PolylineCurve::default();
        c.add_point(&Vec4::new(0.0,0.0,0.0,0.0));
        c.add_point(&Vec4::new(2.0,0.0,0.0,0.0));
        let mut p = Vec4::zero();
        let r = nearest_point_on_polyline(&c, 0.0, &Vec4::new(1.0,1.0,0.0,0.0), &mut p);
        assert!((r - 0.5).abs() < 1e-6);
        assert!((p.x() - 1.0).abs() < 1e-6);
    }
    #[test]
    fn tangent_basic() {
        let pts = vec![Vec4::zero(), Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(2.0,0.0,0.0,0.0)];
        let t = linear_curve_tangent(&pts, 0.1, 0.5);
        assert!((t.x() - 1.0).abs() < 1e-5);
    }
}
