//! B079 共通基盤: 4成分ベクトル・AABB・変換・接触点・モニタログ。
//!
//! Havok 系の計算トレースを Rust で再現するための最小プリミティブ群。
//! 演算の順序・対象成分 (3成分のみか4成分か) は台帳トレースの記述に一致させる。

/// 4成分ベクトル (x, y, z, w)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// 成分 [x, y, z, w]。
    pub v: [f32; 4],
}

impl Vec4 {
    /// 成分を指定して生成する。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { v: [x, y, z, w] }
    }
    /// 全成分ゼロ。
    pub fn zero() -> Self {
        Self { v: [0.0; 4] }
    }
    /// 全成分を同一値で埋める。
    pub fn all(s: f32) -> Self {
        Self { v: [s; 4] }
    }
    /// x 成分。
    pub fn x(&self) -> f32 {
        self.v[0]
    }
    /// y 成分。
    pub fn y(&self) -> f32 {
        self.v[1]
    }
    /// z 成分。
    pub fn z(&self) -> f32 {
        self.v[2]
    }
    /// w 成分。
    pub fn w(&self) -> f32 {
        self.v[3]
    }
    /// 成分 i を返す。
    pub fn comp(&self, i: usize) -> f32 {
        self.v[i]
    }
    /// 成分ごとの加算。
    pub fn add(&self, o: &Vec4) -> Vec4 {
        Vec4::new(self.v[0] + o.v[0], self.v[1] + o.v[1], self.v[2] + o.v[2], self.v[3] + o.v[3])
    }
    /// 成分ごとの減算。
    pub fn sub(&self, o: &Vec4) -> Vec4 {
        Vec4::new(self.v[0] - o.v[0], self.v[1] - o.v[1], self.v[2] - o.v[2], self.v[3] - o.v[3])
    }
    /// 全成分へのスカラ乗算。
    pub fn mul_scalar(&self, s: f32) -> Vec4 {
        Vec4::new(self.v[0] * s, self.v[1] * s, self.v[2] * s, self.v[3] * s)
    }
    /// 成分ごとの乗算。
    pub fn mul_comp(&self, o: &Vec4) -> Vec4 {
        Vec4::new(self.v[0] * o.v[0], self.v[1] * o.v[1], self.v[2] * o.v[2], self.v[3] * o.v[3])
    }
    /// self + b * s (4成分)。
    pub fn add_mul(&self, b: &Vec4, s: f32) -> Vec4 {
        Vec4::new(
            self.v[0] + b.v[0] * s,
            self.v[1] + b.v[1] * s,
            self.v[2] + b.v[2] * s,
            self.v[3] + b.v[3] * s,
        )
    }
    /// self - b * s (4成分)。
    pub fn sub_mul(&self, b: &Vec4, s: f32) -> Vec4 {
        Vec4::new(
            self.v[0] - b.v[0] * s,
            self.v[1] - b.v[1] * s,
            self.v[2] - b.v[2] * s,
            self.v[3] - b.v[3] * s,
        )
    }
    /// 3成分内積。
    pub fn dot3(&self, o: &Vec4) -> f32 {
        self.v[0] * o.v[0] + self.v[1] * o.v[1] + self.v[2] * o.v[2]
    }
    /// 3成分外積 (w は 0)。
    pub fn cross(&self, o: &Vec4) -> Vec4 {
        Vec4::new(
            self.v[1] * o.v[2] - self.v[2] * o.v[1],
            self.v[2] * o.v[0] - self.v[0] * o.v[2],
            self.v[0] * o.v[1] - self.v[1] * o.v[0],
            0.0,
        )
    }
    /// 4成分の符号反転。
    pub fn neg4(&self) -> Vec4 {
        Vec4::new(-self.v[0], -self.v[1], -self.v[2], -self.v[3])
    }
    /// xyz のみ符号反転 (w は保持)。
    pub fn neg3(&self) -> Vec4 {
        Vec4::new(-self.v[0], -self.v[1], -self.v[2], self.v[3])
    }
    /// 3成分の二乗長。
    pub fn length_squared3(&self) -> f32 {
        self.dot3(self)
    }
    /// 成分ごとの絶対値。
    pub fn abs4(&self) -> Vec4 {
        Vec4::new(self.v[0].abs(), self.v[1].abs(), self.v[2].abs(), self.v[3].abs())
    }
    /// 成分ごとの最小。
    pub fn min4(&self, o: &Vec4) -> Vec4 {
        Vec4::new(
            self.v[0].min(o.v[0]),
            self.v[1].min(o.v[1]),
            self.v[2].min(o.v[2]),
            self.v[3].min(o.v[3]),
        )
    }
    /// 成分ごとの最大。
    pub fn max4(&self, o: &Vec4) -> Vec4 {
        Vec4::new(
            self.v[0].max(o.v[0]),
            self.v[1].max(o.v[1]),
            self.v[2].max(o.v[2]),
            self.v[3].max(o.v[3]),
        )
    }
    /// a + (b - a) * t の4成分補間。
    pub fn interpolate4(a: &Vec4, b: &Vec4, t: f32) -> Vec4 {
        a.add(&b.sub(a).mul_scalar(t))
    }
    /// xyz を正規化する (w は保持)。長さ0の場合は原典同様に未定義寄りだが 0 除算を避けず素通しする。
    pub fn normalize3(&self) -> Vec4 {
        let len = self.length_squared3().sqrt();
        Vec4::new(self.v[0] / len, self.v[1] / len, self.v[2] / len, self.v[3])
    }
    /// xyz を正規化し、元の長さを返す版。正規化後のベクトルと長さの組。
    pub fn normalize_with_length3(&self) -> (Vec4, f32) {
        let len = self.length_squared3().sqrt();
        (Vec4::new(self.v[0] / len, self.v[1] / len, self.v[2] / len, self.v[3]), len)
    }
    /// 成分 idx の値を全成分へブロードキャストする。
    pub fn broadcast(&self, idx: usize) -> Vec4 {
        Vec4::all(self.v[idx])
    }
    /// w 成分へ 24bit 整数インデクスを格納する (ビットパターンとして保持)。
    pub fn set_int24w(&mut self, index: i32) {
        self.v[3] = f32::from_bits((index as u32) & 0x00ff_ffff);
    }
    /// w 成分に格納された整数インデクスを取り出す。
    pub fn int24w(&self) -> i32 {
        (self.v[3].to_bits() & 0x00ff_ffff) as i32
    }
    /// 絶対値最大の成分インデクス (xyz のみ)。
    pub fn major_axis3(&self) -> usize {
        let (ax, ay, az) = (self.v[0].abs(), self.v[1].abs(), self.v[2].abs());
        if ax >= ay && ax >= az {
            0
        } else if ay >= az {
            1
        } else {
            2
        }
    }
}

/// 小さい方を返す。
pub fn min2(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// 大きい方を返す。
pub fn max2(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// 軸平行境界ボックス。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
    /// 最小点。
    pub min: Vec4,
    /// 最大点。
    pub max: Vec4,
}

impl Aabb {
    /// 点を取り込む (min/max を拡張する)。
    pub fn include_point(&mut self, p: &Vec4) {
        self.min = self.min.min4(p);
        self.max = self.max.max4(p);
    }
    /// min <= max が全成分で成り立つか。
    pub fn is_valid(&self) -> bool {
        (0..4).all(|i| self.min.v[i] <= self.max.v[i])
    }
    /// 他の AABB を完全に含むか (境界含む、xyz で判定)。
    pub fn contains(&self, o: &Aabb) -> bool {
        (0..3).all(|i| self.min.v[i] <= o.min.v[i] && o.max.v[i] <= self.max.v[i])
    }
}

/// 回転 (3列) + 平行移動の変換。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// 回転行列の列0。
    pub col0: Vec4,
    /// 回転行列の列1。
    pub col1: Vec4,
    /// 回転行列の列2。
    pub col2: Vec4,
    /// 平行移動。
    pub translation: Vec4,
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

impl Transform {
    /// 単位変換。
    pub fn identity() -> Self {
        Self {
            col0: Vec4::new(1.0, 0.0, 0.0, 0.0),
            col1: Vec4::new(0.0, 1.0, 0.0, 0.0),
            col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
            translation: Vec4::zero(),
        }
    }
    /// 回転列 i を返す。
    pub fn column(&self, i: usize) -> Vec4 {
        match i {
            0 => self.col0,
            1 => self.col1,
            _ => self.col2,
        }
    }
    /// 方向ベクトルの回転 (平行移動なし、xyz のみ)。
    pub fn rotated_dir(&self, p: &Vec4) -> Vec4 {
        Vec4::new(
            self.col0.v[0] * p.v[0] + self.col1.v[0] * p.v[1] + self.col2.v[0] * p.v[2],
            self.col0.v[1] * p.v[0] + self.col1.v[1] * p.v[1] + self.col2.v[1] * p.v[2],
            self.col0.v[2] * p.v[0] + self.col1.v[2] * p.v[1] + self.col2.v[2] * p.v[2],
            p.v[3],
        )
    }
    /// 点の変換 (回転 + 平行移動、xyz のみ)。
    pub fn transformed_pos(&self, p: &Vec4) -> Vec4 {
        let r = self.rotated_dir(p);
        Vec4::new(r.v[0] + self.translation.v[0], r.v[1] + self.translation.v[1], r.v[2] + self.translation.v[2], p.v[3])
    }
    /// 逆回転による方向変換 (回転行列の転置適用、xyz のみ)。
    pub fn rotated_inverse_dir(&self, p: &Vec4) -> Vec4 {
        Vec4::new(self.col0.dot3(p), self.col1.dot3(p), self.col2.dot3(p), p.v[3])
    }
    /// 逆変換による点変換。
    pub fn transformed_inverse_pos(&self, p: &Vec4) -> Vec4 {
        self.rotated_inverse_dir(&p.sub(&self.translation))
    }
    /// self = inverse(b) * a の相対変換を合成する。
    pub fn set_mul_inverse_mul(a: &Transform, b: &Transform) -> Transform {
        // 回転: Rb^T * Ra (列は Rb^T * (Ra の列))
        let col0 = b.rotated_inverse_dir(&a.col0);
        let col1 = b.rotated_inverse_dir(&a.col1);
        let col2 = b.rotated_inverse_dir(&a.col2);
        let translation = b.transformed_inverse_pos(&a.translation);
        Transform { col0, col1, col2, translation }
    }
    /// 回転部分の転置 (平行移動は保持しない純回転としての転置列)。
    pub fn transposed_rotation(&self) -> Transform {
        Transform {
            col0: Vec4::new(self.col0.v[0], self.col1.v[0], self.col2.v[0], 0.0),
            col1: Vec4::new(self.col0.v[1], self.col1.v[1], self.col2.v[1], 0.0),
            col2: Vec4::new(self.col0.v[2], self.col1.v[2], self.col2.v[2], 0.0),
            translation: Vec4::zero(),
        }
    }
}

/// レイキャスト入力 (始点・終点)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeRayCastInput {
    /// 始点。
    pub from: Vec4,
    /// 終点。
    pub to: Vec4,
}

/// レイキャスト出力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRayCastOutput {
    /// 法線。
    pub normal: Vec4,
    /// ヒット割合 (初期値は呼び出し側が設定)。
    pub hit_fraction: f32,
    /// 形状キー。
    pub key: u32,
    /// 追加情報 (本体ヒット/キャップ種別など)。
    pub extra_info: i32,
}

impl Default for ShapeRayCastOutput {
    fn default() -> Self {
        Self { normal: Vec4::zero(), hit_fraction: 1.0, key: 0, extra_info: 0 }
    }
}

impl ShapeRayCastOutput {
    /// 形状キーを設定する。
    pub fn set_key(&mut self, key: u32) {
        self.key = key;
    }
}

/// 接触点 (位置・分離法線・距離は法線の w 成分に格納)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactPoint {
    /// 接触位置。
    pub position: Vec4,
    /// 分離法線 (w 成分が距離)。
    pub separating_normal: Vec4,
}

impl ContactPoint {
    /// 距離 (法線 w 成分) を返す。
    pub fn distance(&self) -> f32 {
        self.separating_normal.v[3]
    }
    /// 距離を設定する (法線 w 成分)。
    pub fn set_distance(&mut self, d: f32) {
        self.separating_normal.v[3] = d;
    }
    /// 接触点を反転する: 位置を法線方向へ距離ぶん進め、法線 xyz を反転する。
    pub fn flip(&mut self) {
        self.position = self.position.add_mul(&self.separating_normal, self.distance());
        self.separating_normal = self.separating_normal.neg3();
    }
}

/// モニタストリームのシーム: タイマコマンドの発火順序だけを記録する。
#[derive(Clone, Debug, Default)]
pub struct MonitorLog {
    /// 発火したコマンド名の列。
    pub commands: Vec<&'static str>,
}

impl MonitorLog {
    /// タイマコマンドを1件記録する。
    pub fn timer(&mut self, name: &'static str) {
        self.commands.push(name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec4_ops() {
        let a = Vec4::new(1.0, 2.0, 3.0, 4.0);
        let b = Vec4::new(5.0, 6.0, 7.0, 8.0);
        assert_eq!(a.dot3(&b), 38.0);
        assert_eq!(a.cross(&b), Vec4::new(-4.0, 8.0, -4.0, 0.0));
        assert_eq!(a.add_mul(&b, 2.0), Vec4::new(11.0, 14.0, 17.0, 20.0));
        assert_eq!(a.neg3(), Vec4::new(-1.0, -2.0, -3.0, 4.0));
        assert_eq!(Vec4::interpolate4(&a, &b, 0.5), Vec4::new(3.0, 4.0, 5.0, 6.0));
    }

    #[test]
    fn transform_roundtrip() {
        // z軸まわり90度回転 + 平行移動
        let t = Transform {
            col0: Vec4::new(0.0, 1.0, 0.0, 0.0),
            col1: Vec4::new(-1.0, 0.0, 0.0, 0.0),
            col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
            translation: Vec4::new(10.0, 20.0, 30.0, 0.0),
        };
        let p = Vec4::new(1.0, 0.0, 0.0, 0.0);
        let w = t.transformed_pos(&p);
        assert_eq!(w, Vec4::new(10.0, 21.0, 30.0, 0.0));
        assert_eq!(t.transformed_inverse_pos(&w), p);
        let rel = Transform::set_mul_inverse_mul(&t, &t);
        assert_eq!(rel.transformed_pos(&p), p);
    }

    #[test]
    fn contact_flip() {
        let mut cp = ContactPoint { position: Vec4::new(1.0, 0.0, 0.0, 0.0), separating_normal: Vec4::new(0.0, 1.0, 0.0, 0.5) };
        cp.flip();
        // w 成分も 4成分演算で進む: 0 + 0.5 * 0.5 = 0.25
        assert_eq!(cp.position, Vec4::new(1.0, 0.5, 0.0, 0.25));
        assert_eq!(cp.separating_normal, Vec4::new(0.0, -1.0, 0.0, 0.5));
    }
}
