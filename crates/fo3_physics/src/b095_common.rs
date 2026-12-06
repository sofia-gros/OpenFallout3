//! 共通型: 4成分ベクトルと変換・四元数まわりの最小表現。
//! 根拠: 台帳 G023 のトレース（成分順序・計算順序はトレースどおり）。

/// 4成分ベクトル（x, y, z, w の順で保持する）。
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
    /// 3成分の二乗長（x*x + y*y + z*z の順）。
    pub fn length_squared3(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// 4成分の二乗長。
    pub fn length_squared4(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }
    /// 3成分ドット積。
    pub fn dot3(&self, o: &V4) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 4成分ドット積。
    pub fn dot4(&self, o: &V4) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    /// 外積（self × o）。
    pub fn cross(&self, o: &V4) -> V4 {
        V4::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
            0.0,
        )
    }
}

/// 列基底の変換（列0..2＋平行移動）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Transform {
    pub col0: V4,
    pub col1: V4,
    pub col2: V4,
    pub translation: V4,
}

/// 3x3 行列（列基底）。
#[derive(Clone, Copy, Debug, Default)]
pub struct M3 {
    pub c0: V4,
    pub c1: V4,
    pub c2: V4,
}

/// 行基底の行列（rows[行][列]、トレースの rows 表記どおり）。
#[derive(Clone, Copy, Debug, Default)]
pub struct MatRows {
    pub rows: [[f32; 4]; 3],
}

/// 零ベクトル定数（原典の零ベクトル参照先に相当する値）。
pub const ZERO4: V4 = V4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };

/// 成分ごとの近接判定（トレース AllNear3）: 差の絶対値と eps を比べ、
/// x=8, y=4, z=2, w=1 のマスクを作り (mask & 0xe) == 0xe を返す。
pub fn all_near3(a: &V4, b: &V4, eps: &V4) -> bool {
    let dx = (a.x - b.x).abs();
    let dy = (a.y - b.y).abs();
    let dz = (a.z - b.z).abs();
    let dw = (a.w - b.w).abs();
    let mask: u32 = (if dx <= eps.x { 8 } else { 0 })
        | (if dy <= eps.y { 4 } else { 0 })
        | (if dz <= eps.z { 2 } else { 0 })
        | (if dw <= eps.w { 1 } else { 0 });
    (mask & 0xe) == 0xe
}

/// eps を全成分 0.001f とする近接判定のヘルパ。
pub fn near_zero_0001(v: &V4) -> bool {
    let eps = V4::new(0.001, 0.001, 0.001, 0.001);
    all_near3(v, &ZERO4, &eps)
}
