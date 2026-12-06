//! 空気フィールド修飾子群の下書き: 方向の設定、生成時初期値、
//! 空気摩擦の粒子更新（2系統）、複製、全体更新、読込み、保存。

/// 3成分ベクトルの基本演算（原典の計算順序で書く）。
pub fn v_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// 減算。
pub fn v_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// スカラー倍。
pub fn v_mul(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
/// 内積。
pub fn v_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// 二乗長。
pub fn v_sqr_len(a: [f32; 3]) -> f32 {
    v_dot(a, a)
}
/// 正規化: 長さで割る。長さ 0 の場合はそのまま返す。
pub fn v_normalize(a: [f32; 3]) -> [f32; 3] {
    let len = v_sqr_len(a).sqrt();
    if len == 0.0 {
        return a;
    }
    [a[0] / len, a[1] / len, a[2] / len]
}

/// 方向設定の中核: 元の3成分を2か所（フィールドと方向ベクトル）へ入れ、
/// 方向を正規化し、正規化結果が番兵ベクトルと完全一致したら
/// 代替ベクトルへ置き換える。戻り値は最終方向。
pub fn set_air_direction(source: [f32; 3], sentinel: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let mut dir = v_normalize(source);
    if dir == sentinel {
        dir = fallback;
    }
    dir
}

/// 生成時初期値: 方向は -Z 単位ベクトル、経路オフセットは 0、
/// 第1パラメータは単精度最大値。
pub fn air_field_defaults() -> ([f32; 3], [f32; 3], f32) {
    ([0.0, 0.0, -1.0], [0.0, 0.0, 0.0], f32::MAX)
}

/// 粒子1件（速度と最終更新時刻）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirParticleState {
    /// 速度
    pub velocity: [f32; 3],
    /// 位置（距離判定系統のみ使う）
    pub position: [f32; 3],
    /// 最終更新時刻
    pub last_update: f32,
}

/// 空気摩擦更新の中核（2系統共通）: 影響度が 0 なら何もしない。
/// 空気速度 = 影響度 × ワールド方向（回転適用済みかどうかは呼び出し側）。
/// 各粒子で経過時間が 0 でなければ、（距離判定系統では変換済み位置からの
/// 距離二乗が上限以下かも判定し、）相対速度と空気速度の内積が負のとき
/// 速度 += 摩擦 × 空気速度 × 経過時間。
pub fn update_air_friction(
    influence: f32,
    world_dir: [f32; 3],
    field_position: [f32; 3],
    max_distance_squared: f32,
    distance_check: bool,
    air_friction: f32,
    time: f32,
    particles: &mut [AirParticleState],
) -> bool {
    if influence == 0.0 {
        return false;
    }
    let air_vel = v_mul(world_dir, influence);
    for p in particles.iter_mut() {
        let elapsed = time - p.last_update;
        if elapsed != 0.0 {
            if distance_check {
                let diff = v_sub(p.position, field_position);
                if v_sqr_len(diff) > max_distance_squared {
                    continue;
                }
            }
            let rel = v_sub(p.velocity, air_vel);
            if v_dot(rel, air_vel) < 0.0 {
                p.velocity = v_add(p.velocity, v_mul(v_mul(air_vel, air_friction), elapsed));
            }
        }
    }
    true
}

/// 複製の中核: 確保できれば既定生成し、基底複製（シーム）の後に
/// 自分の方向元（+0x40）で方向設定を行う。確保できなければ無し。
pub fn clone_air_field(allocated: bool, own_source: [f32; 3], sentinel: [f32; 3], fallback: [f32; 3]) -> Option<[f32; 3]> {
    if allocated {
        Some(set_air_direction(own_source, sentinel, fallback))
    } else {
        None
    }
}

/// 全体更新の粒子1件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FullAirParticle {
    /// 位置
    pub position: [f32; 3],
    /// 速度
    pub velocity: [f32; 3],
    /// 生成時刻
    pub creation_time: f32,
}

/// 全体更新の入力。
#[derive(Clone, Copy, Debug)]
pub struct FullAirInput {
    /// 粒子数 0 または発生源なしなら即終了
    pub has_source: bool,
    /// 減衰
    pub attenuation: f32,
    /// 速度継承率
    pub inherit_velocity: f32,
    /// 広がり有効
    pub enable_spread: bool,
    /// 最大距離使用
    pub use_max_distance: bool,
    /// 最大距離二乗
    pub max_distance_squared: f32,
    /// 最大距離
    pub max_distance: f32,
    /// 空気摩擦
    pub air_friction: f32,
    /// 単位速度（変換済み、呼び出し側シームで計算）
    pub unit_velocity: [f32; 3],
    /// 所有者位置
    pub owner_position: [f32; 3],
    /// 広がり角から引いた最小内積（広がり無効時は 0）
    pub min_dot: f32,
}

/// 全体更新の中核ループ: 単位速度の二乗長が 0 なら終了。
/// 各粒子で経過 0 は飛ばし、最大距離使用時は距離二乗で判定し、
/// 広がり時は位置差分を正規化した方向と場速度の内積が最小未満なら飛ばす。
/// 現在速度と目標速度の差と目標の内積が負でなければ飛ばし、
/// 係数は経過時間（距離制限＋減衰時は (1-距離/最大距離)^減衰 × 経過）。
/// 速度 += (摩擦 × 目標速度) × 係数。
pub fn update_air_full(input: &FullAirInput, time: f32, particles: &mut [FullAirParticle]) -> bool {
    if particles.is_empty() || !input.has_source {
        return false;
    }
    if input.attenuation == 0.0 && input.inherit_velocity == 0.0 && !input.enable_spread {
        // この場合は摩擦専用更新へ委譲する分岐（呼び出し側シーム）
        return false;
    }
    let unit_velocity = input.unit_velocity;
    if v_sqr_len(unit_velocity) == 0.0 {
        return false;
    }
    let speed = v_sqr_len(unit_velocity).sqrt();
    let field_velocity = unit_velocity;
    for p in particles.iter_mut() {
        let delta = time - p.creation_time;
        if delta == 0.0 {
            continue;
        }
        let offset = v_sub(p.position, input.owner_position);
        let dist_sqr = v_sqr_len(offset);
        if input.use_max_distance && !(dist_sqr <= input.max_distance_squared) {
            continue;
        }
        let mut velocity = unit_velocity;
        if input.enable_spread {
            velocity = v_normalize(offset);
            if v_dot(field_velocity, velocity) < input.min_dot {
                continue;
            }
            velocity = v_mul(velocity, speed);
        }
        let difference = v_sub(p.velocity, velocity);
        if !(v_dot(difference, velocity) < 0.0) {
            continue;
        }
        let mut factor = delta;
        if input.use_max_distance && input.attenuation != 0.0 {
            let distance = dist_sqr.sqrt();
            let normalized = 1.0 - distance / input.max_distance;
            factor = normalized.powf(input.attenuation) * delta;
        }
        p.velocity = v_add(p.velocity, v_mul(v_mul(velocity, input.air_friction), factor));
    }
    true
}

/// 広がりの最小内積: 角度 = 広がり × 角度定数、表引き
/// index = ((角度 × (512 / 円周定数)) の整数部) & 511。
pub fn spread_min_dot(spread: f32, angle_const: f32, pi_const: f32, table: &[f32; 512]) -> f32 {
    let angle = spread * angle_const;
    table[((angle * (512.0 / pi_const)) as i32 & 511) as usize]
}

/// 読込みの中核順序: 基底読込み、ベクトル読込み（シーム）、方向設定、
/// 2つの浮動値、3つの真偽バイト、最後の浮動値。
pub fn air_load_order() -> [&'static str; 8] {
    ["base_load", "vector_load", "set_direction", "value58", "value5c", "bool60", "bool61", "bool62_and_value64"]
}

/// 保存の中核順序（重力系統）: 基底、色、2つの浮動値、3つの真偽バイト、
/// 最後の浮動値。
pub fn air_save_order() -> [&'static str; 7] {
    ["base_save", "color_save", "value58", "value5c", "bools", "value64", "done"]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direction_sentinel() {
        let d = set_air_direction([0.0, 0.0, 2.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        assert_eq!(d, [1.0, 0.0, 0.0]);
        let d2 = set_air_direction([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        assert_eq!(d2, [1.0, 0.0, 0.0]);
        let (dir, off, p) = air_field_defaults();
        assert_eq!(dir, [0.0, 0.0, -1.0]);
        assert_eq!(off, [0.0; 3]);
        assert_eq!(p, f32::MAX);
    }
    #[test]
    fn friction_applies_when_dot_negative() {
        let mut ps = [AirParticleState { velocity: [0.0, 0.0, 0.0], position: [0.0; 3], last_update: 0.0 }];
        let ran = update_air_friction(1.0, [1.0, 0.0, 0.0], [0.0; 3], 100.0, true, 0.5, 2.0, &mut ps);
        assert!(ran);
        assert_eq!(ps[0].velocity, [1.0, 0.0, 0.0]);
        // 影響度 0 では何もしない
        let mut ps2 = [AirParticleState { velocity: [0.0; 3], position: [0.0; 3], last_update: 0.0 }];
        assert!(!update_air_friction(0.0, [1.0, 0.0, 0.0], [0.0; 3], 1.0, false, 1.0, 1.0, &mut ps2));
        // 経過 0 では変えない
        let mut ps3 = [AirParticleState { velocity: [0.0; 3], position: [0.0; 3], last_update: 1.0 }];
        update_air_friction(1.0, [1.0, 0.0, 0.0], [0.0; 3], 1.0, false, 1.0, 1.0, &mut ps3);
        assert_eq!(ps3[0].velocity, [0.0; 3]);
    }
    #[test]
    fn full_update_moves_toward_field() {
        let input = FullAirInput {
            has_source: true, attenuation: 0.0, inherit_velocity: 1.0, enable_spread: false,
            use_max_distance: false, max_distance_squared: 0.0, max_distance: 1.0,
            air_friction: 1.0, unit_velocity: [2.0, 0.0, 0.0], owner_position: [0.0; 3], min_dot: 0.0,
        };
        let mut ps = [FullAirParticle { position: [0.0; 3], velocity: [0.0; 3], creation_time: 0.0 }];
        assert!(update_air_full(&input, 1.0, &mut ps));
        assert_eq!(ps[0].velocity, [2.0, 0.0, 0.0]);
        let mut table = [0.0f32; 512];
        table[0] = 1.0;
        assert_eq!(spread_min_dot(0.0, 3.0, 3.0, &table), 1.0);
    }
}
