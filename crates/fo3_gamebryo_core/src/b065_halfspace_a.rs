//! 半空間バウンディングボリュームの判定系 (G063 前半)。
use crate::b065_common::{EventLog, Plane, Vec3};

/// 行列モデル (回転 3x3、平行移動、均等スケール)。
#[derive(Clone, Copy, Debug, Default)]
pub struct AffineMatrix {
    /// 回転成分 r[row][col]
    pub r: [[f32; 3]; 3],
    /// 平行移動成分
    pub t: [f32; 3],
    /// 均等スケール
    pub scale: f32,
}

/// 半空間 BV の読み込み: 基底リンク→平面→中心、の順にシームを呼ぶ。
pub fn halfspace_load_binary(log: &mut EventLog) {
    log.push("base.link_object");
    log.push("plane.load_binary");
    log.push("center.load_binary");
}

/// 境界ボリュームの保存: 基底保存→球保存 (+4)→色保存 (+0x14)、の順。
pub fn bounding_volume_save_binary(log: &mut EventLog) {
    log.push("base.save_binary");
    log.push("sphere.save_binary");
    log.push("color.save_binary");
}

/// 平面から半空間を設定: 法線をコピーし、その長さで距離を割ってから代入する。
pub fn set_halfspace_from_plane(normal: Vec3, distance: f32) -> Plane {
    let length = normal.length();
    Plane { normal, constant: distance / length }
}

/// 他 BV の平面 (+1 オフセット相当) から設定する入口。
pub fn set_halfspace_from_other_bv(normal: Vec3, distance: f32) -> Plane {
    set_halfspace_from_plane(normal, distance)
}

/// BV 一致判定: 相手の種別が 5 で、中心側の等価シームが真なら 1、それ以外 0。
pub fn matches_bounding_volume(other_kind: i32, centers_equal: bool) -> i32 {
    if other_kind == 5 {
        if centers_equal {
            return 1;
        }
    }
    0
}

/// 平面の変換: 法線は回転の各行との内積、距離は 変換後法線と平行移動の内積 + スケール×元距離。
pub fn transform_plane(source: Plane, matrix: &AffineMatrix) -> Plane {
    let n = source.normal;
    let transformed = Vec3::new(
        matrix.r[0][0] * n.x + matrix.r[0][1] * n.y + matrix.r[0][2] * n.z,
        matrix.r[1][0] * n.x + matrix.r[1][1] * n.y + matrix.r[1][2] * n.z,
        matrix.r[2][0] * n.x + matrix.r[2][1] * n.y + matrix.r[2][2] * n.z,
    );
    let translation = matrix.t[0] * transformed.x + matrix.t[1] * transformed.y + matrix.t[2] * transformed.z;
    Plane { normal: transformed, constant: translation + matrix.scale * source.constant }
}

/// 球と平面の移動交差: 中心距離が -半径 以上なら真。移動の法線成分が
/// 0 以下なら偽。それ以外は 距離 + 成分×時刻 >= -半径 で判定する。
pub fn sphere_plane_sweep(time: f32, plane: Plane, start: Vec3, center: Vec3, radius: f32, end: Vec3) -> bool {
    let distance = center.dot(plane.normal) - plane.constant;
    let neg_radius = -radius;
    if distance >= neg_radius {
        return true;
    }
    let relative = end - start;
    let speed = plane.normal.dot(relative);
    if speed <= 0.0 {
        return false;
    }
    distance + speed * time >= neg_radius
}

/// 有向ボックスの軸・広がりモデル。
#[derive(Clone, Copy, Debug, Default)]
pub struct OrientedBox {
    /// 中心
    pub center: Vec3,
    /// 3軸
    pub axes: [Vec3; 3],
    /// 各軸の広がり
    pub extents: [f32; 3],
}

/// 半空間とボックスの交差 (移動込み): 投影半径と中心距離で判定し、
/// 不足する場合は移動速度を加味する。
pub fn halfspace_box_intersect(time: f32, plane: Plane, v0: Vec3, v1: Vec3, bx: &OrientedBox) -> bool {
    let d = [
        bx.axes[0].dot(plane.normal) * bx.extents[0],
        bx.axes[1].dot(plane.normal) * bx.extents[1],
        bx.axes[2].dot(plane.normal) * bx.extents[2],
    ];
    let radius = d[0].abs() + d[1].abs() + d[2].abs();
    let dist = bx.center.dot(plane.normal) - plane.constant;
    if dist >= -radius {
        return true;
    }
    let delta = v1 - v0;
    let speed = plane.normal.dot(delta);
    if speed <= 0.0 {
        return false;
    }
    dist + speed * time >= -radius
}

/// 球状対象と平面の別形判定: 中心距離と終端距離の2段で判定し、
/// 最後は e <= dist || d2 >= e で決める。
pub fn plane_sphere_two_stage(
    scale: f32,
    plane: Plane,
    center_u: Vec3,
    center_w: Vec3,
    radius: f32,
    start: Vec3,
    end: Vec3,
) -> bool {
    let mut dist = center_u.dot(plane.normal);
    dist -= plane.constant;
    let t = -radius;
    if dist >= t {
        return true;
    }
    let d2 = center_w.dot(plane.normal) + dist;
    if d2 >= t {
        return true;
    }
    let v = end - start;
    let fdot = plane.normal.dot(v);
    if fdot <= 0.0 {
        return false;
    }
    let e = -(fdot * scale + radius);
    e <= dist || d2 >= e
}

/// 半空間同士の交差: 法線内積が -0.999999 より大きい、または定数の和が
/// 収まる場合は真。移動成分が 0 以下なら偽、最後は定数比較で決める。
pub fn halfspace_pair_intersect(time: f32, a: Plane, b: Plane, p0: Vec3, p1: Vec3) -> bool {
    let fdot = b.normal.dot(a.normal);
    if fdot > -0.999999 {
        return true;
    }
    if a.constant <= -b.constant {
        return true;
    }
    let delta = p1 - p0;
    let t2 = a.normal.dot(delta);
    if t2 <= 0.0 {
        return false;
    }
    a.constant <= t2 * time - b.constant
}

/// 三角形と平面の交差: 3頂点のいずれかが平面の正側なら真。移動方向の
/// 法線成分が 0 以下なら偽、最後は -scale×成分 と各距離の比較で決める。
pub fn plane_triangle_intersect(
    scale: f32,
    plane: Plane,
    origin: Vec3,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    point: Vec3,
) -> bool {
    let d0 = plane.distance(p0);
    if d0 >= 0.0 {
        return true;
    }
    let d1 = plane.distance(p1);
    if d1 >= 0.0 {
        return true;
    }
    let d2 = plane.distance(p2);
    if d2 >= 0.0 {
        return true;
    }
    let diff = point - origin;
    let t = plane.normal.dot(diff);
    if t <= 0.0 {
        return false;
    }
    let s = -scale * t;
    s <= d0 || s <= d1 || s <= d2
}

/// 掃引接触の転送シーム: 引数をそのまま汎用掃引へ渡す。
pub fn forward_sweep_contact(log: &mut EventLog) -> &'static str {
    log.push("sweep_contact");
    "sweep_contact"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn from_plane_normalizes_distance() {
        let p = set_halfspace_from_plane(Vec3::new(0.0, 2.0, 0.0), 6.0);
        assert_eq!(p.constant, 3.0);
        assert_eq!(p.normal, Vec3::new(0.0, 2.0, 0.0));
    }
    #[test]
    fn transform_identity() {
        let m = AffineMatrix { r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [1.0, 0.0, 0.0], scale: 1.0 };
        let out = transform_plane(Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 2.0 }, &m);
        assert_eq!(out.constant, 3.0);
    }
    #[test]
    fn sphere_sweep() {
        let plane = Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 };
        assert!(sphere_plane_sweep(1.0, plane, Vec3::default(), Vec3::new(1.0, 0.0, 0.0), 0.5, Vec3::default()));
        assert!(!sphere_plane_sweep(1.0, plane, Vec3::default(), Vec3::new(-2.0, 0.0, 0.0), 0.5, Vec3::new(-3.0, 0.0, 0.0)));
        assert!(sphere_plane_sweep(1.0, plane, Vec3::default(), Vec3::new(-2.0, 0.0, 0.0), 0.5, Vec3::new(4.0, 0.0, 0.0)));
        assert!(!sphere_plane_sweep(1.0, plane, Vec3::default(), Vec3::new(-2.0, 0.0, 0.0), 0.5, Vec3::new(1.0, 0.0, 0.0)));
    }
    #[test]
    fn box_intersect_and_pair() {
        let plane = Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 };
        let bx = OrientedBox { center: Vec3::new(0.5, 0.0, 0.0), axes: [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)], extents: [1.0, 1.0, 1.0] };
        assert!(halfspace_box_intersect(0.0, plane, Vec3::default(), Vec3::default(), &bx));
        let other = Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 };
        assert!(halfspace_pair_intersect(1.0, plane, other, Vec3::default(), Vec3::default()));
        assert_eq!(matches_bounding_volume(5, true), 1);
        assert_eq!(matches_bounding_volume(4, true), 0);
    }
    #[test]
    fn triangle_and_two_stage() {
        let plane = Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 };
        assert!(plane_triangle_intersect(1.0, plane, Vec3::default(), Vec3::new(1.0, 0.0, 0.0), Vec3::default(), Vec3::default(), Vec3::default()));
        assert!(!plane_triangle_intersect(1.0, plane, Vec3::default(), Vec3::new(-1.0, 0.0, 0.0), Vec3::new(-2.0, 0.0, 0.0), Vec3::new(-3.0, 0.0, 0.0), Vec3::default()));
        assert!(plane_sphere_two_stage(1.0, plane, Vec3::new(1.0, 0.0, 0.0), Vec3::default(), 0.5, Vec3::default(), Vec3::default()));
    }
}
