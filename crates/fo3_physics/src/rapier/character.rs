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

/// 地上移動の速度ゲイン。
///
/// シーム (未同定): 「原典の地上状態が常に 1.0 を渡す」という従来の
/// 説明に対応する原典関数 (Havok キャラクタステート側の本体) は
/// 2026-12-14 の再調査でも同定できなかった。現行値 1.0 は未同定の
/// まま使う (希望速度がそのままサーフェスフレーム上の速度になる)。
pub const CHARACTER_MOVEMENT_GAIN: f32 = 1.0;

/// 1 回の移動計算で許される速度変化の上限 (ゲーム単位/s)。
///
/// シーム (未同定): 従来「原典の地上状態が渡す値」とされた 500.0 の
/// 原典側の出典は同定できていない。通常の歩行・走行速度では制限は
/// 発動しないため影響は限定的だが、値は未同定である (2026-12-14 再調査)。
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

    // 希望速度も同じサーフェスフレームへ写してから差分を取る。
    // 旧実装はワールド空間の希望速度をフレーム空間の相対速度から
    // 直接引いていたため、基底の取り違えで出力が向きに依らず
    // ほぼ一定方向へ回転し、前進入力が後退・横行に化けていた
    // (2026-12-17 実測: 平坦地面・静止から希望速度 (77,0,0) を
    // 渡すと顔向き 0/π/2/π/-π/2 の全てで出力が (-77,0,0) になった。
    // TODDLER-CONTROLLER-REPORT 参照)。
    let desired = Vec3::new(
        input.desired_velocity.dot(tangent),
        input.desired_velocity.dot(binorm),
        input.desired_velocity.dot(input.surface_normal),
    );

    // 希望速度との差分へゲインを適用し、上限を超える場合は切り詰める。
    let mut diff = desired - relative;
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

/// キャラクタ移動の問い合わせフィルタ。
///
/// 所属は CharController レイヤー (collision_layers の写像で
/// GROUP_2)、相手は Static / AnimStatic (GROUP_1)、Biped
/// (GROUP_3)、Debris (GROUP_4) まで。Trigger / AcousticSpace
/// (GROUP_5) は含めない: トリガーは bhkSimpleShapePhantom
/// (references/nifxml/nif.xml の bhkSimpleShapePhantom 定義)
/// であり原典では接触応答を持たず検知専用である
/// (collision_layers.rs の Trigger 項も「キャラクタのみ検知」)。
/// 旧実装は InteractionGroups::all() でトリガー体積も固体として
/// 移動を阻んでいた。
fn character_query_filter() -> QueryFilter<'static> {
    QueryFilter::default().groups(InteractionGroups::new(
        Group::GROUP_2,
        Group::GROUP_1 | Group::GROUP_3 | Group::GROUP_4,
    ))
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
    /// カプセル寸法へ適用中の形態スケール (実効スケール)。
    /// 基準寸法 (成人) へこの倍率を掛けたものが現在の
    /// half_height / radius になる。
    pub capsule_scale: f32,
    /// 前回のフレームで接地していたか
    pub is_grounded: bool,
    /// 直近に接地した面の法線 (未接地の間は最後の値を保持)。
    /// 移動計算のサーフェスフレームに使う。
    pub surface_normal: Vec3,
}

impl RapierCharacterController {
    /// プレイヤー用コントローラーを生成。
    ///
    /// シーム (未同定・2026-12-17 に証拠を精密化、CAPSULE-CANON-REPORT):
    /// 半径 20.0 / 半身高 44.0 (全高 $44 \times 2 + 20 \times 2 = 128$) の
    /// 初期値そのものは未同定のまま現行値を使う。同定できた原典事実は:
    /// (a) 原典 bhkCharacterController は単一の bhkCapsuleShape を所有し
    /// (逆コンパイル f3blk_008e0000_o2.cpp の f3m_008ea020、検証済み
    /// @f3 0x008ea020)、半径変更 (同関数) は全高を不変に保つ
    /// (vertexA.z += Δ、vertexB.z -= Δ、Δ = 旧半径 − 新半径) ため、
    /// 形状は (全高, 半径) の独立パラメータで決まる。
    /// (b) 形状の出所はデータ側に存在しない: nif.xml に
    /// bhkCharacterController ブロック型は無く、出荷スケルトン NIF の
    /// bhkCapsuleShape は全て bhkRigidBody (ラグドール) 所属である
    /// ことを実測で固定した (crates/fo3_engine/tests/
    /// capsule_canon_census_test.rs)。GMST にも該当項目は無い
    /// (幼児レーンのセンサス)。
    /// (c) 未同定なのは生成時の初期値のみ: コントローラ生成関数と
    /// bhkCharacterController コンストラクタは VM 上の f3_decomp 写しに
    /// 未再構成 (FUNCTION-INVENTORY.tsv が同クラスの関数を
    /// 「関数がない未実装」と分類)。解消条件はその同定である。
    ///
    /// 形態スケールの適用 (2026-12-17、BABY-FORM-REPORT): 初期値の
    /// 絶対寸法は未同定のままだが、寸法が実効スケールに比例する
    /// ことは同定済みの導管と同形である — アクターの物理表現は
    /// スケール適用済みモデルの上に構築され、同定済みの唯一の
    /// 寸法である目線の高さ (cameraHeight) はバインド Z × 実効
    /// スケールで導出される (FUN_0076f560 / FUN_004e6d80)。
    /// そのため基準寸法へ実効スケールを掛ける形で形態別寸法を
    /// 導く ([`Self::resize_to_scale`])。幼児形態 (実効 0.32) で
    /// 全高 128 のままだった旧形状は、幼児の頭より高い壁として
    /// 振る舞い移動の引っかかりを生んでいた。
    pub fn new(initial_pos: Vec3) -> Self {
        let half_height = 44.0;
        let radius = 20.0;

        let mut kcc = KinematicCharacterController::default();
        // Fallout 3 / Gamebryo は右手系 Z-up のため、上方向ベクトルを +Z に設定
        kcc.up = Vector3::z_axis();
        // シーム (未同定): KCC の offset 0.1 は Rapier 側の接触余裕であり、
        // 原典 hkpCharacterProxy 側の対応値 (形状の接触許容等) は
        // 同定できていない (2026-12-14 再調査)。
        kcc.offset = CharacterLength::Absolute(0.1);
        // ドア枠下部の低い段差や階段はジャンプなしで越えつつ、壁の細い継ぎ目 (1u 幅) へ
        // 乗り上げてマップ外へ飛び出すのを防ぐため min_width を 8.0 に設定する。
        kcc.autostep = Some(rapier3d::control::CharacterAutostep {
            max_height: CharacterLength::Absolute(22.0),
            min_width: CharacterLength::Absolute(8.0),
            include_dynamic_bodies: false,
        });
        // 06節 M6 是正: 原典 hkpCharacterProxy の m_maxSlopeCosine 表面分類
        // (`hkpcharacterproxy.cpp:3353-3356`) に合わせ、垂直壁の登坂を防ぐ
        // 47° 登坂上限 / 50° 滑落角を設定する。
        kcc.max_slope_climb_angle = 47.0f32.to_radians();
        kcc.min_slope_slide_angle = 50.0f32.to_radians();
        // 原典の地上状態に地面吸着の距離パラメータは無い。
        kcc.snap_to_ground = None;

        Self {
            kcc,
            half_height,
            radius,
            position: initial_pos,
            capsule_scale: 1.0,
            is_grounded: false,
            surface_normal: Vec3::Z,
        }
    }

    /// 基準寸法 (成人: 半身高 44 / 半径 20)。
    pub const BASE_HALF_HEIGHT: f32 = 44.0;
    /// 基準寸法 (成人) のカプセル半径。
    pub const BASE_RADIUS: f32 = 20.0;

    /// カプセル寸法を形態の実効スケールへ合わせ直す。
    ///
    /// 全高・半径とも基準寸法 × scale とし、足元 (feet_position)
    /// が動かないよう中心位置を補正する。同じ値での再適用は
    /// 何もしない (毎フレーム呼んでよい)。
    pub fn resize_to_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.05, 4.0);
        if (scale - self.capsule_scale).abs() < 1e-4 {
            return;
        }
        let old_offset = self.feet_offset();
        self.capsule_scale = scale;
        self.half_height = Self::BASE_HALF_HEIGHT * scale;
        self.radius = Self::BASE_RADIUS * scale;
        let new_offset = self.feet_offset();
        self.position.z += new_offset - old_offset;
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

        let filter = character_query_filter();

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
        // シーム (未同定): この再判定キャスト自体が移植側の補正であり、
        // 原典キャラクタプロキシの接地判定に対応する原典機構は
        // 同定できていない (2026-12-14 再調査)。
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
                    character_query_filter(),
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
                character_query_filter(),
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

#[cfg(test)]
mod tests {
    use super::{calculate_character_movement, CharacterMovementInput};
    use glam::Vec3;

    /// 平坦地面で希望速度を 1 回の移動計算へ通した出力。
    fn flat(yaw: f32, current: Vec3) -> Vec3 {
        let forward = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let input = CharacterMovementInput {
            gain: 1.0,
            forward,
            up: Vec3::Z,
            surface_normal: Vec3::Z,
            current_velocity: current,
            desired_velocity: forward * 77.0,
            max_velocity_delta: 500.0,
            surface_velocity: Vec3::ZERO,
        };
        let mut out = current;
        calculate_character_movement(&input, &mut out);
        out
    }

    /// 前進入力は顔向き方向への速度を返す (基底取り違えの回帰防止)。
    /// 旧実装は基底の異なる希望速度と相対速度を直接引き算していた
    /// ため、全ての顔向きで出力が (-77, 0, 0) に固定されていた
    /// (2026-12-17 実測、TODDLER-CONTROLLER-REPORT)。
    #[test]
    fn forward_input_moves_toward_facing_on_flat_ground() {
        for yaw in [
            0.0_f32,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
            -std::f32::consts::FRAC_PI_2,
            1.5248, // CG01 出現直後のカメラ yaw (マーカー rotz 0.046 から ψ = π/2 − θ)
        ] {
            let forward = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
            for current in [Vec3::ZERO, forward * 77.0] {
                let out = flat(yaw, current);
                assert!(
                    (out - forward * 77.0).length() < 0.01,
                    "yaw={yaw} current={current:?}: 出力 {out:?} は前方 77 であること"
                );
            }
        }
    }

    /// 斜面 (鏡像フレーム) でもフレーム往復は厳密で、静止からの出力は
    /// 希望速度そのものになる。旧実装は基底の取り違えにより斜面でも
    /// 出力が回転していた。斜面への追随そのものは KCC の衝突
    /// スライド側の仕事であり、本関数は速度変化の基底を揃える。
    #[test]
    fn frame_roundtrip_is_exact_on_a_slope() {
        // 法線が前方へ 30 度傾いた登り斜面。前方 = +X。
        let n = Vec3::new(-0.5, 0.0, 3.0_f32.sqrt() / 2.0).normalize();
        let input = CharacterMovementInput {
            gain: 1.0,
            forward: Vec3::X,
            up: Vec3::Z,
            surface_normal: n,
            current_velocity: Vec3::ZERO,
            desired_velocity: Vec3::new(77.0, 0.0, 0.0),
            max_velocity_delta: 500.0,
            surface_velocity: Vec3::ZERO,
        };
        let mut out = Vec3::ZERO;
        calculate_character_movement(&input, &mut out);
        assert!(
            (out - Vec3::new(77.0, 0.0, 0.0)).length() < 0.01,
            "静止からの出力は希望速度そのもの: {out:?}"
        );
    }
}
