//! 物理ステージング領域その 2 の下書き（球の構築、OBB 検証、
//! 変換合成、1 自由度角度制限の情報構築、円錐制限の情報構築）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 変換のモデル（回転の 3 列＋平行移動）。
#[derive(Debug, Clone, Copy, Default)]
pub struct Transform {
    /// 回転列。
    pub cols: [Vec4; 3],
    /// 平行移動。
    pub translation: Vec4,
}

impl Transform {
    /// 列を取り出す（0..2 は回転列、3 は平行移動）。
    pub fn column(&self, i: usize) -> Vec4 {
        if i < 3 {
            self.cols[i]
        } else {
            self.translation
        }
    }
}

/// ベクトルの減算。
pub fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
/// ベクトルの加算。
pub fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
/// スカラ倍。
pub fn mul4(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}
/// 3 成分の二乗長。
pub fn len_sq3(a: Vec4) -> f32 {
    a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
}
/// 3 成分の長さ。
pub fn len3(a: Vec4) -> f32 {
    len_sq3(a).sqrt()
}
/// 3 成分の内積。
pub fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// 外積。
pub fn cross3(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}
/// 回転でベクトルを回す（列の線形結合）。
pub fn rotate(rot: &[Vec4; 3], v: Vec4) -> Vec4 {
    let mut out = [0.0f32; 4];
    for i in 0..3 {
        out[i] = rot[0][i] * v[0] + rot[1][i] * v[1] + rot[2][i] * v[2];
    }
    out[3] = v[3];
    out
}

/// 球（中心＋半径）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    /// 中心。
    pub center: Vec4,
    /// 半径。
    pub radius: f32,
}

/// 2 点から球を作る。
///
/// 中心は中点、半径は半分の長さ＋追加半径。
pub fn sphere_from_segment(p0: Vec4, p1: Vec4, extra_radius: f32) -> Sphere {
    let diff = sub4(p1, p0);
    let half = mul4(diff, 0.5);
    let center = add4(p0, half);
    Sphere {
        center,
        radius: len3(half) + extra_radius,
    }
}

/// 子形状の球列を変換して書き出す。
///
/// 子形状シームから球列と個数を取り、変換シームで一括変換する。
pub fn transform_child_spheres<Child, Xform>(
    child: Child,
    transform: &Transform,
    xform: Xform,
) -> Vec<Vec4>
where
    Child: Fn() -> Vec<Vec4>,
    Xform: Fn(&Transform, &[Vec4], &mut [Vec4]),
{
    let input = child();
    let mut out = vec![[0.0f32; 4]; input.len()];
    xform(transform, &input, &mut out);
    out
}

/// 変換同士を合成する。
///
/// B の 4 列（回転列＋平行移動）を A の回転で回し、平行移動へ A の
/// 平行移動を加える。
pub fn compose_transforms(a: &Transform, b: &Transform, out: &mut Transform) {
    for i in 0..4 {
        let col = b.column(i);
        let rotated = rotate(&a.cols, col);
        if i < 3 {
            out.cols[i] = rotated;
        } else {
            out.translation = rotated;
        }
    }
    out.translation = add4(out.translation, a.translation);
}

/// 近い値かどうかの判定（OBB 検証の補助）。
fn approx_eq(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() < tol
}

/// 点群から OBB を検証・構築する（部分着地）。
///
/// 境界球シームで球を求め、球面上（許容差内）の点がちょうど 8 個
/// なければ失敗。8 点から最も直交に近い 3 軸を選び（内積が
/// 1e-5 を超えたら失敗）、正規化した軸で回転を作って直交化シーム
/// を通し、全点を回して軸平行な範囲を求める。各点が範囲の面の
/// どれかに乗っていることを確認し、半分の大きさと中心から変換を
/// 組む。軸長チェックシームが全て通れば半分の大きさを出力回転で
/// 回して絶対値を取り、回転を単位にする。最後に全点が
/// 半分の大きさ ×1.001 内にあることを確認する。
#[allow(clippy::too_many_arguments)]
pub fn verify_obb<BoundingSphere, Orthonormalize, AxisCheck>(
    points: &[Vec4],
    half_extents: &mut Vec4,
    out: &mut Transform,
    tolerance: f32,
    bounding_sphere: BoundingSphere,
    orthonormalize: Orthonormalize,
    axis_check: AxisCheck,
) -> bool
where
    BoundingSphere: Fn(&[Vec4]) -> Vec4,
    Orthonormalize: Fn(&mut [Vec4; 3], f32),
    AxisCheck: Fn(Vec4, f32) -> bool,
{
    let sphere = bounding_sphere(points);
    let mut on_sphere: Vec<Vec4> = Vec::new();
    for p in points {
        let dx = p[0] - sphere[0];
        let dy = p[1] - sphere[1];
        let dz = p[2] - sphere[2];
        let mut len = (dx * dx + dy * dy + dz * dz).sqrt();
        len -= sphere[3];
        len = len.abs();
        if len < tolerance {
            on_sphere.push(*p);
        }
    }
    if on_sphere.len() != 8 {
        return false;
    }
    let mut buf: Vec<Vec4> = on_sphere[..8].to_vec();
    let mut e1 = sub4(buf[0], buf[1]);
    let mut e2 = sub4(buf[0], buf[2]);
    let mut k = 3usize;
    loop {
        let t = sub4(buf[0], buf[k]);
        let lt = len_sq3(t);
        let l1 = len_sq3(e1);
        if lt < l1 {
            let l2 = len_sq3(e2);
            if l1 < l2 {
                e2 = e1;
            }
            e1 = t;
        } else {
            let l2 = len_sq3(e2);
            if lt < l2 {
                e2 = t;
            }
        }
        k += 1;
        if k >= 8 {
            break;
        }
    }
    if dot3(e1, e2) > 1e-5 {
        return false;
    }
    let mut e3 = cross3(e1, e2);
    let n1 = len3(e1);
    if n1 != 0.0 {
        e1 = mul4(e1, 1.0 / n1);
    }
    let n2 = len3(e2);
    if n2 != 0.0 {
        e2 = mul4(e2, 1.0 / n2);
    }
    let n3 = len3(e3);
    if n3 != 0.0 {
        e3 = mul4(e3, 1.0 / n3);
    }
    let mut rot = [e1, e2, e3];
    orthonormalize(&mut rot, 0.01);
    for p in buf.iter_mut() {
        *p = rotate(&rot, *p);
    }
    let mut min = [buf[0][0], buf[0][1], buf[0][2]];
    let mut max = [buf[0][0], buf[0][1], buf[0][2]];
    for p in buf.iter().skip(1) {
        for axis in 0..3 {
            if min[axis] > p[axis] {
                min[axis] = p[axis];
            } else if max[axis] < p[axis] {
                max[axis] = p[axis];
            }
        }
    }
    for p in buf.iter() {
        let on_x = approx_eq(p[0], min[0], 0.001) || approx_eq(p[0], max[0], 0.001);
        let on_y = approx_eq(p[1], min[1], 0.001) || approx_eq(p[1], max[1], 0.001);
        let on_z = approx_eq(p[2], min[2], 0.001) || approx_eq(p[2], max[2], 0.001);
        if !on_x || !on_y || !on_z {
            return false;
        }
    }
    half_extents[0] = max[0] - min[0];
    half_extents[1] = max[1] - min[1];
    half_extents[2] = max[2] - min[2];
    *half_extents = mul4(*half_extents, 0.5);
    let mut center = [
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
        0.0,
    ];
    center = mul4(center, -1.0);
    let mut t = Transform {
        cols: rot,
        translation: center,
    };
    *out = t;
    if axis_check(rot[0], tolerance) && axis_check(rot[1], tolerance) && axis_check(rot[2], tolerance)
    {
        *half_extents = rotate(&out.cols, *half_extents);
        half_extents[3] = 0.0;
        for c in half_extents.iter_mut() {
            *c = c.abs();
        }
        t = *out;
        t.cols = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        *out = t;
    }
    t = *out;
    for p in points {
        let tp = add4(rotate(&t.cols, *p), t.translation);
        for axis in 0..3 {
            if tp[axis].abs() > half_extents[axis] * 1.001 {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_from_segment_values() {
        let s = sphere_from_segment([0.0, 0.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0], 0.5);
        assert_eq!(s.center, [2.0, 0.0, 0.0, 0.0]);
        assert_eq!(s.radius, 2.5);
    }

    #[test]
    fn compose_translations() {
        let a = Transform {
            cols: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            translation: [10.0, 0.0, 0.0, 0.0],
        };
        let b = Transform {
            cols: a.cols,
            translation: [0.0, 5.0, 0.0, 0.0],
        };
        let mut out = Transform::default();
        compose_transforms(&a, &b, &mut out);
        assert_eq!(out.translation, [10.0, 5.0, 0.0, 0.0]);
    }
}
