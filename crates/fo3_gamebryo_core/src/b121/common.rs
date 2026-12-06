//! 共通の値型と、未モデル化の呼び出し先を記録するシーム基盤。
//! 呼び出し順序そのものが計算トレースの一部なので、シーム呼び出しは
//! 発生順に文字列ログへ記録し、テストで順序を検証できるようにする。

/// 三次元ベクトル（原典の座標型に対応する値型）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }
    /// 成分ごとの加算。
    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    /// 成分ごとの減算。
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    /// スカラー倍。
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
    /// 内積。
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 二乗長。
    pub fn sqr_length(self) -> f32 {
        self.dot(self)
    }
    /// 長さ。
    pub fn length(self) -> f32 {
        self.sqr_length().sqrt()
    }
}

/// シーム呼び出しの発生順ログ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallLog(pub Vec<String>);

impl CallLog {
    pub fn new() -> Self {
        CallLog(Vec::new())
    }
    /// 呼び出しを1件記録する。
    pub fn call(&mut self, name: &str) {
        self.0.push(name.to_string());
    }
    /// 引数つき呼び出しを1件記録する。
    pub fn call1<T: core::fmt::Debug>(&mut self, name: &str, a: T) {
        self.0.push(format!("{}({:?})", name, a));
    }
}

/// 3x3 行列（回転）の値型。要素は行優先で保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 {
    pub m: [f32; 9],
}
