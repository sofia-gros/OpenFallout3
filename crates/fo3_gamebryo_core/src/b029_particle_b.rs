//! 重力フィールドモディファイアの計算モデル（下書き）。
//!
//! 生成・読み込み・複製・粒子への重力/力の適用を、台帳トレースの
//! 計算順序そのままにモデル化する。割り当てや基底処理は名前つきシーム。

use glam::Vec3;

use crate::NiTransform;

/// 名前テーブルへの参照トークン（重力フィールドモディファイア）。
pub const GRAVITY_NAME_TABLE_TOKEN: usize = 0x0120_2708;

/// 三成分ベクトルの大きさを求め、単位化したベクトルと大きさを返す。
/// 元のベクトルが零の場合はそのまま返す。
pub fn compute_magnitude(v: Vec3) -> (Vec3, f32) {
    let len = v.length();
    if len != 0.0 {
        (v / len, len)
    } else {
        (v, len)
    }
}

/// 重力フィールドモディファイアのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct GravityFieldModifier {
    /// 元の方向（オフセット 0x30）。
    pub original_direction: Vec3,
    /// 単位化された方向（オフセット 0x3c）。
    pub normalized_direction: Vec3,
    /// 影響度。
    pub influence: f32,
    /// 強さ。
    pub strength: f32,
    /// 減衰。
    pub attenuation: f32,
    /// 体積判定を使うか。
    pub use_volume: bool,
    /// 半径の二乗。
    pub radius_squared: f32,
    /// 基底読み込み済みか。
    pub base_loaded: bool,
}

impl Default for GravityFieldModifier {
    fn default() -> Self {
        Self {
            original_direction: Vec3::ZERO,
            normalized_direction: Vec3::ZERO,
            influence: 0.0,
            strength: 0.0,
            attenuation: 0.0,
            use_volume: false,
            radius_squared: 0.0,
            base_loaded: false,
        }
    }
}

/// 生成: 基底生成（シーム）の後、元の方向と単位化方向へ同じ方向を入れ、
/// 単位化方向の大きさ計算を行う。
pub fn gravity_field_new(direction: Vec3) -> GravityFieldModifier {
    let mut m = GravityFieldModifier::default();
    m.original_direction = direction;
    m.normalized_direction = direction;
    let (unit, _len) = compute_magnitude(m.normalized_direction);
    m.normalized_direction = unit;
    m
}

/// 読み込み: 基底読み込みの後、方向ベクトルを読み込み（シーム値）、
/// 読み込んだ三成分をそのまま保持し、それを単位化方向へコピーして
/// 大きさ計算（単位化）を行う。
pub fn gravity_field_load(m: &mut GravityFieldModifier, loaded_direction: Vec3) {
    m.base_loaded = true;
    m.original_direction = loaded_direction;
    m.normalized_direction = m.original_direction;
    let (unit, _len) = compute_magnitude(m.normalized_direction);
    m.normalized_direction = unit;
}

/// 粒子情報のモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleInfo {
    /// 速度（値ベクトル）。
    pub velocity: Vec3,
    /// 開始時刻（Z 値）。
    pub start_time: f32,
}

/// トランスフォームの逆変換（回転の逆行列・平行移動の逆適用）。
fn invert_transform(t: &NiTransform) -> NiTransform {
    let inv_rot = t.rotation.inverse();
    NiTransform {
        rotation: inv_rot,
        translation: inv_rot * (-t.translation * t.scale) / t.scale,
        scale: 1.0 / t.scale,
    }
}

/// トランスフォーム合成（a の後に b を適用する合成）。
fn compose_transform(a: &NiTransform, b: &NiTransform) -> NiTransform {
    a.compose(b)
}

/// 重力の適用: フィールド座標系からパーティクルシステム座標系への変換を
/// 作り、光ベクトルを回転・単位化して影響度を掛けた加速度を得る。
/// 各粒子について、経過時間が 0 でない場合に加速度×経過時間を速度へ加える。
pub fn apply_gravity_to_particles(
    field_world: &NiTransform,
    psys_world: &NiTransform,
    light_vector: Vec3,
    influence: f32,
    time: f32,
    particles: &mut [ParticleInfo],
) {
    let inv = invert_transform(psys_world);
    let xform = compose_transform(&inv, field_world);
    let mut direction = xform.rotation * light_vector;
    direction = direction.normalize_or_zero();
    direction *= influence;
    let accel = direction;
    for info in particles.iter_mut() {
        let since_start = time - info.start_time;
        if since_start != 0.0 {
            let change = accel * since_start;
            info.velocity.x += change.x;
            info.velocity.y += change.y;
            info.velocity.z += change.z;
        }
    }
}

/// 複製: 割り当てシームが成功したら生成し、基底複製シームを行い、
/// 元の方向を複製先の元の方向と単位化方向の両方へコピーし、
/// 単位化方向の大きさ計算を行う。割り当て失敗時は None。
pub fn gravity_field_clone(
    source: &GravityFieldModifier,
    alloc_ok: bool,
    process_clone: &dyn Fn(&mut GravityFieldModifier, &GravityFieldModifier),
) -> Option<GravityFieldModifier> {
    if !alloc_ok {
        return None;
    }
    let mut obj = gravity_field_new(source.original_direction);
    process_clone(&mut obj, source);
    obj.original_direction = source.original_direction;
    obj.normalized_direction = source.original_direction;
    let (unit, _len) = compute_magnitude(obj.normalized_direction);
    obj.normalized_direction = unit;
    Some(obj)
}

/// 力の適用（汎用）: 強さ 0・粒子数 0・フィールド無しなら何もしない。
/// 体積判定なしで減衰 0 なら重力適用へ委譲する（委譲シーム）。
/// それ以外は各粒子について距離と減衰から変化量を求め速度へ加える。
#[allow(clippy::too_many_arguments)]
pub fn apply_force_to_particles(
    m: &GravityFieldModifier,
    field_world: &NiTransform,
    owner_world: &NiTransform,
    direction: Vec3,
    time: f32,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
    delegate_gravity: &dyn Fn(&mut [ParticleInfo]),
) {
    if m.strength == 0.0 || particles.is_empty() {
        return;
    }
    if !m.use_volume && m.attenuation == 0.0 {
        delegate_gravity(particles);
        return;
    }
    let inv = invert_transform(owner_world);
    let world = compose_transform(&inv, field_world);
    let half_attenuation = 0.5 * m.attenuation;
    let force_direction = world.rotation * direction;
    for (i, particle) in particles.iter_mut().enumerate() {
        let delta = time - particle.start_time;
        if delta == 0.0 {
            continue;
        }
        let position = positions[i];
        let offset = position - world.translation;
        let distance_squared = offset.length_squared();
        if m.use_volume && !(m.radius_squared >= distance_squared) {
            continue;
        }
        let change = if m.attenuation == 0.0 || distance_squared == 0.0 {
            force_direction * (m.strength * delta)
        } else {
            let denom = 1.0f32.max(distance_squared.powf(half_attenuation));
            let scale = m.strength * delta / denom;
            // x 成分だけ倍精度で掛ける（元の計算トレースどおり）。
            Vec3::new(
                (scale as f64 * force_direction.x as f64) as f32,
                scale * force_direction.y,
                scale * force_direction.z,
            )
        };
        particle.velocity += change;
    }
}

/// ビューア文字列追加: 基底追加（シーム）の後、名前テーブル文字列と
/// "Direction" の方向文字列を、容量不足なら成長させてから追加する。
pub fn gravity_append_viewer_strings(
    array: &mut crate::b029_particle_a::ViewerStringArray,
    base_append: &dyn Fn(&mut crate::b029_particle_a::ViewerStringArray),
    name_table_string: &str,
    direction_string: String,
) {
    base_append(array);
    array.append_entry(name_table_string.to_string());
    array.append_entry(direction_string);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_unitizes_direction() {
        let m = gravity_field_new(Vec3::new(0.0, 3.0, 4.0));
        assert_eq!(m.original_direction, Vec3::new(0.0, 3.0, 4.0));
        assert!((m.normalized_direction - Vec3::new(0.0, 0.6, 0.8)).length() < 1e-6);
    }

    #[test]
    fn gravity_accelerates_only_started_particles() {
        let ident = NiTransform::default();
        let mut parts = vec![
            ParticleInfo { velocity: Vec3::ZERO, start_time: 1.0 },
            ParticleInfo { velocity: Vec3::ZERO, start_time: 2.0 },
        ];
        apply_gravity_to_particles(&ident, &ident, Vec3::new(0.0, 0.0, 2.0), 3.0, 2.0, &mut parts);
        // 方向は単位化され影響度 3、経過 1 秒 → (0,0,3)
        assert!((parts[0].velocity - Vec3::new(0.0, 0.0, 3.0)).length() < 1e-6);
        assert_eq!(parts[1].velocity, Vec3::ZERO);
    }

    #[test]
    fn force_early_outs_and_attenuation() {
        let ident = NiTransform::default();
        let mut m = gravity_field_new(Vec3::X);
        m.strength = 2.0;
        m.attenuation = 2.0;
        let mut parts = vec![ParticleInfo { velocity: Vec3::ZERO, start_time: 0.0 }];
        let pos = vec![Vec3::new(2.0, 0.0, 0.0)];
        apply_force_to_particles(&m, &ident, &ident, Vec3::X, 1.0, &pos, &mut parts, &|_| panic!());
        // 距離二乗 4、半減衰 1 → 分母 max(1, 4^1)=4、scale=2*1/4=0.5
        assert!((parts[0].velocity - Vec3::new(0.5, 0.0, 0.0)).length() < 1e-6);
    }

    #[test]
    fn clone_copies_direction_to_both_fields() {
        let src = gravity_field_new(Vec3::new(0.0, 0.0, 5.0));
        let obj = gravity_field_clone(&src, true, &|_, _| {}).unwrap();
        assert_eq!(obj.original_direction, Vec3::new(0.0, 0.0, 5.0));
        assert!((obj.normalized_direction - Vec3::Z).length() < 1e-6);
        assert!(gravity_field_clone(&src, false, &|_, _| {}).is_none());
    }
}
