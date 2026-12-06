//! B054: 球境界ボリューム (台帳 G063)。一致基準は計算トレース。
//! ストリーム読みや三角形走査ソルバなど未移植部分は名前付きシームとして明示する。

use glam::Vec3;

/// 球: 中心と半径。
#[derive(Clone, Copy, Default, PartialEq)]
pub struct SphereBound { pub center: Vec3, pub radius: f32 }

/// 境界ボリューム種別と球を持つ最小表現。
#[derive(Clone, Copy, Default)]
pub struct SphereBoundingVolume { pub kind: i32, pub sphere: SphereBound }

/// 他ボリュームが球種別 (種別値 0) で、その球が自球を含むかで一致を判定する (G063-94)。
/// 包含判定そのものは contains シーム。
pub fn sphere_bv_matches(other_kind: i32, other_sphere: SphereBound, own: SphereBound,
    contains: impl Fn(SphereBound, SphereBound) -> bool) -> bool {
    other_kind == 0 && contains(other_sphere, own)
}

/// パラメータから初期化する (G063-97): 3 つの整数パラメータと 1 つの実数値を保持する。
#[derive(Clone, Copy, Default)]
pub struct ParamSphereVolume { pub params: [i32; 3], pub value: f32 }
pub fn init_sphere_volume_from_params(value: f32, params: &[i32; 3]) -> ParamSphereVolume {
    ParamSphereVolume { params: *params, value }
}

/// 他ボリュームから球を複写する (G063-98 / G063-212、同一本体の重複行)。
pub fn copy_sphere_from(dst: &mut SphereBoundingVolume, src: &SphereBoundingVolume) {
    dst.sphere = src.sphere;
}

/// 境界を変換する (G063-99): 中心 = scale * (rot * c) + trans、半径 = r * scale。
pub fn transform_sphere_bound(bound: SphereBound, rot: glam::Mat3, scale: f32, trans: Vec3) -> SphereBound {
    SphereBound { center: scale * (rot * bound.center) + trans, radius: bound.radius * scale }
}

/// 掃引球同士の重なり判定 (G063-100)。トレースの分岐順序通りに着地させる。
pub fn check_swept_sphere_overlap(time: f32, s0: SphereBound, v0: Vec3, s1: SphereBound, v1: Vec3) -> bool {
    let vel = v1 - v0;
    let vel_sqr = vel.length_squared();
    let diff = s1.center - s0.center;
    let center_dist_sqr = diff.length_squared();
    let radius_sum = s0.radius + s1.radius;
    let radius_sum_sqr = radius_sum * radius_sum;
    if vel_sqr > 0.0 {
        let center_vel_dot = diff.dot(vel);
        if center_vel_dot <= 0.0 {
            if -time * vel_sqr <= center_vel_dot {
                return vel_sqr * center_dist_sqr - center_vel_dot * center_vel_dot <= vel_sqr * radius_sum_sqr;
            }
            return time * (time * vel_sqr + 2.0 * center_vel_dot) + center_dist_sqr <= radius_sum_sqr;
        }
    }
    center_dist_sqr <= radius_sum_sqr
}

/// 移動する球同士の交差 (G063-101)。戻り値: (交差したか, 時刻, 接触点, 法線0, 法線1)。
#[allow(clippy::too_many_arguments)]
pub fn intersect_moving_spheres(duration: f32, a: SphereBound, vel_a: Vec3, c: SphereBound, vel_d: Vec3,
    calc_normals: bool) -> (bool, f32, Vec3, Vec3, Vec3) {
    let rel = vel_d - vel_a;
    let rel_vel_sq = rel.length_squared();
    let center_diff = c.center - a.center;
    let dist_sq = center_diff.length_squared();
    let sum = a.radius + c.radius;
    let c_sq = sum * sum;
    let mut time = 0.0f32;
    let mut point = Vec3::ZERO;
    let mut n0 = Vec3::ZERO;
    let mut n1 = Vec3::ZERO;
    if rel_vel_sq > 0.0 {
        let p = center_diff.dot(rel);
        if p <= 0.0 {
            if !(p >= -duration * rel_vel_sq)
                && !(duration * (rel_vel_sq * duration + 2.0 * p) + dist_sq <= c_sq + 1.0e-5) {
                return (false, time, point, n0, n1);
            }
            let b = dist_sq - c_sq;
            let mut p_form = p * p - rel_vel_sq * b;
            if p_form >= 0.0 {
                if b <= 0.0 {
                    time = 0.0;
                    point = 0.5 * (a.center + c.center);
                    if calc_normals {
                        if dist_sq > 1.192_092_9e-7 {
                            n0 = center_diff.normalize();
                        } else {
                            n0 = Vec3::X;
                        }
                        n1 = -n0;
                    }
                    return (true, time, point, n0, n1);
                }
                p_form = p_form.sqrt();
                let mut t = -(p + p_form) / rel_vel_sq;
                if t < 0.0 { t = 0.0; } else if t > duration { t = duration; }
                time = t;
                let moved = center_diff + rel * t;
                let disc = a.radius / sum;
                let y = moved * disc;
                point = (a.center + vel_a * t) + y;
                if calc_normals {
                    n0 = moved.normalize();
                    n1 = -n0;
                }
                return (true, time, point, n0, n1);
            }
            return (false, time, point, n0, n1);
        }
    }
    if dist_sq > c_sq { return (false, time, point, n0, n1); }
    time = 0.0;
    if vel_d.length_squared() > vel_a.length_squared() {
        n0 = (c.center - a.center).normalize();
        point = a.center + a.radius * n0;
        n1 = -n0;
    } else {
        n1 = (a.center - c.center).normalize();
        point = c.center + c.radius * n1;
        n0 = -n1;
    }
    (true, time, point, n0, n1)
}

/// 球境界ボリュームを新規生成する (G063-102 / 103 / 213、同一生成本体の重複行)。
/// 中心は原点、半径は 1。
pub fn create_sphere_bounding_volume() -> SphereBoundingVolume {
    SphereBoundingVolume { kind: 0, sphere: SphereBound { center: Vec3::ZERO, radius: 1.0 } }
}

/// 点と三角形の二乗距離 (G063-146)。重心座標 s,t を返す。
/// 領域判定は標準的な最近接点アルゴリズムで、トレースの各領域式と対応する。
pub fn squared_distance_point_triangle(p: Vec3, tri_origin: Vec3, edge1: Vec3, edge2: Vec3) -> (f32, f32, f32) {
    let diff = tri_origin - p;
    let a = edge1.dot(edge1);
    let b = edge1.dot(edge2);
    let c = edge2.dot(edge2);
    let d = diff.dot(edge1);
    let e = diff.dot(edge2);
    let f_sq = diff.length_squared();
    let det = (a * c - b * b).abs();
    let mut s = e * b - d * c;
    let mut t = b * d - a * e;
    if s + t <= det {
        if s < 0.0 {
            if t < 0.0 {
                // 領域 4
                if d < 0.0 {
                    t = 0.0;
                    if -d >= a { s = 1.0; return ((a + 2.0 * d + f_sq).abs(), s, t); }
                    s = -d / a;
                    return ((s * d + f_sq).abs(), s, t);
                }
                s = 0.0;
                if e >= 0.0 { t = 0.0; return (f_sq.abs(), s, t); }
                if -e >= c { t = 1.0; return ((c + 2.0 * e + f_sq).abs(), s, t); }
                t = -e / c;
                return ((t * e + f_sq).abs(), s, t);
            }
            // 領域 3
            s = 0.0;
            if e >= 0.0 { t = 0.0; return (f_sq.abs(), s, t); }
            if -e >= c { t = 1.0; return ((c + 2.0 * e + f_sq).abs(), s, t); }
            t = -e / c;
            return ((t * e + f_sq).abs(), s, t);
        }
        if t < 0.0 {
            // 領域 5
            t = 0.0;
            if d >= 0.0 { s = 0.0; return (f_sq.abs(), s, t); }
            if -d >= a { s = 1.0; return ((a + 2.0 * d + f_sq).abs(), s, t); }
            s = -d / a;
            return ((s * d + f_sq).abs(), s, t);
        }
        // 領域 0
        let inv_det = 1.0 / det;
        s *= inv_det;
        t *= inv_det;
        return ((s * (s * a + t * b + 2.0 * d) + t * (s * b + t * c + 2.0 * e) + f_sq).abs(), s, t);
    }
    // 領域 2 / 6 / 1
    if s < 0.0 {
        let tmp0 = d + b;
        let tmp1 = e + c;
        if tmp1 > tmp0 {
            let numer = tmp1 - tmp0;
            let denom = a - 2.0 * b + c;
            if numer >= denom { s = 1.0; t = 0.0; return ((a + 2.0 * d + f_sq).abs(), s, t); }
            s = numer / denom;
            t = 1.0 - s;
            return (((c + 2.0 * e + f_sq) - numer * s).abs(), s, t);
        }
        s = 0.0;
        if tmp1 <= 0.0 { t = 1.0; return ((c + 2.0 * e + f_sq).abs(), s, t); }
        if e >= 0.0 { t = 0.0; return (f_sq.abs(), s, t); }
        t = -e / c;
        return ((t * e + f_sq).abs(), s, t);
    }
    if t < 0.0 {
        let tmp0 = e + b;
        let tmp1 = d + a;
        if tmp1 > tmp0 {
            let numer = tmp1 - tmp0;
            let denom = a - 2.0 * b + c;
            if numer >= denom { t = 1.0; s = 0.0; return ((c + 2.0 * e + f_sq).abs(), s, t); }
            t = numer / denom;
            s = 1.0 - t;
            return (((a + 2.0 * d + f_sq) - numer * t).abs(), s, t);
        }
        t = 0.0;
        if tmp1 <= 0.0 { s = 1.0; return ((a + 2.0 * d + f_sq).abs(), s, t); }
        if d >= 0.0 { s = 0.0; return (f_sq.abs(), s, t); }
        s = -d / a;
        return ((s * d + f_sq).abs(), s, t);
    }
    // 領域 1
    let numer = c + e - (b + d);
    if numer <= 0.0 { s = 0.0; t = 1.0; return ((c + 2.0 * e + f_sq).abs(), s, t); }
    let denom = a - 2.0 * b + c;
    if numer >= denom { s = 1.0; t = 0.0; return ((a + 2.0 * d + f_sq).abs(), s, t); }
    s = numer / denom;
    t = 1.0 - s;
    ((s * (s * a + t * b + 2.0 * d) + t * (s * b + t * c + 2.0 * e) + f_sq).abs(), s, t)
}

/// 球と三角形の掃引テスト (G063-104)。移動が無い場合は静的距離、ある場合は
/// 区間-三角形距離シームで判定し、半径二乗と比較する。
pub fn sphere_triangle_sweep_test(time: f32, bv: SphereBound, v0: Vec3,
    tri: [Vec3; 3], v1: Vec3,
    segment_triangle_distance: impl Fn(Vec3, Vec3, [Vec3; 3]) -> f32) -> bool {
    let delta = v0 - v1;
    let sqr_distance = if delta != Vec3::ZERO {
        segment_triangle_distance(bv.center, delta * time, tri)
    } else {
        squared_distance_point_triangle(bv.center, tri[0], tri[1] - tri[0], tri[2] - tri[0]).0
    };
    sqr_distance <= bv.radius * bv.radius
}

/// 球と三角形の衝突 (G063-105)。初期重なり判定と平面射影の早期棄却までを着地させ、
/// 反復求解は intersection_solver シームへ委ねる。
#[allow(clippy::too_many_arguments)]
pub fn sphere_triangle_collision(time: f32, sphere: SphereBound, sphere_vel: Vec3,
    v0: Vec3, v1: Vec3, v2: Vec3, tri_vel: Vec3, calc_normals: bool,
    mut intersection_solver: impl FnMut() -> Option<(f32, Vec3, Vec3, Vec3)>,
) -> Option<(f32, Vec3, Vec3, Vec3)> {
    let edge0 = v1 - v0;
    let edge1 = v2 - v0;
    let (dist_sq, s, t) = squared_distance_point_triangle(sphere.center, v0, edge0, edge1);
    let radius_sq = sphere.radius * sphere.radius;
    if dist_sq - radius_sq <= 0.0 {
        let contact = v0 + edge0 * s + edge1 * t;
        let tri_normal = -edge0.cross(edge1).normalize_or_zero();
        let sphere_normal = if calc_normals { -tri_normal } else { Vec3::ZERO };
        let tri_n = if calc_normals { tri_normal } else { Vec3::ZERO };
        return Some((0.0, contact, sphere_normal, tri_n));
    }
    let rel_vel = sphere_vel - tri_vel;
    if (rel_vel.length_squared() as f64) * (time as f64) <= 0.00001f64 { return None; }
    let normal = -edge0.cross(edge1);
    let center_proj = normal.dot(sphere.center);
    let plane_proj = normal.dot(v0);
    let difference = center_proj - plane_proj;
    let normal_sq = normal.length_squared();
    if difference * difference > radius_sq * normal_sq {
        let unit = normal.normalize();
        let direction = unit.dot(rel_vel);
        if center_proj > plane_proj {
            if direction >= 0.0 { return None; }
        } else if direction <= 0.0 { return None; }
    }
    intersection_solver()
}

/// 球ボリュームの複製 (G063-106 / G063-214、同一本体の重複行)。先頭の複写対象値も写す。
#[derive(Clone, Copy, Default)]
pub struct CloneableSphereVolume { pub kind_tag: i32, pub copied_short: i16, pub sphere: SphereBound }
pub fn clone_sphere_volume(src: &CloneableSphereVolume) -> CloneableSphereVolume {
    CloneableSphereVolume { kind_tag: src.kind_tag, copied_short: src.copied_short, sphere: src.sphere }
}

/// ストリームから球ボリュームを読む (G063-107)。3 要素の読みと 3 実数の読みはシーム。
pub fn read_sphere_volume_from_stream(
    mut load_point: impl FnMut() -> Vec3,
    mut read_float: impl FnMut() -> f32,
) -> SphereBoundingVolume {
    let a = load_point();
    let _b = load_point();
    let _c = load_point();
    let _f1 = read_float();
    let _f2 = read_float();
    let f3 = read_float();
    // 生成は 1 番目に読んだ点と 3 番目の実数で行う (トレース通り)。
    SphereBoundingVolume { kind: 0, sphere: SphereBound { center: a, radius: f3 } }
}

/// 書式付きデバッグ文字列の追加 (G063-108)。書式化と出力バッファ拡張はシーム、
/// 追加順序 (本文→子要素→速度表示) はトレース通り。
pub fn append_sphere_debug_text(
    original: &str, rate: f32,
    mut format_line: impl FnMut(&str) -> String,
    mut child_line: impl FnMut() -> String,
    mut push_line: impl FnMut(String),
) {
    push_line(format_line(original));
    push_line(child_line());
    let scaled = (rate * 1.0) as i32;
    push_line(format_line(&format!("{scaled}")));
}
