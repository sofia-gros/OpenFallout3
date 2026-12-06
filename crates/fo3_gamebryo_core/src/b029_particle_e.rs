//! 球エミッタの計算モデル（下書き）。
//!
//! 球面点の生成・生成/複製・読み込み・ビューア文字列追加・等価比較を
//! 台帳トレースの計算順序そのままにモデル化する。
//! 乱数や三角関数表は名前つきシームとして渡す。

use glam::Vec3;

use crate::b029_particle_a::ViewerStringArray;

/// 2π。
pub const TWO_PI: f32 = std::f32::consts::TAU;

/// 行優先 3x3 行列のモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Matrix3RowMajor {
    /// 成分 (行, 列)。
    pub m: [[f32; 3]; 3],
}

impl Matrix3RowMajor {
    /// ベクトルへ行列を掛ける: v.x = m00*x + m01*y + m02*z の順。
    pub fn multiply(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.m[0][0] * v.x + self.m[0][1] * v.y + self.m[0][2] * v.z,
            self.m[1][0] * v.x + self.m[1][1] * v.y + self.m[1][2] * v.z,
            self.m[2][0] * v.x + self.m[2][1] * v.y + self.m[2][2] * v.z,
        )
    }
}

/// 球エミッタのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SphereEmitter {
    /// 境界半径（オフセット 0x58）。
    pub bound_radius: f32,
    /// 円柱半径。
    pub cylinder_radius: f32,
    /// オフセット 0x54 の値。
    pub field_54: u32,
    /// 基底読み込み済みか。
    pub base_loaded: bool,
    /// 基底複製済みか。
    pub base_cloned: bool,
}

/// 球面点の生成: 半径 = 境界半径 × 一様乱数、2 つの角を 2π × 一様乱数で作り、
/// 512 分割の三角関数表を引いて位置を作り、回転行列を位置と運動速度の
/// 両方へ適用する。
pub fn generate_sphere_point(
    e: &SphereEmitter,
    rotate: &Matrix3RowMajor,
    unit_random: &mut dyn FnMut() -> f32,
    cos_table: &[f32; 512],
    sin_table: &[f32; 512],
    position: &mut Vec3,
    motion_velocity: &mut Vec3,
) {
    let radius = e.bound_radius * unit_random();
    let angle1 = TWO_PI * unit_random();
    let angle2 = TWO_PI * unit_random();
    let i1 = (angle1 * (512.0 / TWO_PI)) as i32 & 0x1ff;
    let cos1 = cos_table[i1 as usize];
    let i2 = (angle2 * (512.0 / TWO_PI)) as i32 & 0x1ff;
    let cos2 = cos_table[i2 as usize];
    let sin2 = sin_table[i2 as usize];
    let sin1 = sin_table[i1 as usize];
    position.x = radius * cos2 * sin1;
    position.y = radius * cos2 * cos1;
    position.z = radius * sin2;
    *position = rotate.multiply(*position);
    *motion_velocity = rotate.multiply(*motion_velocity);
}

/// フェードノード複製: 割り当てシーム成功時に生成し境界半径を 0 に戻し、
/// 基底複製シームを行い、元の境界半径をコピーする。失敗時は None。
pub fn sphere_emitter_clone(
    source: &SphereEmitter,
    alloc_ok: bool,
    process_clone: &dyn Fn(&mut SphereEmitter, &SphereEmitter),
) -> Option<SphereEmitter> {
    if !alloc_ok {
        return None;
    }
    let mut obj = SphereEmitter::default();
    obj.bound_radius = 0.0;
    process_clone(&mut obj, source);
    obj.base_cloned = true;
    obj.bound_radius = source.bound_radius;
    Some(obj)
}

/// フェードノード生成: 割り当てシーム成功時に生成し境界半径を 0 にする。
pub fn sphere_emitter_create(alloc_ok: bool) -> Option<SphereEmitter> {
    if !alloc_ok {
        return None;
    }
    let mut obj = SphereEmitter::default();
    obj.bound_radius = 0.0;
    Some(obj)
}

/// 読み込み: 基底読み込みの後、4 バイトの境界半径をストリームから読む。
/// 戻り値は読み込みで進んだバイト数。
pub fn sphere_emitter_load(e: &mut SphereEmitter, read_radius: &dyn Fn() -> (f32, usize)) -> usize {
    e.base_loaded = true;
    let (radius, advanced) = read_radius();
    e.bound_radius = radius;
    advanced
}

/// ビューア文字列追加（2 件）: 基底追加の後、型名文字列と
/// "Bound Radius" の値文字列を、容量不足なら成長させてから追加する。
pub fn sphere_emitter_append_two_values(
    e: &SphereEmitter,
    array: &mut ViewerStringArray,
    base_append: &dyn Fn(&mut ViewerStringArray),
    type_name: &str,
    format_value: &dyn Fn(&str, f32) -> String,
) {
    base_append(array);
    array.append_entry(type_name.to_string());
    let entry = format_value("Bound Radius", e.bound_radius);
    array.append_entry(entry);
}

/// 生成時の初期化: 基底生成の後、オフセット 0x54 の値を 0 にする。
pub fn sphere_emitter_init() -> SphereEmitter {
    let mut e = SphereEmitter::default();
    e.field_54 = 0;
    e
}

/// 等価比較: 基底比較シームが真で、円柱半径が一致すれば真。
pub fn sphere_emitter_equals(a: &SphereEmitter, b: &SphereEmitter, base_equals: bool) -> bool {
    if !base_equals {
        return false;
    }
    if a.cylinder_radius != b.cylinder_radius {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_point_uses_tables_and_rotation() {
        let e = SphereEmitter { bound_radius: 2.0, ..Default::default() };
        let mut cos_t = [0.0f32; 512];
        let mut sin_t = [0.0f32; 512];
        cos_t[0] = 1.0;
        // angle1 = angle2 = 0 → i1 = i2 = 0、cos=1, sin=0
        let mut seq = [0.5f32, 0.0, 0.0].into_iter();
        let ident = Matrix3RowMajor { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
        let mut pos = Vec3::ZERO;
        let mut vel = Vec3::new(1.0, 2.0, 3.0);
        generate_sphere_point(&e, &ident, &mut || seq.next().unwrap(), &cos_t, &sin_t, &mut pos, &mut vel);
        // radius = 2*0.5 = 1、x = 1*1*0 = 0、y = 1*1*1 = 1、z = 0
        assert_eq!(pos, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(vel, Vec3::new(1.0, 2.0, 3.0));
        let _ = &mut sin_t;
    }

    #[test]
    fn clone_and_create() {
        let src = SphereEmitter { bound_radius: 4.5, ..Default::default() };
        let obj = sphere_emitter_clone(&src, true, &|_, _| {}).unwrap();
        assert_eq!(obj.bound_radius, 4.5);
        assert!(sphere_emitter_clone(&src, false, &|_, _| {}).is_none());
        assert_eq!(sphere_emitter_create(true).unwrap().bound_radius, 0.0);
        assert!(sphere_emitter_create(false).is_none());
    }

    #[test]
    fn load_reads_radius() {
        let mut e = SphereEmitter::default();
        let n = sphere_emitter_load(&mut e, &|| (7.25, 4));
        assert_eq!(n, 4);
        assert_eq!(e.bound_radius, 7.25);
        assert!(e.base_loaded);
    }

    #[test]
    fn equals_compares_cylinder_radius() {
        let a = SphereEmitter { cylinder_radius: 1.0, ..Default::default() };
        let b = SphereEmitter { cylinder_radius: 1.0, ..Default::default() };
        let c = SphereEmitter { cylinder_radius: 2.0, ..Default::default() };
        assert!(sphere_emitter_equals(&a, &b, true));
        assert!(!sphere_emitter_equals(&a, &c, true));
        assert!(!sphere_emitter_equals(&a, &b, false));
    }
}
