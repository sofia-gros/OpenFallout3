//! B079 形状系: 三角形/カプセルのレイキャスト、線分サポート、速度射影ヘルパ。
//!
//! いずれも台帳要素トレースの計算順序 (条件評価・代入・呼出の順序) をそのまま写す。
//! モニタストリームは計算に影響しないため `MonitorLog` シームへ記録するだけとする。

use crate::b079_core::{MonitorLog, ShapeRayCastInput, ShapeRayCastOutput, Vec4};

/// 三角形形状 (頂点3つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TriangleShape {
    /// 頂点 (添字 0,1,2)。
    pub vertices: [Vec4; 3],
}

impl TriangleShape {
    /// 頂点 i を返す。
    pub fn get_vertex(&self, i: usize) -> Vec4 {
        self.vertices[i]
    }
}

/// 三角形へのレイキャスト (ledger-G029:3)。
///
/// 平面との符号判定 → 割合計算 → 辺許容誤差 (-0.0001 * 法線二乗長) 付き内包判定の順。
pub fn triangle_cast_ray(
    shape: &TriangleShape,
    input: &ShapeRayCastInput,
    results: &mut ShapeRayCastOutput,
    monitor: &mut MonitorLog,
) -> bool {
    monitor.timer("rcTriangle");
    let vert0 = shape.get_vertex(0);
    let vert1 = shape.get_vertex(1);
    let vert2 = shape.get_vertex(2);
    let v10 = vert1.sub(&vert0);
    let v20 = vert2.sub(&vert0);
    let triangle_normal = v10.cross(&v20);
    let dist = vert0.dot3(&triangle_normal);
    let mut dist_a = triangle_normal.dot3(&input.from);
    dist_a -= dist;
    let mut dist_b = triangle_normal.dot3(&input.to);
    dist_b -= dist;
    if dist_a * dist_b >= 0.0 {
        if dist_a != 0.0 || dist_b == 0.0 {
            monitor.timer("end");
            return false;
        }
    }
    let proj_length = dist_a - dist_b;
    let distance = dist_a / proj_length;
    if distance < results.hit_fraction {
        let mut edge_tolerance = triangle_normal.length_squared3();
        edge_tolerance *= -0.0001;
        let point = Vec4::interpolate4(&input.from, &input.to, distance);
        let v0p = vert0.sub(&point);
        let v1p = vert1.sub(&point);
        let cp0 = v0p.cross(&v1p);
        if cp0.dot3(&triangle_normal) >= edge_tolerance {
            let v2p = vert2.sub(&point);
            let cp1 = v1p.cross(&v2p);
            if cp1.dot3(&triangle_normal) >= edge_tolerance {
                let cp2 = v2p.cross(&v0p);
                if cp2.dot3(&triangle_normal) >= edge_tolerance {
                    results.hit_fraction = distance;
                    if dist_a > 0.0 {
                        results.normal = triangle_normal;
                    } else {
                        results.normal = triangle_normal.neg4();
                    }
                    results.normal = results.normal.normalize3();
                    results.set_key(0xffff_ffff);
                    monitor.timer("end");
                    return true;
                }
            }
        }
    }
    monitor.timer("end");
    false
}

/// 線分形状 (GJK サポート関数用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct LineSegment {
    /// 始点。
    pub start: Vec4,
    /// 終点。
    pub end: Vec4,
}

/// 線分のサポート点 (ledger-G029:15)。方向との内積符号で端点を選び、w へインデクスを格納する。
pub fn line_segment_support(segment: &LineSegment, direction: &Vec4, support_out: &mut Vec4) {
    let diff = segment.end.sub(&segment.start);
    let d = direction.dot3(&diff);
    let index;
    if d < 0.0 {
        *support_out = segment.start;
        index = 0;
    } else {
        *support_out = segment.end;
        index = 0x10;
    }
    support_out.set_int24w(index);
}

/// 2線分間の最接近 (ledger-G029:20)。戻りは (二乗距離, t, u, p, q)。
pub fn segment_segment_closest(
    a: &Vec4,
    da: &Vec4,
    b: &Vec4,
    db: &Vec4,
) -> (f32, f32, f32, Vec4, Vec4) {
    let d12 = b.sub(a);
    let r = da.dot3(db);
    let s1 = da.dot3(&d12);
    let s2 = db.dot3(&d12);
    let d1 = da.dot3(da);
    let d2 = db.dot3(db);
    let denom = d1 * d2 - r * r;
    let eps = (r * r + (d1 * d2).abs()) * 9.5367431640625e-07;
    let t;
    if denom.abs() > eps {
        t = (s1 * d2 - s2 * r) / denom;
    } else {
        t = 0.0;
    }
    let u = (t * r - s2) / d2;
    let pa = a.add_mul(da, t);
    let pb = b.add_mul(db, u);
    let diff = pa.sub(&pb);
    (diff.length_squared3(), t, u, pa, pb)
}

/// カプセル形状 (軸端点2つ + 半径)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsuleShape {
    /// 軸端点 (添字 0,1)。
    pub vertices: [Vec4; 2],
    /// 半径。
    pub radius: f32,
}

/// 追加情報: 本体 (円柱部) ヒット。
pub const EXTRA_HIT_BODY: i32 = 2;
/// 追加情報: 端点0側キャップヒット。
pub const EXTRA_HIT_CAP0: i32 = 0;
/// 追加情報: 端点1側キャップヒット。
pub const EXTRA_HIT_CAP1: i32 = 1;

/// カプセルへのレイキャスト (ledger-G029:23)。
///
/// `closest_on_segment` は始点から軸線分への最近傍点 (別関数のシーム)、
/// `sphere_cast` は球レイキャスト (別関数のシーム) を表す名前つきシーム。
#[allow(clippy::too_many_arguments)]
pub fn capsule_cast_ray(
    shape: &CapsuleShape,
    input: &ShapeRayCastInput,
    results: &mut ShapeRayCastOutput,
    monitor: &mut MonitorLog,
    closest_on_segment: &dyn Fn(&Vec4, &Vec4, &Vec4) -> Vec4,
    sphere_cast: &dyn Fn(f32, &ShapeRayCastInput, &mut ShapeRayCastOutput) -> bool,
) -> bool {
    monitor.timer("rcCapsule");
    let finish = |monitor: &mut MonitorLog, hit: bool| {
        monitor.timer("end");
        hit
    };
    let res = closest_on_segment(&input.from, &shape.vertices[0], &shape.vertices[1]);
    let join = input.from.sub(&res);
    if join.length_squared3() < shape.radius * shape.radius {
        return finish(monitor, false);
    }
    let da = input.to.sub(&input.from);
    let db = shape.vertices[1].sub(&shape.vertices[0]);
    let (inf_inf_dist_squared, t, _u, _p, _q) =
        segment_segment_closest(&input.from, &da, &shape.vertices[0], &db);
    if inf_inf_dist_squared > shape.radius * shape.radius {
        return finish(monitor, false);
    }
    let mut axis = db;
    let axis_length;
    let axis_length_sqrd = axis.length_squared3();
    if axis_length_sqrd > 1.192092896e-07 {
        let (n, l) = axis.normalize_with_length3();
        axis = n;
        axis_length = l;
    } else {
        axis_length = 0.0;
        axis = Vec4::zero();
    }
    let dir = da;
    let component = dir.dot3(&axis);
    let flat_dir = dir.add_mul(&axis, -component);
    let flat_dir_length_squared3 = flat_dir.length_squared3();
    let ip_t;
    if flat_dir_length_squared3 != 0.0 {
        let d = (shape.radius * shape.radius - inf_inf_dist_squared) / flat_dir_length_squared3;
        ip_t = t - d.sqrt();
    } else {
        ip_t = -1.0;
    }
    if ip_t >= results.hit_fraction {
        return finish(monitor, false);
    }
    let point_a_proj = shape.vertices[0].dot3(&axis);
    let intersect_pt = Vec4::interpolate4(&input.from, &input.to, ip_t);
    let pt_height = intersect_pt.dot3(&axis) - point_a_proj;
    if ip_t >= 0.0 && pt_height > 0.0 && axis_length > pt_height {
        let proj_pt_on_axis =
            Vec4::interpolate4(&shape.vertices[0], &shape.vertices[1], pt_height / axis_length);
        let normal = intersect_pt.sub(&proj_pt_on_axis).normalize3();
        results.normal = normal;
        results.hit_fraction = ip_t;
        results.extra_info = EXTRA_HIT_BODY;
        results.set_key(0xffff_ffff);
        return finish(monitor, true);
    }
    let proj_param = input.from.dot3(&axis) - point_a_proj;
    let from_pt_proj_axis =
        Vec4::interpolate4(&shape.vertices[0], &shape.vertices[1], proj_param / axis_length);
    let axis_to_ray_start = input.from.sub(&from_pt_proj_axis);
    if ip_t < 0.0 && axis_to_ray_start.length_squared3() > shape.radius * shape.radius {
        return finish(monitor, false);
    }
    let extra = if pt_height <= 0.0 { EXTRA_HIT_CAP0 } else { EXTRA_HIT_CAP1 };
    let mut sub_input = ShapeRayCastInput::default();
    sub_input.from = input.from.sub(&shape.vertices[extra as usize]);
    sub_input.to = input.to.sub(&shape.vertices[extra as usize]);
    if sphere_cast(shape.radius, &sub_input, results) {
        results.extra_info = extra;
        return finish(monitor, true);
    }
    finish(monitor, false)
}
