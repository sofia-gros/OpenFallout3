//! 4成分ベクトルの基本演算（下書き共通基盤）。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// X成分。
    pub x: f32,
    /// Y成分。
    pub y: f32,
    /// Z成分。
    pub z: f32,
    /// W成分。
    pub w: f32,
}

impl Vec4 {
    /// 全成分を指定して作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// 全成分を同じ値にする。
    pub fn splat(v: f32) -> Self {
        Self::new(v, v, v, v)
    }
    /// 成分アクセス（0=x,1=y,2=z,それ以外=w）。
    pub fn get(&self, i: usize) -> f32 {
        match i {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => self.w,
        }
    }
    /// 加算。
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
    }
    /// 減算。
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w)
    }
    /// スカラー倍。
    pub fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    /// 符号反転。
    pub fn neg(self) -> Self {
        self.mul(-1.0)
    }
    /// 各成分の絶対値。
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs())
    }
    /// XYZの内積。
    pub fn dot3(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// XYZの外積（Wは0）。
    pub fn cross3(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
            0.0,
        )
    }
    /// XYZの長さの二乗。
    pub fn length_squared3(self) -> f32 {
        self.dot3(self)
    }
    /// XYZの長さ。
    pub fn length3(self) -> f32 {
        self.length_squared3().sqrt()
    }
    /// XYZを正規化する（長さ0ならそのまま）。
    pub fn normalize3(self) -> Self {
        let l = self.length3();
        if l != 0.0 {
            self.mul(1.0 / l)
        } else {
            self
        }
    }
    /// 指定成分を全成分へ広げる。
    pub fn broadcast(self, i: usize) -> Self {
        Self::splat(self.get(i))
    }
}

/// 3x3回転行列（列ベクトル3本）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Mat3 {
    /// 第0列。
    pub col0: Vec4,
    /// 第1列。
    pub col1: Vec4,
    /// 第2列。
    pub col2: Vec4,
}

impl Mat3 {
    /// 列を取り出す。
    pub fn column(&self, i: usize) -> Vec4 {
        match i {
            0 => self.col0,
            1 => self.col1,
            _ => self.col2,
        }
    }
    /// ベクトルへ回転を適用する（XYZのみ、Wは入力を保持）。
    pub fn rotate(&self, v: Vec4) -> Vec4 {
        let mut r = self.col0.mul(v.x).add(self.col1.mul(v.y)).add(self.col2.mul(v.z));
        r.w = v.w;
        r
    }
}

/// 剛体変換（回転＋平行移動）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Transform {
    /// 回転。
    pub rotation: Mat3,
    /// 平行移動。
    pub translation: Vec4,
}

impl Transform {
    /// 点を変換する。
    pub fn apply(&self, v: Vec4) -> Vec4 {
        self.rotation.rotate(v).add(self.translation)
    }
}
