//! 行列・球・角度まわりの下書き群。
use crate::b124_block46::geom::Point3;

/// 3x3 行列（行優先）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3Rows {
    pub rows: [[f32; 3]; 3],
}

/// 行列×ベクトル（行ごとの内積、x→y→z の順に格納）。
pub fn mat_apply(m: &Mat3Rows, v: &Point3) -> Point3 {
    Point3 {
        x: m.rows[0][0] * v.x + m.rows[0][1] * v.y + m.rows[0][2] * v.z,
        y: m.rows[1][0] * v.x + m.rows[1][1] * v.y + m.rows[1][2] * v.z,
        z: m.rows[2][0] * v.x + m.rows[2][1] * v.y + m.rows[2][2] * v.z,
    }
}

/// ベクトル×行列（列との内積＝転置適用）。
pub fn vec_apply_transposed(v: &Point3, m: &Mat3Rows) -> Point3 {
    Point3 {
        x: m.rows[0][0] * v.x + m.rows[1][0] * v.y + m.rows[2][0] * v.z,
        y: m.rows[0][1] * v.x + m.rows[1][1] * v.y + m.rows[2][1] * v.z,
        z: m.rows[0][2] * v.x + m.rows[1][2] * v.y + m.rows[2][2] * v.z,
    }
}

/// 随伴行列を d へ書き、行列式がしきい値以下なら false。
/// det は元の第 0 行と d の第 0 列の内積で求める（トレース通り）。
pub fn mat_invert_into(m: &Mat3Rows, d: &mut Mat3Rows) -> bool {
    let a = &m.rows;
    d.rows[0][0] = a[2][2] * a[1][1] - a[2][1] * a[1][2];
    d.rows[0][1] = a[2][1] * a[0][2] - a[0][1] * a[2][2];
    d.rows[0][2] = a[0][1] * a[1][2] - a[0][2] * a[1][1];
    d.rows[1][0] = a[2][0] * a[1][2] - a[1][0] * a[2][2];
    d.rows[1][1] = a[0][0] * a[2][2] - a[2][0] * a[0][2];
    d.rows[1][2] = a[1][0] * a[0][2] - a[1][2] * a[0][0];
    d.rows[2][0] = a[1][0] * a[2][1] - a[2][0] * a[1][1];
    d.rows[2][1] = a[0][1] * a[2][0] - a[2][1] * a[0][0];
    d.rows[2][2] = a[0][0] * a[1][1] - a[1][0] * a[0][1];
    let det = a[0][0] * d.rows[0][0] + a[0][1] * d.rows[1][0] + a[0][2] * d.rows[2][0];
    if det.abs() <= 1.0e-6 {
        return false;
    }
    let inv_det = 1.0 / det;
    for row in d.rows.iter_mut() {
        let (a0, b0, c0) = (row[0], row[1], row[2]);
        row[0] = a0 * inv_det;
        row[1] = b0 * inv_det;
        row[2] = c0 * inv_det;
    }
    true
}

/// その場逆行列。失敗したら全成分を 0 にする。
pub fn invert_or_zero(m: &mut Mat3Rows) {
    let mut d = *m;
    if !mat_invert_into(m, &mut d) {
        m.rows = [[0.0; 3]; 3];
    } else {
        *m = d;
    }
}

/// 球。
#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: Point3,
    pub radius: f32,
}

/// 平面（x,y,z,d 形）。
#[derive(Clone, Copy, Debug)]
pub struct Plane4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub d: f32,
}

/// 球と平面の位置関係。dist = p·c - d とし、dist<=-r で 2、dist>=r で 1、それ以外 0。
pub fn sphere_plane_side(s: &Sphere, p: &Plane4) -> i32 {
    let mut dist = p.x * s.center.x + p.y * s.center.y + p.z * s.center.z;
    dist -= p.d;
    if dist <= -s.radius {
        return 2;
    }
    if dist >= s.radius {
        return 1;
    }
    0
}

/// 4 成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// 行列の 3 行とベクトルの内積を x,y,z に格納し、w = 0 とする。
pub fn vec4_from_mat_vec(m: &Mat3Rows, v: &Point3) -> Vec4 {
    let (px, py, pz) = (v.x, v.y, v.z);
    Vec4 {
        x: m.rows[0][0] * px + m.rows[0][1] * py + m.rows[0][2] * pz,
        y: m.rows[1][0] * px + m.rows[1][1] * py + m.rows[1][2] * pz,
        z: m.rows[2][0] * px + m.rows[2][1] * py + m.rows[2][2] * pz,
        w: 0.0,
    }
}

/// 4 成分を配列へ順に書き出す（中間変数経由、トレース通り）。
pub fn vec4_store(v: &Vec4, dst: &mut [f32; 4]) {
    let a = v.y;
    let b = v.z;
    let c = v.w;
    dst[0] = v.x;
    dst[1] = a;
    dst[2] = b;
    dst[3] = c;
}

/// ソース配列を物理換算して取り込み、w = 0。
pub fn vec4_from_src_scaled(src: &[f32; 4]) -> Vec4 {
    Vec4 {
        x: (src[0] as f64 * crate::b124_block46::geom::HAVOK_SCALE) as f32,
        y: (src[1] as f64 * crate::b124_block46::geom::HAVOK_SCALE) as f32,
        z: (src[2] as f64 * crate::b124_block46::geom::HAVOK_SCALE) as f32,
        w: 0.0,
    }
}

/// 線形補間の式。(p2-p1) * ((p5-p3)/(p4-p3)) + p1。
pub fn lerp_formula(p1: f32, p2: f32, p3: f32, p4: f32, p5: f32) -> f32 {
    (p2 - p1) * ((p5 - p3) / (p4 - p3)) + p1
}

/// 2π の剰余への丸め。負なら 2π を加えてから剰余、正で 2π 以上なら剰余のみ。
pub fn wrap_angle(value: f32) -> f32 {
    let tau: f64 = 6.2831854820251465;
    let mut value = value;
    if value < 0.0 {
        value = (value as f64 + tau) as f32;
        value = (value as f64 % tau) as f32;
        return value;
    } else if value as f64 >= tau {
        value = (value as f64 % tau) as f32;
        return value;
    }
    value
}

/// 方位角。y 成分が 0 でない場合は atan(x/y)（y<0 なら π を加える）、
/// 0 の場合は x>0 で π/2、そうでなければ 3π/2 相当のリテラル。
pub fn heading_angle(vec: &[f32; 2]) -> f32 {
    let angle: f32;
    if vec[1] != 0.0 {
        let mut a = (vec[0] / vec[1]).atan();
        if vec[1] < 0.0 {
            a += 3.1415927410125732;
        }
        angle = a;
    } else if vec[0] > 0.0 {
        angle = 1.5707964;
    } else {
        angle = 4.712389;
    }
    angle
}

/// 方位角を wrap_angle で丸めたもの。
pub fn heading_angle_wrapped(vec: &[f32; 2]) -> f32 {
    wrap_angle(heading_angle(vec))
}

/// 二乗長と半径の二乗の比較。小さければ -1、大きければ 1、等しければ 0。
pub fn radius_compare(squared_length: f32, radius: f32) -> i32 {
    let r = radius * radius;
    if squared_length < r {
        return -1;
    }
    if squared_length > r {
        return 1;
    }
    0
}

/// ステップへの丸め。value/step の小数部が 0.5 未満なら切り捨て方向、そうでなければ +1。
pub fn round_to_step(value: f32, step: f32) -> f32 {
    let value = value / step;
    let add: i32 = if value - (value as i32) as f32 >= 0.5 { 1 } else { 0 };
    // トレースは (value - (int)value < 0.5) ? 0 : 1 の形
    let add = if value - (value as i32) as f32 >= 0.5 { add } else { 0 };
    ((value as i32 + add) as f32) * step
}

/// 2 要素の固定値格納（ecx[2], ecx[1] の順に同じ定数を書く）。
pub fn store_pair_const(slots: &mut [i32; 3]) {
    slots[2] = -10000;
    slots[1] = -10000;
}
