//! 有向境界ボックス（OBB）の下書き：ワールド境界の更新、軸への射影、
//! レイとの交差判定。

/// 3次元ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Vec3 {
    /// 成分から作る。
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 加算。
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    /// 減算。
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    /// スカラー倍。
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    /// 外積。
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    /// 成分アクセス（0=x, 1=y, 2=z）。
    pub fn get(self, i: usize) -> f32 {
        [self.x, self.y, self.z][i]
    }
}

/// 3x3 行列（列ベクトル3本で保持）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mat3 {
    /// 列0。
    pub col0: Vec3,
    /// 列1。
    pub col1: Vec3,
    /// 列2。
    pub col2: Vec3,
}

impl Mat3 {
    /// ベクトルへ行列を適用する（列の線形結合）。
    pub fn apply(self, v: Vec3) -> Vec3 {
        self.col0
            .scale(v.x)
            .add(self.col1.scale(v.y))
            .add(self.col2.scale(v.z))
    }
    /// 列を取り出す。
    pub fn col(self, i: usize) -> Vec3 {
        [self.col0, self.col1, self.col2][i]
    }
}

/// 変換（回転・平行移動・均等スケール）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// 回転。
    pub rotation: Mat3,
    /// 平行移動。
    pub translation: Vec3,
    /// スケール。
    pub scale: f32,
}

/// OBB の状態。ローカル中心・軸・拡がりと、ワールド版を保持する。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Obb {
    /// ローカル中心。
    pub center: Vec3,
    /// ローカル軸（3本）。
    pub axes: [Vec3; 3],
    /// ローカル拡がり。
    pub extents: [f32; 3],
    /// ワールド中心。
    pub world_center: Vec3,
    /// ワールド軸（3本）。
    pub world_axes: [Vec3; 3],
    /// ワールド拡がり。
    pub world_extents: [f32; 3],
}

impl Obb {
    /// ワールド境界を更新する。ワールド中心は
    /// スケール×（回転×中心）＋平行移動、ワールド軸は回転×軸、
    /// ワールド拡がりは拡がり×スケール。
    pub fn update_world_bounds(&mut self, xform: &Transform) {
        self.world_center = xform
            .rotation
            .apply(self.center)
            .scale(xform.scale)
            .add(xform.translation);
        for i in 0..3 {
            self.world_axes[i] = xform.rotation.apply(self.axes[i]);
            self.world_extents[i] = self.extents[i] * xform.scale;
        }
    }
}

/// 軸への射影。法線ベクトル（軸×長さ成分を持つ）を正規化相当に処理し、
/// いずれかの成分が閾値以下なら対応する軸そのものを返す。そうでなければ
/// 入力点から中心を引いたベクトルを各軸へ射影し、軸長の2乗で割り、
/// 最後に正規化シーム相当（ここでは値そのまま）を返す。
pub fn project_onto_axes(
    input: Vec3,
    center: Vec3,
    axis_vectors: [Vec3; 3],
    axis_lengths: [f32; 3],
    threshold: f32,
) -> Vec3 {
    let norm = Vec3::new(axis_lengths[0], axis_lengths[1], axis_lengths[2]);
    if norm.x <= threshold {
        return axis_vectors[0];
    }
    if norm.y <= threshold {
        return axis_vectors[1];
    }
    if norm.z <= threshold {
        return axis_vectors[2];
    }
    let d = input.sub(center);
    Vec3::new(
        d.dot(axis_vectors[0]) / (axis_lengths[0] * axis_lengths[0]),
        d.dot(axis_vectors[1]) / (axis_lengths[1] * axis_lengths[1]),
        d.dot(axis_vectors[2]) / (axis_lengths[2] * axis_lengths[2]),
    )
}

/// レイと OBB の交差判定。近端は最小値、遠端は最大値で初期化し、各軸で
/// スラブ法の区間を更新する。方向成分がほぼ 0 の軸では射影が拡がりを
/// 超えたら不一致。区間が逆転するか遠端が負なら 0、最後まで残れば 1。
pub fn intersect_ray(obb: &Obb, origin: Vec3, dir: Vec3) -> i32 {
    let mut near_t = f32::MIN;
    let mut far_t = f32::MAX;
    let extents = [
        obb.extents[0].abs(),
        obb.extents[1].abs(),
        obb.extents[2].abs(),
    ];
    let delta = obb.center.sub(origin);
    for i in 0..3 {
        let axis = obb.axes[i];
        let p = delta.dot(axis);
        let q = dir.dot(axis);
        if q.abs() > 1.000_000_011_686_097_4e-07 {
            let inv = 1.0 / q;
            let mut t1 = (extents[i] + p) * inv;
            let mut t2 = (p - extents[i]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            if near_t < t1 {
                near_t = t1;
            }
            if t2 < far_t {
                far_t = t2;
            }
            if near_t > far_t || far_t < 0.0 {
                return 0;
            }
        } else if p.abs() > extents[i] {
            return 0;
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_transform() -> Transform {
        Transform {
            rotation: Mat3 {
                col0: Vec3::new(1.0, 0.0, 0.0),
                col1: Vec3::new(0.0, 1.0, 0.0),
                col2: Vec3::new(0.0, 0.0, 1.0),
            },
            translation: Vec3::new(10.0, 0.0, 0.0),
            scale: 2.0,
        }
    }

    #[test]
    fn world_bounds() {
        let mut obb = Obb {
            center: Vec3::new(1.0, 2.0, 3.0),
            axes: [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            extents: [1.0, 2.0, 3.0],
            ..Default::default()
        };
        obb.update_world_bounds(&identity_transform());
        assert_eq!(obb.world_center, Vec3::new(12.0, 4.0, 6.0));
        assert_eq!(obb.world_extents, [2.0, 4.0, 6.0]);
        assert_eq!(obb.world_axes[1], Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn ray_hit_and_miss() {
        let obb = Obb {
            center: Vec3::new(0.0, 0.0, 0.0),
            axes: [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            extents: [1.0, 1.0, 1.0],
            ..Default::default()
        };
        assert_eq!(
            intersect_ray(&obb, Vec3::new(-5.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            1
        );
        assert_eq!(
            intersect_ray(&obb, Vec3::new(-5.0, 3.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            0
        );
        assert_eq!(
            intersect_ray(&obb, Vec3::new(5.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            0
        );
    }

    #[test]
    fn project_threshold_branch() {
        let axes = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let out = project_onto_axes(
            Vec3::new(2.0, 3.0, 4.0),
            Vec3::new(0.0, 0.0, 0.0),
            axes,
            [0.0, 5.0, 5.0],
            0.001,
        );
        assert_eq!(out, axes[0]);
        let out2 = project_onto_axes(
            Vec3::new(2.0, 3.0, 4.0),
            Vec3::new(0.0, 0.0, 0.0),
            axes,
            [2.0, 2.0, 2.0],
            0.001,
        );
        assert_eq!(out2, Vec3::new(0.5, 0.75, 1.0));
    }
}
