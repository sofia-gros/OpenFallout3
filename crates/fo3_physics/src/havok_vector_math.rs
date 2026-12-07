//! Havok の4成分ベクトルとクォータニオンの算術。
//!
//! 各演算は原典のインライン・ベクトルルーチンの成分計算をそのまま
//! 再現する。どの成分を読み、どの成分に書き、積と和をどの順序で
//! 形成するかまで含めて一致させる。特に、外積は第4成分に 0 を書き、
//! 正規化は3成分長の逆数を全4成分に掛け (長さ 0 のときは 0 を掛け)、
//! クォータニオン回転は中間和を全成分について2倍して結果とする。

/// 4成分の単精度ベクトル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// インデックス 0..4 (x, y, z, w) による成分の取得。
    pub fn component(&self, index: usize) -> f32 {
        match index {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => self.w,
        }
    }

    /// インデックス 0..4 (x, y, z, w) による成分への代入。
    pub fn set_component(&mut self, index: usize, value: f32) {
        match index {
            0 => self.x = value,
            1 => self.y = value,
            2 => self.z = value,
            _ => self.w = value,
        }
    }

    /// 2ベクトルの成分ごとの積 (全4成分)。
    pub fn multiplied_components(&self, other: &Vector4) -> Vector4 {
        Vector4::new(
            self.x * other.x,
            self.y * other.y,
            self.z * other.z,
            self.w * other.w,
        )
    }

    /// 2ベクトルの成分ごとの和 (全4成分)。
    pub fn added(&self, other: &Vector4) -> Vector4 {
        Vector4::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }

    /// 2ベクトルの成分ごとの差 (全4成分)。
    pub fn subtracted(&self, other: &Vector4) -> Vector4 {
        Vector4::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }

    /// `scalar * other` を成分ごとに加える (全4成分)。
    pub fn add_scalar_multiple(&mut self, scalar: f32, other: &Vector4) {
        self.x += scalar * other.x;
        self.y += scalar * other.y;
        self.z += scalar * other.z;
        self.w += scalar * other.w;
    }

    /// `scalar * other` を成分ごとに引く (全4成分)。
    pub fn subtract_scalar_multiple(&mut self, scalar: f32, other: &Vector4) {
        self.x -= scalar * other.x;
        self.y -= scalar * other.y;
        self.z -= scalar * other.z;
        self.w -= scalar * other.w;
    }

    /// 全4成分に `scalar` を掛ける。
    pub fn scale_all(&mut self, scalar: f32) {
        self.x *= scalar;
        self.y *= scalar;
        self.z *= scalar;
        self.w *= scalar;
    }

    /// 3成分部分の外積。結果の第4成分は 0。
    pub fn cross(&self, other: &Vector4) -> Vector4 {
        Vector4::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
            0.0,
        )
    }

    /// 3成分部分の内積。
    pub fn dot3(&self, other: &Vector4) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// 3成分部分の長さの2乗。
    pub fn length_squared3(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    /// 3成分長の逆数。長さの2乗が 0 のときは 0。
    pub fn length_inverse3(&self) -> f32 {
        let squared = self.length_squared3();
        if squared != 0.0 {
            1.0 / squared.sqrt()
        } else {
            0.0
        }
    }

    /// 3成分長の逆数を全4成分に掛ける (長さ 0 のときは 0 を掛ける)。
    pub fn normalize3(&mut self) {
        let inverse = self.length_inverse3();
        self.scale_all(inverse);
    }

    /// 3成分部分を反転し、第4成分はそのまま写す。
    pub fn negated3(&self) -> Vector4 {
        Vector4::new(-self.x, -self.y, -self.z, self.w)
    }

    /// 絶対値最大の3成分のインデックス。原典のタイブレーク通り、
    /// y は x に勝ち、z は現在の候補より真に大きいときだけ勝つ。
    pub fn major_axis(&self) -> usize {
        let abs_x = self.x.abs();
        let abs_y = self.y.abs();
        let abs_z = self.z.abs();
        if abs_x < abs_y {
            if abs_y < abs_z {
                2
            } else {
                1
            }
        } else if abs_x < abs_z {
            2
        } else {
            0
        }
    }

    /// クォータニオン `rotation` (第4成分が実部) による方向の回転。
    /// 原典の展開通り、方向のスケール、虚部と方向の内積でスケール
    /// した虚部、実部でスケールした虚部と方向の外積、の和を作り、
    /// 全成分を2倍して結果とする。
    pub fn rotated_direction(rotation: &Vector4, direction: &Vector4) -> Vector4 {
        let real = rotation.w;
        let scaled = real * real - 0.5;
        let mut intermediate = Vector4::new(
            scaled * direction.x,
            scaled * direction.y,
            scaled * direction.z,
            scaled * direction.w,
        );
        let imag_dot_dir = rotation.dot3(direction);
        intermediate.add_scalar_multiple(imag_dot_dir, rotation);
        let imag_cross_dir = rotation.cross(direction);
        intermediate.add_scalar_multiple(real, &imag_cross_dir);
        intermediate.added(&intermediate)
    }
}

/// 4成分ベクトルとして保持するクォータニオン。
/// x, y, z が虚部、w が実部。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub vec: Vector4,
}

impl Quaternion {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self {
            vec: Vector4::new(x, y, z, w),
        }
    }

    /// 2つのクォータニオンの積。ベクトル部は虚部同士の外積に
    /// 相手の実部でスケールした虚部を加えたもの、実部は実部同士の
    /// 積から虚部の内積を引いたもの。
    pub fn multiply(&self, other: &Quaternion) -> Quaternion {
        let mut vec = self.vec.cross(&other.vec);
        vec.add_scalar_multiple(self.vec.w, &other.vec);
        vec.add_scalar_multiple(other.vec.w, &self.vec);
        let real = other.vec.w * self.vec.w - self.vec.dot3(&other.vec);
        vec.w = real;
        Quaternion { vec }
    }

    /// 逆回転。虚部を反転し、実部は保持する。
    pub fn inverse(&self) -> Quaternion {
        Quaternion {
            vec: self.vec.negated3(),
        }
    }
}

/// スケール・回転・平行移動を組み合わせた変換。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QsTransform {
    pub translation: Vector4,
    pub rotation: Quaternion,
    pub scale: Vector4,
}

/// 組み合わせ変換を点へ適用する。点を成分ごとにスケールし、
/// 変換の回転で回し、変換の平行移動を加える。
pub fn qs_transform_apply(transform: &QsTransform, point: &Vector4) -> Vector4 {
    let scaled = transform.scale.multiplied_components(point);
    let rotated = Vector4::rotated_direction(&transform.rotation.vec, &scaled);
    transform.translation.added(&rotated)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32, z: f32, w: f32) -> Vector4 {
        Vector4::new(x, y, z, w)
    }

    #[test]
    fn cross_product_zeroes_fourth_component() {
        let c = v(1.0, 0.0, 0.0, 7.0).cross(&v(0.0, 1.0, 0.0, 9.0));
        assert_eq!(c, v(0.0, 0.0, 1.0, 0.0));
    }

    #[test]
    fn quaternion_multiply_identity_and_quarter_turns() {
        let identity = Quaternion::new(0.0, 0.0, 0.0, 1.0);
        let z90 = Quaternion::new(0.0, 0.0, 0.70710678, 0.70710678);
        assert_eq!(identity.multiply(&z90), z90);
        let z180 = z90.multiply(&z90);
        assert!(z180.vec.x.abs() < 1e-6 && z180.vec.y.abs() < 1e-6);
        assert!((z180.vec.z - 1.0).abs() < 1e-6, "z180 z = {}", z180.vec.z);
        assert!(z180.vec.w.abs() < 1e-6, "z180 w = {}", z180.vec.w);
    }

    #[test]
    fn rotated_direction_quarter_turn_about_z() {
        let rotation = v(0.0, 0.0, 0.70710678, 0.70710678);
        let rotated = Vector4::rotated_direction(&rotation, &v(1.0, 0.0, 0.0, 0.0));
        assert!(rotated.x.abs() < 1e-6, "x = {}", rotated.x);
        assert!((rotated.y - 1.0).abs() < 1e-6, "y = {}", rotated.y);
        assert!(rotated.z.abs() < 1e-6);
    }

    #[test]
    fn qs_transform_scales_rotates_then_translates() {
        let transform = QsTransform {
            translation: v(10.0, 0.0, 0.0, 0.0),
            rotation: Quaternion::new(0.0, 0.0, 0.0, 1.0),
            scale: v(2.0, 3.0, 4.0, 1.0),
        };
        let out = qs_transform_apply(&transform, &v(1.0, 1.0, 1.0, 0.0));
        assert_eq!(out, v(12.0, 3.0, 4.0, 0.0));
    }

    #[test]
    fn major_axis_tie_breaking() {
        assert_eq!(v(1.0, 2.0, 3.0, 0.0).major_axis(), 2);
        assert_eq!(v(3.0, 2.0, 1.0, 0.0).major_axis(), 0);
        assert_eq!(v(1.0, 3.0, 2.0, 0.0).major_axis(), 1);
        assert_eq!(v(-2.0, 2.0, 1.0, 0.0).major_axis(), 0);
    }

    #[test]
    fn normalize3_scales_fourth_component_and_zeroes_on_zero_length() {
        let mut a = v(3.0, 4.0, 0.0, 10.0);
        a.normalize3();
        assert_eq!(a, v(0.6, 0.8, 0.0, 2.0));
        let mut zero = v(0.0, 0.0, 0.0, 5.0);
        zero.normalize3();
        assert_eq!(zero, v(0.0, 0.0, 0.0, 0.0));
    }
}
