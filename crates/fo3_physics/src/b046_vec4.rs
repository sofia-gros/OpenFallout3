//! B046 下書き共有の 4 成分ベクトル型。

/// 4 成分ベクトル（xyz＋w）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// x 成分
    pub x: f32,
    /// y 成分
    pub y: f32,
    /// z 成分
    pub z: f32,
    /// w 成分
    pub w: f32,
}

impl Vec4 {
    /// 成分を指定して作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// xyz の差。
    pub fn sub3(&self, o: &Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z, 0.0)
    }
    /// xyz の和（w は相手の w を使う 4 成分加算ではない簡略形ではなく、xyz のみ）。
    pub fn add3(&self, o: &Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w)
    }
    /// xyz 外積。
    pub fn cross(&self, o: &Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
            0.0,
        )
    }
    /// xyz 内積。
    pub fn dot3(&self, o: &Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// xyz 長さの二乗。
    pub fn length_squared3(&self) -> f32 {
        self.dot3(self)
    }
    /// xyz 長さ。
    pub fn length3(&self) -> f32 {
        self.length_squared3().sqrt()
    }
    /// xyz を正規化する（長さ 0 の場合は不変）。
    pub fn normalize3(&mut self) {
        let l = self.length3();
        if l != 0.0 {
            self.x /= l;
            self.y /= l;
            self.z /= l;
        }
    }
    /// 符号反転（4 成分）。
    pub fn neg4(&self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}
