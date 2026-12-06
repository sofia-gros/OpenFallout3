//! B043: 粒子平面コライダの計算（台帳 G033/G072 行群）。
//!
//! 一致基準は計算トレース。平面許容誤差などの原典グローバル定数は
//! フィールドとして保持し、値の確定は統合フェーズのシームとする。

use glam::{Mat3, Vec3};

/// 平面コライダ本体。
#[derive(Clone, Copy, Debug)]
pub struct PlanarCollider {
    /// 最後に衝突した位置。
    pub collision_position: Vec3,
    /// スポーン率フィールド（衝突時刻の記録にも使われる）。
    pub spawn_rate: f32,
    /// 第1方向ベクトル。
    pub first_vector: Vec3,
    /// 第2方向ベクトル。
    pub second_vector: Vec3,
    /// 幅の二乗。
    pub width_squared: f32,
    /// 高さの二乗。
    pub height_squared: f32,
    /// 半空間平面の法線。
    pub plane_normal: Vec3,
    /// 半空間平面の定数。
    pub plane_constant: f32,
    /// 経路オフセット。
    pub path_offset: Vec3,
    /// 回転（方向ベクトル変換用）。
    pub rotation: Mat3,
    /// 平面許容誤差（原典グローバル定数のシーム）。
    pub plane_tolerance: f32,
    /// 跳ね返り係数。
    pub bounce_factor: f32,
    /// 衝突時スポーンフラグ。
    pub spawn_on_collision: bool,
    /// 衝突時消滅フラグ。
    pub die_on_collision: bool,
}

/// 許容誤差の遅延初期化グローバル。
#[derive(Clone, Copy, Debug, Default)]
pub struct ToleranceGlobals {
    /// 初期化済みフラグ（bit0）。
    pub initialised: bool,
    /// 2 の冪で初期化される許容誤差値。
    pub value: f64,
}

/// 衝突テストの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollideOutcome {
    /// 次のコライダ（連鎖シーム）が返した結果をそのまま返す。
    Next(u32),
    /// このコライダが衝突した。
    HitSelf,
    /// 衝突なし。
    Miss,
}

impl PlanarCollider {
    fn plane_distance(&self, p: Vec3) -> f32 {
        let n = self.plane_normal;
        // 原典は y 成分から加算を始める展開ループで内積を double で計算する
        let sum = n.y as f64 * p.y as f64 + n.x as f64 * p.x as f64 + n.z as f64 * p.z as f64;
        (sum as f32) - self.plane_constant
    }

    fn within_extents(&self, point: Vec3) -> bool {
        let relative = point - self.path_offset;
        let x_axis = self.rotation * self.first_vector;
        let y_axis = self.rotation * self.second_vector;
        let along_x = x_axis * relative.dot(x_axis);
        let along_y = y_axis * relative.dot(y_axis);
        along_x.dot(along_x) < self.width_squared && along_y.dot(along_y) < self.height_squared
    }

    /// 粒子との衝突テスト。`collision_time` は入出力（残り時間→衝突時刻）。
    /// `next_result` は連鎖する次コライダの結果シーム。
    pub fn collide(
        &mut self,
        time: f32,
        collision_time: &mut f32,
        particle: Vec3,
        velocity: Vec3,
        tolerance_globals: &mut ToleranceGlobals,
        tolerance_exponent: f64,
        next_result: Option<u32>,
    ) -> CollideOutcome {
        let mut collided = false;
        let distance = self.plane_distance(particle);
        let tol = self.plane_tolerance;
        if tol > distance && tol > -distance {
            if self.within_extents(particle) {
                *collision_time = time;
                self.spawn_rate = time;
                self.collision_position = particle;
                return CollideOutcome::HitSelf;
            }
        } else {
            let duration = *collision_time - time;
            let delta = velocity * duration;
            let n = self.plane_normal;
            let projected_sum =
                delta.y as f64 * n.y as f64 + delta.x as f64 * n.x as f64 + delta.z as f64 * n.z as f64;
            let projected = projected_sum as f32;
            let mut terminal_distance = projected + distance;
            if terminal_distance.abs() < tol {
                terminal_distance = 0.0;
            }
            if terminal_distance * distance < 0.0 {
                let fraction = (-distance * duration) / projected;
                let mut hit = particle + velocity * fraction;
                if !tolerance_globals.initialised {
                    tolerance_globals.initialised = true;
                    tolerance_globals.value = 2.0f64.powf(tolerance_exponent) as f32 as f64;
                }
                let adjusted = self.plane_distance(hit);
                if adjusted * distance < 0.0 {
                    let max_coord =
                        hit.x.abs().max(hit.y.abs()).max(hit.z.abs());
                    let shift = self.plane_normal * (max_coord * tolerance_globals.value as f32);
                    if distance < 0.0 {
                        hit -= shift;
                    } else {
                        hit += shift;
                    }
                }
                if self.within_extents(hit) {
                    *collision_time = fraction + time;
                    self.collision_position = hit;
                    collided = true;
                    self.spawn_rate = fraction + time;
                }
            }
        }
        if let Some(id) = next_result {
            return CollideOutcome::Next(id);
        }
        if collided {
            CollideOutcome::HitSelf
        } else {
            CollideOutcome::Miss
        }
    }

    /// 平面衝突の応答: スポーン率が時刻と一致し内積が閾値未満なら法線成分を除去、
    /// それ以外は反射して跳ね返り係数を掛け、衝突後処理シームを呼ぶ。
    pub fn apply_planar_collision(
        &self,
        time: f32,
        velocity: &mut Vec3,
        slide_threshold: f32,
        on_collide: &mut dyn FnMut(),
    ) {
        let dot = self.plane_normal.dot(*velocity);
        let projection = self.plane_normal * dot;
        if self.spawn_rate == time && dot < slide_threshold {
            *velocity -= projection;
        } else {
            let twice = projection + projection;
            *velocity = (*velocity - twice) * self.bounce_factor;
            on_collide();
        }
    }
}

pub use crate::b043_collider_object::{
    planar_collider_shared, planar_collider_viewer_strings, HolderDestruction,
    PlanarColliderObject, PlanarColliderShared, RefHolder,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn collider() -> PlanarCollider {
        PlanarCollider {
            collision_position: Vec3::ZERO,
            spawn_rate: 0.0,
            first_vector: Vec3::X,
            second_vector: Vec3::Y,
            width_squared: 100.0,
            height_squared: 100.0,
            plane_normal: Vec3::Z,
            plane_constant: 0.0,
            path_offset: Vec3::ZERO,
            rotation: Mat3::IDENTITY,
            plane_tolerance: 0.001,
            bounce_factor: 0.5,
            spawn_on_collision: false,
            die_on_collision: false,
        }
    }

    #[test]
    fn near_plane_hit_sets_spawn_rate() {
        let mut c = collider();
        let mut ct = 5.0;
        let mut g = ToleranceGlobals::default();
        let out = c.collide(2.0, &mut ct, Vec3::new(1.0, 2.0, 0.0), Vec3::ZERO, &mut g, -8.0, None);
        assert_eq!(out, CollideOutcome::HitSelf);
        assert_eq!(ct, 2.0);
        assert_eq!(c.spawn_rate, 2.0);
        assert_eq!(c.collision_position, Vec3::new(1.0, 2.0, 0.0));
    }

    #[test]
    fn crossing_hit_fraction() {
        let mut c = collider();
        let mut ct = 3.0;
        let mut g = ToleranceGlobals::default();
        // 距離 +2、速度 -z で duration 2 → projected -4、fraction = (-2*2)/(-4) = 1
        let out = c.collide(
            1.0,
            &mut ct,
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, -2.0),
            &mut g,
            -8.0,
            None,
        );
        assert_eq!(out, CollideOutcome::HitSelf);
        assert_eq!(ct, 2.0);
        assert_eq!(c.spawn_rate, 2.0);
        assert!(g.initialised);
    }

    #[test]
    fn response_slides_when_spawn_matches() {
        let mut c = collider();
        c.spawn_rate = 4.0;
        let mut v = Vec3::new(1.0, 0.0, -3.0);
        let mut called = false;
        c.apply_planar_collision(4.0, &mut v, 0.0, &mut || called = true);
        assert_eq!(v, Vec3::new(1.0, 0.0, 0.0));
        assert!(!called);
    }

    #[test]
    fn response_reflects_and_scales() {
        let c = collider();
        let mut v = Vec3::new(1.0, 0.0, -3.0);
        let mut called = false;
        c.apply_planar_collision(9.0, &mut v, 0.0, &mut || called = true);
        assert_eq!(v, Vec3::new(0.5, 0.0, 1.5));
        assert!(called);
    }

}
