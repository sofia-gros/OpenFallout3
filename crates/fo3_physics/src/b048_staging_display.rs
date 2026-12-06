//! 検証用ステージング領域の表示構築・制約描画・連鎖ソルバ部品の下書き
//! （対象クレート: fo3_physics）。
//!
//! 形状から表示オブジェクトを作る分岐、複数レイ形状の AABB、再配向アクション、
//! 制約チェーンの目標速度計算、単純制約情報の初期化などを再現する。
//! 描画先は記録型シンクで表し、呼び出し順と色・タグをそのまま残す。

/// 4 成分ベクトル。
pub type V4 = [f32; 4];
/// 3x3 行列（列ベクトル 3 本）。
pub type M3 = [V4; 3];

fn add(a: V4, b: V4) -> V4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn sub(a: V4, b: V4) -> V4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn mul_s(a: V4, s: f32) -> V4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}
fn dot3(a: V4, b: V4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: V4, b: V4) -> V4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}
fn normalize3(v: V4) -> V4 {
    let l = dot3(v, v).sqrt();
    if l == 0.0 {
        return v;
    }
    [v[0] / l, v[1] / l, v[2] / l, v[3]]
}

/// 複数レイ形状の AABB: 全レイの始点・終点を変換シームで世界へ移し、
/// 成分ごとの最小・最大を取る。初期値は ±3.40282e38。
pub fn multi_ray_aabb(rays: &[(V4, V4)], transform_point: &dyn Fn(V4) -> V4) -> (V4, V4) {
    let mut abs_min = [3.40282e38; 4];
    let mut abs_max = [-3.40282e38; 4];
    for (start, end) in rays {
        let ws = transform_point(*start);
        let we = transform_point(*end);
        for v in [we, ws] {
            for i in 0..4 {
                if v[i] < abs_min[i] {
                    abs_min[i] = v[i];
                }
            }
            for i in 0..4 {
                if v[i] > abs_max[i] {
                    abs_max[i] = v[i];
                }
            }
        }
    }
    (abs_min, abs_max)
}

/// 再配向アクションの角インパルス計算: 上方向を回転軸へ射影し、なす角に
/// 符号を付け、減衰項を引いたインパルスを返す。
pub fn reorient_impulse(
    rotation: M3,
    up_axis: V4,
    rotation_axis_local: V4,
    angular_velocity: V4,
    damping: f32,
    strength: f32,
    inv_delta_time: f32,
    rotate_dir: &dyn Fn(M3, V4) -> V4,
) -> V4 {
    let body_up = rotate_dir(rotation, up_axis);
    let body_rot_axis = rotate_dir(rotation, rotation_axis_local);
    let mut projected = up_axis;
    let distance = dot3(projected, body_rot_axis);
    projected = add(projected, mul_s(body_rot_axis, -distance));
    projected = normalize3(projected);
    let mut angle = dot3(body_up, projected).clamp(-1.0, 1.0).acos();
    let calculated = cross3(body_up, projected);
    let major = |v: V4| -> usize {
        let mut best = 0;
        for i in 1..3 {
            if v[i].abs() > v[best].abs() {
                best = i;
            }
        }
        best
    };
    let cra = calculated[major(calculated)];
    let ra = body_rot_axis[major(body_rot_axis)];
    if (cra < 0.0) != (ra < 0.0) {
        angle = -angle;
    }
    let av = mul_s(angular_velocity, damping * inv_delta_time);
    let impulse = mul_s(body_rot_axis, strength * angle * inv_delta_time);
    sub(impulse, av)
}

/// AABB 合成コンストラクタの中核: キーが空でなければ各キーの AABB を
/// 成分ごとの min/max で合成し、構築シームへ渡す。
pub fn union_aabbs(key_count: usize, aabb_of: &dyn Fn(usize) -> (V4, V4)) -> Option<(V4, V4)> {
    if key_count == 0 {
        return None;
    }
    let (mut mn, mut mx) = aabb_of(0);
    for i in 1..key_count {
        let (bmn, bmx) = aabb_of(i);
        for c in 0..4 {
            if bmn[c] < mn[c] {
                mn[c] = bmn[c];
            }
            if bmx[c] > mx[c] {
                mx[c] = bmx[c];
            }
        }
    }
    Some((mn, mx))
}

/// 連鎖ソルバの目標速度: 各制約について線形 3 成分と角度 3 成分を
/// 目標速度シームで求め、w 成分を 0 にする。
pub fn chain_target_velocities(
    num_constraints: usize,
    calc: &dyn Fn(usize, bool, usize) -> f32,
) -> Vec<(V4, V4)> {
    let mut out = Vec::with_capacity(num_constraints);
    for gi in 0..num_constraints {
        let mut lin = [0.0; 4];
        let mut ang = [0.0; 4];
        for i in 0..3 {
            lin[i] = calc(gi, false, i);
            ang[i] = calc(gi, true, i);
        }
        lin[3] = 0.0;
        ang[3] = 0.0;
        out.push((lin, ang));
    }
    out
}

/// 単純制約情報の初期化: 逆質量行列へ両体の逆質量和を対角に置き、
/// 方向列から基底を作り、各体についてジャコビアン転置と逆慣性積を加算する。
/// 対称行列の反転はシームへ委ね、質量要素と行列式要素を epsilon 付きで求める。
pub fn simple_constraint_info(
    inv_mass: [f32; 2],
    mass_rel_pos: [V4; 2],
    inv_inertia: [M3; 2],
    directions: M3,
    invert_symmetric: &dyn Fn([[f32; 3]; 3]) -> [[f32; 3]; 3],
) -> SimpleConstraintOut {
    let d = inv_mass[0] + inv_mass[1];
    let mut inv_mass_matrix = [[0.0f32; 3]; 3];
    inv_mass_matrix[0][0] = d;
    inv_mass_matrix[1][1] = d;
    inv_mass_matrix[2][2] = d;
    let base = directions;
    let mut body_mass = [0.0f32; 2];
    for side in 0..2 {
        let rel = mass_rel_pos[side];
        let jac_t_cols = [
            cross3(rel, directions[0]),
            cross3(rel, directions[1]),
            cross3(rel, directions[2]),
        ];
        // invIjac = invInertia * jacT（列ごと）、invM = jacT^T * invIjac 相当を加算する。
        let mut inv_m = [[0.0f32; 3]; 3];
        for c in 0..3 {
            let col = jac_t_cols[c];
            let scaled = [
                inv_inertia[side][0][0] * col[0] + inv_inertia[side][1][0] * col[1] + inv_inertia[side][2][0] * col[2],
                inv_inertia[side][0][1] * col[0] + inv_inertia[side][1][1] * col[1] + inv_inertia[side][2][1] * col[2],
                inv_inertia[side][0][2] * col[0] + inv_inertia[side][1][2] * col[1] + inv_inertia[side][2][2] * col[2],
            ];
            for r in 0..3 {
                inv_m[r][c] = jac_t_cols[r][0] * scaled[0] + jac_t_cols[r][1] * scaled[1] + jac_t_cols[r][2] * scaled[2];
            }
        }
        for r in 0..3 {
            for c in 0..3 {
                inv_mass_matrix[r][c] += inv_m[r][c];
            }
        }
        body_mass[side] = 1.0 / (inv_mass[side] + 1.192_092_9e-7);
    }
    let mass_matrix = invert_symmetric(inv_mass_matrix);
    let mass00 = 1.0 / (inv_mass_matrix[0][0] + 1.192_092_9e-7);
    let det12 = inv_mass_matrix[1][1] * inv_mass_matrix[2][2] - inv_mass_matrix[1][2] * inv_mass_matrix[2][1];
    let inv_det12 = 1.0 / (det12 + 1.192_092_9e-7);
    SimpleConstraintOut {
        inv_mass_matrix,
        mass_matrix,
        base,
        body_mass,
        mass00,
        inv_det12,
    }
}

/// 単純制約情報の出力。
pub struct SimpleConstraintOut {
    /// 逆質量行列。
    pub inv_mass_matrix: [[f32; 3]; 3],
    /// 反転した質量行列。
    pub mass_matrix: [[f32; 3]; 3],
    /// 方向基底。
    pub base: M3,
    /// 各体の質量。
    pub body_mass: [f32; 2],
    /// 質量 (0,0) 要素。
    pub mass00: f32,
    /// 1,2 部分行列式の逆数。
    pub inv_det12: f32,
}

/// 相対速度の回転差分: 両体の速度を各フレーム回転で移し、位置差を
/// 第 3 回転の逆向きで移したものと成分ごとに加える。
pub fn rotated_velocity_difference(
    rot_a: M3,
    vel_a: V4,
    rot_b: M3,
    vel_b: V4,
    pos_a: V4,
    pos_b: V4,
    rot_c: M3,
    rotate: &dyn Fn(M3, V4) -> V4,
    rotate_inverse: &dyn Fn(M3, V4) -> V4,
) -> V4 {
    let va = rotate(rot_a, vel_a);
    let vb = rotate(rot_b, vel_b);
    let d = sub(pos_a, pos_b);
    let va = sub(va, vb);
    let d = rotate_inverse(rot_c, d);
    [va[0] + d[0], d[1] + va[1], d[2] + va[2], va[3] + d[3]]
}

/// 重心座標による補間（部分）: 最大 10 回、重心座標が全て非負になるまで
/// 次ノードシームで進み、最後のノードの属性を重み付き合成する。
/// 述語・次ノードは名前つきシーム。
pub fn barycentric_walk(
    start_node: usize,
    bary_of: &dyn Fn(usize) -> [f32; 3],
    next_node: &dyn Fn(usize) -> usize,
    attrs_of: &dyn Fn(usize) -> ([V4; 3], V4, V4),
) -> (V4, V4, V4) {
    let mut node = start_node;
    let mut bary = [0.0; 3];
    for _ in 0..10 {
        bary = bary_of(node);
        if !(bary[0] < 0.0) && !(bary[1] < 0.0) && !(bary[2] < 0.0) {
            break;
        }
        node = next_node(node);
    }
    let (attrs, neg_a, _neg_b) = attrs_of(node);
    let mut tmp = mul_s(attrs[0], bary[0]);
    for i in 0..4 {
        tmp[i] += attrs[1][i] * bary[1] + attrs[2][i] * bary[2];
    }
    (tmp, [-neg_a[0], -neg_a[1], -neg_a[2], -neg_a[3]], neg_a)
}

/// 描画操作の記録。
#[derive(Debug, PartialEq)]
pub enum DrawOp {
    /// 線分（始点, 終点, 色, タグ）。
    Line(V4, V4, u32, i32),
    /// 円弧（半径, 最小, 最大, 分割数, タグ）。
    Arc(f32, f32, f32, i32, i32),
    /// 幾何まとめ描画（タグ）。
    Geometry(i32),
}

/// ヒンジ制約の描画（中核）: ピボット間を赤、軸方向を青系、両端方向を黄で引く。
/// 色パックは引数で受ける（パック方式は統合先に合わせる）。
pub fn hinge_draw_ops(
    pivot_a: V4,
    pivot_b: V4,
    axis_a: V4,
    axis_b: V4,
    normal: V4,
    length: f32,
    minimum: f32,
    maximum: f32,
    tag: i32,
    blue_packed: u32,
) -> Vec<DrawOp> {
    let mut ops = vec![DrawOp::Line(pivot_a, pivot_b, 0xffff_0000, tag)];
    let positive = add(mul_s(axis_a, length * 0.5), pivot_b);
    let negative = add(mul_s(axis_a, length * -0.5), pivot_b);
    ops.push(DrawOp::Line(negative, positive, blue_packed, tag));
    ops.push(DrawOp::Arc(1.5, minimum, maximum, 24, tag));
    ops.push(DrawOp::Geometry(tag));
    let to = add(pivot_b, mul_s(axis_b, length * 0.5));
    ops.push(DrawOp::Line(pivot_b, to, 0xffff_ff00, tag));
    let n = normalize3(normal);
    let to2 = add(pivot_a, mul_s(n, length * 0.5));
    ops.push(DrawOp::Line(pivot_a, to2, 0xffff_ff00, tag));
    ops
}

/// 角度制限付き制約の描画（中核）: ピボット間を赤、軸線を青系、
/// 制限が有効で角度幅が 100000000376832.0 未満なら円弧を描き、
/// 垂直方向と第 2 ピボット方向を黄で引く。
#[allow(clippy::too_many_arguments)]
pub fn angular_limit_draw_ops(
    pivot_a: V4,
    pivot_b: V4,
    axis: V4,
    perp: V4,
    dir_b: V4,
    scale: f32,
    limits_enabled: bool,
    min_angle: f32,
    max_angle: f32,
    id: i32,
    blue_packed: u32,
) -> Vec<DrawOp> {
    let mut ops = vec![DrawOp::Line(pivot_b, pivot_a, 0xffff_0000, id)];
    let end = add(mul_s(axis, scale * 0.5), pivot_a);
    let start = add(mul_s(axis, scale * -0.5), pivot_a);
    ops.push(DrawOp::Line(start, end, blue_packed, id));
    if limits_enabled && max_angle - min_angle < 100_000_000_376_832.0 {
        ops.push(DrawOp::Arc(1.5, min_angle, max_angle, 0x18, id));
        ops.push(DrawOp::Geometry(id));
    }
    let end2 = add(pivot_a, mul_s(perp, scale * 0.5));
    ops.push(DrawOp::Line(pivot_a, end2, 0xffff_ff00, id));
    let dir = normalize3(dir_b);
    let end3 = add(pivot_b, mul_s(dir, scale * 0.5));
    ops.push(DrawOp::Line(pivot_b, end3, 0xffff_ff00, id));
    ops
}

/// 駆動チェーン行列の構築順序（部分）: 行ごとに対角→次の非対角（最終行は零）を
/// 計算し、その後行ごとに LU 分解シームを呼ぶ。計算本体は名前つきシーム。
pub fn powered_chain_matrix_order(num_constraints: i32) -> Vec<String> {
    let mut order = Vec::new();
    for row in 0..num_constraints {
        order.push(format!("diag:{row}"));
        if row < num_constraints - 1 {
            order.push(format!("next-offdiag:{row}"));
        } else {
            order.push(format!("zero-next-offdiag:{row}"));
        }
    }
    for row in 0..num_constraints {
        let is_not_last = num_constraints - 1 - row != 0;
        order.push(format!("lu:{row}:{is_not_last}"));
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_ray_bounds() {
        let rays = [([0.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0, 0.0]), ([-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 5.0, 0.0])];
        let (mn, mx) = multi_ray_aabb(&rays, &|v| v);
        assert_eq!(mn[0], -1.0);
        assert_eq!(mx[2], 5.0);
    }

    #[test]
    fn union_empty_is_none() {
        assert!(union_aabbs(0, &|_| ([0.0; 4], [0.0; 4])).is_none());
        let u = union_aabbs(2, &|i| if i == 0 { ([0.0; 4], [1.0; 4]) } else { ([-1.0; 4], [0.5; 4]) }).unwrap();
        assert_eq!(u.0[0], -1.0);
        assert_eq!(u.1[0], 1.0);
    }

    #[test]
    fn chain_velocities_zero_w() {
        let v = chain_target_velocities(2, &|gi, ang, i| (gi * 10 + i + ang as usize) as f32);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0[3], 0.0);
        assert_eq!(v[1].1[2], 13.0);
    }

    #[test]
    fn hinge_ops_order() {
        let ops = hinge_draw_ops([0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0], 2.0, -1.0, 1.0, 7, 123);
        assert_eq!(ops.len(), 6);
        assert!(matches!(ops[0], DrawOp::Line(_, _, 0xffff_0000, 7)));
    }

    #[test]
    fn powered_chain_order() {
        let o = powered_chain_matrix_order(2);
        assert_eq!(o, vec!["diag:0", "next-offdiag:0", "diag:1", "zero-next-offdiag:1", "lu:0:true", "lu:1:false"]);
    }
}
