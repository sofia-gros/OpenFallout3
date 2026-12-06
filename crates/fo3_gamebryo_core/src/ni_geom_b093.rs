//! 幾何の小物: 浮動小数列比較、3 点からの平面、中央値選択、
//! テクスチャ寸法レベル、3 成分クランプ、平行移動付き点変換、
//! 視錐台平面の構築、拡大した点列加算のモデル。
//!
//! 浮動小数列比較: 先頭から比べ、最初に差が出た要素で -1 / 1、
//! 全て等しければ 0。
//!
//! 3 点からの平面: 辺1 = p1 - p0、辺2 = p2 - p1 とし、
//! 法線 = 辺1 x 辺2、距離 = 法線 . p0 を格納する。
//!
//! 中央値選択: 比較シームで lo / mid / hi の 3 頂点を比べ、
//! 原典の分岐順そのままで中央の頂点番号を返す。
//!
//! テクスチャ寸法レベル: 大きい方の辺で 0x400 / 0x200 / 0x100 /
//! 0x80 の段階に分ける (レベル 4 / 3 / 2 / 1、それ未満は 0)。
//!
//! 3 成分クランプ: 各成分が 1.0 より大きければ 1.0 にする
//! (下限側の処理はない)。
//!
//! 点変換: p = scale * (rot * p) + t とし、自分の scale へ
//! 変換側 scale を掛ける。
//!
//! 視錐台平面: 変換の列ベクトルを direction / up / right とし、近平面・遠平面を作る。
//! 直交射影では左右上下が平行平面、透視では原点を通る
//! 斜め平面になる (係数式は原典通り)。
//! 平面の作り方は (法線, 通る点) から定数項 d = -(法線 . 点) と
//! する標準形でモデル化する (構築そのものは検証段の対象)。
//! 拡大した点列加算: dest[i] += src[i] * scale を件数分。

/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

fn sub(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: Vec3f, b: Vec3f) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 浮動小数列の辞書式比較。
pub fn compare_float_arrays(a: &[f32], b: &[f32], count: usize) -> i32 {
    for i in 0..count {
        if a[i] < b[i] {
            return -1;
        }
        if a[i] > b[i] {
            return 1;
        }
    }
    0
}

/// 3 点から作る平面 (法線と距離)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneFromPoints {
    /// 法線。
    pub normal: Vec3f,
    /// 距離 (法線 . p0)。
    pub distance: f32,
}

/// 3 点から平面を構築する。
pub fn plane_from_points(p0: Vec3f, p1: Vec3f, p2: Vec3f) -> PlaneFromPoints {
    let edge1 = sub(p1, p0);
    let edge2 = sub(p2, p1);
    let normal = cross(edge1, edge2);
    let distance = dot(normal, p0);
    PlaneFromPoints { normal, distance }
}

/// 3 頂点の中央値を返す (比較はシーム)。
pub fn median_of_three(
    indices: &[u16],
    lo: i32,
    hi: i32,
    compare: &mut dyn FnMut(u16, u16) -> i32,
    ctx: u8,
) -> u16 {
    let _ = ctx;
    let mid = (lo + hi) >> 1;
    let at = |i: i32| indices[i as usize];
    if compare(at(lo), at(mid)) < 0 {
        if compare(at(mid), at(hi)) < 0 {
            return at(mid);
        }
        if compare(at(lo), at(hi)) < 0 {
            return at(hi);
        }
        return at(lo);
    }
    if compare(at(lo), at(hi)) < 0 {
        return at(lo);
    }
    if compare(at(mid), at(hi)) < 0 {
        return at(hi);
    }
    at(mid)
}

/// テクスチャ寸法レベル (0..=4)。
pub fn texture_size_level(width: u32, height: u32) -> u32 {
    let size = if height > width { height } else { width };
    if size >= 0x400 {
        4
    } else if size >= 0x200 {
        3
    } else if size >= 0x100 {
        2
    } else if size >= 0x80 {
        1
    } else {
        0
    }
}

/// 3 成分を上限 1.0 でクランプする。
pub fn clamp_three_to_one(values: &mut [f32; 3]) {
    for v in values.iter_mut() {
        if *v > 1.0 {
            *v = 1.0;
        }
    }
}

/// 点列へ拡大した点列を加える。
pub fn add_scaled_points(dest: &mut [Vec3f], scale: f32, src: &[Vec3f], count: usize) {
    for i in 0..count {
        for c in 0..3 {
            dest[i][c] += src[i][c] * scale;
        }
    }
}

/// 変換 (回転 3x3 を列優先の 9 成分 + 位置 + スケール)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointTransform {
    /// 回転成分 m00..m22 (行優先格納、適用は行列 x ベクトル)。
    pub rot: [[f32; 3]; 3],
    /// 平行移動。
    pub translation: Vec3f,
    /// スケール。
    pub scale: f32,
}

/// 変換される点とスケールの所有者。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformablePoint {
    /// 点。
    pub point: Vec3f,
    /// スケール。
    pub scale: f32,
}

impl TransformablePoint {
    /// p = scale * (rot * p) + t、scale *= 変換側 scale。
    pub fn transform_point(&mut self, xf: &PointTransform) {
        let p = self.point;
        let rotated = [
            xf.rot[0][0] * p[0] + xf.rot[0][1] * p[1] + xf.rot[0][2] * p[2],
            xf.rot[1][0] * p[0] + xf.rot[1][1] * p[1] + xf.rot[1][2] * p[2],
            xf.rot[2][0] * p[0] + xf.rot[2][1] * p[1] + xf.rot[2][2] * p[2],
        ];
        self.point = [
            xf.scale * rotated[0] + xf.translation[0],
            xf.scale * rotated[1] + xf.translation[1],
            xf.scale * rotated[2] + xf.translation[2],
        ];
        self.scale = xf.scale * self.scale;
    }
}

/// 視錐台パラメータ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frustum {
    /// 左。
    pub left: f32,
    /// 右。
    pub right: f32,
    /// 上。
    pub top: f32,
    /// 下。
    pub bottom: f32,
    /// 近距離。
    pub near_distance: f32,
    /// 遠距離。
    pub far_distance: f32,
    /// 直交射影か。
    pub orthographic: bool,
}

/// 平面 (法線 x,y,z と定数項 d)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrustumPlane {
    /// 法線。
    pub normal: Vec3f,
    /// 定数項 (-(法線 . 通る点))。
    pub d: f32,
}

fn make_plane(normal: Vec3f, point: Vec3f) -> FrustumPlane {
    FrustumPlane { normal, d: -dot(normal, point) }
}

fn scale_vec(v: Vec3f, s: f32) -> Vec3f {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn add_vec(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn neg_vec(v: Vec3f) -> Vec3f {
    [-v[0], -v[1], -v[2]]
}

/// 視錐台と変換から 6 平面を構築する。
/// 変換の回転は列ベクトルが direction / up / right になる形で渡す。
pub fn frustum_planes_from(
    frustum: &Frustum,
    position: Vec3f,
    direction: Vec3f,
    up: Vec3f,
    right: Vec3f,
) -> [FrustumPlane; 6] {
    let mut data = [FrustumPlane::default(); 6];
    let point = add_vec(position, scale_vec(direction, frustum.near_distance));
    data[0] = make_plane(direction, point);
    let point = add_vec(position, scale_vec(direction, frustum.far_distance));
    data[1] = make_plane(neg_vec(direction), point);
    if frustum.orthographic {
        let point = add_vec(position, scale_vec(right, frustum.left));
        data[2] = make_plane(right, point);
        let point = add_vec(position, scale_vec(right, frustum.right));
        data[3] = make_plane(neg_vec(right), point);
        let point = add_vec(position, scale_vec(up, frustum.top));
        data[4] = make_plane(neg_vec(up), point);
        let point = add_vec(position, scale_vec(up, frustum.bottom));
        data[5] = make_plane(up, point);
    } else {
        let inverse = 1.0f32 / (1.0f32 + frustum.left * frustum.left).sqrt();
        let coefficient = -frustum.left * inverse;
        let normal = add_vec(scale_vec(direction, coefficient), scale_vec(right, inverse));
        data[2] = make_plane(normal, position);

        let inverse = 1.0f32 / (1.0f32 + frustum.right * frustum.right).sqrt();
        let coefficient = frustum.right * inverse;
        let opposite = -inverse;
        let normal = add_vec(scale_vec(direction, coefficient), scale_vec(right, opposite));
        data[3] = make_plane(normal, position);

        let inverse = 1.0f32 / (1.0f32 + frustum.top * frustum.top).sqrt();
        let coefficient = inverse * frustum.top;
        let opposite = -inverse;
        let normal = add_vec(scale_vec(direction, coefficient), scale_vec(up, opposite));
        data[4] = make_plane(normal, position);

        let inverse = 1.0f32 / (1.0f32 + frustum.bottom * frustum.bottom).sqrt();
        let coefficient = -frustum.bottom * inverse;
        let normal = add_vec(scale_vec(direction, coefficient), scale_vec(up, inverse));
        data[5] = make_plane(normal, position);
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_arrays() {
        assert_eq!(compare_float_arrays(&[1.0, 2.0], &[1.0, 3.0], 2), -1);
        assert_eq!(compare_float_arrays(&[1.0, 4.0], &[1.0, 3.0], 2), 1);
        assert_eq!(compare_float_arrays(&[1.0, 3.0], &[1.0, 3.0], 2), 0);
        assert_eq!(compare_float_arrays(&[9.0], &[1.0], 0), 0);
    }

    #[test]
    fn plane_from_axis_points() {
        // p0=(0,0,0) p1=(1,0,0) p2=(1,1,0): edge1=(1,0,0) edge2=(0,1,0)
        // normal=(0,0,1), distance=0
        let plane = plane_from_points([0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
        assert_eq!(plane.normal, [0.0, 0.0, 1.0]);
        assert_eq!(plane.distance, 0.0);
        // p0=(1,2,3): distance = (0,0,1).p0 = 3
        let plane = plane_from_points([1.0, 2.0, 3.0], [2.0, 2.0, 3.0], [2.0, 3.0, 3.0]);
        assert_eq!(plane.normal, [0.0, 0.0, 1.0]);
        assert_eq!(plane.distance, 3.0);
    }

    #[test]
    fn median_picks_middle_value() {
        // 頂点番号そのものが順序値: lo=0,hi=2 -> mid=1
        let indices = [10u16, 30u16, 20u16];
        let result = median_of_three(&indices, 0, 2, &mut |a, b| (a as i32) - (b as i32), 0);
        // 値 10,30,20 の中央は 20
        assert_eq!(result, 20);
        let indices = [30u16, 10u16, 20u16];
        let result = median_of_three(&indices, 0, 2, &mut |a, b| (a as i32) - (b as i32), 0);
        assert_eq!(result, 20);
    }

    #[test]
    fn texture_levels() {
        assert_eq!(texture_size_level(1024, 10), 4);
        assert_eq!(texture_size_level(512, 10), 3);
        assert_eq!(texture_size_level(10, 256), 2);
        assert_eq!(texture_size_level(128, 10), 1);
        assert_eq!(texture_size_level(127, 10), 0);
    }

    #[test]
    fn clamp_only_above_one() {
        let mut v = [2.0f32, 0.5, -3.0];
        clamp_three_to_one(&mut v);
        assert_eq!(v, [1.0, 0.5, -3.0]);
    }

    #[test]
    fn add_scaled() {
        let mut dest = [[1.0f32, 2.0, 3.0]];
        add_scaled_points(&mut dest, 2.0, &[[0.5, 1.0, 1.5]], 1);
        assert_eq!(dest, [[2.0, 4.0, 6.0]]);
    }

    #[test]
    fn transform_point_identity_rotation() {
        let mut tp = TransformablePoint { point: [1.0, 2.0, 3.0], scale: 2.0 };
        let xf = PointTransform {
            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [10.0, 20.0, 30.0],
            scale: 3.0,
        };
        tp.transform_point(&xf);
        assert_eq!(tp.point, [13.0, 26.0, 39.0]);
        assert_eq!(tp.scale, 6.0);
    }

    #[test]
    fn frustum_ortho_planes() {
        let frustum = Frustum {
            left: -2.0,
            right: 2.0,
            top: 3.0,
            bottom: -3.0,
            near_distance: 1.0,
            far_distance: 10.0,
            orthographic: true,
        };
        let planes = frustum_planes_from(
            &frustum,
            [0.0; 3],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        // 近平面: 法線 (0,0,1), 点 (0,0,1) -> d = -1
        assert_eq!(planes[0], FrustumPlane { normal: [0.0, 0.0, 1.0], d: -1.0 });
        // 遠平面: 法線 (0,0,-1), 点 (0,0,10) -> d = 10
        assert_eq!(planes[1], FrustumPlane { normal: [0.0, 0.0, -1.0], d: 10.0 });
        // 左 (直交): 法線 right=(1,0,0), 点 (-2,0,0) -> d = 2
        assert_eq!(planes[2], FrustumPlane { normal: [1.0, 0.0, 0.0], d: 2.0 });
        // 下 (直交): 法線 up=(0,1,0), 点 (0,-3,0) -> d = 3
        assert_eq!(planes[5], FrustumPlane { normal: [0.0, 1.0, 0.0], d: 3.0 });
    }

    #[test]
    fn frustum_perspective_left_plane() {
        let frustum = Frustum {
            left: -1.0,
            right: 1.0,
            top: 1.0,
            bottom: -1.0,
            near_distance: 1.0,
            far_distance: 10.0,
            orthographic: false,
        };
        let planes = frustum_planes_from(
            &frustum,
            [0.0; 3],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        // left=-1: inverse = 1/sqrt(2), coefficient = 1/sqrt(2)
        // normal = dir * (1/sqrt2) + right * (1/sqrt2) = (0.7071, 0, 0.7071), d = 0
        let inv = std::f32::consts::FRAC_1_SQRT_2;
        assert!((planes[2].normal[0] - inv).abs() < 1e-6);
        assert!((planes[2].normal[2] - inv).abs() < 1e-6);
        assert_eq!(planes[2].d, 0.0);
    }
}
