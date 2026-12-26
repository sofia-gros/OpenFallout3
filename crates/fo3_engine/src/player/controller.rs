//! プレイヤーの移動シミュレーション (物理・キャラクタコントローラ)。
//!
//! S8-4 で `fo3_viewer::controller::Controller` を解体して移送した。
//! 旧 `Controller` は入力状態・オービットカメラ (提示) ・プレイヤー・
//! 物理ワールドが同居する混在バンドルだったため、次の形に分けた:
//! - 入力状態は提示側 (`fo3_game::input_state::InputState`) が保持し、
//!   毎フレーム [`PlayerInput`] スナップショットとして本構造体へ渡す。
//! - オービットカメラとカメラモードは殻側の提示状態に残る。本構造体の
//!   更新後に殻が `player_camera` から視点同期を行う。
//! - プレイヤー／プレイヤーカメラ／物理ワールド／キャラクタ
//!   コントローラは本構造体が保持し、`GameState` へ編入される。
//!
//! 参照元: Gamebryo 2.6 カメラ制御 & Havok キャラクタ移動

use crate::camera::{CameraViewMode, PlayerCamera};
use crate::physics_backend::PhysicsBackend;
use crate::player::PlayerActor;
use fo3_physics::{
    calculate_character_movement, CharacterMovementInput, RapierCharacterController,
    RapierPhysicsWorld, CHARACTER_MAX_VELOCITY_DELTA, CHARACTER_MOVEMENT_GAIN, WORLD_GRAVITY_Z,
};
use std::time::Instant;

/// ジャンプの到達高さ (GMST `fJumpHeightMin` = 64.0)。
///
/// exe 側の既定値 (fo3_ui の設定コレクションで 0x42800000 = 64.0)
/// であり、マージ済みロードオーダーの GMST センサスで ESM 側の
/// 上書きは無いことを確認済み (SEAMS S-PLR-8)。Fallout 3 に
/// Acrobatics スキルは無く、ジャンプ高さはこの値で固定される。
const JUMP_HEIGHT_MIN: f32 = 64.0;

/// ジャンプ初速 (単位/秒)。
///
/// 原典の Jumping 状態更新 (逆コンパイル FUN_0096ba00) は
/// `速度 += 上向き × sqrt(2 × |重力| × ジャンプ高さ)` で初速を
/// 与える。到達高さは初速の二乗 / (2 × |重力|) となり、高さ
/// パラメータそのものに一致する。従来の移植値 350.0 は典拠が
/// 無く、到達高さ約 893 単位・滞空約 10 秒になって天井へ
/// 張り付く実機症状 (2026-12-18 オーナー報告) の原因だった。
/// プレイヤー垂直運動の重力加速度 (GU/s^2)。
/// 1m ≒ 69.9904 GU の実ゲーム単位系における地球重力 (`-9.8 m/s^2 × 69.9904 = -685.906`)。
/// `-68.5906` では `fJumpHeightMin = 64 GU` の滞空時間が 2.73 秒（月の重力）になるため、
/// プレイヤー運動学には実寸 GU/s^2 を用いる（滞空 0.86 秒）。
const PLAYER_GRAVITY_Z: f32 = -685.906;

fn jump_initial_velocity() -> f32 {
    (2.0 * PLAYER_GRAVITY_Z.abs() * JUMP_HEIGHT_MIN).sqrt()
}

/// 1フレームにシミュレーションへ渡せる最大時間（秒）。
///
/// デバッガ停止などの復帰時に過大な移動を防ぐための上限であり、通常の
/// 低 FPS 時間を 1/60 秒へ切り詰める用途には使わない。
const MAX_FRAME_DT: f32 = 0.5;

/// 実測フレーム時間をゲーム更新へ渡す値へ正規化する。
fn simulation_delta(raw_dt: f32) -> f32 {
    raw_dt.clamp(0.001, MAX_FRAME_DT)
}

/// 角度差を -π..π へ折り返す。
fn wrap_angle(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

/// 殻側の入力状態から毎フレーム切り取られる入力スナップショット。
///
/// 中核は入力デバイスやキー割当を知らず、本構造体の値だけで移動を
/// 計算する (Step 11 のプラットフォーム trait 化の原型)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerInput {
    /// 前進キー押下。
    pub forward: bool,
    /// 後退キー押下。
    pub backward: bool,
    /// 左移動キー押下。
    pub left: bool,
    /// 右移動キー押下。
    pub right: bool,
    /// ジャンプキー押下。
    pub jump: bool,
    /// 走行状態 (実効値。常時走行と Shift の XOR は殻側で解決済み)。
    pub run: bool,
    /// しゃがみキー押下。
    pub sneak: bool,
    /// 自動移動 (Auto Move) 状態。
    pub auto_move: bool,
    /// 攻撃 (Use) ボタンの保持状態 (マウス左 / パッド Use)。
    /// 押下エッジではなく保持状態を渡し、連射・強攻撃の保持判定は
    /// 攻撃駆動 (`crate::player_attack`) が担う。
    pub attack_down: bool,
    /// ブロックボタンの保持状態 (マウス右 / LeftAlt)。
    pub block_down: bool,
    /// 武器構え/リロード (R) の保持状態。短押し/長押しの解釈は
    /// 攻撃駆動が担う。
    pub ready_weapon_down: bool,
}

/// プレイヤーの移動シミュレーション状態。
///
/// プレイヤーカメラ・プレイヤーアクター・物理ワールド・キャラクタ
/// コントローラを保持する。入力は [`PlayerInput`] で受け取り、
/// オービットカメラ (提示) は持たない。
pub struct PlayerController {
    /// 実機標準プレイヤーカメラ (一人称／三人称)。
    pub player_camera: PlayerCamera,
    /// プレイヤーアクター (三人称全身＋一人称腕)。
    pub player_actor: Option<PlayerActor>,
    /// 物理ワールド (Rapier 具体型のまま保持)。
    pub physics_world: RapierPhysicsWorld,
    /// キャラクタコントローラ (KCC)。
    pub character_controller: RapierCharacterController,
    /// 初期出現点 (リスポーン／モード復帰用)。
    pub initial_spawn_point: glam::Vec3,
    /// 鉛直速度 (重力・ジャンプ)。
    pub vertical_velocity: f32,
    /// 移動計算が最後に出力した水平速度 (次フレームの現在速度として使う)
    pub character_velocity: glam::Vec3,
    /// 前フレームの時刻 (dt 算出用)。
    pub last_frame_time: Instant,
    /// 前フレームのカメラヨー (静止旋回判定用、S-PLR-10)。
    prev_camera_yaw: f32,
    /// プレイヤー攻撃アニメーションの駆動状態 (S-PLR-4/5/6)。
    /// 状態の定義と駆動は `crate::player_attack` が担う。
    pub attack: crate::player_attack::PlayerAttackState,
    /// 着席中の家具 (家具 REFR FormID, 起立時の復帰足元座標)。
    /// `Some` の間は `GetSitting` = 3 として VM へ同期される。
    pub sitting_chair: Option<(fo3_esm::FormId, glam::Vec3)>,
}

impl PlayerController {
    /// 出現位置と物理ワールドからシミュレーション状態を構築する。
    /// プレイヤーカメラの初期ヨー／ピッチは呼び出し側 (殻) が
    /// オービットカメラやマーカー回転に合わせて設定する。
    pub fn new(aspect: f32, spawn_pos: glam::Vec3, physics_world: RapierPhysicsWorld) -> Self {
        let player_camera = PlayerCamera::new(aspect);
        let character_controller = RapierCharacterController::new(spawn_pos);

        Self {
            player_camera,
            player_actor: None,
            physics_world,
            character_controller,
            initial_spawn_point: spawn_pos,
            vertical_velocity: 0.0,
            character_velocity: glam::Vec3::ZERO,
            last_frame_time: Instant::now(),
            prev_camera_yaw: 0.0,
            attack: crate::player_attack::PlayerAttackState::default(),
            sitting_chair: None,
        }
    }

    /// 物理ワールドへの読み取りアクセス (Step 9 の操作境界)。
    /// 保管は具体型のままだが、エンジン側の操作は
    /// [`PhysicsBackend`] トレイト越しに統一する (継ぎ目は
    /// `physics_backend` モジュール冒頭を参照)。
    pub fn physics(&self) -> &dyn PhysicsBackend {
        &self.physics_world
    }

    /// 物理ワールドへの変更アクセス (同上)。
    pub fn physics_mut(&mut self) -> &mut dyn PhysicsBackend {
        &mut self.physics_world
    }

    /// フレーム時刻だけを進め、dt (秒) を返す。
    /// フリーオービット表示など、移動シミュレーションを行わない
    /// フレーム用 (旧 `Controller::update` の非 Standard 経路)。
    pub fn advance_clock(&mut self) -> f32 {
        let now = Instant::now();
        let raw_dt = (now - self.last_frame_time).as_secs_f32();
        let dt = simulation_delta(raw_dt);
        self.last_frame_time = now;
        dt
    }

    /// フレームごとの物理・キャラクタ位置更新を行い、dt (秒) を返す。
    /// 旧 `Controller::update` の Standard モード経路から、オービット
    /// カメラへの視点同期 (提示) を除いたもの。同期は殻側が行う。
    pub fn update(&mut self, input: &PlayerInput) -> f32 {
        let dt = self.advance_clock();

        // カプセル寸法をアクターの実効スケール (スクリプト倍率 ×
        // 種族係数) へ追随させる。形態切替 (SetScale / 年齢種族) で
        // 小さくなる区間は、衝突形状も同じ倍率で小さくならなければ
        // 見た目より大きな壁として移動を阻む (S19-8 の形態側)。
        if let Some(actor) = self.player_actor.as_ref() {
            self.character_controller.resize_to_scale(actor.scale);
        }

        // 着席中は移動/ジャンプ入力で起立する (同フレームのジャンプ誤発火を防止)。
        // 入力が無い間は水平移動を止め、着席目線高で自由に周囲を見回せる。
        if self.sitting_chair.is_some() {
            let wants_stand =
                input.forward || input.backward || input.left || input.right || input.jump;
            if wants_stand {
                if let Some((chair_id, stand_pos)) = self.sitting_chair.take() {
                    let offset = self.character_controller.feet_offset();
                    self.character_controller.position =
                        stand_pos + glam::Vec3::new(0.0, 0.0, offset);
                    self.vertical_velocity = 0.0;
                    self.character_velocity = glam::Vec3::ZERO;
                    println!(
                        "[Furniture] プレイヤーが家具 0x{:08X} から起立しました",
                        chair_id.0
                    );
                }
            } else {
                let feet_pos = self.character_controller.feet_position();
                self.vertical_velocity = 0.0;
                self.character_velocity = glam::Vec3::ZERO;
                let base_h = self
                    .player_actor
                    .as_ref()
                    .map(|a| a.camera_height)
                    .unwrap_or(crate::camera::F_1ST_PERSON_CAMERA_HEIGHT);
                // 着席時の視点高さ: 一人称は机面より上に収まる座位アイレベル (0.65倍)、
                // 三人称は全身を自然なオービット距離で見渡せる通常高さを維持する。
                self.player_camera.camera_height = match self.player_camera.mode {
                    crate::camera::CameraViewMode::FirstPerson => base_h * 0.65,
                    crate::camera::CameraViewMode::ThirdPerson
                    | crate::camera::CameraViewMode::Vanity => base_h,
                };
                self.player_camera.update_crouch(false, dt);
                self.player_camera.update_aim(false, dt);
                self.player_camera.update_recoil(dt);
                self.player_camera
                    .update(feet_pos, Some(&self.physics_world));
                self.prev_camera_yaw = self.player_camera.yaw;
                return dt;
            }
        }

        // Fallout 3 実機標準プレイヤーカメラ（物理シミュレーション & KCC）
        // 水平面上の移動方向（PlayerCamera のヨー角から計算: Z-up 右手系）
        let cam_yaw = self.player_camera.yaw;
        let forward = glam::Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0).normalize();
        let right = glam::Vec3::new(cam_yaw.sin(), -cam_yaw.cos(), 0.0).normalize();

        let mut move_dir = glam::Vec3::ZERO;
        if input.forward || input.auto_move {
            move_dir += forward;
        }
        if input.backward {
            move_dir -= forward;
        }
        if input.right {
            move_dir += right;
        }
        if input.left {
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
        //
        // 形態倍率 = アクターの実効スケール: GMST 側にもクリップ
        // 側にも年齢倍率は存在しない (GMST 全名センサスに該当項目
        // 無し; 出荷 KF のルート速度は成人・子供・幼児とも同一の
        // 85.05/353.88 u/s で実測、baby_form_census_test で固定)。
        // 形態で変わる唯一の量はアクターの実効スケールであり、
        // 原典ではアクターの移動はスケール適用済みのワールド変換を
        // 通る (実効スケール FUN_004e6d80、同定済みの目線の高さも
        // バインド Z × 実効スケールで導出される)。速度へも同じ
        // 倍率を掛ける。成人 (scale 1.0) では従来と同一になる。
        // 幼児 (0.4 × 0.8 = 0.32) では歩行 24.6 / 走行 98.6 u/s。
        let gmst_speed = if input.sneak {
            43.89
        } else if input.run {
            308.0
        } else {
            77.0
        };
        let move_speed = match self.player_actor.as_ref() {
            Some(actor) => gmst_speed * actor.scale,
            None => gmst_speed,
        };
        let horiz_velocity = if let Some(dir) = normalized_dir {
            dir * move_speed
        } else {
            glam::Vec3::ZERO
        };

        // 重力とジャンプ。重力は原典の既定値から換算した共有定数を使う。
        if self.character_controller.is_grounded {
            if input.jump {
                self.vertical_velocity = jump_initial_velocity();
            } else {
                // 原典の接地分岐 (FUN_0096ae60) には重力ステップ
                // 3 倍分の押し下げがあるが、本実装では接地の維持を
                // KCC 側の下向き形状キャスト再判定が担うため、
                // 接地中の鉛直速度は 0 に置く (差異は S-PLR-8)。
                self.vertical_velocity = 0.0;
            }
        } else {
            self.vertical_velocity += PLAYER_GRAVITY_Z * dt;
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
            let input_calc = CharacterMovementInput {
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
            calculate_character_movement(&input_calc, &mut new_velocity);
            new_velocity.z = current_velocity.z;
            self.character_velocity = new_velocity;
            new_velocity
        } else {
            self.character_velocity = horiz_velocity;
            horiz_velocity + glam::Vec3::new(0.0, 0.0, self.vertical_velocity)
        };

        let desired_translation = velocity * dt;

        // 物理エンジンによる移動計算 (階段自動昇降・衝突スライド・接地判定)
        // Step 9 以降は PhysicsBackend トレイト越しに実行する
        // (本体型の継ぎ目は physics_backend モジュール冒頭を参照)。
        self.physics_world.move_character(
            &mut self.character_controller,
            dt,
            desired_translation,
        );

        let feet_pos = self.character_controller.feet_position();

        // 静止旋回の判定 (S-PLR-10): 移動入力が無く接地している間、
        // 向きの変化方向を旋回ステートとして渡す。一人称では体ヨーは
        // カメラヨーと一致するためカメラのフレーム間変化から、三人称
        // では目標ヨーへの追随残差から判定する。ヨー増加は左旋回
        // (前方ベクトルが +X から +Y へ回る反時計回り)。
        let (turn_left, turn_right) = if !is_moving && self.character_controller.is_grounded {
            match self.player_actor.as_ref() {
                Some(actor) if actor.view_mode == CameraViewMode::FirstPerson => {
                    let d = wrap_angle(cam_yaw - self.prev_camera_yaw);
                    (d > 0.002, d < -0.002)
                }
                Some(actor) => {
                    let d = wrap_angle(actor.target_yaw - actor.yaw);
                    (d > 0.02, d < -0.02)
                }
                None => (false, false),
            }
        } else {
            (false, false)
        };
        self.prev_camera_yaw = cam_yaw;

        // ロコモーションステートマシンの入力更新
        if let Some(ref mut actor) = self.player_actor {
            actor.state_machine.update_state(
                input.forward,
                input.backward,
                input.left,
                input.right,
                input.run,
                input.jump,
                input.sneak,
                self.character_controller.is_grounded,
                turn_left,
                turn_right,
            );
        }

        // カメラ高さはロード中モデルの Camera1st ノード由来の値を正とする
        // (原典はモデルロード時に確定する: FUN_0076f560)。アクター未構築の
        // 間は成人実測の既定値のまま。
        if let Some(ref actor) = self.player_actor {
            self.player_camera.camera_height = actor.camera_height;
        }

        // プレイヤーカメラの更新 (しゃがみアイレベル補間 & 右クリック構えズーム & 足元接地面基準 & 壁クリッピング回避)
        self.player_camera.update_crouch(input.sneak, dt);
        let aiming = input.block_down && self.attack.is_drawn() && self.attack.can_iron_sights;
        self.player_camera.update_aim(aiming, dt);
        self.player_camera.update_recoil(dt);
        self.player_camera
            .update(feet_pos, Some(&self.physics_world));

        dt
    }
}

#[cfg(test)]
mod tests {
    use super::{jump_initial_velocity, simulation_delta, JUMP_HEIGHT_MIN, PLAYER_GRAVITY_Z};

    #[test]
    fn ジャンプ初速は原典式で到達高さと一致する() {
        // FUN_0096ba00 の sqrt(2·|g|·h): h = fJumpHeightMin 64.0、
        // |g| = 685.906 (実ゲーム単位系 9.8 m/s^2 × 69.9904 GU/m) → 初速 ≒ 296.30、滞空 0.86s。
        let v = jump_initial_velocity();
        assert!((v - 296.30).abs() < 0.05, "ジャンプ初速: {v}");
        let apex = v * v / (2.0 * PLAYER_GRAVITY_Z.abs());
        assert!(
            (apex - JUMP_HEIGHT_MIN).abs() < 0.01,
            "到達高さが fJumpHeightMin と一致しない: {apex}"
        );
    }

    #[test]
    fn 低フレームレートでも経過時間を一六〇秒へ切り捨てない() {
        assert!((simulation_delta(0.1) - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn 異常に長い停止だけを安全な上限へ制限する() {
        assert!((simulation_delta(3.0) - 0.5).abs() < f32::EPSILON);
    }
}
