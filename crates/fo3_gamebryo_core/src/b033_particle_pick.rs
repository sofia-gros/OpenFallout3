//! B033 ドラフト: ピック方式のパーティクルスポーン (要素を乱数で
//! 引き、文脈オブジェクト間補間または形状頂点から位置/方向を得る)。
//!
//! 乱数・メッシュビュー取得は名前付きシーム (引数) として明示する。

use super::b033_particle_emitter::ParticleEmitterState;
use super::b033_particle_update::{normalize_vector, rotate_vector};

/// 移動器 (点変換 = 回転 + 平行移動、ベクトル変換 = 回転のみ)。
#[derive(Clone, Copy, Debug)]
pub struct PickMover {
    /// 回転
    pub rotation: [[f32; 3]; 3],
    /// 平行移動
    pub translation: [f32; 3],
}

impl PickMover {
    /// 点変換 (回転して平行移動を加える)。
    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 3] {
        let r = rotate_vector(&self.rotation, p);
        [
            r[0] + self.translation[0],
            r[1] + self.translation[1],
            r[2] + self.translation[2],
        ]
    }

    /// ベクトル変換 (回転のみ)。
    pub fn transform_vector(&self, v: [f32; 3]) -> [f32; 3] {
        rotate_vector(&self.rotation, v)
    }
}

/// 文脈オブジェクト (位置と代替オブジェクトを持つ)。
#[derive(Clone, Copy, Debug)]
pub struct PickContextObject {
    /// 位置
    pub position: [f32; 3],
    /// 代替オブジェクトの位置 (補間相手)
    pub alt_position: [f32; 3],
}

/// 形状 (頂点列ペア。メッシュ経由の場合はビューをシームで得る)。
#[derive(Clone, Debug)]
pub struct PickShape {
    /// 要素数
    pub element_count: usize,
    /// 頂点列 A (無い場合はゼロ定数を使う)
    pub vec_a: Vec<[f32; 3]>,
    /// 頂点列 B (無い場合はゼロ定数を使う)
    pub vec_b: Vec<[f32; 3]>,
    /// メッシュ経由かどうか
    pub use_mesh: bool,
    /// メッシュの境界ビューが有効かどうか
    pub mesh_active: bool,
    /// メッシュビュー A
    pub mesh_vec_a: Vec<[f32; 3]>,
    /// メッシュビュー B
    pub mesh_vec_b: Vec<[f32; 3]>,
}

/// ピック対象要素。
#[derive(Clone, Debug)]
pub struct PickElement {
    /// 形状 (引き直し条件にも使う)
    pub shape: Option<PickShape>,
    /// 文脈オブジェクト列
    pub context_objects: Vec<PickContextObject>,
    /// 移動器
    pub mover: PickMover,
}

/// ピック方式で粒子 `index` をスポーンする。形状を持つ要素が
/// 引けるまで乱数で引き直し、文脈があれば 2 オブジェクト間を
/// 補間した位置と乱数方向の変換、無ければ形状頂点 (剰余添字) を
/// 位置/方向とし、変換フラグが立っていれば移動器を適用する。
/// 要素が 0 個なら位置・方向ともゼロ定数。
#[allow(clippy::too_many_arguments)]
pub fn pick_particle(
    emitter: &mut ParticleEmitterState,
    index: usize,
    elements: &[PickElement],
    apply_mover: bool,
    random_u32: &mut dyn FnMut() -> u32,
    random_signed: &mut dyn FnMut() -> f32,
) {
    let mut a = [0.0f32; 3];
    let mut b = [0.0f32; 3];
    if !elements.is_empty() {
        let mut element = &elements[(random_u32() as usize) % elements.len()];
        loop {
            if element.shape.is_some() {
                break;
            }
            element = &elements[(random_u32() as usize) % elements.len()];
        }
        if !element.context_objects.is_empty() {
            let objects = &element.context_objects;
            let obj = &objects[(random_u32() as usize) % objects.len()];
            let t = ((random_u32() as i32) as f64 / 32767.0) as f32;
            let lerp_s = 1.0 - t;
            a = [
                obj.position[0] * t + obj.alt_position[0] * lerp_s,
                obj.position[1] * t + obj.alt_position[1] * lerp_s,
                obj.position[2] * t + obj.alt_position[2] * lerp_s,
            ];
            let direction = normalize_vector([random_signed(), 0.0, random_signed()]);
            b = element.mover.transform_vector(direction);
        } else {
            let shape = element.shape.as_ref().unwrap();
            let remainder = (random_u32() as usize) % shape.element_count.max(1);
            if shape.use_mesh {
                if shape.mesh_active {
                    a = shape
                        .mesh_vec_a
                        .get(remainder)
                        .copied()
                        .unwrap_or([0.0; 3]);
                    b = shape
                        .mesh_vec_b
                        .get(remainder)
                        .copied()
                        .unwrap_or([0.0; 3]);
                }
            } else {
                a = shape.vec_a.get(remainder).copied().unwrap_or([0.0; 3]);
                b = shape.vec_b.get(remainder).copied().unwrap_or([0.0; 3]);
            }
            if apply_mover {
                a = element.mover.transform_point(a);
                b = element.mover.transform_vector(b);
            }
        }
    }
    let particle = &mut emitter.particles[index];
    particle.pos_x = a[0];
    particle.pos_y = a[1];
    particle.pos_z = a[2];
    particle.birth_time = emitter.scale_time;
    particle.dir_x = b[0];
    particle.dir_y = b[1];
    particle.dir_z = b[2];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b033_particle_emitter::ParticleShaderGlobals;

    fn mover_identity() -> PickMover {
        PickMover {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0; 3],
        }
    }

    #[test]
    fn pick_from_shape_vertices() {
        let mut globals = ParticleShaderGlobals::default();
        let mut emitter = ParticleEmitterState::new(1, &mut globals);
        emitter.scale_time = 2.0;
        let element = PickElement {
            shape: Some(PickShape {
                element_count: 2,
                vec_a: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
                vec_b: vec![[7.0, 8.0, 9.0], [10.0, 11.0, 12.0]],
                use_mesh: false,
                mesh_active: false,
                mesh_vec_a: vec![],
                mesh_vec_b: vec![],
            }),
            context_objects: vec![],
            mover: mover_identity(),
        };
        let mut seq = vec![0u32, 1u32].into_iter();
        pick_particle(
            &mut emitter,
            0,
            &[element],
            false,
            &mut || seq.next().unwrap(),
            &mut || 0.0,
        );
        assert_eq!(emitter.particles[0].pos_x, 4.0);
        assert_eq!(emitter.particles[0].dir_x, 10.0);
        assert_eq!(emitter.particles[0].birth_time, 2.0);
    }

    #[test]
    fn pick_from_context_lerp() {
        let mut globals = ParticleShaderGlobals::default();
        let mut emitter = ParticleEmitterState::new(1, &mut globals);
        let element = PickElement {
            shape: Some(PickShape {
                element_count: 1,
                vec_a: vec![],
                vec_b: vec![],
                use_mesh: false,
                mesh_active: false,
                mesh_vec_a: vec![],
                mesh_vec_b: vec![],
            }),
            context_objects: vec![PickContextObject {
                position: [10.0, 0.0, 0.0],
                alt_position: [0.0, 0.0, 0.0],
            }],
            mover: mover_identity(),
        };
        // element draw 0, object draw 0, t raw = 32767 -> t = 1.0
        let mut seq = vec![0u32, 0u32, 32767u32].into_iter();
        pick_particle(
            &mut emitter,
            0,
            &[element],
            false,
            &mut || seq.next().unwrap(),
            &mut || 0.0,
        );
        assert_eq!(emitter.particles[0].pos_x, 10.0);
    }
}
