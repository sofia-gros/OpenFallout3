//! カメラおよびキャラクタ物理移動（ウォークスルー）コントローラー。
//!
//! 参照元: Gamebryo 2.6 カメラ制御 & Havok キャラクタ移動

use crate::camera::PlayerCamera;
use crate::player::PlayerActor;
use crate::types::CameraMode;
use fo3_physics::{
    calculate_character_movement, CharacterMovementInput, RapierCharacterController,
    RapierPhysicsWorld, CHARACTER_MAX_VELOCITY_DELTA, CHARACTER_MOVEMENT_GAIN,
    WORLD_GRAVITY_Z,
};
use fo3_render::OrbitCamera;
use std::time::Instant;

/// 1フレームにシミュレーションへ渡せる最大時間（秒）。
///
/// デバッガ停止などの復帰時に過大な移動を防ぐための上限であり、通常の
/// 低 FPS 時間を 1/60 秒へ切り詰める用途には使わない。
const MAX_FRAME_DT: f32 = 0.5;

/// 実測フレーム時間をゲーム更新へ渡す値へ正規化する。
fn simulation_delta(raw_dt: f32) -> f32 {
    raw_dt.clamp(0.001, MAX_FRAME_DT)
}

/// 入力と移動状態を保持するコントローラー。
pub struct Controller {
    pub camera_mode: CameraMode,
    pub camera: OrbitCamera,
    pub player_camera: PlayerCamera,
    pub player_actor: Option<PlayerActor>,
    pub physics_world: RapierPhysicsWorld,
    pub character_controller: RapierCharacterController,
    pub initial_spawn_point: glam::Vec3,
    pub vertical_velocity: f32,
    /// 移動計算が最後に出力した水平速度 (次フレームの現在速度として使う)
    pub character_velocity: glam::Vec3,
    pub last_frame_time: Instant,
    // キー入力状態
    pub key_forward: bool,
    pub key_backward: bool,
    pub key_left: bool,
    pub key_right: bool,
    pub key_jump: bool,
    pub key_run: bool,
    pub key_sneak: bool,
    /// 常時走行 (Always Run) 状態。実機デフォルトは ON
    /// (Fallout_default.ini [Controls] bAlwaysRunByDefault=1)、CapsLock で切替。
    /// 実効走行 = always_run XOR Shift 押下。
    pub always_run: bool,
    /// 自動移動 (Auto Move, Q) 状態。
    pub auto_move: bool,
    // マウス入力状態
    pub left_mouse_down: bool,
    pub right_mouse_down: bool,
    pub last_mouse_pos: Option<(f64, f64)>,
}

impl Controller {
    pub fn new(
        aspect: f32,
        bounds_center: glam::Vec3,
        bounds_radius: f32,
        spawn_pos: glam::Vec3,
        physics_world: RapierPhysicsWorld,
    ) -> Self {
        let mut camera = OrbitCamera::new(aspect);
        camera.focus(bounds_center, bounds_radius);
        println!(
            "カメラ自動フォーカス: 注視点 {:?}, 距離 {:.1}",
            camera.target, camera.distance
        );

        let mut player_camera = PlayerCamera::new(aspect);
        player_camera.yaw = camera.yaw;
        player_camera.pitch = camera.pitch;

        let character_controller = RapierCharacterController::new(spawn_pos);

        Self {
            camera_mode: CameraMode::Standard,
            camera,
            player_camera,
            player_actor: None,
            physics_world,
            character_controller,
            initial_spawn_point: spawn_pos,
            vertical_velocity: 0.0,
            character_velocity: glam::Vec3::ZERO,
            last_frame_time: Instant::now(),
            key_forward: false,
            key_backward: false,
            key_left: false,
            key_right: false,
            key_jump: false,
            key_run: true, // Fallout 3 デフォルトは常時Run (ShiftでWalk切替)
            key_sneak: false,
            always_run: true,
            auto_move: false,
            left_mouse_down: false,
            right_mouse_down: false,
            last_mouse_pos: None,
        }
    }

    /// フレームごとの物理・キャラクタ位置更新を行い、dt (秒) を返す。
    pub fn update(&mut self) -> f32 {
        let now = Instant::now();
        // デバッガ停止やウィンドウ復帰直後に、単一フレームで過大な物理移動を
        // 発生させないための上限である。低 FPS 時にここで時間を 1/60 秒へ
        // 切り捨てると、クエストタイマーやフェードが実時間より遅く進む。
        let raw_dt = (now - self.last_frame_time).as_secs_f32();
        let dt = simulation_delta(raw_dt);
        self.last_frame_time = now;

        // Fallout 3 実機標準プレイヤーカメラ（物理シミュレーション & KCC）
        if self.camera_mode == CameraMode::Standard {
            // 水平面上の移動方向（PlayerCamera のヨー角から計算: Z-up 右手系）
            let cam_yaw = self.player_camera.yaw;
            let forward = glam::Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0).normalize();
            let right = glam::Vec3::new(cam_yaw.sin(), -cam_yaw.cos(), 0.0).normalize();

            let mut move_dir = glam::Vec3::ZERO;
            if self.key_forward || self.auto_move {
                move_dir += forward;
            }
            if self.key_backward {
                move_dir -= forward;
            }
            if self.key_right {
                move_dir += right;
            }
            if self.key_left {
                move_dir -= right;
            }

            let is_moving = move_dir.length_squared() > 0.001;
            let normalized_dir = if is_moving {
                Some(move_dir.normalize())
            } else {
                None
            };

            // Fallout 3 実機 GMST 移動速度準拠 (マージ済みロードオーダー実測):
            // 歩行 = fMoveBaseSpeed 77.0、走行 = 77.0 × fMoveRunMult 4.0 = 308.0、
            // スニーク = 77.0 × fMoveSneakMult 0.57 = 43.89。
            let move_speed = if self.key_sneak {
                43.89
            } else if self.key_run {
                308.0
            } else {
                77.0
            };
            let horiz_velocity = if let Some(dir) = normalized_dir {
                dir * move_speed
            } else {
                glam::Vec3::ZERO
            };

            // 重力とジャンプ。重力は原典の既定値から換算した共有定数を使う。
            if self.character_controller.is_grounded {
                if self.key_jump {
                    self.vertical_velocity = 350.0; // ジャンプ初速
                } else {
                    // 原典の地上状態に定数の押し下げバイアスは無い。
                    self.vertical_velocity = 0.0;
                }
            } else {
                self.vertical_velocity += WORLD_GRAVITY_Z * dt;
                self.vertical_velocity = self.vertical_velocity.clamp(-1200.0, 500.0);
            }

            // 原典の地上移動: 希望速度 (Z はゼロ) を接地面のサーフェス
            // フレームで現在速度へ寄せ、斜面沿いに全速を保つ。鉛直成分は
            // 移動計算の前後で独立に保持される (計算前の現在速度の Z を
            // 計算後に復元する) ため、重力・ジャンプの経路はフレーム
            // 回転の影響を受けない。
            let velocity = if self.character_controller.is_grounded {
                let current_velocity = glam::Vec3::new(
                    self.character_velocity.x,
                    self.character_velocity.y,
                    self.vertical_velocity,
                );
                let input = CharacterMovementInput {
                    gain: CHARACTER_MOVEMENT_GAIN,
                    forward,
                    up: glam::Vec3::Z,
                    surface_normal: self.character_controller.surface_normal,
                    current_velocity,
                    desired_velocity: horiz_velocity,
                    max_velocity_delta: CHARACTER_MAX_VELOCITY_DELTA,
                    surface_velocity: glam::Vec3::ZERO,
                };
                let mut new_velocity = current_velocity;
                calculate_character_movement(&input, &mut new_velocity);
                new_velocity.z = current_velocity.z;
                self.character_velocity = new_velocity;
                new_velocity
            } else {
                self.character_velocity = horiz_velocity;
                horiz_velocity + glam::Vec3::new(0.0, 0.0, self.vertical_velocity)
            };

            let desired_translation = velocity * dt;

            // 物理エンジンによる移動計算 (階段自動昇降・衝突スライド・接地判定)
            self.character_controller.step_move(
                dt,
                desired_translation,
                &self.physics_world.rigid_body_set,
                &self.physics_world.collider_set,
                &self.physics_world.query_pipeline,
            );

            let feet_pos = self.character_controller.feet_position();

            // ロコモーションステートマシンの入力更新
            if let Some(ref mut actor) = self.player_actor {
                actor.state_machine.update_state(
                    self.key_forward,
                    self.key_backward,
                    self.key_left,
                    self.key_right,
                    self.key_run,
                    self.key_jump,
                    self.key_sneak,
                    self.character_controller.is_grounded,
                );
            }

            // プレイヤーカメラの更新 (しゃがみアイレベル補間 & 足元接地面基準 & 壁クリッピング回避適用)
            self.player_camera.update_crouch(self.key_sneak, dt);
            self.player_camera
                .update(feet_pos, Some(&self.physics_world));

            // OrbitCamera へ視点位置・向きを反映 (レンダリング Uniform 生成用)。
            // 射影パラメータ (FOV・ニアクリップ) も PlayerCamera 側の実機値に
            // 合わせる — 同期しないと描画は OrbitCamera 既定の FOV 60° のままになる。
            self.camera.override_eye = Some(self.player_camera.current_eye);
            self.camera.target = self.player_camera.focal_point(feet_pos);
            self.camera.yaw = self.player_camera.yaw;
            self.camera.pitch = self.player_camera.pitch;
            self.camera.fov_y = self.player_camera.fov_y;
            self.camera.z_near = self.player_camera.z_near;
            self.camera.z_far = self.player_camera.z_far;
        } else {
            self.camera.override_eye = None;
        }

        dt
    }
}

#[cfg(test)]
mod tests {
    use super::simulation_delta;

    #[test]
    fn 低フレームレートでも経過時間を一六〇秒へ切り捨てない() {
        assert!((simulation_delta(0.1) - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn 異常に長い停止だけを安全な上限へ制限する() {
        assert!((simulation_delta(3.0) - 0.5).abs() < f32::EPSILON);
    }
}
