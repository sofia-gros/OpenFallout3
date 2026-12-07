//! B079 ハイトフィールド系 (後半): キー問い合わせとマルチスフィア AABB。

use crate::b079_core::{Aabb, Transform, Vec4};
use crate::b079_heightfield::HeightFieldCells;

/// セル座標への変換 (ledger-G029:48 の前半): 点へ offset を加え scale を掛け、
/// limit と下限ベクトルでクランプし、補正ベクトルを加えて (bits>>7) を取り出す。
fn cell_coord(point: &Vec4, field: &HeightFieldCells, clamp_min: &Vec4, bias: &Vec4) -> (u16, u16) {
    let mut cell = point.add(&field.offset);
    cell = cell.mul_comp(&field.scale);
    cell = cell.min4(&field.limit);
    cell = cell.max4(clamp_min);
    cell = cell.add(bias);
    let bx = (cell.x().to_bits() >> 7) as u16;
    let bz = (cell.z().to_bits() >> 7) as u16;
    (bx, bz)
}

/// ハイトフィールドへの AABB キー問い合わせ (ledger-G029:48)。
///
/// `radius` は形状の余分半径、`clamp_min`/`bias` は原典の定数ベクトル (実値未同定のためシーム引数)、
/// `scaled_height` はスケール済み高さを返すシーム。ヒットキー数を返す。
#[allow(clippy::too_many_arguments)]
pub fn height_field_query_aabb(
    field: &HeightFieldCells,
    input: &Aabb,
    radius: f32,
    clamp_min: &Vec4,
    bias: &Vec4,
    check_bounds: bool,
    scaled_height: &dyn Fn(u32, u32) -> f32,
    hits: &mut [u32],
    max_num_keys: usize,
) -> usize {
    let positive = radius;
    let negative = -radius;
    let mut aabb = *input;
    aabb.max = aabb.max.add(&Vec4::new(positive, positive, positive, 0.0));
    aabb.min = aabb.min.add(&Vec4::new(negative, negative, negative, 0.0));
    let (mut min_x, mut min_z) = cell_coord(&aabb.min, field, clamp_min, bias);
    let (mut max_x, mut max_z) = cell_coord(&aabb.max, field, clamp_min, bias);
    let nx1 = (field.nx - 1) as u16;
    let nz1 = (field.nz - 1) as u16;
    if min_x >= nx1 && max_x >= nx1 {
        return 0;
    }
    if min_z >= nz1 && max_z >= nz1 {
        return 0;
    }
    if min_x >= nx1 {
        min_x = 0;
    }
    if min_z >= nz1 {
        min_z = 0;
    }
    if max_x >= nx1 {
        max_x = field.nx as u16 - 2;
    }
    if max_z >= nz1 {
        max_z = field.nz as u16 - 2;
    }
    let mut num_hits = 0usize;
    let mut push = |num_hits: &mut usize, key: u32| {
        if *num_hits < max_num_keys {
            hits[*num_hits] = key;
            *num_hits += 1;
        }
    };
    if check_bounds {
        let mut all_below = true;
        let mut all_above = true;
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                let key = ((x as u32) << 1) + ((z as u32) << 16);
                push(&mut num_hits, key);
                push(&mut num_hits, key | 1);
                if all_below || all_above {
                    let height = scaled_height(x as u32, z as u32);
                    if aabb.min.y() < height {
                        all_below = false;
                    }
                    if height < aabb.max.y() {
                        all_above = false;
                    }
                }
            }
        }
        if all_below || all_above {
            for x in min_x..=(max_x + 1) {
                let height = scaled_height(x as u32, (max_z + 1) as u32);
                if aabb.min.y() < height {
                    all_below = false;
                }
                if height < aabb.max.y() {
                    all_above = false;
                }
            }
            for z in min_z..=(max_z + 1) {
                let height = scaled_height((max_x + 1) as u32, z as u32);
                if aabb.min.y() < height {
                    all_below = false;
                }
                if height < aabb.max.y() {
                    all_above = false;
                }
            }
            if all_below || all_above {
                return 0;
            }
        }
    } else {
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                let key = ((x as u32) << 1) + ((z as u32) << 16);
                if num_hits < max_num_keys {
                    push(&mut num_hits, key);
                    push(&mut num_hits, key | 1);
                }
            }
        }
    }
    num_hits
}

/// マルチスフィア形状の AABB (ledger-G029:63)。
/// `transform_center` は球中心の変換 (別関数のシーム)。球は (中心, w=半径) の列で与える。
pub fn multi_sphere_get_aabb(
    spheres: &[Vec4],
    transform: &Transform,
    tolerance: f32,
    out: &mut Aabb,
    transform_center: &dyn Fn(&Vec4, &Vec4, &Vec4, &Vec4, &Vec4) -> Vec4,
) {
    let count = spheres.len();
    let mut centers = vec![Vec4::zero(); count];
    if count > 0 {
        // 末尾から先頭へ向けて中心を変換する (原典の do-while 逆順)
        let mut i = count as i32 - 1;
        while i >= 0 {
            centers[i as usize] = transform_center(
                &spheres[i as usize],
                &transform.col0,
                &transform.col1,
                &transform.col2,
                &transform.translation,
            );
            i -= 1;
        }
    }
    let mut minimum = Vec4::all(3.40282e38);
    let mut maximum = Vec4::all(-3.40282e38);
    for (src, center) in spheres.iter().zip(centers.iter()) {
        let radius = Vec4::all(src.w());
        let lower = center.sub(&radius);
        let upper = center.add(&radius);
        minimum = minimum.min4(&lower);
        maximum = maximum.max4(&upper);
    }
    let margin = Vec4::all(tolerance);
    out.min = minimum.sub(&margin);
    out.max = maximum.add(&margin);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_heightfield::{aabb_from_transform, height_field_get_triangle, sampled_height_field_new, HeightFieldInfo};

    #[test]
    fn aabb_identity() {
        let t = Transform::identity();
        let mut out = Aabb::default();
        aabb_from_transform(&t, &Vec4::new(1.0, 2.0, 3.0, 0.0), &Vec4::new(10.0, 0.0, 0.0, 0.0), 0.5, &mut out);
        // c2 へ extra 0.5 が全成分加算されるため max=(1+0.5, 2+0.5, 3+0.5)+中心
        assert_eq!(out.max, Vec4::new(11.5, 2.5, 3.5, 0.5));
        assert_eq!(out.min, Vec4::new(8.5, -2.5, -3.5, -0.5));
    }

    #[test]
    fn height_field_ctor_normal() {
        let info = HeightFieldInfo {
            x_resolution: 5.0,
            z_resolution: 7.0,
            projection: 3,
            min_height: 0.0,
            max_height: 10.0,
            scale: Vec4::new(2.0, 0.5, 2.0, 0.0),
        };
        let s = sampled_height_field_new(&info, &|| Vec4::new(1.0, 9.0, 1.0, 0.0));
        assert_eq!(s.extents, Vec4::new(8.0, 5.0, 12.0, 0.0));
        assert_eq!(s.height_center, 2.5);
        assert_eq!(s.inverse_scale, Vec4::new(0.5, 2.0, 0.5, 0.0));
        assert_eq!(s.offset, Vec4::new(2.0, 0.0, 2.0, 0.0));
    }

    #[test]
    fn height_field_ctor_inverted() {
        let info = HeightFieldInfo {
            x_resolution: 2.0,
            z_resolution: 2.0,
            projection: 0,
            min_height: 10.0,
            max_height: 0.0,
            scale: Vec4::new(1.0, 1.0, 1.0, 0.0),
        };
        let s = sampled_height_field_new(&info, &|| Vec4::zero());
        assert_eq!(s.height_center, -1.0);
        assert_eq!(s.extents.y(), -1.0);
    }

    #[test]
    fn get_triangle_key_split() {
        let field = HeightFieldCells {
            scale: Vec4::new(1.0, 1.0, 1.0, 0.0),
            offset: Vec4::zero(),
            limit: Vec4::zero(),
            nx: 100,
            nz: 100,
        };
        let h = |x: u32, z: u32| (x * 10 + z) as f32;
        // key: x=3, z=2 → key = (3<<1) + (2<<16) = 131078
        let t0 = height_field_get_triangle(&field, 131_078, &h);
        assert_eq!(t0.a, Vec4::new(3.0, 32.0, 2.0, 0.0));
        assert_eq!(t0.b, Vec4::new(3.0, 33.0, 3.0, 0.0));
        assert_eq!(t0.c, Vec4::new(4.0, 42.0, 2.0, 0.0));
        let t1 = height_field_get_triangle(&field, 131_079, &h);
        assert_eq!(t1.a, Vec4::new(4.0, 43.0, 3.0, 0.0));
        assert_eq!(t1.b, Vec4::new(4.0, 42.0, 2.0, 0.0));
        assert_eq!(t1.c, Vec4::new(3.0, 33.0, 3.0, 0.0));
    }

    #[test]
    fn multi_sphere_aabb() {
        let spheres = [Vec4::new(0.0, 0.0, 0.0, 1.0), Vec4::new(4.0, 0.0, 0.0, 2.0)];
        let mut out = Aabb::default();
        multi_sphere_get_aabb(&spheres, &Transform::identity(), 0.25, &mut out, &|s, _, _, _, _| *s);
        // w 成分も半径で広がる: 中心 w = 半径のため lower w = 0, upper w = 2*半径
        assert_eq!(out.min, Vec4::new(-1.25, -2.25, -2.25, -0.25));
        assert_eq!(out.max, Vec4::new(6.25, 2.25, 2.25, 4.25));
    }

    #[test]
    fn query_aabb_keys_no_bounds_check() {
        // scale を 2^7 倍にすると bits>>7 でセル座標がそのまま出る構成にする代わりに、
        // ここでは cell 変換を恒等化できる定数を選ぶ: offset=0, scale は float bits を使うため
        // 値 128.0 の bits は 0x43000000、>>7 = 0x860000 → u16 へ落ちる。よって小さな座標系で検証する。
        // 代替として scale=(1,1,1), limit=大, clamp=0, bias=0 とし、座標は float bits 経由になることを
        // 避けるため、入力座標に 2^-7 刻みの値を用いる。
        let field = HeightFieldCells {
            scale: Vec4::new(1.0, 1.0, 1.0, 0.0),
            offset: Vec4::zero(),
            limit: Vec4::all(1.0e30),
            nx: 40000,
            nz: 40000,
        };
        // 0.0078125 = 2^-7 → bits 0x3C000000 >>7 = 0x780000 → u16 = 0
        let input = Aabb { min: Vec4::new(0.0, 0.0, 0.0, 0.0), max: Vec4::new(0.0, 0.0, 0.0, 0.0) };
        let mut hits = [0u32; 8];
        let n = height_field_query_aabb(&field, &input, 0.0, &Vec4::all(-1.0e30), &Vec4::zero(), false, &|_, _| 0.0, &mut hits, 8);
        assert_eq!(n, 2);
        assert_eq!(hits[0], 0);
        assert_eq!(hits[1], 1);
    }
}
