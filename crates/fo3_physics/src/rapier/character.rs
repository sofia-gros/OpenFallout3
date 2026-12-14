//! # Rapier キャラクタコントローラー
//!
//! Rapier の `KinematicCharacterController` を衝突解決の基盤として使い、
//! 速度そのものは原典のキャラクタ移動モデル (接地面の法線を第3軸とする
//! サーフェスフレームへ希望速度を写し直す方式) で決める。
//! 平面投影によるスライドは登坂時に cos θ 倍の速度低下を生むため使わない。
//!
//! 参照元: `knowledge/physics_engine_evaluation_and_architecture.md`

use crate::traits::CharacterState;
use glam::Vec3;
use rapier3d::control::{CharacterLength, KinematicCharacterController};
use rapier3d::na::{Isometry3, Point3, Translation3, UnitQuaternion, Vector3};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

/// 地上移動の速度ゲイン。原典の地上状態は常に 1.0 を渡す
/// (希望速度がそのままサーフェスフレーム上の速度になる)。
pub const CHARACTER_MOVEMENT_GAIN: f32 = 1.0;

/// 1 回の移動計算で許される速度変化の上限 (ゲーム単位/s)。
/// 原典の地上状態が渡す値。通常の歩行・走行速度では制限は発動しない。
pub const CHARACTER_MAX_VELOCITY_DELTA: f32 = 500.0;

/// キャラクタ移動計算への入力一式。
pub struct CharacterMovementInput {
    /// 速度ゲイン
    pub gain: f32,
    /// アクターの前方ベクトル
    pub forward: Vec3,
    /// アクターの上方ベクトル
    pub up: Vec3,
    /// 接地面の法線
    pub surface_normal: Vec3,
    /// 現在の速度
    pub current_velocity: Vec3,
    /// 希望速度
    pub desired_velocity: Vec3,
    /// 速度変化の上限
    pub max_velocity_delta: f32,
    /// 接地面自体の速度 (移動する足場など)
    pub surface_velocity: Vec3,
}

/// 原典のキャラクタ移動計算: 希望速度をサーフェスフレーム
/// (接地面法線を第3軸とする直交フレーム) の中で現在速度へ寄せ、
/// ワールドへ戻す。ゲイン 1.0 かつ上限未発動なら、出力は希望速度を
/// 接地面へ写し直したものになり、斜面沿いの速さは希望速度の全量を保つ。
///
/// 前方と上方の外積がほぼ零 (長さ二乗 < 1.192092896e-07) の場合は
/// 原典どおり何も書かずにreturnする。
pub fn calculate_character_movement(input: &CharacterMovementInput, velocity_out: &mut Vec3) {
    // サーフェスフレーム構築: binorm = forward x up を法線で張り直す。
    let mut binorm = input.forward.cross(input.up);
    if binorm.length_squared() < 1.192092896e-07 {
        return;
    }
    binorm = binorm.normalize();
    let tangent = binorm.cross(input.surface_normal).normalize();
    binorm = tangent.cross(input.surface_normal).normalize();

    // 相対速度をサーフェスフレームへ写す (フレーム軸との内積)。
    let relative_world = input.current_velocity - input.surface_velocity;
    let mut relative = Vec3::new(
        relative_world.dot(tangent),
        relative_world.dot(binorm),
        relative_world.dot(input.surface_normal),
    );

    // 希望速度との差分へゲインを適用し、上限を超える場合は切り詰める。
    let mut diff = input.desired_velocity - relative;
    if diff.length_squared() * input.gain
        > input.max_velocity_delta * input.max_velocity_delta
    {
        diff = diff.normalize() * (input.max_velocity_delta / input.gain);
    }
    relative += input.gain * diff;

    // ワールドへ戻し、接地面自体の速度を加える。
    *velocity_out = tangent * relative.x
        + binorm * relative.y
        + input.surface_normal * relative.z
        + input.surface_velocity;
}

/// キャラクタコントローラー設定および状態保持。
pub struct RapierCharacterController {
    /// Rapier KCC エンジンインスタンス
    pub kcc: KinematicCharacterController,
    /// キャラクタのカプセルコライダー半身高 (通常 Z 方向)
    pub half_height: f32,
    /// キャラクタのカプセル半径
    pub radius: f32,
    /// 現在のワールド位置 [X, Y, Z]
    pub position: Vec3,
    /// 前回のフレームで接地していたか
    pub is_grounded: bool,
    /// 直近に接地した面の法線 (未接地の間は最後の値を保持)。
    /// 移動計算のサーフェスフレームに使う。
    pub surface_normal: Vec3,
}

impl RapierCharacterController {
    /// Fallout 3 標準プレイヤーサイズ (全高 約 128 ゲーム単位 $\approx 1.8$m) でコントローラーを生成。
    ///
    /// 半径 20.0 (約 28cm), 半身高 44.0 (全高 $44 \times 2 + 20 \times 2 = 128$)
    pub fn new(initial_pos: Vec3) -> Self {
        let half_height = 44.0;
        let radius = 20.0;

        let mut kcc = KinematicCharacterController::default();
        // Fallout 3 / Gamebryo は右手系 Z-up のため、上方向ベクトルを +Z に設定
        kcc.up = Vector3::z_axis();
        kcc.offset = CharacterLength::Absolute(0.1);
        // 原典にオートステップのパラメータ対は存在しない (段差の処理は
        // カプセルと拘束ソルバから生じる)。有効な段差高さは原典証拠では
        // 未確定のため、移植側で値を発明せず無効のままにする。
        kcc.autostep = None;
        // 原典に 45 度の登坂限界と 46 度の滑落開始の対は存在しない
        // (支持判定は角度ではなく拘束ソルバの結果で分類される)。
        // 原典が使う最大斜度は未確定のため、両者を直角へ置いて
        // Rapier 側の壁・滑落トリガーを発動させない。
        kcc.max_slope_climb_angle = std::f32::consts::FRAC_PI_2;
        kcc.min_slope_slide_angle = std::f32::consts::FRAC_PI_2;
        // 原典の地上状態に地面吸着の距離パラメータは無い。
        kcc.snap_to_ground = None;

        Self {
            kcc,
            half_height,
            radius,
            position: initial_pos,
            is_grounded: false,
            surface_normal: Vec3::Z,
        }
    }

    /// カプセルの幾何学的中心から足元底面までのオフセット距離を取得。
    /// 半身高 (half_height) + カプセル球半径 (radius)
    #[inline]
    pub fn feet_offset(&self) -> f32 {
        self.half_height + self.radius
    }

    /// キャラクタの足元（地面接地）ワールド座標を取得。
    /// Gamebryo 2.6 のアクター原点は足元接地面 (Z = 0) であるため、
    /// カプセル中心 position から half_height + radius を減算した座標を返す。
    #[inline]
    pub fn feet_position(&self) -> Vec3 {
        self.position - Vec3::new(0.0, 0.0, self.feet_offset())
    }

    /// カプセル形状を取得。
    pub fn shape(&self) -> SharedShape {
        let p1 = Point3::new(0.0, 0.0, -self.half_height);
        let p2 = Point3::new(0.0, 0.0, self.half_height);
        SharedShape::capsule(p1, p2, self.radius)
    }

    /// キャラクタの現在姿勢 (Isometry3) を取得。
    pub fn isometry(&self) -> Isometry3<Real> {
        Isometry3::from_parts(
            Translation3::new(self.position.x, self.position.y, self.position.z),
            UnitQuaternion::identity(),
        )
    }

    /// 移動シミュレーションを実行し、位置を更新する。
    pub fn step_move(
        &mut self,
        dt: f32,
        desired_translation: Vec3,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        queries: &QueryPipeline,
    ) -> CharacterState {
        let char_shape = self.shape();
        let char_pos = self.isometry();
        let desired_vec = Vector3::new(
            desired_translation.x,
            desired_translation.y,
            desired_translation.z,
        );

        let filter = QueryFilter::default().groups(InteractionGroups::all());

        let movement = self.kcc.move_shape(
            dt,
            bodies,
            colliders,
            queries,
            char_shape.as_ref(),
            &char_pos,
            desired_vec,
            filter,
            |_| {},
        );

        let effective = Vec3::new(
            movement.translation.x,
            movement.translation.y,
            movement.translation.z,
        );

        self.position += effective;
        self.is_grounded = movement.grounded;

        // 移動量が零のフレームでは move_shape が地面との衝突を生成せず、
        // 接地していても grounded が落ちる (静止時に接地判定が 2 フレーム
        // 周期で振動する実測あり)。位置は動かさず、移動後の位置から
        // 足元への短い形状キャストで接地だけを再判定する。キャスト距離は
        // KCC の offset (0.1) に同量の余裕を加えた 0.2 で、接地とみなす
        // 範囲を offset の 2 倍までに限る。
        if !self.is_grounded {
            let cast_options = ShapeCastOptions {
                max_time_of_impact: 0.2,
                target_distance: 0.0,
                stop_at_penetration: true,
                compute_impact_geometry_on_penetration: false,
            };
            if queries
                .cast_shape(
                    bodies,
                    colliders,
                    &self.isometry(),
                    &Vector3::new(0.0, 0.0, -1.0),
                    char_shape.as_ref(),
                    cast_options,
                    QueryFilter::default().groups(InteractionGroups::all()),
                )
                .is_some()
            {
                self.is_grounded = true;
            }
        }

        // 接地中は足元へのレイで接地面法線を記録し、次回の移動計算の
        // サーフェスフレームに使う。空中では最後の法線を保持する。
        if self.is_grounded {
            let ray_origin = Point3::new(self.position.x, self.position.y, self.position.z);
            let ray_dir = Vector3::new(0.0, 0.0, -1.0);
            let ray = Ray::new(ray_origin, ray_dir);
            if let Some((_, hit)) = queries.cast_ray_and_get_normal(
                bodies,
                colliders,
                &ray,
                self.feet_offset() + 1.0,
                true,
                QueryFilter::default().groups(InteractionGroups::all()),
            ) {
                let normal = Vec3::new(hit.normal.x, hit.normal.y, hit.normal.z);
                if normal.length_squared() > 0.5 {
                    self.surface_normal = normal.normalize();
                }
            }
        }

        CharacterState {
            is_grounded: self.is_grounded,
            effective_translation: effective,
        }
    }
}
