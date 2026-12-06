//! 渦フィールドとエアフィールドの計算モデル（下書き）。
//!
//! 渦の速度変化・複製・ビューア文字列追加・エアフィールドの複製処理と
//! 空力適用を台帳トレースの計算順序そのままにモデル化する。

use glam::Vec3;

use crate::b029_particle_a::{CloneMap, ViewerStringArray};
use crate::b029_particle_b::ParticleInfo;
use crate::NiTransform;
use std::collections::HashMap;

/// 渦の速度変化: 点と軸原点の差を取り、軸方向成分を差し引き、
/// 残りが零ベクトルならそれを返し、それ以外は軸方向と残りの外積を返す。
pub fn vortex_delta(origin: Vec3, direction: Vec3, point: Vec3) -> Vec3 {
    let mut diff = point - origin;
    let dot = diff.dot(direction);
    diff -= direction * dot;
    if diff == Vec3::ZERO {
        return diff;
    }
    direction.cross(diff)
}

/// 渦モディファイアのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VortexModifier {
    /// 方向（オフセット 0x30）。
    pub direction: Vec3,
    /// 影響度。
    pub influence: f32,
    /// 距離上限。
    pub distance_limit: f32,
}

/// 複製: 割り当てシーム成功時に生成し、基底複製シームを行い、
/// 方向をコピーする。失敗時は None。
pub fn vortex_clone(
    source: &VortexModifier,
    alloc_ok: bool,
    process_clone: &dyn Fn(&mut VortexModifier, &VortexModifier),
) -> Option<VortexModifier> {
    if !alloc_ok {
        return None;
    }
    let mut obj = VortexModifier::default();
    process_clone(&mut obj, source);
    obj.direction = source.direction;
    Some(obj)
}

/// 渦の適用: フィールドからシステムへの変換を作り、方向を回転・単位化する。
/// 各粒子について経過時間が 0 でなく、距離が 0 でなく上限二乗以下なら、
/// 渦の速度変化に影響度×経過時間を掛けて粒子値へ加える。
/// （距離は長さのまま上限の二乗と比較する。元のトレースどおり。）
pub fn apply_vortex(
    m: &VortexModifier,
    field_world: &NiTransform,
    psys_world: &NiTransform,
    light_vector: Vec3,
    time: f32,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
) {
    let inv = NiTransform {
        rotation: psys_world.rotation.inverse(),
        translation: psys_world.rotation.inverse() * (-psys_world.translation),
        scale: 1.0,
    };
    let field_to_psys = inv.compose(field_world);
    let position = field_to_psys.translation;
    let mut direction = field_to_psys.rotation * light_vector;
    direction = direction.normalize_or_zero();
    let max_distance_sqr = m.distance_limit * m.distance_limit;
    for (i, info) in particles.iter_mut().enumerate() {
        let delta_t = time - info.start_time;
        if delta_t != 0.0 {
            let particle_position = positions[i];
            let distance = (particle_position - field_to_psys.translation).length();
            if distance != 0.0 && distance <= max_distance_sqr {
                let mut delta_v = vortex_delta(position, direction, particle_position);
                delta_v *= m.influence * delta_t;
                info.velocity += delta_v;
            }
        }
    }
}

/// 力の所有者適用（渦と同型）: 2 ノードの変換を合成し、軸と原点を作り、
/// 各粒子について年齢（引数時刻から粒子の年齢を引いたもの）が 0 でなければ
/// 渦の速度変化に係数×年齢を掛けて速度へ加える。
pub fn force_owner_apply(
    combined: &NiTransform,
    direction: Vec3,
    coefficient: f32,
    delta: f32,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
) {
    let mut axis = combined.rotation * direction;
    axis = axis.normalize_or_zero();
    let origin = combined.translation;
    for (i, info) in particles.iter_mut().enumerate() {
        let mut age = delta;
        age -= info.start_time;
        if age != 0.0 {
            let mut result = vortex_delta(origin, axis, positions[i]);
            let scale = coefficient * age;
            result.x = scale * result.x;
            result.y = scale * result.y;
            result.z = scale * result.z;
            info.velocity += result;
        }
    }
}

/// ビューア文字列追加: 基底追加の後、型名文字列と "Direction" の方向文字列を
/// 容量不足なら成長させてから追加する。
pub fn vortex_append_name_and_direction(
    array: &mut ViewerStringArray,
    base_append: &dyn Fn(&mut ViewerStringArray),
    type_name: &str,
    direction_string: String,
) {
    base_append(array);
    array.append_entry(type_name.to_string());
    array.append_entry(direction_string);
}

/// エアフィールドのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AirFieldModifier {
    /// 大きさ。
    pub magnitude: f32,
    /// フィールドオブジェクト識別子（0 = 無し）。
    pub field_id: usize,
    /// 近距離。
    pub near_distance: f32,
    /// 遠距離。
    pub far_distance: f32,
    /// 方向。
    pub direction: Vec3,
    /// 保持オブジェクト識別子（オフセット 0x18）。
    pub held_object_id: usize,
}

/// エアフィールドの複製処理: 基底複製の後、自分の複製先を取り出す。
/// 保持オブジェクトが有れば、その複製先が引けた場合はそれを書き込んで
/// 終わり、引けなければ元の識別子をそのまま書き込む。
pub fn air_field_process_clone(
    m: &AirFieldModifier,
    self_id: usize,
    clone_map: &CloneMap,
    clones: &mut HashMap<usize, AirFieldModifier>,
) {
    let dest_id = match clone_map.get(&self_id) {
        Some(&d) => d,
        None => return,
    };
    let mut dest = clones.get(&dest_id).cloned().unwrap_or_default();
    if m.held_object_id != 0 {
        if let Some(&mapped) = clone_map.get(&m.held_object_id) {
            dest.held_object_id = mapped;
            clones.insert(dest_id, dest);
            return;
        }
        dest.held_object_id = m.held_object_id;
    }
    clones.insert(dest_id, dest);
}

/// エアフィールドの空力適用: 大きさが正でなく・粒子数が 0 以下・
/// フィールド無しなら何もしない。各粒子について距離による減衰と
/// 年齢（0.03333330154418945 で割る）から軸方向の速度補正を行う。
pub fn air_field_apply(
    m: &AirFieldModifier,
    combined_rotation: glam::Mat3,
    combined_translation: Vec3,
    time: f32,
    positions: &[Vec3],
    particles: &mut [ParticleInfo],
) {
    if !(m.magnitude > 0.0) {
        return;
    }
    if particles.is_empty() {
        return;
    }
    if m.field_id == 0 {
        return;
    }
    let mut axis = combined_rotation * m.direction;
    axis = axis.normalize_or_zero();
    let axis_squared = axis.length_squared();
    let range = m.far_distance - m.near_distance;
    for (i, info) in particles.iter_mut().enumerate() {
        let position = positions[i];
        let displacement = position - combined_translation;
        let mut distance = displacement.length_squared().sqrt();
        let mut force = m.magnitude;
        let mut age = (time - info.start_time) / 0.03333330154418945f32;
        if distance > m.near_distance {
            if distance >= m.far_distance {
                continue;
            }
            distance -= m.near_distance;
            force *= 1.0 - distance / range;
        }
        let along = axis.dot(info.velocity);
        if force * age > 1.0 {
            age = -along / axis_squared;
            info.velocity += axis * age;
        } else {
            age = -force * age * (along / axis_squared);
            info.velocity += axis * age;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vortex_delta_projects_and_crosses() {
        // 軸 z、点 (1,0,5): 差 (1,0,5) から軸成分を引くと (1,0,0)、
        // 外積 z×(1,0,0) = (0,1,0)
        let d = vortex_delta(Vec3::ZERO, Vec3::Z, Vec3::new(1.0, 0.0, 5.0));
        assert_eq!(d, Vec3::Y);
        // 軸上の点は零を返す
        assert_eq!(vortex_delta(Vec3::ZERO, Vec3::Z, Vec3::new(0.0, 0.0, 3.0)), Vec3::ZERO);
    }

    #[test]
    fn apply_vortex_scales_by_influence_and_dt() {
        let m = VortexModifier { influence: 2.0, distance_limit: 10.0, ..Default::default() };
        let ident = NiTransform::default();
        let mut parts = vec![ParticleInfo { velocity: Vec3::ZERO, start_time: 0.0 }];
        let pos = vec![Vec3::new(1.0, 0.0, 0.0)];
        apply_vortex(&m, &ident, &ident, Vec3::Z, 0.5, &pos, &mut parts);
        // delta_v = z×(1,0,0) = (0,1,0)、×2.0×0.5 = (0,1,0)
        assert_eq!(parts[0].velocity, Vec3::Y);
    }

    #[test]
    fn air_field_early_outs() {
        let mut m = AirFieldModifier { magnitude: 0.0, field_id: 1, ..Default::default() };
        let mut parts = vec![ParticleInfo::default()];
        let pos = vec![Vec3::ZERO];
        air_field_apply(&m, glam::Mat3::IDENTITY, Vec3::ZERO, 1.0, &pos, &mut parts);
        assert_eq!(parts[0].velocity, Vec3::ZERO);
        m.magnitude = 1.0;
        m.field_id = 0;
        air_field_apply(&m, glam::Mat3::IDENTITY, Vec3::ZERO, 1.0, &pos, &mut parts);
        assert_eq!(parts[0].velocity, Vec3::ZERO);
    }

    #[test]
    fn air_field_velocity_correction() {
        // 方向 x、速度 (2,0,0)、年齢 = 0.0333../0.0333.. = 1、force*age = 1 → else 側
        // age = -1*1*(2/1) = -2、速度 += x*(-2) → 0
        let m = AirFieldModifier {
            magnitude: 1.0,
            field_id: 3,
            near_distance: 0.0,
            far_distance: 10.0,
            direction: Vec3::X,
            ..Default::default()
        };
        let mut parts = vec![ParticleInfo { velocity: Vec3::X * 2.0, start_time: 0.0 }];
        let pos = vec![Vec3::ZERO];
        air_field_apply(&m, glam::Mat3::IDENTITY, Vec3::ZERO, 0.03333330154418945, &pos, &mut parts);
        assert!((parts[0].velocity - Vec3::ZERO).length() < 1e-5);
    }

    #[test]
    fn air_clone_map_paths() {
        let m = AirFieldModifier { held_object_id: 30, ..Default::default() };
        let mut map = CloneMap::new();
        map.insert(1, 2);
        map.insert(30, 40);
        let mut clones = HashMap::new();
        air_field_process_clone(&m, 1, &map, &mut clones);
        assert_eq!(clones[&2].held_object_id, 40);
        // 引けない場合は元の識別子
        let mut map2 = CloneMap::new();
        map2.insert(1, 2);
        let mut clones2 = HashMap::new();
        air_field_process_clone(&m, 1, &map2, &mut clones2);
        assert_eq!(clones2[&2].held_object_id, 30);
    }
}
