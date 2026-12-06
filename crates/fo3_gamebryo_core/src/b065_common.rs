//! B065 共通型 (Vec3/Plane/EventLog)。scratch 下書きの共通型をそのまま配置する。

/// 3成分ベクトル (計算トレース用)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// x 成分
    pub x: f32,
    /// y 成分
    pub y: f32,
    /// z 成分
    pub z: f32,
}

impl Vec3 {
    /// 成分から作る。
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 長さ。
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// 正規化する (長さで割る)。
    pub fn unitize(&mut self) {
        let l = self.length();
        self.x /= l;
        self.y /= l;
        self.z /= l;
    }
}

impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}
impl std::ops::Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}
impl std::ops::AddAssign for Vec3 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl std::ops::SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}

/// 平面 (法線 + 定数、距離 = 法線・点 - 定数)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane {
    /// 法線
    pub normal: Vec3,
    /// 平面定数
    pub constant: f32,
}

impl Plane {
    /// 点までの符号付き距離。
    pub fn distance(&self, p: Vec3) -> f32 {
        self.normal.dot(p) - self.constant
    }
}

/// 呼び出し順序を記録するイベントログ (シーム呼び出しの観測用)。
pub type EventLog = Vec<&'static str>;
