//! B075 下書き: GSK 接触まわりのベクトル計算群。
//!
//! 4成分ベクトルと回転 (3x3 行列) の基礎演算、支持半径の合算、
//! 角度誤差でスケールされた分離速度、AABB への隅点拡張、
//! ワールド空間での接触点再計算を収める。いずれも計算トレース
//! (条件評価・演算順序・定数) を原典どおりに写した下書きであり、
//! 検証は後段フェーズで行う。

/// 4成分ベクトル (xyz が空間成分、w が補助成分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl Vec4 {
    /// 成分を指定して作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// 添字 (0..=3) で成分を読む。
    pub fn get(&self, i: usize) -> f32 {
        [self.x, self.y, self.z, self.w][i]
    }
    /// xyz の差 (w は第1引数のものを保つ形ではなく 0 側の慣習に従い引数 b の w を引く)。
    pub fn sub4(&self, b: &Vec4) -> Vec4 {
        Vec4::new(self.x - b.x, self.y - b.y, self.z - b.z, self.w - b.w)
    }
    /// xyz の和。
    pub fn add4(&self, b: &Vec4) -> Vec4 {
        Vec4::new(self.x + b.x, self.y + b.y, self.z + b.z, self.w + b.w)
    }
    /// 全成分にスカラを掛ける。
    pub fn mul4(&self, s: f32) -> Vec4 {
        Vec4::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    /// self + b * s (xyz と w の全成分)。
    pub fn add_mul4(&self, s: f32, b: &Vec4) -> Vec4 {
        Vec4::new(
            self.x + b.x * s,
            self.y + b.y * s,
            self.z + b.z * s,
            self.w + b.w * s,
        )
    }
    /// self - b * s。
    pub fn sub_mul4(&self, s: f32, b: &Vec4) -> Vec4 {
        Vec4::new(
            self.x - b.x * s,
            self.y - b.y * s,
            self.z - b.z * s,
            self.w - b.w * s,
        )
    }
    /// xyz の外積 (w は 0)。
    pub fn cross3(&self, b: &Vec4) -> Vec4 {
        Vec4::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
            0.0,
        )
    }
    /// xyz の内積。
    pub fn dot3(&self, b: &Vec4) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    /// xyz の符号反転 (w はそのまま)。
    pub fn neg3(&self) -> Vec4 {
        Vec4::new(-self.x, -self.y, -self.z, self.w)
    }
    /// 全成分の符号反転。
    pub fn neg4(&self) -> Vec4 {
        Vec4::new(-self.x, -self.y, -self.z, -self.w)
    }
    /// xyz の長さの二乗。
    pub fn length_squared3(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// xyz を正規化する (長さ二乗が 0 のとき逆数は 0 になり全成分 0 へ潰れる。w も同じ倍率)。
    pub fn normalize3(&self) -> Vec4 {
        let l2 = self.length_squared3();
        let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
        self.mul4(inv)
    }
    /// (1 - t) * a + t * b の線形補間 (全成分)。
    pub fn interpolate4(a: &Vec4, b: &Vec4, t: f32) -> Vec4 {
        let s = 1.0 - t;
        Vec4::new(
            s * a.x + t * b.x,
            s * a.y + t * b.y,
            s * a.z + t * b.z,
            s * a.w + t * b.w,
        )
    }
}

/// 回転行列 (列ベクトル 3 本 + 平行移動)。列が基底ベクトル。
#[derive(Clone, Copy, Debug, Default)]
pub struct Transform {
    /// 第0列。
    pub col0: Vec4,
    /// 第1列。
    pub col1: Vec4,
    /// 第2列。
    pub col2: Vec4,
    /// 平行移動 (w 成分は位置の補助値)。
    pub translation: Vec4,
}

impl Transform {
    /// 方向ベクトルを回転させる (平行移動なし、w は 0)。
    pub fn rotate_dir(&self, v: &Vec4) -> Vec4 {
        Vec4::new(
            self.col0.x * v.x + self.col1.x * v.y + self.col2.x * v.z,
            self.col0.y * v.x + self.col1.y * v.y + self.col2.y * v.z,
            self.col0.z * v.x + self.col1.z * v.y + self.col2.z * v.z,
            0.0,
        )
    }
    /// 点を変換する (回転 + 平行移動)。
    pub fn transform_point(&self, v: &Vec4) -> Vec4 {
        let r = self.rotate_dir(v);
        Vec4::new(
            r.x + self.translation.x,
            r.y + self.translation.y,
            r.z + self.translation.z,
            v.w,
        )
    }
    /// 逆回転で方向を戻す (転置行列との積、w は 0)。
    pub fn rotate_inverse_dir(&self, v: &Vec4) -> Vec4 {
        Vec4::new(self.col0.dot3(v), self.col1.dot3(v), self.col2.dot3(v), 0.0)
    }
    /// 逆変換で点を戻す ((v - translation) を逆回転)。
    pub fn transform_inverse_point(&self, v: &Vec4) -> Vec4 {
        self.rotate_inverse_dir(&v.sub4(&self.translation))
    }
    /// 相対変換 self^-1 * other を作る。
    pub fn relative_to(&self, other: &Transform) -> Transform {
        Transform {
            col0: self.rotate_inverse_dir(&other.col0),
            col1: self.rotate_inverse_dir(&other.col1),
            col2: self.rotate_inverse_dir(&other.col2),
            translation: self.transform_inverse_point(&other.translation),
        }
    }
}

/// 軸平行境界ボックス (最小点と最大点)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb {
    /// 最小点。
    pub min: Vec4,
    /// 最大点。
    pub max: Vec4,
}

/// 支持半径の合算: 2 本の稜ベクトル a, b と方向 s の外積の長さに
/// 各物体のスケールを掛けて合計し、併せて s と d の内積を返す。
/// 長さは倍精度で平方根を取る (原典の sqrt 呼び出し順序どおり)。
pub fn support_radius_sum(
    edge_a: &Vec4,
    edge_b: &Vec4,
    s: &Vec4,
    d: &Vec4,
    scale0: f32,
    scale1: f32,
) -> (f32, f32) {
    let c1 = edge_a.cross3(s);
    let c2 = edge_b.cross3(s);
    let l1 = ((c1.x as f64 * c1.x as f64 + c1.y as f64 * c1.y as f64 + c1.z as f64 * c1.z as f64)
        as f32)
        .sqrt();
    let r1 = l1 * scale0;
    let l2 = ((c2.x as f64 * c2.x as f64 + c2.y as f64 * c2.y as f64 + c2.z as f64 * c2.z as f64)
        as f32)
        .sqrt();
    let r2 = l2 * scale1;
    let out_sum = r2 + r1;
    let out_dot = d.y * s.y + s.x * d.x + d.z * s.z;
    (out_dot, out_sum)
}

/// 掃引変換の要約 (重心の両端。w 成分が基準時刻と逆時間幅を持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweptTransform {
    /// 時刻 0 側の重心 (w は基準時刻)。
    pub center_of_mass0: Vec4,
    /// 時刻 1 側の重心 (w は逆時間幅)。
    pub center_of_mass1: Vec4,
}

impl SweptTransform {
    /// 時刻 t に対する補間係数 ((t - 基準時刻) * 逆時間幅)。
    pub fn interpolation_value(&self, t: f32) -> f32 {
        (t - self.center_of_mass0.w) * self.center_of_mass1.w
    }
}

/// 角度誤差スケール係数 (原典の倍精度定数)。
pub const ANGULAR_ERROR_FACTOR: f64 = 1.2000000476837158;

/// 1 剛体ぶんの角速度寄与: 補間した重心から分離点への腕と角度差の外積を
/// 分離法線へ射影し、符号に応じて係数で乗じるか除くかを切り替える。
/// 戻り値は分離速度への加算量 (倍精度で返す)。
fn angular_part(
    swept: &SweptTransform,
    separating_point: &Vec4,
    separating_normal: &Vec4,
    delta_angle: &Vec4,
    t: f32,
    is_b: bool,
) -> f64 {
    let rel_t = swept.interpolation_value(t);
    let mass_center = Vec4::interpolate4(&swept.center_of_mass0, &swept.center_of_mass1, rel_t);
    let rel_pos = separating_point.sub4(&mass_center);
    let arm = delta_angle.cross3(&rel_pos);
    let ang_vel = arm.dot3(separating_normal) as f64;
    if is_b {
        if ang_vel >= 0.0 {
            -ang_vel * ANGULAR_ERROR_FACTOR
        } else {
            -ang_vel / ANGULAR_ERROR_FACTOR
        }
    } else if ang_vel <= 0.0 {
        ang_vel * ANGULAR_ERROR_FACTOR
    } else {
        ang_vel / ANGULAR_ERROR_FACTOR
    }
}

/// 分離速度の計算: 線形時間情報の反転と分離法線の内積を基礎に、
/// A 側・B 側の角速度寄与を非対称な係数規則で加減する。
pub fn separating_velocity(
    swept_a: &SweptTransform,
    swept_b: &SweptTransform,
    separating_point: &Vec4,
    separating_normal: &Vec4,
    linear_tim_info: &Vec4,
    delta_angles: &[Vec4; 2],
    t: f32,
) -> f32 {
    let lin_vel = linear_tim_info.neg4();
    let mut velocity = separating_normal.dot3(&lin_vel);
    velocity = (velocity as f64
        + angular_part(swept_a, separating_point, separating_normal, &delta_angles[0], t, false))
        as f32;
    velocity = (velocity as f64
        + angular_part(swept_b, separating_point, separating_normal, &delta_angles[1], t, true))
        as f32;
    velocity
}

/// AABB への隅点拡張: 半径ベクトルと方向の成分積を作り、変換して、
/// 最小点は成分ごとの最小、最大点は成分ごとの最大で広げる (w も含む)。
pub fn expand_aabb_by_corner(half_extents: &Vec4, dir: &Vec4, t: &Transform, aabb: &mut Aabb) {
    let p = Vec4::new(
        half_extents.x * dir.x,
        half_extents.y * dir.y,
        half_extents.z * dir.z,
        0.0,
    );
    let v = t.transform_point(&p);
    aabb.min.x = if aabb.min.x < v.x { aabb.min.x } else { v.x };
    aabb.min.y = if aabb.min.y < v.y { aabb.min.y } else { v.y };
    aabb.min.z = if aabb.min.z < v.z { aabb.min.z } else { v.z };
    aabb.min.w = if aabb.min.w < v.w { aabb.min.w } else { v.w };
    aabb.max.x = if aabb.max.x > v.x { aabb.max.x } else { v.x };
    aabb.max.y = if aabb.max.y > v.y { aabb.max.y } else { v.y };
    aabb.max.z = if aabb.max.z > v.z { aabb.max.z } else { v.z };
    aabb.max.w = if aabb.max.w > v.w { aabb.max.w } else { v.w };
}

/// GSK の次元情報と最近接点の要約 (接触点再計算の入力)。
#[derive(Clone, Debug, Default)]
pub struct GskCache {
    /// A 側の単体次元。
    pub dim_a: i32,
    /// B 側の単体次元。
    pub dim_b: i32,
    /// A 側の頂点列。
    pub vertices_a: Vec<Vec4>,
    /// A 座標系で表した B 側の頂点列。
    pub vertices_b_in_a: Vec<Vec4>,
    /// A 側の最近接点。
    pub closest_point_a: Vec4,
}

/// 接触の再計算に必要な形状解決のシーム (分離法線と距離を求める本体は別行の担当)。
pub trait GskSolver {
    /// A 座標系での分離法線 (w に距離) を返す。
    fn solve(&mut self, cache: &GskCache, a_tb: &Transform) -> Vec4;
}

/// ワールド空間での接触点・法線の再計算。
/// 相対変換を作り、解いた分離法線を A の回転でワールドへ戻し、
/// 次元に応じて選んだ点から距離ぶん法線方向へ戻し、相対変換の逆で写す。
/// 法線の w には距離から両形状の半径を引いた値を入れる。
pub fn recalculate_contact<S: GskSolver>(
    solver: &mut S,
    world_t_b: &Transform,
    world_t_a: &Transform,
    cache: &GskCache,
    radius_a: f32,
    radius_b: f32,
) -> (Vec4, Vec4) {
    let a_tb = world_t_a.relative_to(world_t_b);
    let separating_normal = solver.solve(cache, &a_tb);
    let mut normal_out = world_t_a.rotate_dir(&separating_normal);
    let distance = separating_normal.w;
    let point_in_a = if cache.dim_a == 1 {
        cache.vertices_a[0]
    } else if cache.dim_b == 1 {
        let p = cache.vertices_b_in_a[0];
        p.add_mul4(distance, &separating_normal)
    } else {
        cache.closest_point_a
    };
    let point_in_a = point_in_a.sub_mul4(distance, &separating_normal);
    let point_out = a_tb.transform_inverse_point(&point_in_a);
    normal_out.w = distance - radius_a - radius_b;
    (normal_out, point_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 支持半径: a=(1,0,0), b=(0,1,0), s=(0,0,1) の外積長は共に 1。
    #[test]
    fn support_radius_sum_unit() {
        let (dot, sum) = support_radius_sum(
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(0.0, 1.0, 0.0, 0.0),
            &Vec4::new(0.0, 0.0, 1.0, 0.0),
            &Vec4::new(1.0, 2.0, 3.0, 0.0),
            2.0,
            3.0,
        );
        assert_eq!(sum, 5.0);
        assert_eq!(dot, 3.0);
    }

    /// 分離速度: 線形項のみ (角度差ゼロ) では -lin と法線の内積。
    #[test]
    fn separating_velocity_linear_only() {
        let swept = SweptTransform {
            center_of_mass0: Vec4::default(),
            center_of_mass1: Vec4::new(0.0, 0.0, 0.0, 1.0),
        };
        let v = separating_velocity(
            &swept,
            &swept,
            &Vec4::default(),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(-2.0, 0.0, 0.0, 0.0),
            &[Vec4::default(), Vec4::default()],
            0.5,
        );
        assert_eq!(v, 2.0);
    }

    /// AABB 拡張: 恒等変換で隅点 (1,2,3) が最大側へ入る。
    #[test]
    fn expand_aabb_identity() {
        let t = Transform {
            col0: Vec4::new(1.0, 0.0, 0.0, 0.0),
            col1: Vec4::new(0.0, 1.0, 0.0, 0.0),
            col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
            translation: Vec4::default(),
        };
        let mut aabb = Aabb::default();
        expand_aabb_by_corner(
            &Vec4::new(1.0, 2.0, 3.0, 0.0),
            &Vec4::new(1.0, 1.0, 1.0, 0.0),
            &t,
            &mut aabb,
        );
        assert_eq!(aabb.max, Vec4::new(1.0, 2.0, 3.0, 0.0));
        assert_eq!(aabb.min, Vec4::default());
    }
}
