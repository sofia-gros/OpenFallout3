//! B075 下書き: 形状まわりの幾何ヘルパ群。
//!
//! コンテナ形状の支持範囲射影、三角形法線、二面角、
//! レイと三角形の交差、平行移動形状のレイキャストと AABB。
//! 検証は後段フェーズで行う。

use crate::b075_gsk::{Aabb, Transform, Vec4};

/// 子形状の支持関数シーム。
pub trait SupportShape {
    /// 方向への支持値 (方向ベクトルとの内積の最大値側の値)。
    fn support(&mut self, direction: &Vec4) -> f32;
}

/// コンテナの子取得シーム。
pub trait ChildContainer {
    /// キーから子形状を得る (無い場合は None)。
    fn child_shape(&mut self, key: u32) -> Option<&mut dyn SupportShape>;
}

/// 支持範囲の射影: 子ごとに方向と反対方向の支持を取り、
/// 最小・最大を全子にわたって集める。子が無いキーは 0..0 として扱う。
pub fn project_support_range<C: ChildContainer>(
    container: &mut C,
    direction: &Vec4,
    keys: &[u32],
) -> (f32, f32) {
    let eval = |container: &mut C, key: u32| -> (f32, f32) {
        match container.child_shape(key) {
            Some(shape) => {
                let hi = shape.support(direction);
                let neg = direction.neg4();
                let lo = -shape.support(&neg);
                (lo, hi)
            }
            None => (0.0, 0.0),
        }
    };
    let (lo, hi) = eval(container, keys[0]);
    let mut min_val = lo;
    let mut max_val = hi;
    for &key in &keys[1..] {
        let (lo, hi) = eval(container, key);
        if lo < min_val {
            min_val = lo;
        }
        if hi > max_val {
            max_val = hi;
        }
    }
    (min_val, max_val)
}

/// 三角形の法線: 稜 (b-a) と (c-b) の外積を正規化する (w は 0 にしてから正規化)。
pub fn triangle_normal(a: &Vec4, b: &Vec4, c: &Vec4) -> Vec4 {
    let e0 = b.sub4(a);
    let e1 = c.sub4(b);
    let mut n = e0.cross3(&e1);
    n.w = 0.0;
    n.normalize3()
}

/// 四角形の二面角: 対向する 2 三角形の法線と共有稜の方向から、
/// atan2( 稜×法線2 と 法線1 の内積, 法線同士の内積 ) を返す。
/// 共有稜の長さ二乗が 0 のとき逆数は 0 (方向は零ベクトルになる)。
pub fn quad_dihedral_angle(p: &[Vec4; 4]) -> f32 {
    let n = triangle_normal(&p[0], &p[1], &p[2]);
    let m = triangle_normal(&p[1], &p[0], &p[3]);
    let q = &p[1];
    let mut d = q.sub4(&p[0]);
    d.w = 0.0;
    let len_sq = d.length_squared3();
    let inv = if len_sq != 0.0 {
        1.0f32 / (len_sq as f64).sqrt() as f32
    } else {
        0.0
    };
    d = d.mul4(inv);
    let cross = d.cross3(&n);
    let out_a = m.x * cross.x + cross.y * m.y + cross.z * m.z;
    let out_b = m.dot3(&n);
    out_a.atan2(out_b)
}

/// レイと三角形の交差 (両面・片面の切り替え付き)。
/// 行列式の絶対値が 1e-4 未満なら平行として失敗。成功時は
/// t, u, v を書き換えて true を返す。
pub fn ray_triangle(
    t: &mut f32,
    u: &mut f32,
    v: &mut f32,
    pos: &Vec4,
    dir: &Vec4,
    a: &Vec4,
    b: &Vec4,
    c: &Vec4,
    perform_culling: bool,
) -> bool {
    let edge1 = b.sub4(a);
    let edge2 = c.sub4(a);
    let pvec = dir.cross3(&edge2);
    let det = edge1.dot3(&pvec);
    if perform_culling {
        if det < 1e-4 {
            return false;
        }
    } else if det > -1e-4 && det < 1e-4 {
        return false;
    }
    let inv_det = 1.0 / det;
    let tvec = pos.sub4(a);
    *u = tvec.dot3(&pvec);
    if *u < 0.0 || *u > det {
        return false;
    }
    let qvec = tvec.cross3(&edge1);
    *v = dir.dot3(&qvec);
    if *v < 0.0 || *u + *v > det {
        return false;
    }
    *t = edge2.dot3(&qvec);
    *t *= inv_det;
    *u *= inv_det;
    *v *= inv_det;
    true
}

/// レイ入力 (始点と終点)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RayInput {
    /// 始点。
    pub from: Vec4,
    /// 終点。
    pub to: Vec4,
}

/// 子形状へのレイキャストシーム。
pub trait RayCastChild {
    /// 平行移動を差し引いた入力で子へレイキャストする。
    fn cast_ray(&mut self, input: &RayInput, collector: &mut Vec<u32>);
    /// コレクタの階層を上下させる。
    fn change_level(&mut self, delta: i32);
    /// ヒットキー 0 を設定する。
    fn set_key_zero(&mut self);
}

/// 平行移動形状のレイキャスト (素通し型): 入力の両端から平行移動を
/// 差し引いて子へ委譲する。
pub fn cast_ray_translated(
    child: &mut dyn RayCastChild,
    translation: &Vec4,
    input: &RayInput,
    collector: &mut Vec<u32>,
) {
    let local = RayInput {
        from: input.from.sub4(translation),
        to: input.to.sub4(translation),
    };
    child.cast_ray(&local, collector);
}

/// 平行移動形状のレイキャスト (コレクタ型): 階層を 1 上げて子へ委譲し、
/// 戻してから、ヒットがあればキー 0 を設定する。計時マーカーは
/// 計測シーム側の関心事として下書きでは省く。
pub fn cast_ray_translated_collector(
    child: &mut dyn RayCastChild,
    translation: &Vec4,
    input: &RayInput,
    collector: &mut Vec<u32>,
    hit_flag: &mut bool,
) {
    let local = RayInput {
        from: input.from.sub4(translation),
        to: input.to.sub4(translation),
    };
    child.change_level(1);
    child.cast_ray(&local, collector);
    child.change_level(-1);
    if *hit_flag {
        child.set_key_zero();
    }
}

/// 子形状の AABB シーム。
pub trait ChildAabb {
    /// 回転と余白から子の AABB を得る。
    fn child_aabb(&mut self, rotation: &Transform, margin: f32) -> Aabb;
}

/// 平行移動形状の AABB: 子の AABB を得てから、オフセットを回転させた
/// 平行移動を最小・最大の両方へ加える (w も含む)。
pub fn translated_shape_aabb(child: &mut dyn ChildAabb, rotation: &Transform, margin: f32, offset: &Vec4) -> Aabb {
    let mut out = child.child_aabb(rotation, margin);
    let t = Vec4::new(
        rotation.col0.x * offset.x + rotation.col1.x * offset.y + rotation.col2.x * offset.z,
        rotation.col0.y * offset.x + rotation.col1.y * offset.y + rotation.col2.y * offset.z,
        rotation.col0.z * offset.x + rotation.col1.z * offset.y + rotation.col2.z * offset.z,
        0.0,
    );
    out.min = out.min.add4(&t);
    out.max = out.max.add4(&t);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 法線: xy 平面上の三角形 (0,0),(1,0),(1,1) の法線は +z。
    #[test]
    fn triangle_normal_z() {
        let n = triangle_normal(
            &Vec4::new(0.0, 0.0, 0.0, 0.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(1.0, 1.0, 0.0, 0.0),
        );
        assert_eq!(n, Vec4::new(0.0, 0.0, 1.0, 0.0));
    }

    /// レイ交差: 原点から +z へ、z=5 の三角形へ当たる (t=5)。
    #[test]
    fn ray_triangle_hit() {
        let (mut t, mut u, mut v) = (0.0, 0.0, 0.0);
        let hit = ray_triangle(
            &mut t,
            &mut u,
            &mut v,
            &Vec4::new(0.25, 0.25, 0.0, 0.0),
            &Vec4::new(0.0, 0.0, 1.0, 0.0),
            &Vec4::new(0.0, 0.0, 5.0, 0.0),
            &Vec4::new(0.0, 1.0, 5.0, 0.0),
            &Vec4::new(1.0, 0.0, 5.0, 0.0),
            true,
        );
        assert!(hit);
        assert!((t - 5.0).abs() < 1e-5);
        assert!((u - 0.25).abs() < 1e-5);
        assert!((v - 0.25).abs() < 1e-5);
    }

    /// 二面角: 平らな四角形では第 2 法線が -z になり、内積 -1・外積射影 0 で π。
    #[test]
    fn dihedral_flat() {
        let p = [
            Vec4::new(0.0, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(1.0, 1.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
        ];
        let angle = quad_dihedral_angle(&p);
        assert!((angle - std::f32::consts::PI).abs() < 1e-5, "angle={angle}");
    }
}
