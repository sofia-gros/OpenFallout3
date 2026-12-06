//! 乱流フィールドモディファイアの計算モデル（下書き）。
//!
//! ランダムオフセット・フィールド内適用・複製・読み込み・更新・
//! ビューア文字列追加を台帳トレースの計算順序そのままにモデル化する。
//! 乱数や定数グローバルは名前つきシームとして渡す。

use glam::Vec3;

use crate::b029_particle_a::ViewerStringArray;
use crate::b029_particle_b::ParticleInfo;
use crate::NiTransform;

/// 乱流モディファイアのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct TurbulenceModifier {
    /// 周波数。
    pub frequency: f32,
    /// 周波数の逆数（または既定値）。
    pub inverse_frequency: f32,
    /// フィールド距離（最終更新時刻）。
    pub field_distance: f32,
    /// フィールド大きさ（更新間隔）。
    pub field_magnitude: f32,
    /// 影響度。
    pub influence: f32,
    /// フィールド強さ（距離二乗の上限として比較される）。
    pub field_strength: f32,
    /// 減衰。
    pub field_attenuation: f32,
    /// 最大距離を使うか。
    pub enable_max_distance: bool,
    /// 距離上限。
    pub distance_limit: f32,
    /// 基底読み込み済みか。
    pub base_loaded: bool,
}

impl Default for TurbulenceModifier {
    fn default() -> Self {
        Self {
            frequency: 0.0,
            inverse_frequency: 0.0,
            field_distance: 0.0,
            field_magnitude: 0.0,
            influence: 0.0,
            field_strength: 0.0,
            field_attenuation: 0.0,
            enable_max_distance: false,
            distance_limit: 0.0,
            base_loaded: false,
        }
    }
}

/// 複製・読み込みで使う定数グローバルのシーム。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbulenceConstants {
    /// フィールド距離の既定値。
    pub field_distance_default: f32,
    /// フィールド大きさの既定値。
    pub field_magnitude_default: f32,
    /// 周波数の下限しきい値。
    pub frequency_epsilon: f32,
}

/// ランダムオフセット適用: 全粒子について、対称乱数ベクトルに影響度を
/// 掛けたものを粒子値へ加える。
pub fn apply_random_offset(
    m: &TurbulenceModifier,
    particles: &mut [ParticleInfo],
    symmetric_random: &mut dyn FnMut() -> f32,
) {
    for info in particles.iter_mut() {
        let rand = Vec3::new(symmetric_random(), symmetric_random(), symmetric_random());
        info.velocity += rand * m.influence;
    }
}

/// フィールド内適用: フィールドからシステムへの変換を作り、各粒子の
/// 位置との差の二乗長がフィールド強さ以下なら、対称乱数ベクトルに
/// 影響度を掛けたものを粒子値へ加える。
pub fn apply_within_field(
    m: &TurbulenceModifier,
    field_world: &NiTransform,
    psys_world: &NiTransform,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
    symmetric_random: &mut dyn FnMut() -> f32,
) {
    let inv = NiTransform {
        rotation: psys_world.rotation.inverse(),
        translation: psys_world.rotation.inverse() * (-psys_world.translation),
        scale: 1.0,
    };
    let field_to_psys = inv.compose(field_world);
    for (i, info) in particles.iter_mut().enumerate() {
        let pos = positions[i];
        let diff = pos - field_to_psys.translation;
        if diff.length_squared() <= m.field_strength {
            let rand = Vec3::new(symmetric_random(), symmetric_random(), symmetric_random());
            info.velocity += rand * m.influence;
        }
    }
}

/// 複製: 割り当てシーム成功時に基底生成し、周波数 0・距離と大きさに
/// 既定値を入れ、基底複製シームを行い、元の周波数をコピーする。
/// 周波数がしきい値未満なら大きさは既定値、それ以外は 1/周波数。
pub fn turbulence_clone(
    source: &TurbulenceModifier,
    alloc_ok: bool,
    constants: &TurbulenceConstants,
    process_clone: &dyn Fn(&mut TurbulenceModifier, &TurbulenceModifier),
) -> Option<TurbulenceModifier> {
    if !alloc_ok {
        return None;
    }
    let mut obj = TurbulenceModifier::default();
    obj.frequency = 0.0;
    obj.field_distance = constants.field_distance_default;
    obj.field_magnitude = constants.field_magnitude_default;
    process_clone(&mut obj, source);
    obj.frequency = source.frequency;
    if obj.frequency < constants.frequency_epsilon {
        obj.field_magnitude = constants.field_magnitude_default;
    } else {
        obj.field_magnitude = 1.0 / obj.frequency;
    }
    Some(obj)
}

/// 読み込み: 基底読み込みの後、周波数を読み（シーム値）、しきい値未満なら
/// 逆数欄へ既定値、それ以外は 1/周波数を入れる。
pub fn turbulence_load(
    m: &mut TurbulenceModifier,
    read_frequency: &dyn Fn() -> f32,
    constants: &TurbulenceConstants,
) {
    m.base_loaded = true;
    m.frequency = read_frequency();
    if m.frequency < constants.frequency_epsilon {
        m.inverse_frequency = constants.field_magnitude_default;
    } else {
        m.inverse_frequency = 1.0 / m.frequency;
    }
}

/// 乱流更新: 時刻が [距離, 距離+大きさ) の範囲内なら何もしない。
/// 距離へ時刻を記録し、スカラ読み（シーム）が 0・粒子数 0・フィールド
/// 無しなら終わる。減衰 0 なら最大距離の有無でフィールド内適用か
/// ランダムオフセット適用（どちらもシーム）へ委譲する。それ以外は
/// 各粒子について距離で減衰させた乱数を粒子値へ加える。
#[allow(clippy::too_many_arguments)]
pub fn update_turbulence(
    m: &mut TurbulenceModifier,
    time: f32,
    particle_count: usize,
    has_field: bool,
    read_scalar: &dyn Fn() -> f32,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
    field_translation: Vec3,
    rand_unit: &mut dyn FnMut() -> f32,
    apply_within: &dyn Fn(&mut [ParticleInfo]),
    apply_offset: &dyn Fn(&mut [ParticleInfo]),
) {
    if time >= m.field_distance && time < m.field_distance + m.field_magnitude {
        return;
    }
    m.field_distance = time;
    let scalar = read_scalar();
    if scalar == 0.0 || particle_count == 0 || !has_field {
        return;
    }
    if m.field_attenuation == 0.0 {
        if m.enable_max_distance {
            apply_within(particles);
        } else {
            apply_offset(particles);
        }
        return;
    }
    for (i, info) in particles.iter_mut().enumerate() {
        let pt = positions[i];
        let diff = pt - field_translation;
        let dist = diff.length();
        if !m.enable_max_distance || dist <= m.distance_limit {
            // 3 成分目は倍精度経由で作る（元の計算トレースどおり）。
            let rand = Vec3::new(
                (rand_unit() as f64 * 2.0 / 32767.0 - 1.0) as f32,
                (rand_unit() as f64 * 2.0 / 32767.0 - 1.0) as f32,
                ((rand_unit() as f64 * 2.0 / 32767.0 - 1.0) as f64) as f32,
            );
            let factor = scalar / (1.0 + m.field_attenuation * dist);
            info.velocity += rand * factor;
        }
    }
}

/// ビューア文字列追加: 基底追加の後、型名と "Frequency" の値文字列を追加する。
pub fn turbulence_append_strings(
    m: &TurbulenceModifier,
    array: &mut ViewerStringArray,
    base_append: &dyn Fn(&mut ViewerStringArray),
    type_name: &str,
    format_value: &dyn Fn(&str, f32) -> String,
) {
    base_append(array);
    array.append_entry(type_name.to_string());
    array.append_entry(format_value("Frequency", m.frequency));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn constants() -> TurbulenceConstants {
        TurbulenceConstants {
            field_distance_default: 10.0,
            field_magnitude_default: 20.0,
            frequency_epsilon: 0.001,
        }
    }

    #[test]
    fn random_offset_adds_scaled_random() {
        let m = TurbulenceModifier { influence: 2.0, ..Default::default() };
        let mut parts = vec![ParticleInfo::default()];
        let mut seq = [0.5f32, -0.5, 0.25].into_iter();
        apply_random_offset(&m, &mut parts, &mut || seq.next().unwrap());
        assert_eq!(parts[0].velocity, Vec3::new(1.0, -1.0, 0.5));
    }

    #[test]
    fn clone_frequency_rule() {
        let mut src = TurbulenceModifier::default();
        src.frequency = 4.0;
        let obj = turbulence_clone(&src, true, &constants(), &|_, _| {}).unwrap();
        assert_eq!(obj.field_magnitude, 0.25);
        src.frequency = 0.0;
        let obj = turbulence_clone(&src, true, &constants(), &|_, _| {}).unwrap();
        assert_eq!(obj.field_magnitude, 20.0);
        assert_eq!(obj.field_distance, 10.0);
    }

    #[test]
    fn load_inverse_rule() {
        let mut m = TurbulenceModifier::default();
        turbulence_load(&mut m, &|| 2.0, &constants());
        assert_eq!(m.inverse_frequency, 0.5);
        turbulence_load(&mut m, &|| 0.0, &constants());
        assert_eq!(m.inverse_frequency, 20.0);
    }

    #[test]
    fn update_gate_and_attenuated_path() {
        let mut m = TurbulenceModifier {
            field_distance: 5.0,
            field_magnitude: 2.0,
            field_attenuation: 1.0,
            ..Default::default()
        };
        let mut parts = vec![ParticleInfo::default()];
        let pos = vec![Vec3::ZERO];
        // 範囲内 (6.0 は [5,7)) → 何もしない
        update_turbulence(&mut m, 6.0, 1, true, &|| 1.0, &pos, &mut parts, Vec3::ZERO, &mut || 0.0, &|_| panic!(), &|_| panic!());
        assert_eq!(parts[0].velocity, Vec3::ZERO);
        // 範囲外 → 距離 0、乱数 (0*2/32767-1) = -1、factor = 1/(1+0) = 1
        update_turbulence(&mut m, 9.0, 1, true, &|| 1.0, &pos, &mut parts, Vec3::ZERO, &mut || 0.0, &|_| panic!(), &|_| panic!());
        assert_eq!(parts[0].velocity, Vec3::new(-1.0, -1.0, -1.0));
        assert_eq!(m.field_distance, 9.0);
    }
}
