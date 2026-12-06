//! 共通の 4 成分ベクトル型と原典トレース準拠の基本演算。
//! 計算トレース（評価順序・副作用順序）を変えない素直な実装のみを置く。

/// 4 成分単精度ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl V4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// 全成分へ同値を設定する。
    pub fn set_all(v: f32) -> Self {
        Self::new(v, v, v, v)
    }
    /// 成分ごとの加算 a + b。
    pub fn add(a: Self, b: Self) -> Self {
        Self::new(a.x + b.x, a.y + b.y, a.z + b.z, a.w + b.w)
    }
    /// 成分ごとの減算 a - b。
    pub fn sub(a: Self, b: Self) -> Self {
        Self::new(a.x - b.x, a.y - b.y, a.z - b.z, a.w - b.w)
    }
    /// スカラー倍。
    pub fn mul_scalar(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    /// 成分ごとの乗算。
    pub fn mul_comp(a: Self, b: Self) -> Self {
        Self::new(a.x * b.x, a.y * b.y, a.z * b.z, a.w * b.w)
    }
    /// xyz の内積（w は含めない）。
    pub fn dot3(a: Self, b: Self) -> f32 {
        a.x * b.x + a.y * b.y + a.z * b.z
    }
    /// xyzw の内積。
    pub fn dot4(a: Self, b: Self) -> f32 {
        a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w
    }
    /// xyz の外積（w は 0）。
    pub fn cross3(a: Self, b: Self) -> Self {
        Self::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
            0.0,
        )
    }
    /// xyz の長さの二乗。
    pub fn len_sq3(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// xyz の長さ。
    pub fn len3(self) -> f32 {
        self.len_sq3().sqrt()
    }
    /// xyz を正規化する（長さ 0 の場合の扱いは呼び出し側トレースに従う）。
    pub fn normalize3(self) -> Self {
        let l = self.len3();
        Self::new(self.x / l, self.y / l, self.z / l, self.w)
    }
    /// 符号反転。
    pub fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
    /// 線形補間 a + (b - a) * t。
    pub fn interpolate(a: Self, b: Self, t: f32) -> Self {
        Self::new(
            a.x + (b.x - a.x) * t,
            a.y + (b.y - a.y) * t,
            a.z + (b.z - a.z) * t,
            a.w + (b.w - a.w) * t,
        )
    }
    /// 成分ごとの最小。
    pub fn min_comp(a: Self, b: Self) -> Self {
        Self::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z), a.w.min(b.w))
    }
    /// 成分ごとの最大。
    pub fn max_comp(a: Self, b: Self) -> Self {
        Self::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z), a.w.max(b.w))
    }
    /// 添字アクセス（0=x,1=y,2=z,3=w）。
    pub fn get(&self, i: usize) -> f32 {
        [self.x, self.y, self.z, self.w][i]
    }
    /// 添字代入。
    pub fn set(&mut self, i: usize, v: f32) {
        match i {
            0 => self.x = v,
            1 => self.y = v,
            2 => self.z = v,
            _ => self.w = v,
        }
    }
}

/// 3x4 変換（回転 3 列＋平行移動）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Transform {
    pub col: [V4; 3],
    pub translation: V4,
}

impl Transform {
    /// 点の変換: col0*x + col1*y + col2*z + translation（xyz のみ、w は 0 化しない呼び出し側向け生計算）。
    pub fn transform_point(&self, p: V4) -> V4 {
        V4::new(
            self.col[0].x * p.x + self.col[1].x * p.y + self.col[2].x * p.z + self.translation.x,
            self.col[0].y * p.x + self.col[1].y * p.y + self.col[2].y * p.z + self.translation.y,
            self.col[0].z * p.x + self.col[1].z * p.y + self.col[2].z * p.z + self.translation.z,
            0.0,
        )
    }
    /// 方向の回転のみ（平行移動なし）。
    pub fn rotate_dir(&self, d: V4) -> V4 {
        V4::new(
            self.col[0].x * d.x + self.col[1].x * d.y + self.col[2].x * d.z,
            self.col[0].y * d.x + self.col[1].y * d.y + self.col[2].y * d.z,
            self.col[0].z * d.x + self.col[1].z * d.y + self.col[2].z * d.z,
            d.w,
        )
    }
    /// 逆回転（転置）による方向変換。
    pub fn rotate_inv_dir(&self, d: V4) -> V4 {
        V4::new(
            V4::dot3(self.col[0], d),
            V4::dot3(self.col[1], d),
            V4::dot3(self.col[2], d),
            d.w,
        )
    }
}
