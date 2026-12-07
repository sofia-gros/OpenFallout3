//! B080 共通基盤: 4成分ベクトル・四元数回転・回転行列・変換・AABB・色。
//!
//! 演算順序と対象成分は台帳トレースに一致させる。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// 成分 [x, y, z, w]。
    pub v: [f32; 4],
}
impl Vec4 {
    /// 生成する。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { v: [x, y, z, w] } }
    /// ゼロ。
    pub fn zero() -> Self { Self { v: [0.0; 4] } }
    /// x 成分。
    pub fn x(&self) -> f32 { self.v[0] }
    /// y 成分。
    pub fn y(&self) -> f32 { self.v[1] }
    /// z 成分。
    pub fn z(&self) -> f32 { self.v[2] }
    /// w 成分。
    pub fn w(&self) -> f32 { self.v[3] }
    /// 成分ごとの加算。
    pub fn add4(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[0]+o.v[0], self.v[1]+o.v[1], self.v[2]+o.v[2], self.v[3]+o.v[3]) }
    /// 成分ごとの減算 (4成分)。
    pub fn sub4(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[0]-o.v[0], self.v[1]-o.v[1], self.v[2]-o.v[2], self.v[3]-o.v[3]) }
    /// スカラ乗算 (4成分)。
    pub fn mul4(&self, s: f32) -> Vec4 { Vec4::new(self.v[0]*s, self.v[1]*s, self.v[2]*s, self.v[3]*s) }
    /// 成分ごとの乗算。
    pub fn mul_comp(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[0]*o.v[0], self.v[1]*o.v[1], self.v[2]*o.v[2], self.v[3]*o.v[3]) }
    /// self + o * s (4成分)。
    pub fn add_mul4(&self, o: &Vec4, s: f32) -> Vec4 { Vec4::new(self.v[0]+o.v[0]*s, self.v[1]+o.v[1]*s, self.v[2]+o.v[2]*s, self.v[3]+o.v[3]*s) }
    /// self - o * s (4成分)。
    pub fn sub_mul4(&self, o: &Vec4, s: f32) -> Vec4 { Vec4::new(self.v[0]-o.v[0]*s, self.v[1]-o.v[1]*s, self.v[2]-o.v[2]*s, self.v[3]-o.v[3]*s) }
    /// 3成分内積。
    pub fn dot3(&self, o: &Vec4) -> f32 { self.v[0]*o.v[0] + self.v[1]*o.v[1] + self.v[2]*o.v[2] }
    /// 4成分内積。
    pub fn dot4(&self, o: &Vec4) -> f32 { self.v[0]*o.v[0] + self.v[1]*o.v[1] + self.v[2]*o.v[2] + self.v[3]*o.v[3] }
    /// 3成分外積 (w=0)。
    pub fn cross(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[1]*o.v[2]-self.v[2]*o.v[1], self.v[2]*o.v[0]-self.v[0]*o.v[2], self.v[0]*o.v[1]-self.v[1]*o.v[0], 0.0) }
    /// 4成分符号反転。
    pub fn neg4(&self) -> Vec4 { Vec4::new(-self.v[0], -self.v[1], -self.v[2], -self.v[3]) }
    /// 4成分二乗長。
    pub fn length_squared4(&self) -> f32 { self.dot4(self) }
    /// 3成分二乗長。
    pub fn length_squared3(&self) -> f32 { self.dot3(self) }
    /// 3成分長。
    pub fn length3(&self) -> f32 { self.length_squared3().sqrt() }
    /// 3成分正規化 (w は保持)。長さ0なら不変。
    pub fn normalize3(&self) -> Vec4 {
        let l = self.length_squared3();
        if l == 0.0 { return *self; }
        let inv = 1.0 / l.sqrt();
        Vec4::new(self.v[0]*inv, self.v[1]*inv, self.v[2]*inv, self.v[3])
    }
    /// 長さを返しつつ3成分正規化する。
    pub fn normalize_with_length3(&mut self) -> f32 {
        let l = self.length3();
        if l != 0.0 { let inv = 1.0 / l; self.v[0]*=inv; self.v[1]*=inv; self.v[2]*=inv; }
        l
    }
    /// 線形補間 a + (b-a)*t (4成分)。
    pub fn interpolate4(a: &Vec4, b: &Vec4, t: f32) -> Vec4 {
        Vec4::new(a.v[0]+(b.v[0]-a.v[0])*t, a.v[1]+(b.v[1]-a.v[1])*t, a.v[2]+(b.v[2]-a.v[2])*t, a.v[3]+(b.v[3]-a.v[3])*t)
    }
    /// 3成分の水平和。
    pub fn horizontal_add3(&self) -> f32 { self.v[0] + self.v[1] + self.v[2] }
    /// 成分ごとの最小 (4成分)。
    pub fn min4(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[0].min(o.v[0]), self.v[1].min(o.v[1]), self.v[2].min(o.v[2]), self.v[3].min(o.v[3])) }
    /// 成分ごとの最大 (4成分)。
    pub fn max4(&self, o: &Vec4) -> Vec4 { Vec4::new(self.v[0].max(o.v[0]), self.v[1].max(o.v[1]), self.v[2].max(o.v[2]), self.v[3].max(o.v[3])) }
    /// 全3成分を同一値にする (w は保持しない: トレースの setAll3 は xyz のみだが呼び出し側で w を別途扱う)。
    pub fn all3(s: f32) -> Vec4 { Vec4::new(s, s, s, 0.0) }
}

/// 軸・角度から作る四元数回転。
#[derive(Clone, Copy, Debug)]
pub struct Quat {
    /// (x, y, z, w)。
    pub q: [f32; 4],
}
impl Quat {
    /// 軸と角度 (ラジアン) から生成する。
    pub fn from_axis_angle(axis: &Vec4, angle: f32) -> Self {
        let half = angle * 0.5;
        let s = half.sin();
        Self { q: [axis.v[0]*s, axis.v[1]*s, axis.v[2]*s, half.cos()] }
    }
    /// 単位四元数。
    pub fn identity() -> Self { Self { q: [0.0, 0.0, 0.0, 1.0] } }
    /// ベクトルを回転する (xyz を回転し w は入力を保持)。
    pub fn rotate(&self, v: &Vec4) -> Vec4 {
        let (x, y, z, w) = (self.q[0], self.q[1], self.q[2], self.q[3]);
        let uv = Vec4::new(y*v.v[2]-z*v.v[1], z*v.v[0]-x*v.v[2], x*v.v[1]-y*v.v[0], 0.0);
        let uuv = Vec4::new(y*uv.v[2]-z*uv.v[1], z*uv.v[0]-x*uv.v[2], x*uv.v[1]-y*uv.v[0], 0.0);
        Vec4::new(v.v[0] + 2.0*(w*uv.v[0]+uuv.v[0]), v.v[1] + 2.0*(w*uv.v[1]+uuv.v[1]), v.v[2] + 2.0*(w*uv.v[2]+uuv.v[2]), v.v[3])
    }
    /// 2つの四元数から回転行列の列を作るための合成 (self * o)。
    pub fn mul(&self, o: &Quat) -> Quat {
        let (x1,y1,z1,w1) = (self.q[0],self.q[1],self.q[2],self.q[3]);
        let (x2,y2,z2,w2) = (o.q[0],o.q[1],o.q[2],o.q[3]);
        Quat { q: [w1*x2+x1*w2+y1*z2-z1*y2, w1*y2-x1*z2+y1*w2+z1*x2, w1*z2+x1*y2-y1*x2+z1*w2, w1*w2-x1*x2-y1*y2-z1*z2] }
    }
}

/// 回転行列 (列3本)。
#[derive(Clone, Copy, Debug)]
pub struct Rotation {
    /// 列 0,1,2。
    pub cols: [Vec4; 3],
}
impl Default for Rotation { fn default() -> Self { Self::identity() } }
impl Rotation {
    /// 単位行列。
    pub fn identity() -> Self { Self { cols: [Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0), Vec4::new(0.0,0.0,1.0,0.0)] } }
    /// 列 i を返す。
    pub fn column(&self, i: usize) -> Vec4 { self.cols[i] }
    /// 方向ベクトルを回転する: col0*x + col1*y + col2*z。
    pub fn rotate_dir(&self, v: &Vec4) -> Vec4 {
        Vec4::new(
            self.cols[0].v[0]*v.v[0] + self.cols[1].v[0]*v.v[1] + self.cols[2].v[0]*v.v[2],
            self.cols[0].v[1]*v.v[0] + self.cols[1].v[1]*v.v[1] + self.cols[2].v[1]*v.v[2],
            self.cols[0].v[2]*v.v[0] + self.cols[1].v[2]*v.v[1] + self.cols[2].v[2]*v.v[2],
            v.v[3])
    }
    /// 逆回転 (転置) で方向を回転する。
    pub fn rotate_inverse_dir(&self, v: &Vec4) -> Vec4 {
        Vec4::new(self.cols[0].dot3(v), self.cols[1].dot3(v), self.cols[2].dot3(v), v.v[3])
    }
    /// 四元数から作る。
    pub fn from_quat(q: &Quat) -> Self {
        let (x,y,z,w) = (q.q[0],q.q[1],q.q[2],q.q[3]);
        Self { cols: [
            Vec4::new(1.0-2.0*(y*y+z*z), 2.0*(x*y+z*w), 2.0*(x*z-y*w), 0.0),
            Vec4::new(2.0*(x*y-z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z+x*w), 0.0),
            Vec4::new(2.0*(x*z+y*w), 2.0*(y*z-x*w), 1.0-2.0*(x*x+y*y), 0.0),
        ] }
    }
    /// 合成 self * o (列は self が o の列を回転)。
    pub fn mul_rot(&self, o: &Rotation) -> Rotation {
        Rotation { cols: [self.rotate_dir(&o.cols[0]), self.rotate_dir(&o.cols[1]), self.rotate_dir(&o.cols[2])] }
    }
}

/// 変換 (回転+平行移動)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Transform {
    /// 回転。
    pub rotation: Rotation,
    /// 平行移動。
    pub translation: Vec4,
}
impl Transform {
    /// 単位変換。
    pub fn identity() -> Self { Self { rotation: Rotation::identity(), translation: Vec4::zero() } }
    /// 点を変換する: rotation * p + translation。
    pub fn transform_pos(&self, p: &Vec4) -> Vec4 { self.rotation.rotate_dir(p).add4(&self.translation) }
    /// 点を逆変換する。
    pub fn inverse_transform_pos(&self, p: &Vec4) -> Vec4 { self.rotation.rotate_inverse_dir(&p.sub4(&self.translation)) }
    /// 合成 self * o。
    pub fn mul_tf(&self, o: &Transform) -> Transform {
        Transform { rotation: self.rotation.mul_rot(&o.rotation), translation: self.transform_pos(&o.translation) }
    }
    /// 逆変換を掛ける: self^-1 * o。
    pub fn inverse_mul(&self, o: &Transform) -> Transform {
        let rot = Rotation { cols: [
            Vec4::new(self.rotation.cols[0].v[0], self.rotation.cols[1].v[0], self.rotation.cols[2].v[0], 0.0),
            Vec4::new(self.rotation.cols[0].v[1], self.rotation.cols[1].v[1], self.rotation.cols[2].v[1], 0.0),
            Vec4::new(self.rotation.cols[0].v[2], self.rotation.cols[1].v[2], self.rotation.cols[2].v[2], 0.0),
        ] };
        Transform { rotation: rot.mul_rot(&o.rotation), translation: rot.rotate_dir(&o.translation.sub4(&self.translation)) }
    }
}

/// AABB。
#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb {
    /// 最小点。
    pub min: Vec4,
    /// 最大点。
    pub max: Vec4,
}

/// 方向ベクトルに対する垂直ベクトルを作る。
///
/// 本バンドルの垂直化トレース (最小絶対成分の軸と入れ替えて符号反転) に従う。
pub fn calculate_perpendicular_vector(v: &Vec4) -> Vec4 {
    let ax = v.v[0].abs(); let ay = v.v[1].abs(); let az = v.v[2].abs();
    let (mut i, mut j, mut k) = (0usize, 1usize, 2usize);
    let mut smallest = ax;
    if ay < smallest { smallest = ay; j = 0; i = 1; }
    if az < smallest { k = i; }
    let mut out = Vec4::zero();
    out.v[j] = v.v[k];
    out.v[k] = -v.v[j];
    out
}

/// 浮動小数色 (r,g,b,a) を 0xAARRGGBB に詰める。
pub fn color_from_rgba(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let c = |x: f32| -> u32 { (x.clamp(0.0, 1.0) * 255.0) as u32 };
    (c(a) << 24) | (c(r) << 16) | (c(g) << 8) | c(b)
}

/// 色定数: 赤。
pub const COLOR_RED: u32 = 0xffff0000;
/// 色定数: 緑。
pub const COLOR_GREEN: u32 = 0xff00ff00;
/// 色定数: 青。
pub const COLOR_BLUE: u32 = 0xff0000ff;
/// 色定数: 黄。
pub const COLOR_YELLOW: u32 = 0xffffff00;
/// 色定数: 白。
pub const COLOR_WHITE: u32 = 0xffffffff;
/// 色定数: 75%灰。
pub const COLOR_GREY75: u32 = 0xffbfbfbf;

/// 線描画ハンドラ (シーム)。
pub trait LineHandler {
    /// 線分を描く。
    fn display_line(&mut self, a: &Vec4, b: &Vec4, color: u32, id: i32);
}

/// 記録用ハンドラ (テスト用)。
#[derive(Clone, Debug, Default)]
pub struct RecordedLines {
    /// 記録した線分 (始点, 終点, 色, id)。
    pub lines: Vec<(Vec4, Vec4, u32, i32)>,
}
impl LineHandler for RecordedLines {
    fn display_line(&mut self, a: &Vec4, b: &Vec4, color: u32, id: i32) { self.lines.push((*a, *b, color, id)); }
}

/// 容量フラグ付き配列の容量を取り出す。
pub fn capacity_of(capacity_and_flags: u32) -> u32 { capacity_and_flags & 0x3fff_ffff }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perp_is_orthogonal() {
        let v = Vec4::new(1.0, 0.0, 0.0, 0.0);
        let p = calculate_perpendicular_vector(&v);
        assert_eq!(v.dot3(&p), 0.0);
    }
    #[test]
    fn color_pack() {
        assert_eq!(color_from_rgba(1.0, 0.0, 0.0, 1.0), 0xffff0000);
        assert_eq!(color_from_rgba(1.0, 1.0, 0.0, 1.0), 0xffffff00);
    }
    #[test]
    fn quat_rotate_z90() {
        let q = Quat::from_axis_angle(&Vec4::new(0.0, 0.0, 1.0, 0.0), std::f32::consts::FRAC_PI_2);
        let r = q.rotate(&Vec4::new(1.0, 0.0, 0.0, 5.0));
        assert!(r.x().abs() < 1e-5 && (r.y() - 1.0).abs() < 1e-5 && r.w() == 5.0);
    }
}
