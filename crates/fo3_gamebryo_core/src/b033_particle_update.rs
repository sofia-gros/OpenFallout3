//! B033 ドラフト: パーティクルの毎フレーム更新とスポーン
//! (対象リスト方式 / エミッタリスト方式)。
//!
//! 乱数・座標変換・スポーン方式の実処理は名前付きシーム (引数)
//! として明示する。

use super::b033_particle_emitter::{ParticleEmitterState, PARTICLE_DEAD_MARKER};

/// 3x3 回転 (行優先) でベクトルを回転させる (平行移動なし)。
pub fn rotate_vector(rotation: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        rotation[0][0] * v[0] + rotation[0][1] * v[1] + rotation[0][2] * v[2],
        rotation[1][0] * v[0] + rotation[1][1] * v[1] + rotation[1][2] * v[2],
        rotation[2][0] * v[0] + rotation[2][1] * v[1] + rotation[2][2] * v[2],
    ]
}

/// ベクトルを正規化する (原典の正規化呼び出しに対応するシーム実装)。
pub fn normalize_vector(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// スポーン対象オブジェクト (変換つき)。
#[derive(Clone, Copy, Debug)]
pub struct SpawnTargetObject {
    /// 点変換の回転
    pub rotation: [[f32; 3]; 3],
    /// 点変換の平行移動
    pub translation: [f32; 3],
}

/// 対象リスト方式で粒子 `index` をスポーンする。対象配列が空で
/// なければ先頭オブジェクトを使い、方向 (0, パラメータ1 × 一様乱数,
/// 0) を位置とし、符号付き乱数の方向を正規化する。有効フラグが
/// 立っていればオブジェクト変換を点/ベクトルへ適用する。配列が
/// 空なら位置・方向ともゼロ。配列に要素はあるが先頭が無効な場合、
/// 原典は未初期化値を使う (未定義) ため、本実装ではゼロとして
/// 記録する。
pub fn spawn_particle_from_targets(
    emitter: &mut ParticleEmitterState,
    index: usize,
    targets: &[Option<SpawnTargetObject>],
    random_unit: &mut dyn FnMut() -> f32,
    random_signed: &mut dyn FnMut() -> f32,
) {
    let mut position = [0.0f32; 3];
    let mut direction = [0.0f32; 3];
    if !targets.is_empty() {
        if let Some(object) = targets[0] {
            direction = [0.0, emitter.parameter1 * random_unit(), 0.0];
            position = direction;
            direction = normalize_vector([random_signed(), 0.0, random_signed()]);
            if emitter.enabled {
                let p = rotate_vector(&object.rotation, position);
                position = [
                    p[0] + object.translation[0],
                    p[1] + object.translation[1],
                    p[2] + object.translation[2],
                ];
                direction = rotate_vector(&object.rotation, direction);
            }
        }
    }
    let particle = &mut emitter.particles[index];
    particle.pos_x = position[0];
    particle.pos_y = position[1];
    particle.pos_z = position[2];
    particle.birth_time = emitter.scale_time;
    particle.dir_x = direction[0];
    particle.dir_y = direction[1];
    particle.dir_z = direction[2];
}

/// エミッタリスト方式のスポーンノード。
#[derive(Clone, Copy, Debug)]
pub struct SpawnNode {
    /// ノード位置
    pub position: [f32; 3],
    /// 子の数
    pub child_count: usize,
    /// 親位置 (親がある場合)
    pub parent_position: Option<[f32; 3]>,
    /// 回転 (ベクトル変換用)
    pub rotation: [[f32; 3]; 3],
}

/// エミッタリスト方式で粒子 `index` をスポーンする。リストが空で
/// なければ乱数でノードを引き (無効な間は引き直す)、親と子を持つ
/// ノードでは親位置と補間し、回転を適用する。リストが空なら
/// 位置・方向ともゼロ定数。
pub fn spawn_particle_from_emitters(
    emitter: &mut ParticleEmitterState,
    index: usize,
    nodes: &[Option<SpawnNode>],
    pick_index: &mut dyn FnMut(usize) -> usize,
    random_unit: &mut dyn FnMut() -> f32,
    random_signed: &mut dyn FnMut() -> f32,
    random_last: &mut dyn FnMut() -> f32,
) {
    let mut position = [0.0f32; 3];
    let mut direction = [0.0f32; 3];
    if !nodes.is_empty() {
        let mut node = nodes[pick_index(nodes.len())];
        while node.is_none() {
            node = nodes[pick_index(nodes.len())];
        }
        let node = node.unwrap();
        if node.child_count > 0 {
            if let Some(parent) = node.parent_position {
                let t = random_unit();
                position = [
                    node.position[0] * t + parent[0] * (1.0 - t),
                    node.position[1] * t + parent[1] * (1.0 - t),
                    node.position[2] * t + parent[2] * (1.0 - t),
                ];
                let z = random_signed();
                direction = normalize_vector([random_last(), 0.0, z]);
                direction = rotate_vector(&node.rotation, direction);
            } else {
                position = node.position;
                let z = random_signed();
                let y = random_signed();
                direction = normalize_vector([random_last(), y, z]);
            }
        } else {
            position = node.position;
            let z = random_signed();
            let y = random_signed();
            direction = normalize_vector([random_last(), y, z]);
        }
    }
    let particle = &mut emitter.particles[index];
    particle.pos_x = position[0];
    particle.pos_y = position[1];
    particle.pos_z = position[2];
    particle.birth_time = emitter.scale_time;
    particle.dir_x = direction[0];
    particle.dir_y = direction[1];
    particle.dir_z = direction[2];
}

/// 粒子の毎フレーム更新。放出量を端数蓄積つきで計算し、寿命切れ
/// 粒子を未生存化し、残量があればスポーン方式 (data_value) で
/// 再スポーンする。補正移動量とスポーン実処理はシーム。
/// スポーンシームはエミッタの data_value (0=ピック / 1=エミッタ /
/// 2=対象) を見て方式を切り替える。
#[allow(clippy::too_many_arguments)]
pub fn update_particles(
    emitter: &mut ParticleEmitterState,
    time: f32,
    compensate: bool,
    emit: bool,
    compensate_movement: &dyn Fn() -> [f32; 3],
    spawn: &mut dyn FnMut(&mut ParticleEmitterState, usize),
) {
    let mut delta = time - emitter.scale_time;
    delta = delta.abs();
    let mut amount = delta;
    let count = emitter.particles.len() as i32;
    let maximum = (count as f32 * emitter.parameter4) as i32;
    let mut limit = count;
    if count >= maximum {
        limit = maximum;
    }
    amount = amount / emitter.parameter5 * limit as f32 + emitter.parameter3;
    let mut remaining = amount as i32;
    emitter.parameter3 = amount - remaining as f32;
    let movement = if compensate {
        compensate_movement()
    } else {
        [0.0; 3]
    };
    for i in 0..count as usize {
        let age = time - emitter.particles[i].birth_time;
        if !(age < 0.0) && !(age * emitter.particles[i].life_factor > emitter.parameter5) {
            continue;
        }
        if emitter.particles[i].pos_x != PARTICLE_DEAD_MARKER {
            emitter.particles[i].reset_to_dead();
            emitter.particle_count -= 1;
        }
        if emit && remaining > 0 && emitter.particle_count < limit {
            spawn(emitter, i);
            remaining -= 1;
            emitter.particle_count += 1;
            if compensate {
                emitter.particles[i].pos_x -= movement[0];
                emitter.particles[i].pos_y -= movement[1];
                emitter.particles[i].pos_z -= movement[2];
            }
        }
    }
    emitter.scale_time = time;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b033_particle_emitter::ParticleShaderGlobals;

    fn make_emitter(count: usize) -> ParticleEmitterState {
        let mut globals = ParticleShaderGlobals::default();
        let emitter = ParticleEmitterState::new(count, &mut globals);
        std::mem::forget(globals);
        emitter
    }

    #[test]
    fn spawn_from_targets_empty_and_object() {
        let mut emitter = make_emitter(1);
        emitter.scale_time = 3.0;
        spawn_particle_from_targets(&mut emitter, 0, &[], &mut || 0.5, &mut || 0.0);
        assert_eq!(emitter.particles[0].pos_x, 0.0);
        assert_eq!(emitter.particles[0].birth_time, 3.0);
        emitter.parameter1 = 2.0;
        let object = SpawnTargetObject {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [10.0, 0.0, 0.0],
        };
        spawn_particle_from_targets(
            &mut emitter,
            0,
            &[Some(object)],
            &mut || 0.5,
            &mut || 0.0,
        );
        // position = (0, 2*0.5, 0) rotated identity + (10,0,0)
        assert_eq!(emitter.particles[0].pos_x, 10.0);
        assert_eq!(emitter.particles[0].pos_y, 1.0);
    }

    #[test]
    fn spawn_from_emitters_interpolates() {
        let mut emitter = make_emitter(1);
        let node = SpawnNode {
            position: [4.0, 0.0, 0.0],
            child_count: 2,
            parent_position: Some([0.0, 0.0, 0.0]),
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        };
        spawn_particle_from_emitters(
            &mut emitter,
            0,
            &[Some(node)],
            &mut |_| 0,
            &mut || 0.25,
            &mut || 0.0,
            &mut || 0.0,
        );
        assert_eq!(emitter.particles[0].pos_x, 1.0);
    }

    #[test]
    fn update_kills_and_respawns() {
        let mut emitter = make_emitter(2);
        emitter.parameter5 = 1.0;
        emitter.parameter4 = 1.0;
        emitter.particles[0].birth_time = 0.0;
        emitter.particles[0].life_factor = 2.0;
        emitter.particles[1].pos_x = PARTICLE_DEAD_MARKER;
        emitter.particles[1].birth_time = -10000.0;
        emitter.particle_count = 1;
        let mut spawned: Vec<usize> = Vec::new();
        update_particles(
            &mut emitter,
            1.0,
            false,
            true,
            &|| [0.0; 3],
            &mut |e, i| {
                spawned.push(i);
                e.particles[i].pos_x = 42.0;
            },
        );
        // delta=1, amount = 1/1*2 + 0 = 2 -> remaining 2
        // particle0: age 1, 1*2 > 1 -> killed then respawned
        assert_eq!(spawned, vec![0]);
        assert_eq!(emitter.particles[0].pos_x, 42.0);
        assert_eq!(emitter.particle_count, 1);
        assert_eq!(emitter.scale_time, 1.0);
    }
}
