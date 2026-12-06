//! 剛体変換・四元数まわりの基礎計算の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、原典データ領域に
//! 置かれた未解決の閾値定数は名前つきシーム（引数）として分離する。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl Vec4 {
    /// 成分を指定して作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// 3成分の内積。
    pub fn dot3(&self, o: &Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 外積（w は 0）。
    pub fn cross(&self, o: &Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
            0.0,
        )
    }
    /// 成分ごとの差。
    pub fn sub(&self, o: &Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w)
    }
    /// 3成分の長さの二乗。
    pub fn length_squared3(&self) -> f32 {
        self.dot3(self)
    }
    /// 3成分を正規化する（長さ 0 のときは原典式に従い逆数 0 で全成分 0）。
    pub fn normalize3(&mut self) {
        let ls = self.length_squared3();
        let inv = if ls != 0.0 { 1.0 / ls.sqrt() } else { 0.0 };
        self.x *= inv;
        self.y *= inv;
        self.z *= inv;
    }
    /// 添字で成分を取る（0=x,1=y,2=z,3=w）。
    pub fn get(&self, i: usize) -> f32 {
        [self.x, self.y, self.z, self.w][i]
    }
    /// 添字で成分を置く。
    pub fn set(&mut self, i: usize, v: f32) {
        match i {
            0 => self.x = v,
            1 => self.y = v,
            2 => self.z = v,
            _ => self.w = v,
        }
    }
}

/// 3x3 回転（列ベクトル3本）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotation {
    /// 列 0。
    pub col0: Vec4,
    /// 列 1。
    pub col1: Vec4,
    /// 列 2。
    pub col2: Vec4,
}

impl Rotation {
    /// 添字で列を取る。
    pub fn col(&self, i: usize) -> Vec4 {
        [self.col0, self.col1, self.col2][i]
    }
}

/// 剛体変換（回転＋平行移動）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    /// 回転。
    pub rotation: Rotation,
    /// 平行移動。
    pub translation: Vec4,
}

/// 行列の平行移動再計算：平行移動を符号反転し、転置回転を掛ける。
/// 対象ベクトルはまず正規化シームを通る。
pub fn recompute_matrix_translation(
    m: &Rotation,
    source_translation: Vec4,
    mut normalize_seam: impl FnMut(&mut Vec4),
) -> Vec4 {
    let mut v = source_translation;
    normalize_seam(&mut v);
    let n = [-v.x, -v.y, -v.z];
    Vec4::new(
        m.col0.x * n[0] + m.col1.x * n[1] + m.col2.x * n[2],
        m.col0.y * n[0] + m.col1.y * n[1] + m.col2.y * n[2],
        m.col0.z * n[0] + m.col1.z * n[1] + m.col2.z * n[2],
        0.0,
    )
}

/// 四元数の球面線形補間。閾値は原典データ領域の未解決定数のためシーム引数。
pub fn quaternion_slerp(q0: Vec4, q1: Vec4, t: f32, cos_threshold: f32) -> Vec4 {
    let mut cos_theta = q0.x * q1.x + q0.y * q1.y + q0.z * q1.z + q0.w * q1.w;
    let mut sign = 1.0f32;
    if cos_theta < 0.0 {
        cos_theta = -cos_theta;
        sign = -1.0;
    }
    let mut s = Vec4::default();
    if cos_theta < cos_threshold {
        let theta = cos_theta.clamp(-1.0, 1.0).acos();
        let i_sin = 1.0 / (1.0 - cos_theta * cos_theta).sqrt();
        let t_theta = t * theta;
        let s0 = (theta - t_theta).sin() * i_sin;
        s.x = q0.x * s0;
        s.y = s0 * q0.y;
        s.z = q0.z * s0;
        s.w = s0 * q0.w;
        let mut s1 = t_theta.sin() * i_sin;
        s1 *= sign;
        s.x += q1.x * s1;
        s.y += s1 * q1.y;
        s.z += q1.z * s1;
        s.w += s1 * q1.w;
    } else {
        let s0 = 1.0 - t;
        s.x = q0.x * s0;
        s.y = s0 * q0.y;
        s.z = q0.z * s0;
        s.w = s0 * q0.w;
        let s1 = t * sign;
        s.x += q1.x * s1;
        s.y += s1 * q1.y;
        s.z += q1.z * s1;
        s.w += s1 * q1.w;
    }
    let ls = s.x * s.x + s.y * s.y + s.z * s.z + s.w * s.w;
    let inv = if ls != 0.0 { 1.0 / ls.sqrt() } else { 0.0 };
    Vec4::new(inv * s.x, inv * s.y, inv * s.z, inv * s.w)
}

/// 平行移動同士の許容誤差判定：最初の3成分が全て許容内なら真。
/// 4成分目はマスクに含まれるが合否判定からは除外される。
pub fn translation_within_tolerance(a: Vec4, b: Vec4, eps: f32) -> bool {
    let d = [
        (a.x - b.x).abs(),
        (a.y - b.y).abs(),
        (a.z - b.z).abs(),
        (a.w - b.w).abs(),
    ];
    let mask = (if d[0] <= eps { 8u32 } else { 0 })
        | (if d[1] <= eps { 4 } else { 0 })
        | (if d[2] <= eps { 2 } else { 0 })
        | (if d[3] <= eps { 1 } else { 0 });
    (mask & 0xe) == 0xe
}

/// 変換の合成：回転は左×右、平行移動は右の平行移動を左の回転で回して左の平行移動を加える。
/// 原典は添字 3（平行移動スロット）を含む 4 本ループで同じ結果を作る。
pub fn compose_transform(left: &Transform, right: &Transform) -> Transform {
    let r = [left.rotation.col0, left.rotation.col1, left.rotation.col2];
    let inp = [
        right.rotation.col0,
        right.rotation.col1,
        right.rotation.col2,
        right.translation,
    ];
    let mut out = [Vec4::default(); 4];
    for i in (0..=3usize).rev() {
        let (x, y, z) = (inp[i].x, inp[i].y, inp[i].z);
        out[i] = Vec4::new(
            r[0].x * x + r[1].x * y + r[2].x * z,
            r[0].y * x + r[1].y * y + r[2].y * z,
            r[0].z * x + r[1].z * y + r[2].z * z,
            0.0,
        );
    }
    let mut translation = out[3];
    translation.x += left.translation.x;
    translation.y += left.translation.y;
    translation.z += left.translation.z;
    translation.w += left.translation.w;
    Transform {
        rotation: Rotation {
            col0: out[0],
            col1: out[1],
            col2: out[2],
        },
        translation,
    }
}

/// 逆変換の合成：回転は転置同士の積、平行移動は差を転置回転で回す。
pub fn compose_inverse_transform(a: &Transform, c: &Transform) -> Transform {
    // 回転: 列 i は a の転置行列に c の列 i を掛けたもの（逆回転した点群）。
    let mut cols = [Vec4::default(); 3];
    for i in 0..3 {
        let v = c.rotation.col(i);
        cols[i] = Vec4::new(
            a.rotation.col0.x * v.x + a.rotation.col0.y * v.y + a.rotation.col0.z * v.z,
            a.rotation.col1.x * v.x + a.rotation.col1.y * v.y + a.rotation.col1.z * v.z,
            a.rotation.col2.x * v.x + a.rotation.col2.y * v.y + a.rotation.col2.z * v.z,
            0.0,
        );
    }
    let h = c.translation.sub(&a.translation);
    let t = Vec4::new(
        a.rotation.col0.x * h.x + a.rotation.col1.x * h.y + a.rotation.col2.x * h.z,
        a.rotation.col0.y * h.x + a.rotation.col1.y * h.y + a.rotation.col2.y * h.z,
        a.rotation.col0.z * h.x + a.rotation.col1.z * h.y + a.rotation.col2.z * h.z,
        0.0,
    );
    Transform {
        rotation: Rotation {
            col0: cols[0],
            col1: cols[1],
            col2: cols[2],
        },
        translation: t,
    }
}

/// 位置変化の監視：許容 0.001 を超える変化があり、通知先が有効なら通知する。
/// 判定後に現在位置を新しい値で置き換える。
pub fn track_position(
    position: &mut Vec4,
    v: Vec4,
    listener_active: bool,
    mut notify: impl FnMut(),
) {
    let d = Vec4::new(
        (v.x - position.x).abs(),
        (v.y - position.y).abs(),
        (v.z - position.z).abs(),
        (v.w - position.w).abs(),
    );
    let mask = (if d.x <= 0.001 { 8 } else { 0 })
        | (if d.y <= 0.001 { 4 } else { 0 })
        | (if d.z <= 0.001 { 2 } else { 0 })
        | (if d.w <= 0.001 { 1 } else { 0 });
    if (mask & 0xe) != 0xe && listener_active {
        notify();
    }
    *position = v;
}

/// 回転行列の正規直交判定：各列の長さが 1 に近く、第3列が第1列×第2列に一致する。
pub fn rotation_is_orthonormal(r: &Rotation, eps: f32) -> bool {
    if (r.col0.dot3(&r.col0) - 1.0).abs() > eps {
        return false;
    }
    if (r.col1.dot3(&r.col1) - 1.0).abs() > eps {
        return false;
    }
    if (r.col2.dot3(&r.col2) - 1.0).abs() > eps {
        return false;
    }
    let c = r.col0.cross(&r.col1);
    (c.x - r.col2.x).abs() <= eps
        && (c.y - r.col2.y).abs() <= eps
        && (c.z - r.col2.z).abs() <= eps
        && (c.w - r.col2.w).abs() <= eps
}

/// 四元数で方向を回す要素式（回転方向計算）。
pub fn quaternion_rotate_dir(q: Vec4, dir: Vec4) -> Vec4 {
    let qreal = q.w;
    let q2minus1 = qreal * qreal - 0.5;
    let mut ret = Vec4::new(q2minus1 * dir.x, q2minus1 * dir.y, q2minus1 * dir.z, q2minus1 * dir.w);
    let imag = Vec4::new(q.x, q.y, q.z, 0.0);
    let imag_dot = imag.dot3(&dir);
    ret.x += imag_dot * imag.x;
    ret.y += imag_dot * imag.y;
    ret.z += imag_dot * imag.z;
    ret.w += imag_dot * imag.w;
    let cross = imag.cross(&dir);
    ret.x += qreal * cross.x;
    ret.y += qreal * cross.y;
    ret.z += qreal * cross.z;
    ret.w += qreal * cross.w;
    Vec4::new(ret.x + ret.x, ret.y + ret.y, ret.z + ret.z, ret.w + ret.w)
}

/// 四元数から軸まわり成分を取り除く：軸を回した先への最短回転だけを残す。
/// 単位四元数への変換（軸と角度からの設定）は名前つきシーム。
pub fn remove_axis_component(
    q: Vec4,
    axis: Vec4,
    mut set_axis_angle: impl FnMut(Vec4, f32) -> Vec4,
    mut perpendicular: impl FnMut(Vec4) -> Vec4,
) -> Vec4 {
    let rotated = quaternion_rotate_dir(q, axis);
    let dot = axis.dot3(&rotated);
    if (dot - 1.0) > -1e-3 {
        return Vec4::new(0.0, 0.0, 0.0, 1.0);
    }
    if (dot + 1.0) < 1e-3 {
        let perp = perpendicular(axis);
        return set_axis_angle(perp, 3.14159265);
    }
    let angle = dot.clamp(-1.0, 1.0).acos();
    let mut rot_axis = axis.cross(&rotated);
    rot_axis.normalize3();
    set_axis_angle(rot_axis, angle)
}

/// ベクトルに垂直なベクトルを作る：絶対値が最小の成分軸まわりの組み立て。
/// 戻り値は（垂直ベクトル、その外積相手）の組み立てに使う中間値も含む。
pub fn perpendicular_basis(v: [f32; 3]) -> (Vec4, Vec4) {
    let ax = v[0].abs();
    let ay = v[1].abs();
    let az = v[2].abs();
    let mut i = 0usize;
    let mut j = 1usize;
    let mut k = 2usize;
    let mut smallest = ax;
    if ay < smallest {
        smallest = ay;
        j = 0;
        i = k - 1;
    }
    if az < smallest {
        k = i;
    }
    let mut t = [0.0f32; 4];
    t[j] = v[k];
    t[k] = -v[j];
    let sum = t[0] * t[0] + t[1] * t[1] + t[2] * t[2];
    let inv = if sum != 0.0 { 1.0 / sum.sqrt() } else { 0.0 };
    for e in t.iter_mut().take(4) {
        *e *= inv;
    }
    let tv = Vec4::new(t[0], t[1], t[2], t[3]);
    let cv = Vec4::new(
        v[1] * t[2] - v[2] * t[1],
        v[2] * t[0] - v[0] * t[2],
        v[0] * t[1] - v[1] * t[0],
        0.0,
    );
    (tv, cv)
}

/// ストライド付き点群の軸平行境界箱：最小・最大の w は 0 に潰す。
pub fn strided_points_aabb(points: &[f32], count: usize, stride_bytes: usize) -> (Vec4, Vec4) {
    let get = |i: usize| -> [f32; 3] {
        let base = i * stride_bytes / 4;
        [points[base], points[base + 1], points[base + 2]]
    };
    let first = get(0);
    let mut mn = Vec4::new(first[0], first[1], first[2], 0.0);
    let mut mx = mn;
    for i in 1..count {
        let v = get(i);
        mn.x = if mn.x < v[0] { mn.x } else { v[0] };
        mn.y = if mn.y < v[1] { mn.y } else { v[1] };
        mn.z = if mn.z < v[2] { mn.z } else { v[2] };
        mx.x = if mx.x > v[0] { mx.x } else { v[0] };
        mx.y = if mx.y > v[1] { mx.y } else { v[1] };
        mx.z = if mx.z > v[2] { mx.z } else { v[2] };
    }
    mn.w = 0.0;
    mx.w = 0.0;
    (mn, mx)
}

#[cfg(test)]
#[path = "b072_math_tests.rs"]
mod tests;
