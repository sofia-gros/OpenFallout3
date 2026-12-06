//! B062 カプセル境界体積その3：スイープ判定と三角形交差（部分着地を含む）。
use crate::b062_capsule_a::Segment;
use crate::b062_capsule_b::{point_segment_distance_squared, segment_segment_distance_squared};
use crate::vec4::Vec4;

/// 球。
#[derive(Clone, Copy, Debug, Default)]
pub struct Sphere {
    /// 中心。
    pub pos: Vec4,
    /// 半径。
    pub radius: f32,
}

/// カプセル（線分＋半径）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Capsule {
    /// 線分。
    pub seg: Segment,
    /// 半径。
    pub radius: f32,
    /// 中心点。
    pub center: Vec4,
    /// 半長相当。
    pub extent: f32,
}

/// 球をカプセルへ向けてスイープしたときの接触判定。
/// 移動量がゼロでない場合は移動後の線分との距離、ゼロの場合は点と線分の距離で判定する。
pub fn sweep_sphere_against_capsule(t: f32, capsule: &Capsule, from: Vec4, sphere: &Sphere, to: Vec4) -> bool {
    let mut d = to.sub(from);
    let nz = d.x != 0.0 || d.y != 0.0 || d.z != 0.0;
    let dist_sq = if nz {
        d = d.mul(t);
        let sweep = Segment { p: sphere.pos, d };
        let (mut s, mut u) = (0.0, 0.0);
        segment_segment_distance_squared(&sweep, &capsule.seg, &mut s, &mut u)
    } else {
        let mut s = 0.0;
        point_segment_distance_squared(sphere.pos, &capsule.seg, &mut s)
    };
    let sum = capsule.radius + sphere.radius;
    dist_sq <= sum * sum
}

/// 2カプセルのスイープ接触判定：相対速度がある場合は掃引体との距離、無い場合は線分同士の距離で判定する。
/// 部分着地：掃引体との距離計算はシームとして引数で受ける。
pub fn capsule_swept_hit(
    time: f32,
    c0: &Capsule,
    v0: Vec4,
    c1: &Capsule,
    v1: Vec4,
    swept_distance: &mut dyn FnMut(&Segment, &Segment) -> f32,
) -> bool {
    let rel = v1.sub(v0);
    let dist_sq = if rel.x != 0.0 || rel.y != 0.0 || rel.z != 0.0 {
        let swept = Segment { p: c1.seg.p, d: c1.seg.d };
        let _ = swept;
        let carrier = Segment { p: c1.seg.p, d: rel.mul(time) };
        swept_distance(&c0.seg, &carrier)
    } else {
        let (mut s, mut t) = (0.0, 0.0);
        segment_segment_distance_squared(&c0.seg, &c1.seg, &mut s, &mut t)
    };
    let sum = c0.radius + c1.radius;
    dist_sq <= sum * sum
}

/// 三角形。
#[derive(Clone, Copy, Debug, Default)]
pub struct Triangle {
    /// 原点。
    pub p: Vec4,
    /// 辺U。
    pub u: Vec4,
    /// 辺V。
    pub v: Vec4,
}

/// カプセルと三角形の静的交差の中核：分離量が半径二乗以下なら接触。
/// 分離量の計算はシーム（線分―三角形距離）。
pub fn capsule_triangle_static(
    capsule: &Capsule,
    tri_a: Vec4,
    tri_b: Vec4,
    tri_c: Vec4,
    segment_triangle_distance: &mut dyn FnMut(&Segment, &Triangle) -> f32,
) -> Option<(f32, Vec4)> {
    let tri = Triangle { p: tri_a, u: tri_b.sub(tri_a), v: tri_c.sub(tri_a) };
    let separation = segment_triangle_distance(&capsule.seg, &tri) - capsule.radius * capsule.radius;
    if separation <= 0.0 {
        Some((0.0, tri_a))
    } else {
        None
    }
}

/// 平面による早期棄却：中心と三角形平面の距離が、法線長×最大寸法を超えたら接触なし。
pub fn capsule_triangle_plane_reject(capsule: &Capsule, tri_a: Vec4, tri_b: Vec4, tri_c: Vec4) -> bool {
    let u = tri_b.sub(tri_a);
    let v = tri_c.sub(tri_a);
    let n = u.cross3(v).neg();
    let center_plane = n.dot3(capsule.center);
    let extent = capsule.extent.max(capsule.radius);
    let radius_plane_sq = n.length_squared3() * extent * extent;
    let tri_plane = n.dot3(tri_a);
    let pd = center_plane - tri_plane;
    pd * pd > radius_plane_sq
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sweep_zero_motion() {
        let cap = Capsule {
            seg: Segment { p: Vec4::new(0.0, 0.0, 0.0, 0.0), d: Vec4::new(2.0, 0.0, 0.0, 0.0) },
            radius: 1.0,
            ..Default::default()
        };
        let sph = Sphere { pos: Vec4::new(1.0, 1.5, 0.0, 0.0), radius: 1.0 };
        // 距離1.5 <= 半径和2 → 接触。
        assert!(sweep_sphere_against_capsule(1.0, &cap, sph.pos, &sph, sph.pos));
        let far = Sphere { pos: Vec4::new(1.0, 3.0, 0.0, 0.0), radius: 1.0 };
        assert!(!sweep_sphere_against_capsule(1.0, &cap, far.pos, &far, far.pos));
    }
    #[test]
    fn swept_static_capsules() {
        let c0 = Capsule { seg: Segment { p: Vec4::default(), d: Vec4::new(1.0, 0.0, 0.0, 0.0) }, radius: 0.5, ..Default::default() };
        let c1 = Capsule { seg: Segment { p: Vec4::new(0.0, 0.5, 0.0, 0.0), d: Vec4::new(1.0, 0.0, 0.0, 0.0) }, radius: 0.5, ..Default::default() };
        let mut seam = |_: &Segment, _: &Segment| 0.0f32;
        assert!(capsule_swept_hit(1.0, &c0, Vec4::default(), &c1, Vec4::default(), &mut seam));
    }
}
