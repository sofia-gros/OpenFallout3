//! 円柱レイキャスト（009e6380）と円柱メッシュ生成（009e6e80）の純粋部。
use crate::b097_convex::RayIn;
use crate::b097_vec4::V4;

/// 線分同士の最近点シーム結果。
#[derive(Clone, Copy, Debug)]
pub struct ClosestSeg {
    pub closest: V4,
}

/// VA 009e6380: 円柱へのレイキャスト本体。最近点計算 2 種はシーム。
#[allow(clippy::too_many_arguments)]
pub fn f009e6380(
    input: &RayIn,
    hit_fraction: f32,
    vertex: &dyn Fn(usize) -> V4,
    perp1: V4,
    perp2: V4,
    radius: f32,
    cyl_radius: f32,
    closest_line_seg: &dyn Fn(V4, V4, V4) -> V4,
    closest_inf: &dyn Fn(V4, V4, V4, V4) -> (f32, f32, f32),
) -> Option<(V4, f32)> {
    let radius_axis = V4::cross3(perp2, perp1).mul_scalar(radius);
    let vertex0 = V4::add(vertex(0), radius_axis);
    let vertex1 = V4::sub(vertex(1), radius_axis);
    let total_radius = radius + cyl_radius;
    let res = closest_line_seg(input.from, vertex0, vertex1);
    let join = V4::sub(input.from, res);
    if join.len3() < total_radius {
        let axis = V4::sub(vertex1, vertex0);
        let from_bottom = V4::sub(input.from, vertex0);
        if V4::dot3(axis, from_bottom) > 0.0 {
            let from_top = V4::sub(input.from, vertex1);
            if V4::dot3(axis, from_top) < 0.0 {
                return None;
            }
        }
    }
    let da = V4::sub(input.to, input.from);
    let db = V4::sub(vertex1, vertex0);
    let (dist_sq, t, _u) = closest_inf(input.from, da, vertex0, db);
    if dist_sq > total_radius * total_radius {
        return None;
    }
    let mut axis = db;
    let axis_len_sq = axis.len_sq3();
    if axis_len_sq <= 1.192092896e-07 {
        return None;
    }
    let axis_len = axis_len_sq.sqrt();
    axis = axis.mul_scalar(1.0 / axis_len);
    let component = V4::dot3(da, axis);
    let flat_dir = V4::add(da, axis.mul_scalar(-component));
    let mut d = (total_radius * total_radius - dist_sq).sqrt();
    let ip_t;
    if flat_dir.len_sq3() != 0.0 {
        d *= 1.0 / flat_dir.len3();
        ip_t = t - d;
    } else {
        ip_t = -1.0;
    }
    if ip_t >= hit_fraction {
        return None;
    }
    let point_a_proj = V4::dot3(vertex0, axis);
    let intersect = V4::interpolate(input.from, input.to, ip_t);
    let pt_height = V4::dot3(intersect, axis) - point_a_proj;
    if ip_t >= 0.0 && pt_height > 0.0 && pt_height < axis_len {
        let proj_on_axis = V4::interpolate(vertex0, vertex1, pt_height / axis_len);
        let normal = V4::sub(intersect, proj_on_axis).normalize3();
        return Some((normal, ip_t));
    }
    let from_proj = V4::dot3(input.from, axis);
    let (axis_sign, cap_center) = if from_proj < point_a_proj {
        (-1.0f32, vertex0)
    } else if from_proj > point_a_proj + axis_len {
        (1.0f32, vertex1)
    } else {
        return None;
    };
    let to_cap = V4::sub(cap_center, input.from);
    let mut hit_fract = V4::dot3(to_cap, axis) * axis_sign * -1.0;
    if hit_fract < 0.0 {
        return None;
    }
    let div = axis_sign * -1.0 * V4::dot3(da, axis);
    if hit_fract >= div * hit_fraction {
        return None;
    }
    hit_fract /= div;
    let hit_on_plane = V4::interpolate(input.from, input.to, hit_fract);
    let diff = V4::sub(hit_on_plane, cap_center);
    if diff.len_sq3() > total_radius * total_radius {
        return None;
    }
    Some((axis.mul_scalar(axis_sign), hit_fract))
}

/// VA 009e6e80: 円柱メッシュの頂点列と三角形列を生成する純粋部。
/// 回転生成（四元数）はシーム `rot_at`（ステップ回転の累積を index で与える）。
pub struct Mesh6e80 {
    pub vertices: Vec<V4>,
    pub triangles: Vec<[i32; 3]>,
}

/// VA 009e6e80 本体。
pub fn f009e6e80(
    start: V4,
    end: V4,
    radius: f32,
    axial: i32,
    radial_count: i32,
    basis_pick: &dyn Fn(V4) -> V4,
    rot_at: &dyn Fn(i32, V4) -> V4,
) -> Mesh6e80 {
    let mut delta = V4::sub(end, start);
    let inv = 1.0 / axial as f32;
    delta = delta.mul_scalar(inv);
    let direction = delta.normalize3();
    let basis = basis_pick(direction);
    let mut radial = V4::cross3(direction, basis).normalize3().mul_scalar(radius);
    radial.w = 0.0;
    let mut vertices: Vec<V4> = Vec::new();
    vertices.push(start);
    let endpoint = V4::add(delta.mul_scalar(axial as f32), start);
    vertices.push(endpoint);
    for i in 0..radial_count {
        let offset = rot_at(i, radial);
        let mut point = V4::add(start, offset);
        for _ in 0..axial {
            vertices.push(point);
            point = V4::add(point, delta);
        }
        vertices.push(point);
    }
    let stride = axial + 1;
    let limit = (axial + 1) * radial_count + 2;
    let mut quad = [2i32, stride + 2, 3, stride + 3];
    let mut triangles: Vec<[i32; 3]> = Vec::new();
    for _ in 0..radial_count {
        for _ in 0..axial {
            triangles.push([quad[0], quad[1], quad[2]]);
            triangles.push([quad[2], quad[1], quad[3]]);
            quad[0] += 1;
            quad[1] += 1;
            quad[2] += 1;
            quad[3] += 1;
        }
        quad[0] += 1;
        quad[1] += 1;
        quad[2] += 1;
        quad[3] += 1;
        if quad[3] >= limit {
            quad[1] += 2 - limit;
            quad[3] += 2 - limit;
        }
    }
    for side in 0..2 {
        let mut current = (if side == 1 { axial } else { 0 }) + 2;
        for _ in 0..radial_count {
            let mut next = current + stride;
            if next >= limit {
                next += 2 - limit;
            }
            if side == 1 {
                triangles.push([side, current, next]);
            } else {
                triangles.push([0, next, current]);
            }
            current = next;
        }
    }
    Mesh6e80 { vertices, triangles }
}

/// VA 009e6e80 の基底選択: |成分| > 0.5 の軸に対応する基底シーム値を選ぶ。
pub fn f009e6e80_basis(direction: V4, bx: V4, by: V4, bz: V4) -> V4 {
    if direction.x.abs() > 0.5 {
        bx
    } else if direction.y.abs() > 0.5 {
        by
    } else if direction.z.abs() > 0.5 {
        bz
    } else {
        V4::default()
    }
}
