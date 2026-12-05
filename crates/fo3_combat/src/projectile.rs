//! 発射体の飛行 (PROJ レコードに基づく)。
//!
//! 弾道の基礎量のみを扱う。衝突判定そのものはレンダラ/物理 (Phase 5, 10)
//! の責務で、本モジュールは飛行時間・落下・射程・トレーサーの決定規則を供給する。

use fo3_esm::ProjectileData;

use crate::rng::CombatRng;

/// 飛行時間 (秒) = 距離 / 速度。速度 0 以下は無限大を返す。
pub fn flight_time(distance: f32, speed: f32) -> f32 {
    if speed <= 0.0 {
        return f32::INFINITY;
    }
    distance / speed
}

/// 落下量 (ゲームユニット) = 0.5 * gravity * t^2。
///
/// PROJ の gravity フィールドは原典パーサの注記通り units/s^2 相当として
/// 読む。ビーム系 (gravity 0) では落下しない。
pub fn drop(distance: f32, proj: &ProjectileData) -> f32 {
    let t = flight_time(distance, proj.speed);
    if !t.is_finite() {
        return 0.0;
    }
    0.5 * proj.gravity * t * t
}

/// 射程内か (PROJ の range を超えた発射体は消滅する)。
pub fn within_range(distance: f32, proj: &ProjectileData) -> bool {
    distance <= proj.range
}

/// 到達時の残存速度は原典では減衰しない (一定速) ため、
/// ダメージの距離減衰は発射体側には存在しない。
/// (V.A.T.S. の距離要素は命中率側でのみ扱う。)
pub fn is_beam(proj: &ProjectileData) -> bool {
    // 実測: レーザー系 PROJ の種別は 4 (Fallout3.esm 実測)。
    // fo3_esm 側の種別注記 (3: Beam) との差異は Phase 10 で再確認する。
    proj.projectile_type == 4 || proj.speed <= 0.0
}

/// トレーサー発生の判定: rng < tracer_chance。
pub fn tracer_roll(proj: &ProjectileData, rng: &mut dyn CombatRng) -> bool {
    rng.next_f32() < proj.tracer_chance
}

/// 爆発タイマー/近接信管を持つ発射体か。
pub fn has_explosion(proj: &ProjectileData) -> bool {
    proj.explosion.0 != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;
    use fo3_esm::FormId;

    fn proj(speed: f32, gravity: f32, range: f32) -> ProjectileData {
        ProjectileData {
            flags: 0,
            projectile_type: 1,
            gravity,
            speed,
            range,
            light: FormId(0),
            muzzle_flash_light: FormId(0),
            tracer_chance: 1.0,
            explosion_proximity: 0.0,
            explosion_timer: 0.0,
            explosion: FormId(0),
            sound: FormId(0),
            tail_slots: [0; 6],
        }
    }

    #[test]
    fn bullet_no_drop_and_fast() {
        // 実測: 通常弾 PROJ は speed 10000, gravity 0, range 10000
        let p = proj(10000.0, 0.0, 10000.0);
        assert_eq!(drop(5000.0, &p), 0.0);
        assert!((flight_time(5000.0, p.speed) - 0.5).abs() < 1e-6);
        assert!(within_range(9999.0, &p));
        assert!(!within_range(10001.0, &p));
    }

    #[test]
    fn fatman_like_arc() {
        // 実測: FatMan 発射体は speed 1500, gravity 1.0
        let p = proj(1500.0, 1.0, 10000.0);
        let d = drop(1500.0, &p);
        assert!((d - 0.5).abs() < 1e-6, "got {d}");
    }

    #[test]
    fn tracer_always_at_chance_one() {
        let p = proj(10000.0, 0.0, 10000.0);
        let mut rng = ScriptedRng::new(vec![0.999]);
        assert!(tracer_roll(&p, &mut rng));
    }
}
