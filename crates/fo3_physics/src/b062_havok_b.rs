//! B062 Havok系その2：MOPP構築補助・6x6行列・平面・AABB・OBB照会範囲。
use crate::vec4::{Mat3, Transform, Vec4};

/// MOPPレイ照会の初期化結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct RayQuerySetup {
    /// 長さの逆数。
    pub inv_length: f32,
    /// スケール（全成分同値）。
    pub scale: Vec4,
    /// レイベクトル（差分の2倍）。
    pub ray_vector: Vec4,
    /// 入力トークン。
    pub input_token: u32,
    /// 出力トークン。
    pub output_token: u32,
    /// 要素インデックス初期値。
    pub element_index: i32,
}

/// レイ照会を初期化する：逆数、スケール、2倍した差分ベクトルを順に設定する。
pub fn setup_ray_query(seg_to: Vec4, to: Vec4, input: u32, output: u32, unit_scale: f32) -> RayQuerySetup {
    let inv_length = 1.0 / seg_to.w;
    let t = inv_length * unit_scale;
    let mut dir = Vec4::new(to.x - seg_to.x, to.y - seg_to.y, to.z - seg_to.z, 0.0);
    dir.x += dir.x;
    dir.y += dir.y;
    dir.z += dir.z;
    RayQuerySetup {
        inv_length,
        scale: Vec4::splat(t),
        ray_vector: Vec4::new(dir.x, dir.y, dir.z, to.w + to.w),
        input_token: input,
        output_token: output,
        element_index: 16,
    }
}

/// 球照会の初期化結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereQuerySetup {
    /// スケールの逆数。
    pub inverse_scale: f32,
    /// 境界半径。
    pub bounds_radius: f32,
    /// 球（中心差分の2倍、半径の2倍）。
    pub sphere: Vec4,
    /// 結果の要素インデックス初期値。
    pub result_index: i32,
}

/// 球照会を初期化する。
pub fn setup_sphere_query(origin: Vec4, sphere: Vec4, unit_scale: f32) -> SphereQuerySetup {
    let inverse_scale = 1.0 / origin.w;
    let mut point = Vec4::new(sphere.x - origin.x, sphere.y - origin.y, sphere.z - origin.z, 0.0);
    point.x += point.x;
    point.y += point.y;
    point.z += point.z;
    SphereQuerySetup {
        inverse_scale,
        bounds_radius: inverse_scale * unit_scale,
        sphere: Vec4::new(point.x, point.y, point.z, sphere.w + sphere.w),
        result_index: 16,
    }
}

/// 頂点群を4つずつ転置ブロック化する際の末尾ソース選択（残り1→bは先頭、2→cは先頭、3→dは先頭）。
pub fn mopp_tail_sources(remaining: i32) -> (i32, i32, i32) {
    // 既定は src+1, src+2, src+3。残り数で先頭へ差し替える。
    let (mut b, mut c, mut d) = (1, 2, 3);
    match remaining {
        1 => b = 0,
        2 => c = 0,
        3 => d = 0,
        _ => {}
    }
    (b, c, d)
}

/// 4頂点の転置（成分ごとに横並びにする）。
pub fn transpose4(v: &[Vec4; 4]) -> [Vec4; 4] {
    [
        Vec4::new(v[0].x, v[1].x, v[2].x, v[3].x),
        Vec4::new(v[0].y, v[1].y, v[2].y, v[3].y),
        Vec4::new(v[0].z, v[1].z, v[2].z, v[3].z),
        Vec4::new(v[0].w, v[1].w, v[2].w, v[3].w),
    ]
}

/// 変換した頂点群のAABBを半径＋許容分だけ膨らませて返す。
pub fn shape_aabb(transform: &Transform, vertices: &[Vec4], radius: f32, tolerance: f32) -> (Vec4, Vec4) {
    let mut min = Vec4::splat(3.40282e38);
    let mut max = Vec4::splat(-3.40282e38);
    for v in vertices {
        let p = transform.apply(*v);
        min = Vec4::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z), min.w.min(p.w));
        max = Vec4::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z), max.w.max(p.w));
    }
    let r = radius + tolerance;
    (min.sub(Vec4::splat(r)), max.add(Vec4::splat(r)))
}

/// 6次元ベクトル（線形＋角）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Vector6 {
    /// 線形成分。
    pub linear: Vec4,
    /// 角成分。
    pub angular: Vec4,
}

/// 6x6行列（3x3ブロック4つ）によるベクトル変換。
pub fn multiply_matrix6(blocks: &[[Mat3; 2]; 2], v: &Vector6) -> Vector6 {
    let first = blocks[0][0].rotate(v.linear);
    let mut linear = blocks[0][1].rotate(v.angular);
    let second = blocks[1][0].rotate(v.linear);
    let mut angular = blocks[1][1].rotate(v.angular);
    linear = linear.add(first);
    angular = angular.add(second);
    Vector6 { linear, angular }
}

/// 3点から平面を作る：辺の外積を正規化し、距離は第1点との内積。
pub fn plane_from_points(v0: Vec4, v1: Vec4, v2: Vec4) -> (Vec4, f32) {
    let e0 = v0.sub(v1);
    let e1 = v1.sub(v2);
    // 辺は XYZ のみで引く。
    let e0 = Vec4::new(e0.x, e0.y, e0.z, 0.0);
    let e1 = Vec4::new(e1.x, e1.y, e1.z, 0.0);
    let mut plane = e0.cross3(e1);
    let l2 = plane.x * plane.x + plane.y * plane.y + plane.z * plane.z;
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    plane = plane.mul(inv);
    let d = plane.dot3(v0);
    (plane, d)
}

/// 平行四辺形ノードの4隅（キャッシュ付き）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SheetNode {
    /// 中心。
    pub center: Vec4,
    /// X方向の半幅ベクトル量。
    pub extent_x: f32,
    /// Y方向の半幅ベクトル量。
    pub extent_y: f32,
    /// 向き。
    pub orientation: Mat3,
    /// 汚れフラグ。
    pub dirty: bool,
    /// キャッシュした4隅。
    pub cache: [Vec4; 4],
}

/// 隅を計算する：汚れていなければキャッシュを返し、そうでなければ再計算して保存する。
pub fn sheet_corners(node: &mut SheetNode) -> [Vec4; 4] {
    if !node.dirty {
        return node.cache;
    }
    let a = node.orientation.rotate(Vec4::new(node.extent_x, 0.0, 0.0, 0.0));
    let b = node.orientation.rotate(Vec4::new(0.0, 0.0, node.extent_y, 0.0));
    let mut out = [Vec4::default(); 4];
    out[3] = node.center.sub(a).add(b);
    out[2] = node.center.sub(a).sub(b);
    out[1] = node.center.add(a).sub(b);
    out[0] = node.center.add(a).add(b);
    node.cache = out;
    node.dirty = false;
    out
}

/// 直方体の面（法線＋距離）。
#[derive(Clone, Copy, Debug, Default)]
pub struct BoxPlane {
    /// 法線。
    pub normal: Vec4,
    /// 距離。
    pub distance: f32,
}

/// 直方体の3面を作る：軸と中心から平面を設定する。
pub fn box_planes(center: Vec4, axes: &[Vec4; 3]) -> [BoxPlane; 3] {
    let mut planes = [BoxPlane::default(); 3];
    for (i, axis) in axes.iter().enumerate() {
        planes[i].normal = *axis;
        planes[i].distance = center.y * axis.y + center.x * axis.x + center.z * axis.z;
    }
    planes
}

/// OBB照会の整数範囲。
#[derive(Clone, Copy, Debug, Default)]
pub struct ObbQueryRange {
    /// X下限（上位へ寄せた値）。
    pub x_lo: i32,
    /// X上限。
    pub x_hi: i32,
    /// Y下限。
    pub y_lo: i32,
    /// Y上限。
    pub y_hi: i32,
    /// Z下限。
    pub z_lo: i32,
    /// Z上限。
    pub z_hi: i32,
    /// X中点。
    pub x_m: i32,
    /// Y中点。
    pub y_m: i32,
    /// Z中点。
    pub z_m: i32,
    /// 半径。
    pub radius: i32,
}

/// OBBのワールドAABBから照会整数範囲を計算する。
pub fn mopp_obb_range(extent: Vec4, transform: &Transform, radius: f32, offset: Vec4, scale: f32) -> ObbQueryRange {
    let he = [extent.broadcast(0), extent.broadcast(1), extent.broadcast(2)];
    let mut cols = [Vec4::default(); 3];
    for i in 0..3 {
        cols[i] = he[i].mul(1.0).mul(0.0).add(transform.rotation.column(i).mul(he[i].x));
        // broadcast後の成分は全て同値なので列ベクトルへスカラー倍する。
        cols[i] = transform.rotation.column(i).mul(extent.get(i)).abs();
    }
    let mut max = cols[1].add(cols[0]).add(cols[2]);
    max = max.add(Vec4::splat(radius));
    let min = max.neg();
    let max = max.add(transform.translation);
    let min = min.add(transform.translation);
    let to_int = |v: f32| v as i32; // 高速整数化（切り捨て）
    let x_lo = to_int((min.x - offset.x) * scale) - 1;
    let x_hi = to_int((max.x - offset.x) * scale) + 1;
    let y_lo = to_int((min.y - offset.y) * scale) - 1;
    let y_hi = to_int((max.y - offset.y) * scale) + 1;
    let z_lo = to_int((min.z - offset.z) * scale) - 1;
    let z_hi = to_int((max.z - offset.z) * scale) + 1;
    let radius_i = to_int((extent.length3() + radius) * scale) + 1;
    ObbQueryRange {
        x_lo: x_lo >> 16,
        x_hi: (x_hi >> 16) + 1,
        y_lo: y_lo >> 16,
        y_hi: (y_hi >> 16) + 1,
        z_lo: z_lo >> 16,
        z_hi: (z_hi >> 16) + 1,
        x_m: ((x_lo + x_hi) >> 1) >> 16,
        y_m: ((y_lo + y_hi) >> 1) >> 16,
        z_m: ((z_lo + z_hi) >> 1) >> 16,
        radius: (radius_i >> 16) + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plane_from_z_points() {
        let (n, d) = plane_from_points(
            Vec4::new(0.0, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 1.0, 0.0, 0.0),
        );
        // e0=(-1,0,0), e1=(0,-1,0) → cross=(0,0,1), d=0
        assert_eq!(n, Vec4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(d, 0.0);
    }
    #[test]
    fn aabb_expands() {
        let t = Transform {
            rotation: Mat3 {
                col0: Vec4::new(1.0, 0.0, 0.0, 0.0),
                col1: Vec4::new(0.0, 1.0, 0.0, 0.0),
                col2: Vec4::new(0.0, 0.0, 1.0, 0.0),
            },
            translation: Vec4::default(),
        };
        let (min, max) = shape_aabb(&t, &[Vec4::new(1.0, 2.0, 3.0, 0.0)], 0.5, 0.25);
        assert_eq!(min, Vec4::new(0.25, 1.25, 2.25, -0.75));
        assert_eq!(max, Vec4::new(1.75, 2.75, 3.75, 0.75));
    }
    #[test]
    fn ray_setup_doubles_dir() {
        let q = setup_ray_query(Vec4::new(0.0, 0.0, 0.0, 2.0), Vec4::new(1.0, 0.0, 0.0, 3.0), 7, 9, 10.0);
        assert_eq!(q.inv_length, 0.5);
        assert_eq!(q.ray_vector, Vec4::new(2.0, 0.0, 0.0, 6.0));
        assert_eq!(q.element_index, 16);
    }
    #[test]
    fn tail_sources() {
        assert_eq!(mopp_tail_sources(1), (0, 2, 3));
        assert_eq!(mopp_tail_sources(2), (1, 0, 3));
        assert_eq!(mopp_tail_sources(3), (1, 2, 0));
        assert_eq!(mopp_tail_sources(0), (1, 2, 3));
    }
}
