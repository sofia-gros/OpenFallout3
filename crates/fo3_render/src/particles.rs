//! # パーティクルシミュレーション (Phase 10c)
//!
//! Gamebryo NiPSys 系の CPU シミュレーション。fo3_nif の型付きブロックから
//! 解決済みの [`ParticleSystemDef`] を構築し (scene::features)、固定シードの
//! 決定的 RNG で実行する (差分テスト可能)。
//!
//! 意味論の出典: Gamebryo 2.6 NiParticle 系 + nif.xml の
//! NiPSysModifierOrder (0=KillOld, 1000=Emitter, 2000=Spawn, 3000=General,
//! 4000=Force, 5000=Collider, 6000=PosUpdate, 7000=BoundUpdate)。
//! 近似として明示するもの: 爆発 (Bomb) は連続力場として近似、
//! 風 (BSWindModifier, 全 2 件) はシステム軸方向の定数加速度として近似、
//! 親速度 (BSParentVelocityModifier) は静止エミッタでは無作用、
//! ストリップ系 (BSStripParticleSystem) はクアッド描画で近似する。

use glam::{Mat4, Vec3};

/// コントローラのキー列 (時刻はコントローラ局所時間)。
#[derive(Clone, Debug, Default)]
pub struct KeyTrack {
    pub keys: Vec<(f32, f32)>,
    pub constant: f32,
    /// TimeControllerFlags の Cycle Type (0=LOOP, 1=REVERSE, 2=CLAMP)
    pub cycle: u16,
    pub frequency: f32,
    pub phase: f32,
    pub start: f32,
    pub stop: f32,
}

impl KeyTrack {
    pub fn constant(value: f32) -> Self {
        KeyTrack {
            keys: Vec::new(),
            constant: value,
            cycle: 2,
            frequency: 1.0,
            phase: 0.0,
            start: 0.0,
            stop: 0.0,
        }
    }

    /// コントローラ局所時刻への変換 (Gamebryo: phase + frequency * t を
    /// [start, stop] へ cycle 方式で写す)。
    pub fn local_time(&self, t: f32) -> f32 {
        if self.stop <= self.start {
            return self.start;
        }
        let span = self.stop - self.start;
        let mut lt = self.phase + self.frequency * t;
        match self.cycle {
            0 => {
                // LOOP
                lt = (lt - self.start).rem_euclid(span) + self.start;
            }
            1 => {
                // REVERSE (ping-pong)
                let x = (lt - self.start).rem_euclid(2.0 * span);
                lt = if x <= span {
                    self.start + x
                } else {
                    self.start + 2.0 * span - x
                };
            }
            _ => {
                lt = lt.clamp(self.start, self.stop);
            }
        }
        lt
    }

    /// 線形補間でサンプルする。
    pub fn sample(&self, t: f32) -> f32 {
        if self.keys.is_empty() {
            return self.constant;
        }
        let lt = self.local_time(t);
        let keys = &self.keys;
        if lt <= keys[0].0 {
            return keys[0].1;
        }
        for w in keys.windows(2) {
            if lt <= w[1].0 {
                let (t0, v0) = w[0];
                let (t1, v1) = w[1];
                if t1 <= t0 {
                    return v1;
                }
                return v0 + (v1 - v0) * (lt - t0) / (t1 - t0);
            }
        }
        keys[keys.len() - 1].1
    }

    /// bool トラック用: 直前のキーの値を取る (段階補間)。
    pub fn sample_step(&self, t: f32) -> f32 {
        if self.keys.is_empty() {
            return self.constant;
        }
        let lt = self.local_time(t);
        let mut v = self.keys[0].1;
        for &(kt, kv) in &self.keys {
            if kt <= lt {
                v = kv;
            } else {
                break;
            }
        }
        v
    }
}

/// エミッタ種別ごとの放出形状。
#[derive(Clone, Debug)]
pub enum EmitterShape {
    Box { width: f32, height: f32, depth: f32 },
    Cylinder { radius: f32, height: f32 },
    Sphere { radius: f32 },
    /// メッシュ頂点から放出 (頂点はエミッタ局所座標)。
    Mesh { vertices: Vec<Vec3> },
}

#[derive(Clone, Debug)]
pub struct EmitterDef {
    pub name: String,
    pub shape: EmitterShape,
    /// エミッタオブジェクト (またはシステム) のワールド変換
    pub world: Mat4,
    pub speed: f32,
    pub speed_variation: f32,
    pub declination: f32,
    pub declination_variation: f32,
    pub planar_angle: f32,
    pub planar_angle_variation: f32,
    pub initial_color: [f32; 4],
    pub initial_radius: f32,
    pub radius_variation: f32,
    pub life_span: f32,
    pub life_span_variation: f32,
    pub active: bool,
    /// 出生率 (particles/sec) トラック。None の場合は
    /// capacity / life_span で代替する (コントローラ無し系の近似)。
    pub birth_rate: Option<KeyTrack>,
    /// コントローラで駆動される速度上書き (EmitterSpeedCtlr)。
    pub speed_track: Option<KeyTrack>,
    pub life_span_track: Option<KeyTrack>,
    pub radius_track: Option<KeyTrack>,
}

#[derive(Clone, Debug)]
pub enum ModifierDef {
    AgeDeath {
        name: String,
        spawn_on_death: bool,
        spawn_modifier: Option<usize>,
        active_track: Option<KeyTrack>,
    },
    Spawn(Box<SpawnDef>),
    Gravity {
        name: String,
        object_world: Mat4,
        axis: Vec3,
        decay: f32,
        strength: f32,
        /// 0 = Wind (方向性), 1 = Point (点引力)
        force_type: u32,
        strength_track: Option<KeyTrack>,
        active_track: Option<KeyTrack>,
    },
    Drag {
        name: String,
        object_pos: Vec3,
        percentage: f32,
        range: f32,
        range_falloff: f32,
        active_track: Option<KeyTrack>,
    },
    Bomb {
        name: String,
        object_pos: Vec3,
        axis: Vec3,
        decay: f32,
        delta_v: f32,
        active_track: Option<KeyTrack>,
    },
    Wind {
        name: String,
        axis: Vec3,
        strength: f32,
        active_track: Option<KeyTrack>,
    },
    GrowFade {
        grow_time: f32,
        grow_generation: u16,
        fade_time: f32,
        fade_generation: u16,
        base_scale: f32,
        active_track: Option<KeyTrack>,
    },
    SimpleColor {
        fade_in_percent: f32,
        fade_out_percent: f32,
        color1_start: f32,
        color1_end: f32,
        color2_start: f32,
        color2_end: f32,
        colors: [[f32; 4]; 3],
        active_track: Option<KeyTrack>,
    },
    Rotation {
        rotation_speed: f32,
        rotation_speed_variation: f32,
        rotation_angle: f32,
        rotation_angle_variation: f32,
        random_rot_speed_sign: bool,
        active_track: Option<KeyTrack>,
    },
    PlanarCollider {
        object_world: Mat4,
        width: f32,
        height: f32,
        bounce: f32,
        die_on_collide: bool,
        spawn_on_collide: bool,
        spawn_modifier: Option<usize>,
    },
    SphericalCollider {
        center: Vec3,
        radius: f32,
        bounce: f32,
        die_on_collide: bool,
        spawn_on_collide: bool,
        spawn_modifier: Option<usize>,
    },
    /// 作用なし (バウンド更新・ストリップ更新・親速度など)。
    NoOp,
}

#[derive(Clone, Debug)]
pub struct SpawnDef {
    pub num_spawn_generations: u16,
    pub percentage_spawned: f32,
    pub min_num_to_spawn: u16,
    pub max_num_to_spawn: u16,
    pub spawn_speed_variation: f32,
    pub spawn_dir_variation: f32,
    pub life_span: f32,
    pub life_span_variation: f32,
}

/// 解決済みパーティクルシステム定義。
#[derive(Clone, Debug)]
pub struct ParticleSystemDef {
    pub world: Mat4,
    pub world_space: bool,
    pub capacity: usize,
    pub texture_path: Option<String>,
    /// true = 加算ブレンド (NiAlphaProperty の dst=ONE 系)
    pub additive: bool,
    /// (u_size, v_offset, v_size, u_offset) — 実データの格納順
    pub subtexture_offsets: Vec<[f32; 4]>,
    pub has_texture_indices: bool,
    pub emitters: Vec<EmitterDef>,
    /// order 昇順にソート済み
    pub modifiers: Vec<(u32, ModifierDef)>,
    /// ストリップ系 (BSStripParticleSystem) か
    pub is_strip: bool,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub life: f32,
    pub radius: f32,
    pub color: [f32; 4],
    pub angle: f32,
    pub angle_speed: f32,
    pub generation: u16,
    /// SimpleColor / GrowFade 適用後の描画半径
    pub draw_radius: f32,
    /// 描画色 (SimpleColor 適用後)
    pub draw_color: [f32; 4],
}

/// 決定的 RNG (xorshift32)。
#[derive(Clone, Copy, Debug)]
pub struct SimRng(pub u32);

impl SimRng {
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// [0, 1)
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// [-1, 1]
    pub fn signed(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
    /// base ± variation * U(-1,1) (Gamebryo の変動モデル)
    pub fn varied(&mut self, base: f32, variation: f32) -> f32 {
        base + variation * self.signed()
    }
}

/// パーティクルシミュレーションの実行状態。
pub struct ParticleSim {
    pub def: ParticleSystemDef,
    pub particles: Vec<Particle>,
    spawn_acc: Vec<f32>,
    pub time: f32,
    rng: SimRng,
    /// 累計スポーン数 (検証用)
    pub total_spawned: u64,
}

impl ParticleSim {
    pub fn new(def: ParticleSystemDef, seed: u32) -> Self {
        let n = def.emitters.len();
        ParticleSim {
            def,
            particles: Vec::new(),
            spawn_acc: vec![0.0; n],
            time: 0.0,
            rng: SimRng(seed | 1),
            total_spawned: 0,
        }
    }

    pub fn alive_count(&self) -> usize {
        self.particles.len()
    }

    fn track_active(track: &Option<KeyTrack>, t: f32) -> bool {
        match track {
            None => true,
            Some(tr) => tr.sample_step(t) > 0.5,
        }
    }

    /// 1 ステップ進める。
    pub fn update(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        self.time += dt;
        let t = self.time;
        let def = &self.def;

        // 1) 加齢と AgeDeath (ORDER_KILLOLDPARTICLES)
        let mut spawned_children: Vec<Particle> = Vec::new();
        let mut i = 0;
        while i < self.particles.len() {
            self.particles[i].age += dt;
            if self.particles[i].age >= self.particles[i].life {
                let dead = self.particles.swap_remove(i);
                // 死時スポーン
                for (_, m) in &def.modifiers {
                    if let ModifierDef::AgeDeath {
                        spawn_on_death,
                        spawn_modifier,
                        active_track,
                        ..
                    } = m
                    {
                        if *spawn_on_death && Self::track_active(active_track, t) {
                            if let Some(sp_idx) = spawn_modifier {
                                let room = def
                                    .capacity
                                    .saturating_sub(self.particles.len() + spawned_children.len());
                                let (kids, n) =
                                    make_children(def, &mut self.rng, *sp_idx, &dead, room);
                                spawned_children.extend(kids);
                                self.total_spawned += n;
                            }
                        }
                    }
                }
                continue;
            }
            i += 1;
        }

        // 2) 放出 (ORDER_EMITTER)
        for (ei, emitter) in def.emitters.iter().enumerate() {
            if !emitter.active {
                continue;
            }
            let rate = match &emitter.birth_rate {
                Some(track) => track.sample(t).max(0.0),
                None => {
                    if emitter.life_span > 0.0 {
                        def.capacity as f32 / emitter.life_span
                    } else {
                        0.0
                    }
                }
            };
            self.spawn_acc[ei] += rate * dt;
            let mut n = self.spawn_acc[ei].floor();
            self.spawn_acc[ei] -= n;
            while n >= 1.0 {
                n -= 1.0;
                if self.particles.len() + spawned_children.len() >= def.capacity {
                    break;
                }
                let p = make_particle(def, &mut self.rng, emitter, t);
                self.particles.push(p);
                self.total_spawned += 1;
            }
        }
        self.particles.extend(spawned_children);

        // 3) 力・衝突・位置 (order 昇順: GENERAL -> FORCE -> COLLIDER -> POS)
        //    位置積分は最後に一括で行う (NiPSysPositionModifier 相当)。
        for (_, m) in &def.modifiers {
            match m {
                ModifierDef::Gravity {
                    object_world,
                    axis,
                    decay,
                    strength,
                    force_type,
                    strength_track,
                    active_track,
                    ..
                } => {
                    if !Self::track_active(active_track, t) {
                        continue;
                    }
                    let s = strength_track
                        .as_ref()
                        .map(|tr| tr.sample(t))
                        .unwrap_or(*strength);
                    let origin = object_world.transform_point3(Vec3::ZERO);
                    let axis_w = object_world
                        .transform_vector3(*axis)
                        .normalize_or_zero();
                    for p in &mut self.particles {
                        let accel = if *force_type == 1 {
                            // Point: オブジェクト位置への引力 (decay で減衰)
                            let to = origin - p.pos;
                            let dist = to.length();
                            if dist > 1e-3 {
                                to / dist * (s / (1.0 + decay * dist))
                            } else {
                                Vec3::ZERO
                            }
                        } else {
                            axis_w * s
                        };
                        p.vel += accel * dt;
                    }
                }
                ModifierDef::Drag {
                    object_pos,
                    percentage,
                    range,
                    range_falloff,
                    active_track,
                    ..
                } => {
                    if !Self::track_active(active_track, t) {
                        continue;
                    }
                    let factor = (1.0 - percentage * dt).max(0.0);
                    for p in &mut self.particles {
                        let mut f = factor;
                        if *range > 0.0 {
                            let d = p.pos.distance(*object_pos);
                            if d > *range {
                                continue;
                            }
                            if *range_falloff > 0.0 {
                                f = 1.0 - (1.0 - factor) * (1.0 - d / range).powf(*range_falloff);
                            }
                        }
                        p.vel *= f;
                    }
                }
                ModifierDef::Bomb {
                    object_pos,
                    decay,
                    delta_v,
                    active_track,
                    ..
                } => {
                    if !Self::track_active(active_track, t) {
                        continue;
                    }
                    // 近似: 連続的な放射力場として適用する。
                    for p in &mut self.particles {
                        let to = p.pos - *object_pos;
                        let dist = to.length();
                        if dist > 1e-3 {
                            let a = delta_v * (-decay * dist).exp();
                            p.vel += (to / dist) * a * dt;
                        }
                    }
                }
                ModifierDef::Wind {
                    axis,
                    strength,
                    active_track,
                    ..
                } => {
                    if !Self::track_active(active_track, t) {
                        continue;
                    }
                    for p in &mut self.particles {
                        p.vel += *axis * strength * dt;
                    }
                }
                _ => {}
            }
        }
        // 位置積分
        for p in &mut self.particles {
            p.pos += p.vel * dt;
        }
        // 衝突 (積分後)
        let mut extra: Vec<Particle> = Vec::new();
        let mut i = 0;
        'outer: while i < self.particles.len() {
            for (_, m) in &def.modifiers {
                match m {
                    ModifierDef::PlanarCollider {
                        object_world,
                        width,
                        height,
                        bounce,
                        die_on_collide,
                        spawn_on_collide,
                        spawn_modifier,
                    } => {
                        let local = object_world.inverse().transform_point3(self.particles[i].pos);
                        if local.z.abs() < 1.0
                            && (*width <= 0.0 || local.x.abs() <= width * 0.5)
                            && (*height <= 0.0 || local.y.abs() <= height * 0.5)
                        {
                            // 平面近傍: 法線方向速度を反射 or 死亡
                            if *die_on_collide {
                                let dead = self.particles.swap_remove(i);
                                if *spawn_on_collide {
                                    if let Some(sp) = spawn_modifier {
                                        let room = def
                                            .capacity
                                            .saturating_sub(self.particles.len() + extra.len());
                                        let (kids, n) = make_children(
                                            def,
                                            &mut self.rng,
                                            *sp,
                                            &dead,
                                            room,
                                        );
                                        extra.extend(kids);
                                        self.total_spawned += n;
                                    }
                                }
                                continue 'outer;
                            }
                            let n = object_world
                                .transform_vector3(Vec3::Z)
                                .normalize_or_zero();
                            let vn = self.particles[i].vel.dot(n);
                            if vn < 0.0 {
                                self.particles[i].vel -= n * ((1.0 + bounce) * vn);
                            }
                        }
                    }
                    ModifierDef::SphericalCollider {
                        center,
                        radius,
                        bounce,
                        die_on_collide,
                        spawn_on_collide,
                        spawn_modifier,
                    } => {
                        let to = self.particles[i].pos - *center;
                        let dist = to.length();
                        if (dist - radius).abs() < 1.0 && dist > 1e-3 {
                            if *die_on_collide {
                                let dead = self.particles.swap_remove(i);
                                if *spawn_on_collide {
                                    if let Some(sp) = spawn_modifier {
                                        let room = def
                                            .capacity
                                            .saturating_sub(self.particles.len() + extra.len());
                                        let (kids, n) = make_children(
                                            def,
                                            &mut self.rng,
                                            *sp,
                                            &dead,
                                            room,
                                        );
                                        extra.extend(kids);
                                        self.total_spawned += n;
                                    }
                                }
                                continue 'outer;
                            }
                            let n = to / dist;
                            let vn = self.particles[i].vel.dot(n);
                            if vn < 0.0 {
                                self.particles[i].vel -= n * ((1.0 + bounce) * vn);
                            }
                        }
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        self.particles.extend(extra);

        // 4) 描画パラメータ (GrowFade / SimpleColor / Rotation)
        for p in &mut self.particles {
            let u = if p.life > 0.0 {
                (p.age / p.life).clamp(0.0, 1.0)
            } else {
                1.0
            };
            p.draw_radius = p.radius;
            p.draw_color = p.color;
            for (_, m) in &def.modifiers {
                match m {
                    ModifierDef::GrowFade {
                        grow_time,
                        grow_generation,
                        fade_time,
                        fade_generation,
                        base_scale,
                        active_track,
                    } => {
                        if !Self::track_active(active_track, t) {
                            continue;
                        }
                        let mut s = *base_scale;
                        if p.generation == *grow_generation && *grow_time > 0.0 {
                            s *= (p.age / grow_time).clamp(0.0, 1.0);
                        }
                        if p.generation == *fade_generation && *fade_time > 0.0 {
                            let remain = p.life - p.age;
                            s *= (remain / fade_time).clamp(0.0, 1.0);
                        }
                        p.draw_radius = p.radius * s;
                    }
                    ModifierDef::SimpleColor {
                        fade_in_percent,
                        fade_out_percent,
                        color1_start,
                        color1_end,
                        color2_start,
                        color2_end,
                        colors,
                        active_track,
                    } => {
                        if !Self::track_active(active_track, t) {
                            continue;
                        }
                        let c = if u < *color1_start {
                            colors[0]
                        } else if u < *color1_end {
                            let f = (u - color1_start) / (color1_end - color1_start).max(1e-6);
                            lerp4(colors[0], colors[1], f)
                        } else if u < *color2_start {
                            colors[1]
                        } else if u < *color2_end {
                            let f = (u - color2_start) / (color2_end - color2_start).max(1e-6);
                            lerp4(colors[1], colors[2], f)
                        } else {
                            colors[2]
                        };
                        let mut alpha = c[3];
                        if *fade_in_percent > 0.0 {
                            alpha *= (u / fade_in_percent).clamp(0.0, 1.0);
                        }
                        if *fade_out_percent > 0.0 {
                            alpha *= ((1.0 - u) / fade_out_percent).clamp(0.0, 1.0);
                        }
                        p.draw_color = [c[0], c[1], c[2], p.color[3] * alpha];
                    }
                    ModifierDef::Rotation { .. } => {
                        // 回転はスポーン時に angle / angle_speed へ焼き込み、
                        // ここでは age に応じて angle を進めるだけ。
                    }
                    _ => {}
                }
            }
            p.angle += p.angle_speed * dt;
        }
    }

    /// 描画用ワールド座標 (シミュレーションはワールド空間で実施)。
    pub fn particle_world_pos(&self, p: &Particle) -> Vec3 {
        p.pos
    }
}

/// エミッタから 1 粒子を生成する (純関数)。
fn make_particle(
    def: &ParticleSystemDef,
    rng: &mut SimRng,
    emitter: &EmitterDef,
    t: f32,
) -> Particle {
    // 放出位置 (エミッタ局所 -> ワールド)
    let local_pos = match &emitter.shape {
        EmitterShape::Box {
            width,
            height,
            depth,
        } => Vec3::new(
            rng.signed() * width * 0.5,
            rng.signed() * height * 0.5,
            rng.signed() * depth * 0.5,
        ),
        EmitterShape::Cylinder { radius, height } => {
            let a = rng.next_f32() * std::f32::consts::TAU;
            let r = radius * rng.next_f32().sqrt();
            Vec3::new(a.cos() * r, a.sin() * r, rng.signed() * height * 0.5)
        }
        EmitterShape::Sphere { radius } => {
            Vec3::new(rng.signed(), rng.signed(), rng.signed()).normalize_or_zero()
                * (radius * rng.next_f32())
        }
        EmitterShape::Mesh { vertices } => {
            if vertices.is_empty() {
                Vec3::ZERO
            } else {
                vertices[(rng.next_u32() as usize) % vertices.len()]
            }
        }
    };
    let pos = emitter.world.transform_point3(local_pos);
    // 速度方向: declination は +Z 軸からの角度、planar は XY 平面内の角度
    // (Gamebryo エミッタ規約)。
    let speed_base = emitter
        .speed_track
        .as_ref()
        .map(|tr| tr.sample(t))
        .unwrap_or(emitter.speed);
    let speed = rng.varied(speed_base, emitter.speed_variation);
    let dec = rng.varied(emitter.declination, emitter.declination_variation);
    let planar = rng.varied(emitter.planar_angle, emitter.planar_angle_variation);
    let dir_local = Vec3::new(
        dec.sin() * planar.sin(),
        dec.sin() * planar.cos(),
        dec.cos(),
    );
    let vel = emitter.world.transform_vector3(dir_local) * speed;
    let life_base = emitter
        .life_span_track
        .as_ref()
        .map(|tr| tr.sample(t))
        .unwrap_or(emitter.life_span);
    let life = rng.varied(life_base, emitter.life_span_variation).max(0.01);
    let radius_base = emitter
        .radius_track
        .as_ref()
        .map(|tr| tr.sample(t))
        .unwrap_or(emitter.initial_radius);
    let radius = rng.varied(radius_base, emitter.radius_variation).max(0.0);
    // 回転: RotationModifier があればその速度・初期角で初期化する
    let mut angle_speed = 0.0;
    let mut angle0 = 0.0;
    for (_, m) in &def.modifiers {
        if let ModifierDef::Rotation {
            rotation_speed,
            rotation_speed_variation,
            rotation_angle,
            rotation_angle_variation,
            random_rot_speed_sign,
            ..
        } = m
        {
            angle0 = rng.varied(*rotation_angle, *rotation_angle_variation);
            angle_speed = rng.varied(*rotation_speed, *rotation_speed_variation);
            if *random_rot_speed_sign && rng.next_f32() < 0.5 {
                angle_speed = -angle_speed;
            }
        }
    }
    Particle {
        // 注: シミュレーションは常にワールド空間で行う。Gamebryo の
        // world_space=false は「動くシステムに付着」する意味だが、
        // 本レンダラのシステムは配置後に動かないため等価になる。
        pos,
        vel,
        age: 0.0,
        life,
        radius,
        color: emitter.initial_color,
        angle: angle0,
        angle_speed,
        generation: 0,
        draw_radius: radius,
        draw_color: emitter.initial_color,
    }
}

/// Spawn モディファイアによる子粒子生成 (純関数)。
/// 戻り値: (生成された子粒子, 生成数)。`room` は容量の残り。
fn make_children(
    def: &ParticleSystemDef,
    rng: &mut SimRng,
    spawn_idx: usize,
    parent: &Particle,
    room: usize,
) -> (Vec<Particle>, u64) {
    let mut out = Vec::new();
    let spawn = match def.modifiers.get(spawn_idx) {
        Some((_, ModifierDef::Spawn(d))) => (**d).clone(),
        _ => return (out, 0),
    };
    if parent.generation >= spawn.num_spawn_generations {
        return (out, 0);
    }
    if rng.next_f32() > spawn.percentage_spawned.clamp(0.0, 1.0) {
        return (out, 0);
    }
    let lo = spawn.min_num_to_spawn as u32;
    let hi = spawn.max_num_to_spawn as u32;
    let count = if hi > lo {
        lo + rng.next_u32() % (hi - lo + 1)
    } else {
        lo
    };
    let mut n = 0u64;
    for _ in 0..count {
        if out.len() >= room {
            break;
        }
        let life = rng
            .varied(spawn.life_span, spawn.life_span_variation)
            .max(0.01);
        let speed_var = 1.0 + spawn.spawn_speed_variation * rng.signed();
        let mut vel = parent.vel * speed_var;
        if spawn.spawn_dir_variation > 0.0 {
            let jitter = Vec3::new(rng.signed(), rng.signed(), rng.signed())
                * (spawn.spawn_dir_variation * parent.vel.length());
            vel += jitter;
        }
        out.push(Particle {
            pos: parent.pos,
            vel,
            age: 0.0,
            life,
            radius: parent.radius,
            color: parent.color,
            angle: parent.angle,
            angle_speed: parent.angle_speed,
            generation: parent.generation + 1,
            draw_radius: parent.radius,
            draw_color: parent.color,
        });
        n += 1;
    }
    (out, n)
}

fn lerp4(a: [f32; 4], b: [f32; 4], f: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
        a[3] + (b[3] - a[3]) * f,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_def() -> ParticleSystemDef {
        ParticleSystemDef {
            world: Mat4::IDENTITY,
            world_space: true,
            capacity: 100,
            texture_path: None,
            additive: false,
            subtexture_offsets: Vec::new(),
            has_texture_indices: false,
            emitters: vec![EmitterDef {
                name: "emit".to_string(),
                shape: EmitterShape::Box {
                    width: 1.0,
                    height: 1.0,
                    depth: 1.0,
                },
                world: Mat4::IDENTITY,
                speed: 10.0,
                speed_variation: 0.0,
                declination: 0.0,
                declination_variation: 0.0,
                planar_angle: 0.0,
                planar_angle_variation: 0.0,
                initial_color: [1.0, 1.0, 1.0, 1.0],
                initial_radius: 2.0,
                radius_variation: 0.0,
                life_span: 1.0,
                life_span_variation: 0.0,
                active: true,
                birth_rate: Some(KeyTrack::constant(10.0)),
                speed_track: None,
                life_span_track: None,
                radius_track: None,
            }],
            modifiers: vec![(6000, ModifierDef::NoOp)],
            is_strip: false,
        }
    }

    #[test]
    fn emission_and_death_balance() {
        let mut sim = ParticleSim::new(test_def(), 42);
        let dt = 1.0 / 30.0;
        for _ in 0..60 {
            sim.update(dt);
        }
        // 10/s * 2s = 20 spawned; life 1s -> steady state ~10 alive
        assert_eq!(sim.total_spawned, 20);
        assert!(sim.alive_count() >= 9 && sim.alive_count() <= 11);
    }

    #[test]
    fn gravity_accelerates() {
        let mut def = test_def();
        def.modifiers = vec![(
            4000,
            ModifierDef::Gravity {
                name: "g".to_string(),
                object_world: Mat4::IDENTITY,
                axis: Vec3::new(0.0, 0.0, -1.0),
                decay: 0.0,
                strength: 100.0,
                force_type: 0,
                strength_track: None,
                active_track: None,
            },
        )];
        def.emitters[0].speed = 0.0;
        let mut sim = ParticleSim::new(def, 7);
        for _ in 0..30 {
            sim.update(1.0 / 30.0);
        }
        assert!(sim.alive_count() > 0);
        // 1 second of -100 z acceleration from rest -> the oldest particles
        // approach z velocity -100 (the newest are near 0, so scan all).
        assert!(
            sim.particles.iter().any(|p| p.vel.z < -50.0),
            "no particle accelerated: {:?}",
            sim.particles.iter().map(|p| p.vel.z).collect::<Vec<_>>()
        );
    }

    #[test]
    fn key_track_loop_and_clamp() {
        let mut tr = KeyTrack::constant(0.0);
        tr.keys = vec![(0.0, 0.0), (1.0, 10.0)];
        tr.start = 0.0;
        tr.stop = 1.0;
        tr.cycle = 2; // CLAMP
        assert_eq!(tr.sample(0.5), 5.0);
        assert_eq!(tr.sample(2.0), 10.0);
        tr.cycle = 0; // LOOP
        assert_eq!(tr.sample(1.5), 5.0);
    }
}
