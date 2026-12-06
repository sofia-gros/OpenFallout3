//! B033 ドラフト: パーティクルエミッタの状態・生成/破棄・時刻進行・
//! 初期化・共有クアッド表。
//!
//! 外部依存 (乱数・テクスチャ選択・シェーダ粒子数) は名前付きシーム
//! (引数) として明示する。未生存マーカーは f32 最大値。

/// 未生存パーティクルのマーカー値 (単精度最大値)。
pub const PARTICLE_DEAD_MARKER: f32 = f32::MAX;

/// パーティクル 1 個 (先頭 3 成分が位置、次の 3 成分が方向)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle {
    /// 位置 x
    pub pos_x: f32,
    /// 位置 y
    pub pos_y: f32,
    /// 位置 z
    pub pos_z: f32,
    /// 生成時刻 (スケール時刻系)
    pub birth_time: f32,
    /// 方向 x
    pub dir_x: f32,
    /// 方向 y
    pub dir_y: f32,
    /// 方向 z
    pub dir_z: f32,
    /// 寿命係数
    pub life_factor: f32,
    /// 角度 (ラジアン)
    pub angle: f32,
    /// 回転速度 (ラジアン)
    pub rotation_speed: f32,
    /// 速度係数
    pub speed_factor: f32,
    /// テクスチャ座標 (v * 100 + u の packed 値)
    pub texture_coord: f32,
}

impl Particle {
    /// 未生存状態へリセットする代入列 (位置=マーカー、時刻=-10000、方向=0)。
    pub fn reset_to_dead(&mut self) {
        self.pos_x = PARTICLE_DEAD_MARKER;
        self.pos_y = PARTICLE_DEAD_MARKER;
        self.pos_z = PARTICLE_DEAD_MARKER;
        self.birth_time = -10000.0;
        self.dir_x = 0.0;
        self.dir_y = 0.0;
        self.dir_z = 0.0;
    }
}

/// パーティクルシェーダ全体で共有する状態 (参照数とクアッド表)。
#[derive(Clone, Debug, Default)]
pub struct ParticleShaderGlobals {
    /// 生存中のエミッタ数 (生成で加算、破棄で減算)
    pub ref_count: u32,
    /// 共有フロートクアッド表 (遅延生成)
    pub quad_table: Option<Vec<[f32; 4]>>,
}

/// 共有クアッド表を取得する。既にあればそれを返し、無ければ
/// 粒子数 × 4 個のクアッドを確保し、先頭 粒子数 個へ添字値を
/// 4 成分すべてへ書き込んで返す。
pub fn ensure_float_quad_table(
    globals: &mut ParticleShaderGlobals,
    particle_count: usize,
) -> &[[f32; 4]] {
    if globals.quad_table.is_none() {
        let mut table = vec![[0.0f32; 4]; particle_count * 4];
        for (i, quad) in table.iter_mut().take(particle_count).enumerate() {
            let value = i as f32;
            *quad = [value, value, value, value];
        }
        globals.quad_table = Some(table);
    }
    globals.quad_table.as_deref().unwrap_or(&[])
}

/// エミッタのパラメータと粒子バッファ。
#[derive(Clone, Debug)]
pub struct ParticleEmitterState {
    /// 粒子バッファ
    pub particles: Vec<Particle>,
    /// 生存粒子数
    pub particle_count: i32,
    /// スケール時刻
    pub scale_time: f32,
    /// 保持オブジェクト ID (無し = None)
    pub retained_object: Option<u64>,
    /// パラメータ 1 (スポーン方向の大きさ)
    pub parameter1: f32,
    /// パラメータ 2
    pub parameter2: f32,
    /// パラメータ 3 (放出量の端数蓄積)
    pub parameter3: f32,
    /// パラメータ 4 (放出上限の割合)
    pub parameter4: f32,
    /// パラメータ 5 (寿命/放出間隔)
    pub parameter5: f32,
    /// パラメータ 6 (寿命ばらつき分子)
    pub parameter6: f32,
    /// パラメータ 7 (速度ばらつき分母)
    pub parameter7: f32,
    /// パラメータ 8 (速度ばらつき分子)
    pub parameter8: f32,
    /// パラメータ 9 (角度ばらつき)
    pub parameter9: f32,
    /// パラメータ 10 (回転速度中心)
    pub parameter10: f32,
    /// パラメータ 11 (回転速度ばらつき)
    pub parameter11: f32,
    /// パラメータ 12 (テクスチャ横分割)
    pub parameter12: f32,
    /// パラメータ 13 (テクスチャ縦分割)
    pub parameter13: f32,
    /// 回転中心角 (度)
    pub rotation: f32,
    /// スポーン方式の選択値 (0=ピック / 1=エミッタ / 2=対象)
    pub data_value: i32,
    /// 有効フラグ
    pub enabled: bool,
    /// 速度ベクトル
    pub velocity: [f32; 3],
    /// 加速度ベクトル
    pub acceleration: [f32; 3],
    /// 色 1 (RGBA)
    pub color1: [f32; 4],
    /// 色 2 (RGBA)
    pub color2: [f32; 4],
    /// 色 3 (RGBA)
    pub color3: [f32; 4],
    /// アルファ
    pub alpha: f32,
    /// 粒子位置
    pub particle_position: [f32; 3],
    /// 末尾フィールド (オフセット 148 相当)
    pub field_148: f32,
    /// 対象配列の初期容量
    pub array_capacity: u32,
    /// 対象配列の増加量
    pub array_grow: u32,
    /// オフセット 0x58 へ書かれる値
    pub field_58: i32,
    /// オフセット 0x1c へ書かれる値
    pub field_1c: i32,
}

impl ParticleEmitterState {
    /// エミッタを生成する。対象配列は容量 10 / 増加 10 で初期化され、
    /// 共有クアッド表を確保し、粒子バッファはシェーダ粒子数ぶん
    /// ゼロ初期化される。共有参照数は 1 増える。
    pub fn new(shader_particle_count: usize, globals: &mut ParticleShaderGlobals) -> Self {
        ensure_float_quad_table(globals, shader_particle_count);
        globals.ref_count += 1;
        ParticleEmitterState {
            particles: vec![Particle::default(); shader_particle_count],
            particle_count: 0,
            scale_time: 0.0,
            retained_object: None,
            parameter1: 0.0,
            parameter2: 0.0,
            parameter3: 0.0,
            parameter4: 1.0,
            parameter5: 0.0,
            parameter6: 0.0,
            parameter7: 0.0,
            parameter8: 0.0,
            parameter9: 0.0,
            parameter10: 0.0,
            parameter11: 0.0,
            parameter12: 1.0,
            parameter13: 1.0,
            rotation: 0.0,
            data_value: 0,
            enabled: true,
            velocity: [0.0; 3],
            acceleration: [0.0; 3],
            color1: [0.0; 4],
            color2: [0.0; 4],
            color3: [0.0; 4],
            alpha: 1.0,
            particle_position: [0.0; 3],
            field_148: 0.0,
            array_capacity: 10,
            array_grow: 10,
            field_58: 0x18,
            field_1c: 0x10,
        }
    }

    /// エミッタを破棄する。保持オブジェクトの参照を外し (戻り値 =
    /// 外した ID)、共有参照数を減らし、0 になれば共有クアッド表を
    /// 解放する。
    pub fn destroy(&mut self, globals: &mut ParticleShaderGlobals) -> Option<u64> {
        let released = self.retained_object.take();
        globals.ref_count -= 1;
        if globals.ref_count == 0 {
            globals.quad_table = None;
        }
        released
    }

    /// 全粒子の時刻を進める。スケール時刻との差分を、未生存でない
    /// 粒子の生成時刻へ加算し、スケール時刻を更新する。
    pub fn advance_particle_times(&mut self, time: f32) {
        let delta = time - self.scale_time;
        for particle in self.particles.iter_mut() {
            if particle.pos_x != PARTICLE_DEAD_MARKER {
                particle.birth_time += delta;
            }
        }
        self.scale_time = time;
    }

    /// 全粒子を初期化する。寿命/速度ばらつきを先に計算し、スケール
    /// 時刻を設定してから各粒子へ初期値を書き込む。テクスチャ添字は
    /// シーム、乱数は `random_range(a, b)` シーム (引数順は原典通り)。
    pub fn init_particles(
        &mut self,
        time: f32,
        random_range: &mut dyn FnMut(f32, f32) -> f32,
        texture_index: &dyn Fn(i32) -> i32,
    ) {
        let life_variation = self.parameter6 / self.parameter5;
        let speed_variation = self.parameter8 / self.parameter7;
        self.scale_time = time;
        for i in 0..self.particles.len() {
            let life = random_range(1.0 + life_variation, 1.0 - life_variation);
            let mut angle = random_range(
                self.parameter9 + self.rotation,
                self.rotation - self.parameter9,
            );
            angle *= 0.01745329238474369;
            let mut rotation_speed = random_range(
                self.parameter11 + self.parameter10,
                self.parameter10 - self.parameter11,
            );
            rotation_speed *= 0.01745329238474369;
            let speed = random_range(1.0 + speed_variation, 1.0 - speed_variation);
            let bound_x = self.parameter12 as i32;
            let texture_x = texture_index(bound_x) as f32;
            let bound_y = self.parameter13 as i32;
            let texture_y = texture_index(bound_y) as f32;
            let v = texture_y / self.parameter13;
            let u = texture_x / self.parameter12;
            let texture = v * 100.0 + u;
            let particle = &mut self.particles[i];
            particle.pos_x = PARTICLE_DEAD_MARKER;
            particle.pos_y = PARTICLE_DEAD_MARKER;
            particle.pos_z = PARTICLE_DEAD_MARKER;
            particle.birth_time = -10000.0;
            particle.dir_x = 0.0;
            particle.dir_y = 0.0;
            particle.dir_z = 0.0;
            particle.life_factor = life;
            particle.angle = angle;
            particle.rotation_speed = rotation_speed;
            particle.speed_factor = speed;
            particle.texture_coord = texture;
        }
        self.particle_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctor_defaults_and_destroy_refcount() {
        let mut globals = ParticleShaderGlobals::default();
        let mut emitter = ParticleEmitterState::new(3, &mut globals);
        assert_eq!(globals.ref_count, 1);
        assert_eq!(emitter.parameter4, 1.0);
        assert_eq!(emitter.parameter12, 1.0);
        assert_eq!(emitter.alpha, 1.0);
        assert!(emitter.enabled);
        assert_eq!(emitter.field_58, 0x18);
        assert_eq!(emitter.field_1c, 0x10);
        assert_eq!(emitter.particles.len(), 3);
        emitter.retained_object = Some(77);
        assert_eq!(emitter.destroy(&mut globals), Some(77));
        assert_eq!(globals.ref_count, 0);
        assert!(globals.quad_table.is_none());
    }

    #[test]
    fn quad_table_fill() {
        let mut globals = ParticleShaderGlobals::default();
        let table = ensure_float_quad_table(&mut globals, 3).to_vec();
        assert_eq!(table.len(), 12);
        assert_eq!(table[0], [0.0; 4]);
        assert_eq!(table[1], [1.0; 4]);
        assert_eq!(table[2], [2.0; 4]);
        assert_eq!(table[3], [0.0; 4]);
    }

    #[test]
    fn advance_times_skips_dead() {
        let mut globals = ParticleShaderGlobals::default();
        let mut emitter = ParticleEmitterState::new(2, &mut globals);
        emitter.scale_time = 2.0;
        emitter.particles[0].birth_time = 1.0;
        emitter.particles[1].pos_x = PARTICLE_DEAD_MARKER;
        emitter.particles[1].birth_time = 5.0;
        emitter.advance_particle_times(4.5);
        assert_eq!(emitter.particles[0].birth_time, 3.5);
        assert_eq!(emitter.particles[1].birth_time, 5.0);
        assert_eq!(emitter.scale_time, 4.5);
    }

    #[test]
    fn init_particles_values() {
        let mut globals = ParticleShaderGlobals::default();
        let mut emitter = ParticleEmitterState::new(1, &mut globals);
        emitter.parameter5 = 2.0;
        emitter.parameter6 = 1.0;
        emitter.parameter7 = 4.0;
        emitter.parameter8 = 2.0;
        emitter.parameter12 = 4.0;
        emitter.parameter13 = 2.0;
        emitter.particle_count = 9;
        let mut calls: Vec<(f32, f32)> = Vec::new();
        emitter.init_particles(
            7.0,
            &mut |a, b| {
                calls.push((a, b));
                a
            },
            &|bound| bound - 1,
        );
        // life: (1+0.5, 1-0.5), angle: (0,0), rot: (0,0), speed: (1+0.5, 1-0.5)
        assert_eq!(calls[0], (1.5, 0.5));
        assert_eq!(calls[3], (1.5, 0.5));
        let p = emitter.particles[0];
        assert_eq!(p.pos_x, PARTICLE_DEAD_MARKER);
        assert_eq!(p.birth_time, -10000.0);
        assert_eq!(p.life_factor, 1.5);
        // texture: x = (4-1)/4 = 0.75, y = (2-1)/2 = 0.5 -> 0.5*100+0.75
        assert_eq!(p.texture_coord, 50.75);
        assert_eq!(emitter.scale_time, 7.0);
        assert_eq!(emitter.particle_count, 0);
    }
}
