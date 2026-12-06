//! 共通の 4 成分ベクトル演算（Havok hkVector4 / NiPoint 相当の計算トレース用）。
/// 4 成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
/// Havok への変換係数（0x00dbe7c0 の double 定数）。
pub const HK_SCALE: f64 = 0.1428767293691635;
/// 単位換算係数（式中で 6.999040126800537 として現れる値）。
pub const UNIT_SCALE: f32 = 6.999040126800537;
/// 長さ換算係数（式中で現れる値）。
pub const LEN_SCALE: f32 = 0.1428767293691635;
impl V4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// xyz の二乗長。
    pub fn len_sq3(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// xyz の長さ。
    pub fn len3(&self) -> f32 {
        self.len_sq3().sqrt()
    }
    /// xyz を正規化する（長さ 0 の扱いは呼び出し側トレースに従う）。
    pub fn normalize3(&mut self) {
        let inv = 1.0 / self.len3();
        self.x *= inv;
        self.y *= inv;
        self.z *= inv;
        self.w *= inv;
    }
    /// xyz の内積。
    pub fn dot3(&self, o: &Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 外積（xyz）。
    pub fn cross(&self, o: &Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
            self.w,
        )
    }
    pub fn add4(&self, o: &Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
    }
    pub fn sub4(&self, o: &Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w)
    }
    pub fn mul4(&self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    /// 成分ごとの近似一致（許容 eps）。
    pub fn equals3(&self, o: &Self, eps: f32) -> bool {
        (self.x - o.x).abs() <= eps && (self.y - o.y).abs() <= eps && (self.z - o.z).abs() <= eps
    }
    /// 4 成分すべての近似一致。
    pub fn equals4(&self, o: &Self, eps: f32) -> bool {
        self.equals3(o, eps) && (self.w - o.w).abs() <= eps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn len_and_dot() {
        let v = V4::new(3.0, 4.0, 0.0, 9.0);
        assert_eq!(v.len3(), 5.0);
        assert_eq!(v.dot3(&V4::new(1.0, 0.0, 0.0, 0.0)), 3.0);
    }
    #[test]
    fn cross_z() {
        let c = V4::new(1.0, 0.0, 0.0, 0.0).cross(&V4::new(0.0, 1.0, 0.0, 0.0));
        assert_eq!(c, V4::new(0.0, 0.0, 1.0, 0.0));
    }
}
