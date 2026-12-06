//! 半空間バウンディングボリュームの掃引・生成系 (G063 後半)。
use crate::b065_halfspace_a::OrientedBox;
use crate::b065_common::{EventLog, Plane, Vec3};

/// 半空間とボックスの掃引接触: 既に重なれば時刻 0 で中心投影点を返し、
/// 移動で届く場合は交点時刻と面寄せした交点を計算する。
#[allow(clippy::too_many_arguments)]
pub fn halfspace_box_sweep(
    time_limit: f32,
    plane: Plane,
    v0: Vec3,
    v1: Vec3,
    bx: &OrientedBox,
    calc_normals: bool,
) -> Option<(f32, Vec3, Vec3, Vec3)> {
    let normal = plane.normal;
    let proj = [
        normal.dot(bx.axes[0]) * bx.extents[0],
        normal.dot(bx.axes[1]) * bx.extents[1],
        normal.dot(bx.axes[2]) * bx.extents[2],
    ];
    let radius = proj[0].abs() + proj[1].abs() + proj[2].abs();
    let distance = plane.distance(bx.center);
    if distance >= -radius {
        let intr = bx.center - normal * distance;
        let (n0, n1) = if calc_normals { (-normal, normal) } else { (Vec3::default(), Vec3::default()) };
        return Some((0.0, intr, n0, n1));
    }
    let ndv = (v1 - v0).dot(normal);
    if ndv <= 0.0 {
        return None;
    }
    if distance + time_limit * ndv >= -radius {
        let t = -(distance + radius) / ndv;
        let mut intr = bx.center + v1 * t;
        for i in 0..3 {
            if proj[i].abs() > 0.001 {
                if proj[i] > 0.0 {
                    intr += bx.axes[i] * bx.extents[i];
                } else {
                    intr -= bx.axes[i] * bx.extents[i];
                }
            }
        }
        let (n0, n1) = if calc_normals {
            (-normal, intr - bx.center)
        } else {
            (Vec3::default(), Vec3::default())
        };
        return Some((t, intr, n0, n1));
    }
    None
}

/// カプセル形状モデル。
#[derive(Clone, Copy, Debug, Default)]
pub struct Capsule {
    /// 始点
    pub origin: Vec3,
    /// 方向ベクトル (始点→終点)
    pub direction: Vec3,
    /// 半径
    pub radius: f32,
    /// 中心 (球フォールバック用)
    pub center: Vec3,
}

/// カプセルと半空間の掃引: 端点距離の符号が跨げば時刻 0 で交点を返す。
/// 片端が半径内なら球掃引シームへ委譲する。どちらも外なら接近率で判定する。
/// 球掃引シームの結果は呼び出し側が合成するため、委譲ケースは専用の戻りで示す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CapsuleSweep {
    /// 交差なし
    Miss,
    /// その場で交差 (交点)
    HitNow(Vec3),
    /// 球掃引シームへ委譲 (使う中心)
    DelegateSphere(Vec3),
    /// 接近による交差 (時刻, 交点)
    HitApproach(f32, Vec3),
}

/// カプセル掃引の中核計算 (上記)。
#[allow(clippy::too_many_arguments)]
pub fn capsule_halfspace_sweep_core(
    max_time: f32,
    plane: Plane,
    half_velocity: Vec3,
    capsule: &Capsule,
    capsule_velocity: Vec3,
) -> (CapsuleSweep, Option<(Vec3, Vec3)>) {
    let origin = capsule.origin;
    let direction = capsule.direction;
    let d0 = plane.distance(origin);
    let endpoint = direction + origin;
    let d1 = plane.distance(endpoint);
    let mut normals = None;
    if (d0 < 0.0 && d1 > 0.0) || (d0 > 0.0 && d1 < 0.0) {
        let parameter = d0 / (d0 - d1);
        return (CapsuleSweep::HitNow(origin + direction * parameter), normals);
    } else if -capsule.radius <= d0 {
        if d1 >= -capsule.radius {
            return (CapsuleSweep::DelegateSphere(capsule.center), normals);
        }
        return (CapsuleSweep::DelegateSphere(origin), normals);
    } else if d1 >= -capsule.radius {
        return (CapsuleSweep::DelegateSphere(origin + direction), normals);
    }
    let relative = capsule_velocity - half_velocity;
    let rate = plane.normal.dot(relative);
    if rate <= 0.0 {
        return (CapsuleSweep::Miss, normals);
    }
    let reach = -(rate * max_time + capsule.radius);
    if !(d0 >= reach || d1 >= reach) {
        return (CapsuleSweep::Miss, normals);
    }
    let (t, point) = if d1 + 0.000001 < d0 {
        let t = -(capsule.radius + d0) / rate;
        (t, origin + capsule_velocity * t + plane.normal * capsule.radius)
    } else if d0 + 0.000001 < d1 {
        let t = -(d1 + capsule.radius) / rate;
        (t, origin + direction + capsule_velocity * t + plane.normal * capsule.radius)
    } else {
        let t = -(capsule.radius + d1) / rate;
        (t, origin + direction * 0.5 + capsule_velocity * t + plane.normal * capsule.radius)
    };
    normals = Some((plane.normal, -plane.normal));
    (CapsuleSweep::HitApproach(t, point), normals)
}

/// 2平面の交差: 内積が -0.999999 より大きければ交線上の点を返す。
/// 平行に近い場合は定数比較→移動判定の順に処理する。
#[allow(clippy::too_many_arguments)]
pub fn intersect_two_planes(
    time_limit: f32,
    p0: Plane,
    v0: Vec3,
    p1: Plane,
    v1: Vec3,
) -> Option<(f32, Vec3, Option<(Vec3, Vec3)>)> {
    let fdot = p1.normal.dot(p0.normal);
    if fdot > -0.999999 {
        let finv = 1.0 / (1.0 - fdot * fdot);
        let c0 = (p0.constant - p1.constant * fdot) * finv;
        let c1 = (p1.constant - p0.constant * fdot) * finv;
        let point = p0.normal * c0 + p1.normal * c1;
        return Some((0.0, point, Some((-p0.normal, -p1.normal))));
    }
    if p0.constant <= -p1.constant {
        let point = p0.normal * (p0.constant - p1.constant);
        return Some((0.0, point, Some((p1.normal, p0.normal))));
    }
    let diff = v1 - v0;
    let fdot2 = diff.dot(p0.normal);
    if fdot2 <= 0.0 {
        return None;
    }
    if p0.constant <= fdot2 * time_limit - p1.constant {
        let w = (p1.constant + p0.constant) / fdot2;
        let point = p0.normal * p0.constant + v0 * w;
        return Some((w, point, Some((p1.normal, p0.normal))));
    }
    None
}

/// 球 (3頂点で代表) と平面の掃引: いずれかの頂点が正側なら時刻 0、
/// そうでなければ最も浅い頂点の侵入時刻を求める。
#[allow(clippy::too_many_arguments)]
pub fn sphere_triangle_plane_sweep(
    radius: f32,
    plane: Plane,
    start: Vec3,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    end: Vec3,
    calc_normals: bool,
) -> Option<(f32, Vec3, Option<(Vec3, Vec3)>)> {
    let n = plane.normal;
    let d0 = n.dot(p0) - plane.constant;
    if d0 >= 0.0 {
        return Some((0.0, p0, normals_if(calc_normals, n)));
    }
    let d1 = n.dot(p1) - plane.constant;
    if d1 >= 0.0 {
        return Some((0.0, p1, normals_if(calc_normals, n)));
    }
    let d2 = n.dot(p2) - plane.constant;
    if d2 >= 0.0 {
        return Some((0.0, p2, normals_if(calc_normals, n)));
    }
    let speed = (end - start).dot(n);
    if speed <= 0.0 {
        return None;
    }
    let threshold = -radius * speed;
    if !(threshold <= d0 || threshold <= d1 || threshold <= d2) {
        return None;
    }
    let (t, intr) = if d0 >= d1 {
        if d0 >= d2 {
            (-d0 / speed, p0 + end * radius)
        } else {
            (-d2 / speed, p2 + end * radius)
        }
    } else if d1 >= d2 {
        (-d1 / speed, p1 + end * radius)
    } else {
        (-d2 / speed, p2 + end * radius)
    };
    Some((t, intr, normals_if(calc_normals, n)))
}

fn normals_if(calc: bool, n: Vec3) -> Option<(Vec3, Vec3)> {
    if calc {
        Some((-n, n))
    } else {
        None
    }
}

/// 点と法線から半空間 BV を作る: 法線を保持し、定数 = 点・法線、設定シームを呼ぶ。
pub fn halfspace_from_point_and_normal(point: Vec3, normal: Vec3, log: &mut EventLog) -> Plane {
    let plane = Plane { normal, constant: point.dot(normal) };
    log.push("set_from_plane");
    plane
}

/// 既定の半空間 BV 生成: 確保できれば原点・既定法線で作る。
pub fn create_default_halfspace(allocated: bool, default_normal: Vec3, log: &mut EventLog) -> Option<Plane> {
    if allocated {
        return Some(halfspace_from_point_and_normal(Vec3::default(), default_normal, log));
    }
    None
}

/// 半空間 BV の複製: 新規作成シーム→平面設定→点をコピーする。
pub fn clone_halfspace(src: Plane, src_point: Vec3, allocated: bool, log: &mut EventLog) -> Option<(Plane, Vec3)> {
    if !allocated {
        return None;
    }
    log.push("init_clone_member");
    let plane = set_from_plane_member(src, log);
    Some((plane, src_point))
}

fn set_from_plane_member(src: Plane, log: &mut EventLog) -> Plane {
    log.push("set_from_plane");
    src
}

/// 生成して引数シームを呼ぶ: 確保結果で BV を作り、仮想呼び出しシームを通して返す。
pub fn create_halfspace_and_call(
    allocated: bool,
    point: Vec3,
    normal: Vec3,
    log: &mut EventLog,
) -> Option<Plane> {
    let result = if allocated {
        Some(halfspace_from_point_and_normal(point, normal, log))
    } else {
        None
    };
    log.push("result.virtual_call_arg");
    result
}

/// 閲覧用名前文字列: 名前長 + 16 のバッファで書式化し配列へ追加する。
pub fn halfspace_viewer_name(name: &str) -> String {
    format!("{} = HALFSPACE_BV", name)
}

/// 閲覧用名前のバッファ長 (名前長 + 16)。
pub fn halfspace_viewer_name_buffer_len(name: &str) -> usize {
    name.len() + 16
}

/// 条件関数で走査するコンテナ検索: 先に一致した索引を記録して真を返す。
pub fn find_in_container<T>(
    value: f32,
    items: &[T],
    condition: &dyn Fn(f32, &T) -> bool,
) -> Option<usize> {
    for (i, e) in items.iter().enumerate() {
        if condition(value, e) {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plane_x() -> Plane {
        Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 }
    }
    #[test]
    fn box_sweep_overlap() {
        let bx = OrientedBox { center: Vec3::new(0.5, 0.0, 0.0), axes: [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)], extents: [1.0, 1.0, 1.0] };
        let hit = halfspace_box_sweep(1.0, plane_x(), Vec3::default(), Vec3::default(), &bx, true).unwrap();
        assert_eq!(hit.0, 0.0);
        assert_eq!(hit.1, Vec3::new(0.0, 0.0, 0.0));
    }
    #[test]
    fn capsule_crossing() {
        let cap = Capsule { origin: Vec3::new(-1.0, 0.0, 0.0), direction: Vec3::new(2.0, 0.0, 0.0), radius: 0.5, center: Vec3::default() };
        let (r, _) = capsule_halfspace_sweep_core(1.0, plane_x(), Vec3::default(), &cap, Vec3::default());
        assert_eq!(r, CapsuleSweep::HitNow(Vec3::new(0.0, 0.0, 0.0)));
    }
    #[test]
    fn two_planes() {
        let p1 = Plane { normal: Vec3::new(0.0, 1.0, 0.0), constant: 0.0 };
        let hit = intersect_two_planes(1.0, plane_x(), Vec3::default(), p1, Vec3::default()).unwrap();
        assert_eq!(hit.1, Vec3::default());
        let parallel = Plane { normal: Vec3::new(-1.0, 0.0, 0.0), constant: 1.0 };
        assert!(intersect_two_planes(1.0, plane_x(), Vec3::default(), parallel, Vec3::default()).is_none());
        let parallel_hit = Plane { normal: Vec3::new(-1.0, 0.0, 0.0), constant: -1.0 };
        assert!(intersect_two_planes(1.0, plane_x(), Vec3::default(), parallel_hit, Vec3::default()).is_some());
    }
    #[test]
    fn sphere_tri_and_names() {
        let hit = sphere_triangle_plane_sweep(1.0, plane_x(), Vec3::default(), Vec3::new(1.0, 0.0, 0.0), Vec3::default(), Vec3::default(), Vec3::default(), true).unwrap();
        assert_eq!(hit.0, 0.0);
        assert_eq!(halfspace_viewer_name("Foo"), "Foo = HALFSPACE_BV");
        assert_eq!(halfspace_viewer_name_buffer_len("Foo"), 19);
        assert_eq!(find_in_container(2.0, &[1, 2, 3], &|v, e| *e as f32 == v), Some(1));
        assert_eq!(find_in_container(9.0, &[1, 2, 3], &|v, e| *e as f32 == v), None);
    }
}
