//! 形状構築・境界・メッシュ変換の下書き。
use crate::nw_b094_vec::{V4, HK_SCALE, UNIT_SCALE};

/// 008ee9e0 の分類結果（広い軸がある場合のカプセル化パラメータ）。
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeClassify {
    pub wide: bool,
    pub diameter: f32,
    pub radius: f32,
    pub z: f32,
    pub axis: u8,
}
/// 008ee9e0 後段の分類: x か y が z より大きければ wide。
/// flags の向き（axis: 0=x 優位, 1=y 優位）に応じて diameter/radius/z を選ぶ。
pub fn classify_extents(extents: V4, flipped: bool) -> ShapeClassify {
    let wide = extents.x > extents.z || extents.y > extents.z;
    if !wide {
        return ShapeClassify {
            wide: false,
            diameter: extents.z + extents.z,
            radius: (extents.x + extents.y) * 0.5,
            z: extents.z,
            axis: 0,
        };
    }
    if flipped {
        if extents.x > extents.y {
            let (radius, z) = if extents.y < extents.z { (extents.y, extents.z) } else { (extents.z, extents.y) };
            ShapeClassify { wide: true, diameter: 2.0 * extents.x, radius, z, axis: 0 }
        } else {
            let (radius, z) = if extents.x < extents.z { (extents.x, extents.z) } else { (extents.z, extents.x) };
            ShapeClassify { wide: true, diameter: 2.0 * extents.y, radius, z, axis: 1 }
        }
    } else {
        ShapeClassify { wide: true, diameter: extents.z + extents.z, radius: (extents.x + extents.y) * 0.5, z: extents.z, axis: 0 }
    }
}

/// 008ee9e0 の既定寸法（ノードが無い場合）: scale を掛けた (23, 17.5, 64)。
pub fn default_extents(scale: f32, flag96: bool) -> V4 {
    let s = if flag96 { 1.0 } else { scale };
    V4::new(23.0 * s, 17.5 * s, 64.0 * s, 0.0)
}

/// 008f7730: 頂点を係数（シーム）倍し、三角形インデックスを 3 つずつ u16 で並べる。
pub fn build_mesh_arrays(
    verts: &[V4],
    tris: &[(i32, i32, i32)],
    scale: f32,
) -> Option<(Vec<V4>, Vec<u16>)> {
    if verts.is_empty() || tris.is_empty() {
        return None;
    }
    let vertices: Vec<V4> = verts.iter().map(|v| V4::new(scale * v.x, scale * v.y, scale * v.z, v.w)).collect();
    let mut indices = Vec::with_capacity(tris.len() * 3);
    for t in tris {
        indices.push(t.0 as u16);
        indices.push(t.1 as u16);
        indices.push(t.2 as u16);
    }
    Some((vertices, indices))
}

/// 境界の半分サイズと中心（008f9580 / 008f96c0 共通の計算）。
pub fn half_extents(low: V4, high: V4) -> (V4, V4) {
    let mut half = high.sub4(&low);
    half = half.mul4(0.5);
    let center = low.add4(&half);
    (half, center)
}
/// 008f9580: 中心を求め、半分サイズに単位換算係数を掛けた変換平行移動を作る。
pub fn bounds_transform_translation(low: V4, high: V4) -> V4 {
    let (half, _) = half_extents(low, high);
    half.mul4(UNIT_SCALE)
}
/// 008f96c0: 位置（変換係数倍）を中心に、半分サイズで対称な箱を作る。
pub fn symmetric_box(low: V4, high: V4, pose: V4) -> (V4, V4) {
    let (half, _) = half_extents(low, high);
    let pos = V4::new(
        (pose.x as f64 * HK_SCALE) as f32,
        (pose.y as f64 * HK_SCALE) as f32,
        (pose.z as f64 * HK_SCALE) as f32,
        (pose.w as f64 * HK_SCALE) as f32,
    );
    let lo = V4::new(-half.x, -half.y, -half.z, -half.w).add4(&pos);
    let hi = half.add4(&pos);
    (lo, hi)
}

/// 008fece0 のコピー元。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopySrc {
    pub a: i32,
    pub b: i32,
    pub vecs: [V4; 6],
    pub f_b0: f32,
    pub byte_b4: u8,
    pub byte_b5: u8,
    pub clamp_field: f32,
}
/// 008fece0 のコピー先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopyDst {
    pub a: i32,
    pub a_copy: i32,
    pub b: i32,
    pub b_copy: i32,
    pub vecs: [V4; 6],
    pub vec_b0_from_a0: V4,
    pub f_c0: f32,
    pub byte_d0: u8,
    pub byte_d1: u8,
    pub clamp_field: f32,
}
/// 008fece0: 作業領域を経由して 6 本のベクトルをずらして写し、最後に 1000 でクランプする。
pub fn copy_transform_block(src: &CopySrc) -> CopyDst {
    let mut d = CopyDst::default();
    d.a = src.a;
    d.a_copy = d.a;
    d.b = src.b;
    d.b_copy = d.b;
    // work.common/second を経由する順序をそのまま写す。
    d.vecs[0] = src.vecs[0];
    d.vecs[1] = src.vecs[1];
    d.vecs[2] = src.vecs[2];
    d.vecs[3] = src.vecs[3];
    d.vecs[4] = src.vecs[4];
    d.vec_b0_from_a0 = src.vecs[4];
    d.vecs[5] = src.vecs[5];
    d.f_c0 = src.f_b0;
    d.byte_d0 = src.byte_b4;
    d.byte_d1 = src.byte_b5;
    d.clamp_field = src.clamp_field;
    if d.clamp_field > 1000.0 {
        d.clamp_field = 1000.0;
    }
    d
}

/// 008ea810 の素材抽出結果。
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceInfo {
    pub material: i32,
    pub layer: i32,
    pub flag_a: bool,
    pub flag_b: bool,
}
/// 008ea810: 現在素材が 15 なら何もしない。キー -1 なら形状情報から、
/// そうでなく層が 0x11 でなければ素材情報（シーム値）から素材とフラグを取り出す。
/// 最後に素材が 32 のまま、または取り出した素材が 15 の時だけ確定する。
pub fn extract_surface(
    current_material: i32,
    key: i32,
    layer: i32,
    shape_info: Option<u32>,
    mapped_info: Option<u32>,
) -> Option<SurfaceInfo> {
    if current_material == 15 {
        return None;
    }
    let mut mat = 32;
    let mut flag_b = false;
    let mut flag_a = false;
    if key == -1 {
        if let Some(info) = shape_info {
            mat = if (info & 0x1f) < 0x1f { (info & 0x1f) as i32 } else { 0x1f };
            flag_b = ((info >> 6) & 1) != 0;
            flag_a = ((info >> 5) & 1) != 0;
        }
    } else if layer != 0x11 {
        if let Some(info) = mapped_info {
            mat = if info < 0x1f { info as i32 } else { 0x1f };
            flag_b = ((info >> 6) & 1) != 0;
            flag_a = ((info >> 5) & 1) != 0;
        }
    }
    if current_material == 32 || mat == 15 {
        Some(SurfaceInfo { material: mat, layer, flag_a, flag_b })
    } else {
        None
    }
}

/// 008ea4f0: 命中した時、z を fraction 分だけ戻す計算。
pub fn pick_z_after_hit(z: f32, hit_fraction: f32) -> f32 {
    let fraction = 1.0 - hit_fraction;
    fraction * 25.0 + z
}
/// 008ea4f0: 採取点はコピー後に z を 25 引く。
pub fn pick_target_z(z: f32) -> f32 {
    z - 25.0
}

/// 008ea1f0: 位置（シーム、無い場合はゼロシーム）から局所変換済みベクトルを引く。
pub fn offset_difference(pos: Option<V4>, local: V4) -> V4 {
    let p = pos.unwrap_or(V4::default());
    p.sub4(&local)
}

/// 008e9fc0: 対象がある時だけ、ハンドル源（無ければ 0 扱いのシーム値）の xyz と
/// 引数 f を w にしたベクトルを書き込む。
pub fn write_indexed_vector(has_target: bool, src: Option<V4>, f: f32) -> Option<V4> {
    if !has_target {
        return None;
    }
    let s = src.unwrap_or(V4::default());
    Some(V4::new(s.x, s.y, s.z, f))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classify_narrow() {
        let c = classify_extents(V4::new(2.0, 3.0, 10.0, 0.0), false);
        assert!(!c.wide);
        assert_eq!(c.diameter, 20.0);
        assert_eq!(c.radius, 2.5);
    }
    #[test]
    fn classify_wide_x() {
        let c = classify_extents(V4::new(10.0, 3.0, 4.0, 0.0), true);
        assert!(c.wide);
        assert_eq!(c.diameter, 20.0);
        assert_eq!(c.radius, 3.0);
        assert_eq!(c.z, 4.0);
    }
    #[test]
    fn default_extents_values() {
        assert_eq!(default_extents(2.0, false), V4::new(46.0, 35.0, 128.0, 0.0));
        assert_eq!(default_extents(2.0, true), V4::new(23.0, 17.5, 64.0, 0.0));
    }
    #[test]
    fn mesh_arrays() {
        let r = build_mesh_arrays(&[V4::new(1.0, 2.0, 3.0, 0.0)], &[(0, 0, 0)], 2.0).unwrap();
        assert_eq!(r.0[0], V4::new(2.0, 4.0, 6.0, 0.0));
        assert_eq!(r.1, vec![0u16, 0, 0]);
        assert!(build_mesh_arrays(&[], &[(0, 0, 0)], 1.0).is_none());
    }
    #[test]
    fn half_and_symmetric() {
        let (h, c) = half_extents(V4::new(0.0, 0.0, 0.0, 0.0), V4::new(4.0, 6.0, 8.0, 0.0));
        assert_eq!(h, V4::new(2.0, 3.0, 4.0, 0.0));
        assert_eq!(c, V4::new(2.0, 3.0, 4.0, 0.0));
    }
    #[test]
    fn copy_clamps() {
        let mut s = CopySrc::default();
        s.clamp_field = 1500.0;
        assert_eq!(copy_transform_block(&s).clamp_field, 1000.0);
    }
    #[test]
    fn surface_extract() {
        let r = extract_surface(32, -1, 1, Some(0x40 | 0x20 | 10), None).unwrap();
        assert_eq!(r.material, 10);
        assert!(r.flag_a && r.flag_b);
        assert!(extract_surface(15, -1, 1, Some(10), None).is_none());
    }
    #[test]
    fn pick_z() {
        assert_eq!(pick_z_after_hit(100.0, 0.5), 112.5);
        assert_eq!(pick_target_z(100.0), 75.0);
    }
}
