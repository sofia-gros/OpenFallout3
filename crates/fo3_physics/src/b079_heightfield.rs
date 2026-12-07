//! B079 ハイトフィールド系: 形状構築・AABB 算出・三角形取得・キー問い合わせ・マルチスフィア AABB。
//!
//! 高さ取得やセル定数など外部依存は名前つきシーム (クロージャ/引数) として明示する。

use crate::b079_core::{Aabb, Transform, Vec4};

/// AABB 算出ユーティリティ (ledger-G029:36)。
/// 各軸の半extentを回転列へ掛け絶対値を取り、和へ余分半径を足して中心まわりの AABB を作る。
pub fn aabb_from_transform(
    local_to_world: &Transform,
    half_extents: &Vec4,
    center: &Vec4,
    extra_radius: f32,
    aabb_out: &mut Aabb,
) {
    let he0 = half_extents.broadcast(0);
    let he1 = half_extents.broadcast(1);
    let he2 = half_extents.broadcast(2);
    let mut c0 = he0.mul_comp(&local_to_world.column(0));
    let mut c1 = he1.mul_comp(&local_to_world.column(1));
    let mut c2 = he2.mul_comp(&local_to_world.column(2));
    c0 = c0.abs4();
    c1 = c1.abs4();
    c2 = c2.abs4();
    let extra = Vec4::all(extra_radius);
    c2 = c2.add(&extra);
    let mut max = c1.add(&c0);
    max = max.add(&c2);
    let mut min = max.neg4();
    let center_ws = local_to_world.transformed_pos(center);
    max = max.add(&center_ws);
    min = min.add(&center_ws);
    aabb_out.max = max;
    aabb_out.min = min;
}

/// ハイトフィールド構築情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct HeightFieldInfo {
    /// x 解像度。
    pub x_resolution: f32,
    /// z 解像度。
    pub z_resolution: f32,
    /// 投影種別。
    pub projection: i32,
    /// 最小高さ。
    pub min_height: f32,
    /// 最大高さ。
    pub max_height: f32,
    /// スケール。
    pub scale: Vec4,
}

/// サンプル型ハイトフィールド形状。
#[derive(Clone, Copy, Debug, Default)]
pub struct SampledHeightFieldShape {
    /// x 解像度 (整数)。
    pub x_res: i32,
    /// z 解像度 (整数)。
    pub z_res: i32,
    /// 投影種別。
    pub projection: i32,
    /// extent (構築時に計算)。
    pub extents: Vec4,
    /// 高さ中心。
    pub height_center: f32,
    /// スケール。
    pub scale: Vec4,
    /// 逆スケール。
    pub inverse_scale: Vec4,
    /// オフセット。
    pub offset: Vec4,
    /// 整数→浮動小数スケール。
    pub int_to_float_scale: Vec4,
}

/// ハイトフィールド形状の構築 (ledger-G029:33)。
/// `projection_offset_source` は投影オフセット元ベクトルを返す別関数のシーム。
pub fn sampled_height_field_new(info: &HeightFieldInfo, projection_offset_source: &dyn Fn() -> Vec4) -> SampledHeightFieldShape {
    let mut shape = SampledHeightFieldShape::default();
    shape.x_res = info.x_resolution as i32;
    shape.z_res = info.z_resolution as i32;
    shape.projection = info.projection;
    let mut extents = Vec4::new(info.x_resolution - 1.0, info.max_height - info.min_height, info.z_resolution - 1.0, 0.0);
    extents = extents.mul_comp(&info.scale);
    if info.min_height > info.max_height {
        shape.height_center = -1.0;
        extents.v[1] = -1.0;
    } else {
        shape.height_center = (info.max_height + info.min_height) * 0.5 * info.scale.y();
    }
    shape.extents = extents;
    shape.scale = info.scale;
    shape.inverse_scale = Vec4::new(1.0 / info.scale.x(), 1.0 / info.scale.y(), 1.0 / info.scale.z(), 0.0);
    let mut corrected = projection_offset_source().mul_comp(&info.scale);
    corrected.v[1] = 0.0;
    shape.offset = corrected;
    shape
}

/// ハイトフィールド形状の AABB (ledger-G029:34)。
/// extent.y が負の場合だけ全セル走査で高さ範囲を再計算し、中心と extent を更新する。
pub fn sampled_height_field_get_aabb(
    shape: &mut SampledHeightFieldShape,
    local_to_world: &Transform,
    tolerance: f32,
    out: &mut Aabb,
    get_height_at: &dyn Fn(i32, i32) -> f32,
) {
    let mut min_height = get_height_at(0, 0);
    let mut max_height = min_height;
    if shape.extents.y() < 0.0 {
        for i in 0..shape.x_res {
            for j in 0..shape.z_res {
                let z = get_height_at(i, j);
                min_height = min_height.min(z);
                max_height = max_height.max(z);
            }
        }
        min_height *= shape.int_to_float_scale.y();
        max_height *= shape.int_to_float_scale.y();
        let old_min = min_height;
        min_height = min_height.min(max_height);
        max_height = old_min.max(max_height);
        shape.height_center = (max_height + min_height) * 0.5;
        shape.extents.v[1] = max_height - min_height;
    }
    let mut center = shape.extents.mul_scalar(0.5);
    let half_extents = center;
    center.v[1] = shape.height_center;
    aabb_from_transform(local_to_world, &half_extents, &center, tolerance, out);
}

/// ハイトフィールドのセル情報 (三角形取得・キー問い合わせ用シーム)。
pub struct HeightFieldCells {
    /// セルスケール。
    pub scale: Vec4,
    /// オフセット。
    pub offset: Vec4,
    /// セル座標上限。
    pub limit: Vec4,
    /// x セル数。
    pub nx: u32,
    /// z セル数。
    pub nz: u32,
}

/// 三角形 (頂点3つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct HeightTriangle {
    /// 頂点 a。
    pub a: Vec4,
    /// 頂点 b。
    pub b: Vec4,
    /// 頂点 c。
    pub c: Vec4,
}

/// キーから三角形を取得する (ledger-G029:40)。
/// x = (key>>1)&0x7fff、z = key>>16。key の最下位ビットで2三角形のどちらかを選ぶ。
pub fn height_field_get_triangle(
    field: &HeightFieldCells,
    key: u32,
    get_height: &dyn Fn(u32, u32) -> f32,
) -> HeightTriangle {
    let x = (key >> 1) & 0x7fff;
    let z = key >> 16;
    let mk = |fx: f32, h: f32, fz: f32| Vec4::new(fx, h, fz, 0.0).mul_comp(&field.scale);
    let a = mk(x as f32, get_height(x, z), z as f32);
    let b = mk(x as f32, get_height(x, z + 1), (z + 1) as f32);
    let c = mk((x + 1) as f32, get_height(x + 1, z), z as f32);
    let d = mk((x + 1) as f32, get_height(x + 1, z + 1), (z + 1) as f32);
    if key & 1 == 0 {
        HeightTriangle { a, b, c }
    } else {
        HeightTriangle { a: d, b: c, c: b }
    }
}
