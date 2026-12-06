//! B038 下書き: Havok 系ソルバー／形状の計算トレース移植。
//!
//! カプセルの AABB、表面拘束の摩擦解決（1 面／2 面）、三角形の溶接判定の
//! 中核、モーション積分の中核を扱う。回転行列・溶接ユーティリティ・
//! 積分サブステップは名前つきシームとして明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 成分ごとの加算。
pub fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
/// 成分ごとの減算。
pub fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
/// スカラー倍。
pub fn mul4(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}
/// 3 成分内積。
pub fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// 3 成分外積。
pub fn cross(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}
/// 3 成分二乗長。
pub fn length_squared3(a: Vec4) -> f32 {
    dot3(a, a)
}
/// a - s*b（3 成分主体、全成分に適用）。
pub fn sub_mul4(a: Vec4, s: f32, b: Vec4) -> Vec4 {
    [a[0] - s * b[0], a[1] - s * b[1], a[2] - s * b[2], a[3] - s * b[3]]
}
/// a + s*b。
pub fn add_mul4(a: Vec4, b: Vec4, s: f32) -> Vec4 {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s, a[3] + b[3] * s]
}

/// カプセルの AABB: 2 端点を変換シームで移し、最小／最大を
/// (許容差＋半径) で膨らませる。
pub fn capsule_aabb(
    vertices: [Vec4; 2],
    transform_points: &dyn Fn([Vec4; 2]) -> [Vec4; 2],
    radius: f32,
    tolerance: f32,
) -> (Vec4, Vec4) {
    let tol = tolerance + radius;
    let obj = transform_points(vertices);
    let mut min = [
        obj[0][0].min(obj[1][0]),
        obj[0][1].min(obj[1][1]),
        obj[0][2].min(obj[1][2]),
        obj[0][3].min(obj[1][3]),
    ];
    let mut max = [
        obj[0][0].max(obj[1][0]),
        obj[0][1].max(obj[1][1]),
        obj[0][2].max(obj[1][2]),
        obj[0][3].max(obj[1][3]),
    ];
    for k in 0..4 {
        min[k] -= tol;
        max[k] += tol;
    }
    (min, max)
}

/// 表面拘束情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceConstraint {
    /// 静止摩擦。
    pub static_friction: f32,
    /// 動摩擦。
    pub dynamic_friction: f32,
    /// 平面（法線＋定数）。
    pub plane: Vec4,
    /// 表面速度。
    pub velocity: Vec4,
    /// 上向き追加静止摩擦。
    pub extra_up_static: f32,
    /// 下向き追加静止摩擦。
    pub extra_down_static: f32,
    /// 優先度。
    pub priority: i32,
}

/// 摩擦解決の入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverInput {
    /// 上向きベクトル。
    pub up: Vec4,
    /// 最大表面速度。
    pub max_surface_velocity: Vec4,
}

/// 1 面の摩擦解決。相対速度を平面へ射影し、静止摩擦で止まる場合は
/// 表面速度をそのまま返し、動摩擦で減衰させてから表面速度へ戻す。
pub fn solve_surface_friction(info: &SolverInput, sci: &SurfaceConstraint, velocity_in: Vec4) -> Vec4 {
    let static_friction = sci.static_friction;
    let dynamic_friction = sci.dynamic_friction;
    let plane = sci.plane;
    let mut relative = sub4(velocity_in, sci.velocity);
    let plane_vel = dot3(relative, plane);
    let orig_len2 = length_squared3(relative);
    relative = sub_mul4(relative, plane_vel, plane);
    let vp2 = plane_vel * plane_vel;
    let extra = if dot3(relative, info.up) > 0.0 {
        sci.extra_up_static
    } else {
        sci.extra_down_static
    };
    if extra > 0.0 {
        let mut horizontal = cross(info.up, plane);
        let hor_len2 = length_squared3(horizontal);
        let mut hor_vel = 0.0f32;
        if hor_len2 > 1.192092896e-07 {
            horizontal = mul4(horizontal, 1.0 / hor_len2.sqrt());
            hor_vel = dot3(horizontal, relative);
            let sf2 = static_friction * static_friction;
            if sf2 * vp2 >= hor_vel * hor_vel {
                relative = sub_mul4(relative, hor_vel, horizontal);
                hor_vel = 0.0;
            }
        }
        let f2 = (extra + static_friction) * (extra + static_friction);
        let rest2 = orig_len2 - hor_vel * hor_vel - vp2;
        if f2 * vp2 >= rest2 {
            if hor_vel == 0.0 {
                return sci.velocity;
            }
            relative = mul4(horizontal, hor_vel);
        }
    } else {
        let sf2 = static_friction * static_friction;
        if (sf2 + 1.0) * vp2 >= orig_len2 {
            return sci.velocity;
        }
    }
    if dynamic_friction < 1.0 {
        let vel_out2 = length_squared3(relative);
        if vel_out2 >= 1.192092896e-07 && orig_len2 * 0.001 < vel_out2 {
            let ratio = orig_len2 / vel_out2;
            let root = ratio.sqrt();
            let f = dynamic_friction + (1.0 - dynamic_friction) * root;
            relative = mul4(relative, f);
            let p = dot3(plane, relative);
            relative = sub_mul4(relative, p, plane);
        }
    }
    add4(sci.velocity, relative)
}

/// 2 面の摩擦解決。軸が退化していれば逐次 1 面解決へフォールバック
/// （優先度の高い面を後に適用）し、失敗ステータスを記録する。
/// 通常経路は軸速度を組み立て、静止摩擦判定と動摩擦減衰を行う。
pub fn solve_surface_friction_2d(
    info: &SolverInput,
    sci0: &SurfaceConstraint,
    sci1: &SurfaceConstraint,
    velocity_in: Vec4,
    status: &mut [i32; 2],
) -> Vec4 {
    let mut axis = cross(sci0.plane, sci1.plane);
    let axis_len2 = length_squared3(axis);
    if axis_len2 <= 1.192092896e-07 {
        status[0] = 1; // 2D 失敗
        status[1] = 1;
        if sci0.priority > sci1.priority {
            let tmp = solve_surface_friction(info, sci1, velocity_in);
            return solve_surface_friction(info, sci0, tmp);
        }
        let tmp = solve_surface_friction(info, sci0, velocity_in);
        return solve_surface_friction(info, sci1, tmp);
    }
    let inv_axis_len = 1.0 / axis_len2.sqrt();
    axis = mul4(axis, inv_axis_len);
    // 基底行列の列: r0 = axis（再計算した交差軸）、r1 = plane1 × axis、r2 = axis × plane0。
    let r0 = cross(sci0.plane, sci1.plane);
    let r1 = cross(sci1.plane, axis);
    let r2 = cross(axis, sci0.plane);
    let s_vel = add4(sci0.velocity, sci1.velocity);
    let t = [
        0.5 * dot3(axis, s_vel),
        dot3(sci0.plane, sci0.velocity),
        dot3(sci1.plane, sci1.velocity),
    ];
    let mut axis_vel = [
        r0[0] * t[0] + r1[0] * t[1] + r2[0] * t[2],
        r0[1] * t[0] + r1[1] * t[1] + r2[1] * t[2],
        r0[2] * t[0] + r1[2] * t[1] + r2[2] * t[2],
        0.0,
    ];
    axis_vel = mul4(axis_vel, inv_axis_len);
    // 最大表面速度を超えたら逐次経路へ。
    let exceeds = (0..3).any(|k| axis_vel[k].abs() > info.max_surface_velocity[k]);
    if exceeds {
        status[0] = 1;
        status[1] = 1;
        if sci0.priority > sci1.priority {
            let tmp = solve_surface_friction(info, sci1, velocity_in);
            return solve_surface_friction(info, sci0, tmp);
        }
        let tmp = solve_surface_friction(info, sci0, velocity_in);
        return solve_surface_friction(info, sci1, tmp);
    }
    let ground_velocity = axis_vel;
    let relative = sub4(velocity_in, ground_velocity);
    let vel2 = length_squared3(relative);
    let axis_vert = dot3(info.up, axis);
    let mut axis_proj_velocity = dot3(relative, axis);
    let mut static_friction = sci0.static_friction + sci1.static_friction;
    if axis_vert * axis_proj_velocity > 0.0 {
        static_friction += (sci0.extra_up_static + sci1.extra_up_static) * axis_vert;
    } else {
        static_friction += (sci0.extra_down_static + sci1.extra_down_static) * axis_vert;
    }
    static_friction *= 0.5;
    let dynamic_friction = (sci0.dynamic_friction + sci1.dynamic_friction) * 0.5;
    let f2 = static_friction * static_friction;
    let av2 = axis_proj_velocity * axis_proj_velocity;
    if (vel2 - av2) * f2 >= av2 {
        return ground_velocity;
    }
    if dynamic_friction < 1.0 && axis_proj_velocity * axis_proj_velocity > 0.001 * vel2 {
        let mut f = vel2.sqrt() * (1.0 / axis_proj_velocity).abs();
        f = dynamic_friction + (1.0 - dynamic_friction) * f;
        axis_proj_velocity *= f;
    }
    add_mul4(ground_velocity, axis, axis_proj_velocity)
}

/// 溶接結果コード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeldResult {
    /// 接触点をそのまま受理。
    AcceptUnmodified = 0,
    /// 接触点を変更して受理。
    AcceptModified = 1,
    /// 接触点を棄却。
    Reject = 2,
}

/// 三角形溶接判定の中核: 溶接種別が無しなら即受理。特徴点の辺 ID を
/// テーブルで引き、3 点が全頂点なら受理。辺の連続性を整えた後、
/// スナップ判定シームへ委ねる（片面経路）。
pub fn triangle_weld_core(
    welding_type: i32,
    edge_table: &[i32],
    feature_points: &mut [i32],
    num_points: &mut u8,
    should_snap_one_sided: &mut dyn FnMut(i32) -> Option<bool>,
) -> WeldResult {
    if welding_type == 0 {
        return WeldResult::AcceptUnmodified;
    }
    let mut edge0 = edge_table[feature_points[0] as usize];
    if *num_points > 1 {
        let mut edge1 = edge_table[feature_points[1] as usize];
        if *num_points == 3 {
            if feature_points[0] + feature_points[1] + feature_points[2] == 3 {
                return WeldResult::AcceptUnmodified;
            }
            if edge1 == edge0 {
                edge1 = edge_table[feature_points[2] as usize];
            }
            *num_points = 2;
            feature_points[0] = edge0;
            feature_points[1] = edge1;
        }
        if edge_table[(edge0 + 1) as usize] != edge1 {
            edge0 = edge1;
        }
        let _ = edge0;
    }
    match should_snap_one_sided(welding_type) {
        Some(true) => WeldResult::AcceptModified,
        Some(false) => WeldResult::Reject,
        None => WeldResult::AcceptUnmodified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capsule_aabb_expands() {
        let (min, max) = capsule_aabb(
            [[0.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]],
            &|v| v,
            0.5,
            0.25,
        );
        assert_eq!(min[0], -0.75);
        assert_eq!(max[0], 2.75);
    }

    #[test]
    fn friction_full_stop_returns_surface_velocity() {
        let info = SolverInput { up: [0.0, 0.0, 1.0, 0.0], max_surface_velocity: [1e9; 4] };
        let sci = SurfaceConstraint {
            static_friction: 10.0,
            dynamic_friction: 0.5,
            plane: [0.0, 0.0, 1.0, 0.0],
            velocity: [1.0, 0.0, 0.0, 0.0],
            extra_up_static: 0.0,
            extra_down_static: 0.0,
            priority: 0,
        };
        // 入力速度が表面速度と一致すれば相対速度 0 で表面速度が返る。
        let out = solve_surface_friction(&info, &sci, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn weld_none_accepts() {
        let table = [0, 1, 2, 0];
        let mut pts = [0, 1, 2];
        let mut n = 3u8;
        let r = triangle_weld_core(0, &table, &mut pts, &mut n, &mut |_| None);
        assert_eq!(r, WeldResult::AcceptUnmodified);
    }

    #[test]
    fn weld_three_points_all_vertices_accepts() {
        let table = [0, 1, 2, 0];
        let mut pts = [0, 1, 2];
        let mut n = 3u8;
        let r = triangle_weld_core(1, &table, &mut pts, &mut n, &mut |_| Some(true));
        assert_eq!(r, WeldResult::AcceptUnmodified);
    }
}
