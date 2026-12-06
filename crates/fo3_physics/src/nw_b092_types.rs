//! B092 共通型: 4 成分ベクトル / 回転 (3 列) / クォータニオン変換。
//! 原典のベクトル演算 (setSub4 / dot3 / setCross / normalize3 等) の
//! 計算順序をそのまま写すための最小モデル。

/// 4 成分ベクトル (x, y, z, w)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl V4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// setSub4: 成分ごとの差。
    pub fn sub4(a: V4, b: V4) -> V4 {
        V4::new(a.x - b.x, a.y - b.y, a.z - b.z, a.w - b.w)
    }
    /// setAdd4: 成分ごとの和。
    pub fn add4(a: V4, b: V4) -> V4 {
        V4::new(a.x + b.x, a.y + b.y, a.z + b.z, a.w + b.w)
    }
    /// mul4: スカラ倍 (全成分)。
    pub fn mul4(self, s: f32) -> V4 {
        V4::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    /// addMul4: self + s * v。
    pub fn add_mul4(self, s: f32, v: V4) -> V4 {
        V4::new(
            self.x + s * v.x,
            self.y + s * v.y,
            self.z + s * v.z,
            self.w + s * v.w,
        )
    }
    /// setAddMul4: a + s * v。
    pub fn add_mul_of(a: V4, v: V4, s: f32) -> V4 {
        a.add_mul4(s, v)
    }
    /// dot3: 先頭 3 成分の内積 (x,y,z の順に加算)。
    pub fn dot3(self, o: V4) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// dot4: 4 成分の内積。
    pub fn dot4(self, o: V4) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    /// setCross: 先頭 3 成分の外積、w は 0。
    pub fn cross(a: V4, b: V4) -> V4 {
        V4::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
            0.0,
        )
    }
    /// lengthSquared3。
    pub fn length_squared3(self) -> f32 {
        self.dot3(self)
    }
    /// length3。
    pub fn length3(self) -> f32 {
        self.length_squared3().sqrt()
    }
    /// normalize3: 1/length3 を掛ける (原典の正規化呼び出し位置に対応)。
    pub fn normalize3(self) -> V4 {
        let inv = 1.0 / self.length3();
        V4::new(self.x * inv, self.y * inv, self.z * inv, self.w)
    }
    /// setNeg3: 先頭 3 成分を反転。
    pub fn neg3(self) -> V4 {
        V4::new(-self.x, -self.y, -self.z, self.w)
    }
    /// setInterpolate4: a + (b - a) * t。
    pub fn interpolate4(a: V4, b: V4, t: f32) -> V4 {
        V4::add4(a, V4::sub4(b, a).mul4(t))
    }
}

/// 回転行列 (3 列ベクトル)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rot3 {
    pub col0: V4,
    pub col1: V4,
    pub col2: V4,
}

impl Default for Rot3 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Rot3 {
    pub fn identity() -> Self {
        Self {
            col0: V4::new(1.0, 0.0, 0.0, 0.0),
            col1: V4::new(0.0, 1.0, 0.0, 0.0),
            col2: V4::new(0.0, 0.0, 1.0, 0.0),
        }
    }
    /// setCols(right, up, axis) の一般形: 列をそのまま格納。
    pub fn from_cols(c0: V4, c1: V4, c2: V4) -> Self {
        Self {
            col0: c0,
            col1: c1,
            col2: c2,
        }
    }
    /// 方向ベクトルへ回転を適用: col0*x + col1*y + col2*z。
    pub fn rotate_dir(self, v: V4) -> V4 {
        V4::new(
            self.col0.x * v.x + self.col1.x * v.y + self.col2.x * v.z,
            self.col0.y * v.x + self.col1.y * v.y + self.col2.y * v.z,
            self.col0.z * v.x + self.col1.z * v.y + self.col2.z * v.z,
            v.w,
        )
    }
    /// 逆回転 (転置) で方向を戻す。
    pub fn rotate_dir_inverse(self, v: V4) -> V4 {
        V4::new(self.col0.dot3(v), self.col1.dot3(v), self.col2.dot3(v), v.w)
    }
    /// 行列積 self * o (列合成)。
    pub fn mul_rot(self, o: Rot3) -> Rot3 {
        Rot3::from_cols(
            self.rotate_dir(o.col0),
            self.rotate_dir(o.col1),
            self.rotate_dir(o.col2),
        )
    }
}

/// クォータニオン (x, y, z, w)。回転行列との変換は標準形。
pub fn quat_from_rot(r: Rot3) -> V4 {
    let m00 = r.col0.x;
    let m10 = r.col0.y;
    let m20 = r.col0.z;
    let m01 = r.col1.x;
    let m11 = r.col1.y;
    let m21 = r.col1.z;
    let m02 = r.col2.x;
    let m12 = r.col2.y;
    let m22 = r.col2.z;
    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        V4::new((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        V4::new(0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        V4::new((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        V4::new((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
    }
}

/// クォータニオンから回転行列へ (標準形)。
pub fn rot_from_quat(q: V4) -> Rot3 {
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    Rot3::from_cols(
        V4::new(
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y + z * w),
            2.0 * (x * z - y * w),
            0.0,
        ),
        V4::new(
            2.0 * (x * y - z * w),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z + x * w),
            0.0,
        ),
        V4::new(
            2.0 * (x * z + y * w),
            2.0 * (y * z - x * w),
            1.0 - 2.0 * (x * x + y * y),
            0.0,
        ),
    )
}

/// クォータニオン積 a * b。
pub fn quat_mul(a: V4, b: V4) -> V4 {
    V4::new(
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    )
}

/// 共役 (逆回転; 単位クォータニオン前提)。
pub fn quat_conj(q: V4) -> V4 {
    V4::new(-q.x, -q.y, -q.z, q.w)
}

/// 正規化 (4 成分)。
pub fn quat_normalize(q: V4) -> V4 {
    let inv = 1.0 / q.dot4(q).sqrt();
    q.mul4(inv)
}

/// 回転角: 2 * acos(w) (w は [-1, 1] に丸める)。
pub fn quat_angle(q: V4) -> f32 {
    2.0 * q.w.clamp(-1.0, 1.0).acos()
}

/// 回転軸が有効か: 1 - w*w が正か。
pub fn quat_has_valid_axis(q: V4) -> bool {
    1.0 - q.w * q.w > 0.0
}

/// 回転軸: xyz / sqrt(1 - w*w)。
pub fn quat_axis(q: V4) -> V4 {
    let s = (1.0 - q.w * q.w).sqrt();
    V4::new(q.x / s, q.y / s, q.z / s, 0.0)
}

/// スケール付き変換 (平行移動・回転クォータニオン・スケール)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QsTransform {
    pub translation: V4,
    pub rotation: V4,
    pub scale: V4,
}

impl Default for QsTransform {
    fn default() -> Self {
        Self::identity()
    }
}

impl QsTransform {
    pub fn identity() -> Self {
        Self {
            translation: V4::new(0.0, 0.0, 0.0, 0.0),
            rotation: V4::new(0.0, 0.0, 0.0, 1.0),
            scale: V4::new(1.0, 1.0, 1.0, 1.0),
        }
    }
    /// setMul: self = a * b (スケール→回転→平行移動の順で合成)。
    pub fn set_mul(&mut self, a: &QsTransform, b: &QsTransform) {
        let scaled = V4::new(
            a.scale.x * b.translation.x,
            a.scale.y * b.translation.y,
            a.scale.z * b.translation.z,
            0.0,
        );
        let rotated = rot_from_quat(a.rotation).rotate_dir(scaled);
        self.translation = V4::add4(a.translation, rotated);
        self.rotation = quat_mul(a.rotation, b.rotation);
        self.scale = V4::new(
            a.scale.x * b.scale.x,
            a.scale.y * b.scale.y,
            a.scale.z * b.scale.z,
            a.scale.w * b.scale.w,
        );
    }
    /// setInverse: 逆変換。
    pub fn set_inverse(&mut self, t: &QsTransform) {
        self.rotation = quat_conj(quat_normalize(t.rotation));
        self.scale = V4::new(
            1.0 / t.scale.x,
            1.0 / t.scale.y,
            1.0 / t.scale.z,
            1.0 / t.scale.w,
        );
        let scaled = V4::new(
            self.scale.x * t.translation.x,
            self.scale.y * t.translation.y,
            self.scale.z * t.translation.z,
            0.0,
        );
        let rotated = rot_from_quat(self.rotation).rotate_dir(scaled);
        self.translation = V4::new(-rotated.x, -rotated.y, -rotated.z, 0.0);
    }
    /// 点の変換 (スケール→回転→平行移動)。
    pub fn transform_pos(&self, p: V4) -> V4 {
        let scaled = V4::new(
            self.scale.x * p.x,
            self.scale.y * p.y,
            self.scale.z * p.z,
            0.0,
        );
        V4::add4(
            self.translation,
            rot_from_quat(self.rotation).rotate_dir(scaled),
        )
    }
    /// 逆変換で点を戻す (_setTransformedInversePos 相当)。
    pub fn transformed_inverse_pos(&self, p: V4) -> V4 {
        let d = V4::sub4(p, self.translation);
        let unrot = rot_from_quat(self.rotation).rotate_dir_inverse(d);
        V4::new(
            unrot.x / self.scale.x,
            unrot.y / self.scale.y,
            unrot.z / self.scale.z,
            0.0,
        )
    }
}

/// 回転のみの変換 (平行移動 + 回転行列)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    pub rotation: Rot3,
    pub translation: V4,
}

impl Transform {
    /// FUN_009251b0 相当の合成: self = a * b。
    pub fn set_mul(&mut self, a: &Transform, b: &Transform) {
        self.rotation = a.rotation.mul_rot(b.rotation);
        self.translation = V4::add4(a.translation, a.rotation.rotate_dir(b.translation));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec_ops_literals() {
        let a = V4::new(1.0, 2.0, 3.0, 4.0);
        let b = V4::new(5.0, 6.0, 7.0, 8.0);
        assert_eq!(V4::sub4(b, a), V4::new(4.0, 4.0, 4.0, 4.0));
        assert_eq!(a.dot3(b), 38.0);
        assert_eq!(a.dot4(b), 70.0);
        assert_eq!(
            V4::cross(V4::new(1.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0)),
            V4::new(0.0, 0.0, 1.0, 0.0)
        );
        assert_eq!(V4::new(3.0, 4.0, 0.0, 9.0).length3(), 5.0);
        assert_eq!(
            V4::new(0.0, 3.0, 0.0, 7.0).normalize3(),
            V4::new(0.0, 1.0, 0.0, 7.0)
        );
        assert_eq!(
            V4::interpolate4(
                V4::new(0.0, 0.0, 0.0, 0.0),
                V4::new(4.0, 8.0, 12.0, 16.0),
                0.25
            ),
            V4::new(1.0, 2.0, 3.0, 4.0)
        );
    }

    #[test]
    fn qs_identity_and_mul() {
        let id = QsTransform::identity();
        let t = QsTransform {
            translation: V4::new(1.0, 2.0, 3.0, 0.0),
            ..Default::default()
        };
        let mut out = QsTransform::default();
        out.set_mul(&id, &t);
        assert_eq!(out.translation, V4::new(1.0, 2.0, 3.0, 0.0));
        let mut inv = QsTransform::default();
        inv.set_inverse(&t);
        assert_eq!(inv.translation, V4::new(-1.0, -2.0, -3.0, 0.0));
        assert_eq!(
            t.transform_pos(V4::new(1.0, 1.0, 1.0, 0.0)),
            V4::new(2.0, 3.0, 4.0, 0.0)
        );
        assert_eq!(
            t.transformed_inverse_pos(V4::new(2.0, 3.0, 4.0, 0.0)),
            V4::new(1.0, 1.0, 1.0, 0.0)
        );
    }

    #[test]
    fn quat_identity_angle() {
        let q = V4::new(0.0, 0.0, 0.0, 1.0);
        assert_eq!(quat_angle(q), 0.0);
        assert!(!quat_has_valid_axis(q));
        assert_eq!(quat_from_rot(Rot3::identity()), q);
    }
}
