//! # プレイヤーカメラコントローラー (`PlayerCamera`)
//!
//! Fallout 3 (Gamebryo 2.6) の実機仕様に準拠した統合カメラシステム。
//! 一人称視点、三人称肩越し追従視点、バニティモード、および物理レイキャストによる壁クリッピング回避を実装。
//!
//! 参照元 (実測): カメラ高さは実機スケルトン `_1stperson\skeleton.nif` の
//! Camera1st / `_male\skeleton.nif` の Camera3rd ノードのバインドポーズ・
//! ワールド位置 (Z = 118.0 / 118.4)。肩越しオフセット・ホイール最小距離は
//! 実機 GMST `fOverShoulderPosX` = 40.0, `fOverShoulderPosZ` = -10.0,
//! `fVanityModeWheelMin` = 30.0。FOV 75° / ニアクリップ 5 は
//! Fallout_default.ini `fDefaultFOV` / `fNearDistance` (一人称腕の別パス用
//! `fDefault1stPersonFOV` = 55°)。旧コメントが引用していた
//! `f1stPersonCameraHeight` 等の GMST は実機に存在しない (全 GMST ダンプで
//! 確認済み)。OpenMW 由来の推測値だった。

use crate::physics_backend::PhysicsBackend;
use fo3_render::CameraUniform;
use glam::{Mat3, Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// 一人称時のプレイヤー目線高さ (Camera1st ノード実測)。定義の正本は
/// ここで、`fo3_engine::F_1ST_PERSON_CAMERA_HEIGHT` は combat 用の再公開。
pub const F_1ST_PERSON_CAMERA_HEIGHT: f32 = 118.0;
/// 三人称時の注視点高さ (Camera3rd ノード実測)
pub const F_3RD_PERSON_CAMERA_HEIGHT: f32 = 118.4;
/// しゃがみ (Sneak) 時のプレイヤー目線高さ。実機ではスニーク姿勢
/// (アニメーション) の頭部位置で決まるため、ここでは直立比からの近似値。
pub const F_SNEAK_CAMERA_HEIGHT: f32 = 76.0;
/// 三人称追従カメラの最大距離 (ビューア側の上限。実機 GMST には存在しない)
pub const F_CHASE_CAMERA_MAX: f32 = 400.0;
/// 三人称追従カメラの既定距離
pub const F_CHASE_CAMERA_DEFAULT: f32 = 150.0;
/// ズーム切り替え最小距離 (実機 GMST: fVanityModeWheelMin = 30.0)。
/// これより近づくと自動的に一人称視点へ遷移する。
pub const F_VANITY_MODE_MIN_DIST: f32 = 30.0;
/// バニティモードの最大ズーム距離 (ビューア側の上限)
pub const F_VANITY_MODE_MAX_DIST: f32 = 300.0;
/// 肩越しカメラの水平オフセット (実機 GMST: fOverShoulderPosX = 40.0, 右肩)
pub const F_OVER_SHOULDER_POS_X: f32 = 40.0;
/// 肩越しカメラの垂直オフセット (実機 GMST: fOverShoulderPosZ = -10.0)
pub const F_OVER_SHOULDER_POS_Z: f32 = -10.0;
/// 三人称カメラのプレイヤーめり込み防止用最小距離 (ビューア側の安全ガード)
pub const F_CAMERA_MIN_THIRD_PERSON_DIST: f32 = 20.0;
/// 壁衝突（クリッピング）回避時の安全マージン距離
pub const CAMERA_CLIP_MARGIN: f32 = 10.0;
/// カメラの視点モード
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraViewMode {
    /// 一人称視点 (First Person) - プレイヤーの全身は非表示、一人称腕のみ描画
    FirstPerson,
    /// 三人称肩越し視点 (Third Person) - プレイヤー全身を描画、追従肩越しカメラ
    ThirdPerson,
    /// バニティ・自撮りモード (Vanity) - キャラクターの向きを固定したまま 360 度周回
    Vanity,
}

/// ポーズ済みスケルトンのカメラノードのワールド変換。原典の一人称
/// カメラはプレイヤーモデルの `Camera1st` ノードのワールド変換から
/// 視点を決める (PlayerCharacter::FUN_0077d670、ノード取得は
/// Player76::FUN_0076f560)。その読み出し結果の受け渡し用。
#[derive(Clone, Copy, Debug)]
pub struct CameraNodePose {
    /// ノードのワールド位置 (一人称では目位置そのもの)
    pub world_position: Vec3,
    /// ノードのワールド回転 (列ベクトル = ローカル軸のワールド表現)
    pub world_rotation: Mat3,
}


/// Fallout 3 準拠のプレイヤーカメラコントローラー
#[derive(Clone, Debug)]
pub struct PlayerCamera {
    /// 現在の視点モード
    pub mode: CameraViewMode,
    /// 水平角 (Yaw) - ラジアン (0 〜 2π)。プレイヤーの保持角 (原典
    /// DAT_0107ba1c) で、入力・配置・ドア遷移だけが書く。
    pub yaw: f32,
    /// 仰角 (Pitch) - ラジアン (-89° 〜 +89°)。プレイヤーの保持角 (原典
    /// DAT_0107ba14) で、書き手は [`Self::yaw`] と同じ。
    pub pitch: f32,
    /// スクリプト拘束中 (モーダル制御状態) にノード回転から合成した
    /// そのフレーム限りの視点向き (Yaw, Pitch)。原典 FUN_0077d670 の
    /// ノード回転分岐はフレーム内の局所値として回転を合成するだけで、
    /// 保持角 (DAT_0107ba1c / DAT_0107ba14) へは一切書き戻さない。
    /// 保持角と同じフィールドへ書くと、拘束が解けた後もノード由来の
    /// 向きが残り続ける (Step 17 スライス4)。通常経路 ([`Self::update`])
    /// が毎フレーム None へ戻し、拘束側が同フレーム後段で再設定する。
    pub scripted_orientation: Option<(f32, f32)>,
    /// 三人称カメラの目標距離
    pub distance: f32,
    /// 実際のカメラワールド位置 (壁クリッピング処理適用後)
    pub current_eye: Vec3,
    /// 一人称カメラ高さ (現在ロード中のプレイヤーモデルの Camera1st
    /// ノードのワールド Z)。原典はモデルロード時にこの値を保持する
    /// (Player76::FUN_0076f560) ため、体格が変われば値も変わる。
    /// 既定値は成人スケルトン実測の [`F_1ST_PERSON_CAMERA_HEIGHT`]。
    pub camera_height: f32,
    /// 垂直視野角 (FOV) - ラジアン
    pub fov_y: f32,
    /// 画面アスペクト比 (Width / Height)
    pub aspect: f32,
    /// 前方クリップ距離
    pub z_near: f32,
    /// 後方クリップ距離
    pub z_far: f32,
    /// バニティモード時の周回オフセット角 (Yaw, Pitch)
    pub vanity_yaw: f32,
    pub vanity_pitch: f32,
    /// しゃがみ (Sneak) 状態フラグ
    pub is_sneaking: bool,
    /// しゃがみ補間率 (0.0: 直立, 1.0: しゃがみ完了)
    pub crouch_factor: f32,
    /// 右クリック構え (Iron Sights / Aim) 状態フラグ
    pub is_aiming: bool,
    /// 構えズーム補間率 (0.0: 腰だめ FOV 75°, 1.0: 構え FOV)
    pub aim_factor: f32,
    /// 装備武器の構え目標 FOV (度、WEAP `DNAM.sightFOV`)。既定 50°。
    pub aim_target_fov_deg: f32,
    /// 発射反動による一時ピッチ加算量 (ラジアン、減衰回復用)。
    pub recoil_pitch: f32,
}

impl PlayerCamera {
    /// 新しいプレイヤーカメラを作成する。
    pub fn new(aspect: f32) -> Self {
        Self {
            mode: CameraViewMode::FirstPerson,
            yaw: -FRAC_PI_2,
            pitch: 0.0,
            scripted_orientation: None,
            distance: F_CHASE_CAMERA_DEFAULT,
            current_eye: Vec3::ZERO,
            camera_height: F_1ST_PERSON_CAMERA_HEIGHT,
            fov_y: 75.0_f32.to_radians(), // Fallout 3 デフォルト FOV 75度 (fDefaultFOV)
            aspect,
            z_near: 5.0, // Fallout_default.ini fNearDistance
            z_far: 100000.0,
            vanity_yaw: 0.0,
            vanity_pitch: 0.0,
            is_sneaking: false,
            crouch_factor: 0.0,
            is_aiming: false,
            aim_factor: 0.0,
            aim_target_fov_deg: 50.0,
            recoil_pitch: 0.0,
        }
    }

    /// しゃがみ状態を設定し、カメラアイレベル遷移を時間補間する。
    pub fn update_crouch(&mut self, sneaking: bool, dt: f32) {
        self.is_sneaking = sneaking;
        let target = if sneaking { 1.0 } else { 0.0 };
        self.crouch_factor += (target - self.crouch_factor) * (10.0 * dt).min(1.0);
    }

    /// 右クリック構え (Iron Sights / Aim) 状態を更新し、FOV を滑らかに補間する。
    /// 原典 Fallout 3: fDefaultFOV (75°) から武器固有 `sightFOV` (未指定時は 50°) へズーム。
    pub fn update_aim(&mut self, aiming: bool, dt: f32) {
        self.is_aiming = aiming;
        let target = if aiming { 1.0 } else { 0.0 };
        self.aim_factor += (target - self.aim_factor) * (12.0 * dt).min(1.0);
        let target_fov = self.aim_target_fov_deg.clamp(10.0, 74.0);
        let fov_deg = 75.0 - (75.0 - target_fov) * self.aim_factor;
        self.fov_y = fov_deg.to_radians();
    }

    /// 発射反動をカメラピッチへ適用する (上限 0.25 rad)。
    pub fn apply_recoil(&mut self, kick_rad: f32) {
        if kick_rad <= 0.0 {
            return;
        }
        let max_recoil = 0.25_f32;
        let add = kick_rad.min((max_recoil - self.recoil_pitch).max(0.0));
        if add <= 0.0 {
            return;
        }
        let limit = 89.0_f32.to_radians();
        let next_pitch = (self.pitch + add).clamp(-limit, limit);
        let applied = next_pitch - self.pitch;
        self.pitch = next_pitch;
        self.recoil_pitch = (self.recoil_pitch + applied).clamp(0.0, max_recoil);
    }

    /// 発射反動のピッチを指数減衰で元へ戻す。
    pub fn update_recoil(&mut self, dt: f32) {
        if self.recoil_pitch <= 0.0 {
            return;
        }
        let recover = self.recoil_pitch * (10.0 * dt.max(0.0)).min(1.0);
        let limit = 89.0_f32.to_radians();
        self.pitch = (self.pitch - recover).clamp(-limit, limit);
        self.recoil_pitch = (self.recoil_pitch - recover).max(0.0);
        if self.recoil_pitch < 1e-5 {
            self.recoil_pitch = 0.0;
        }
    }
    /// マウス移動による視線回転を適用する。
    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32) {
        match self.mode {
            CameraViewMode::FirstPerson | CameraViewMode::ThirdPerson => {
                self.yaw += delta_yaw;
                self.pitch -= delta_pitch;
                // ピッチ角を -89度 〜 +89度にクランプし、ヨー角を正規化
                let limit = 89.0_f32.to_radians();
                self.pitch = self.pitch.clamp(-limit, limit);
                self.yaw = self.yaw.rem_euclid(2.0 * PI);
            }
            CameraViewMode::Vanity => {
                self.vanity_yaw += delta_yaw;
                self.vanity_pitch -= delta_pitch;
                let limit = 85.0_f32.to_radians();
                self.vanity_pitch = self.vanity_pitch.clamp(-limit, limit);
                self.vanity_yaw = self.vanity_yaw.rem_euclid(2.0 * PI);
            }
        }
    }

    /// マウスホイールによるズーム操作。一人称時に手前に引くと三人称へ、
    /// 三人称で近づきすぎると一人称へ切り替わる。
    pub fn zoom(&mut self, delta: f32) {
        match self.mode {
            CameraViewMode::FirstPerson => {
                if delta < 0.0 {
                    self.mode = CameraViewMode::ThirdPerson;
                    self.distance = F_VANITY_MODE_MIN_DIST + 10.0;
                }
            }
            CameraViewMode::ThirdPerson => {
                self.distance -= delta * 15.0;
                if self.distance < F_VANITY_MODE_MIN_DIST {
                    self.mode = CameraViewMode::FirstPerson;
                    self.distance = F_VANITY_MODE_MIN_DIST;
                } else if self.distance > F_CHASE_CAMERA_MAX {
                    self.distance = F_CHASE_CAMERA_MAX;
                }
            }
            CameraViewMode::Vanity => {
                self.distance -= delta * 15.0;
                self.distance = self
                    .distance
                    .clamp(F_VANITY_MODE_MIN_DIST, F_VANITY_MODE_MAX_DIST);
            }
        }
    }

    /// 一人称 ⇄ 三人称のトグル切り替え (Fキー / マウス中ボタン)。
    pub fn toggle_view_mode(&mut self) {
        match self.mode {
            CameraViewMode::FirstPerson => {
                self.mode = CameraViewMode::ThirdPerson;
                self.distance = F_CHASE_CAMERA_DEFAULT;
            }
            CameraViewMode::ThirdPerson | CameraViewMode::Vanity => {
                self.mode = CameraViewMode::FirstPerson;
            }
        }
    }

    /// カメラの視線注視点 (頭部・目線位置) を取得する。引数 `feet_pos`
    /// はアクターの足元（地面接地）ワールド座標。高さは視点モードで
    /// 異なる: 一人称はロード中モデルの Camera1st ノード高さ
    /// (`camera_height`)、三人称/バニティは Camera3rd ノード (118.4)。
    /// しゃがみ時は F_SNEAK_CAMERA_HEIGHT へ滑らかに補間するが、これは
    /// 三人称の注視点と、姿勢済みノードが無い場合の予備経路だけの話で、
    /// 標準の一人称目位置は姿勢済み Camera1st ノードそのものになる
    /// (update_actors の通常経路、S17-8)。原典に固定高への補間は無く、
    /// しゃがみ時の目線低下はスニーク姿勢の KF がノードを下げることで
    /// 生じる。
    #[inline]
    pub fn focal_point(&self, feet_pos: Vec3) -> Vec3 {
        let standing = match self.mode {
            CameraViewMode::FirstPerson => self.camera_height,
            _ => F_3RD_PERSON_CAMERA_HEIGHT,
        };
        let eye_height =
            standing * (1.0 - self.crouch_factor) + F_SNEAK_CAMERA_HEIGHT * self.crouch_factor;
        feet_pos + Vec3::new(0.0, 0.0, eye_height)
    }

    /// そのフレームの実効水平角。拘束中はノード由来の向き
    /// ([`Self::scripted_orientation`])、通常時は保持角。
    pub fn effective_yaw(&self) -> f32 {
        self.scripted_orientation.map_or(self.yaw, |(y, _)| y)
    }
    /// そのフレームの実効仰角 ([`Self::effective_yaw`] と対)。
    pub fn effective_pitch(&self) -> f32 {
        self.scripted_orientation.map_or(self.pitch, |(_, p)| p)
    }

    /// カメラの前方注視単位ベクトルを計算する。
    pub fn forward_vector(&self) -> Vec3 {
        let (y, p) = match self.mode {
            CameraViewMode::Vanity => (self.yaw + self.vanity_yaw, self.pitch + self.vanity_pitch),
            _ => (self.effective_yaw(), self.effective_pitch()),
        };
        Vec3::new(p.cos() * y.cos(), p.cos() * y.sin(), p.sin()).normalize()
    }

    /// カメラの右方向単位ベクトルを計算する。
    pub fn right_vector(&self) -> Vec3 {
        let fwd = self.forward_vector();
        fwd.cross(Vec3::Z).normalize()
    }

    /// 物理ワールドを参照し、壁クリッピング（壁オクルージョン回避）を
    /// 行った後の最終カメラ位置を計算・更新する。引数 `feet_pos` は
    /// アクターの足元接地面座標。
    pub fn update(&mut self, feet_pos: Vec3, physics_world: Option<&dyn PhysicsBackend>) {
        // 通常経路はそのフレームの向きを保持角から組み直す。前フレームに
        // 拘束側が設定したノード由来の向きはここで破棄される (原典の
        // ノード回転分岐がフレーム局所の合成であることに対応)。
        self.scripted_orientation = None;
        let focal = self.focal_point(feet_pos);
        match self.mode {
            CameraViewMode::FirstPerson => {
                // 一人称視点: 目線位置そのものがカメラ位置
                self.current_eye = focal;
            }
            CameraViewMode::ThirdPerson => {
                let forward = self.forward_vector();
                let right = self.right_vector();
                // 肩越しオフセット (右肩方向 + Zオフセット)
                let shoulder_offset =
                    right * F_OVER_SHOULDER_POS_X + Vec3::Z * F_OVER_SHOULDER_POS_Z;
                let origin = focal + shoulder_offset;
                let ideal_eye = origin - forward * self.distance;
                let dist = self.clipped_distance(origin, ideal_eye, physics_world);
                self.current_eye = origin - forward * dist;
            }
            CameraViewMode::Vanity => {
                let forward = self.forward_vector();
                let ideal_eye = focal - forward * self.distance;
                let dist = self.clipped_distance(focal, ideal_eye, physics_world);
                self.current_eye = focal - forward * dist;
            }
        }
    }

    /// 壁クリッピング後の実効カメラ距離。物理レイキャストで衝突した
    /// 場合は衝突点の手前 (CAMERA_CLIP_MARGIN) に制限し、身体内部へ
    /// めり込まないよう最小距離ガードを適用する。
    fn clipped_distance(
        &self,
        origin: Vec3,
        ideal_eye: Vec3,
        physics_world: Option<&dyn PhysicsBackend>,
    ) -> f32 {
        let mut actual_dist = self.distance;
        if let Some(physics) = physics_world {
            let dir = (ideal_eye - origin).normalize();
            if let Some(hit) = physics.cast_ray(origin, dir, self.distance) {
                let clipped =
                    (hit.distance - CAMERA_CLIP_MARGIN).max(F_CAMERA_MIN_THIRD_PERSON_DIST);
                actual_dist = actual_dist.min(clipped);
            }
        }
        actual_dist
    }

    /// 原典の一人称カメラ更新 (PlayerCharacter::FUN_0077d670 の一人称
    /// 分岐) をポーズ済みカメラノードから適用する。
    ///
    /// 目位置は一人称モデルの Camera1st ノードのワールド位置そのもの
    /// で、視点遷移中は三人称モデルの Camera3rd ノードのワールド位置へ
    /// アニメーションブレンド率で寄せられる。向きは通常時は保持角
    /// (DAT_0107ba1c / DAT_0107ba14) が正だが、モーダル制御状態
    /// (Mobile::FUN_00765e10 が false) ではノードのワールド回転へ
    /// 切り替わる。`use_node_rotation` はその切り替えに対応し、結果は
    /// 保持角へ書かず [`Self::scripted_orientation`] へ置く (原典の
    /// 分岐が保持角へ書き戻さないことに対応)。
    ///
    /// 継ぎ目: ブレンド率へ乗じる GMST 既定値 (exe データ 0x00F5EA70、
    /// 名称未同定) のため実効ブレンド率は引数で受ける (S17-1)。
    /// 原典はノード回転へ X 回転 (-DAT_0107ba20) を合成する。
    /// DAT_0107ba20 は FUN_007757e0 が毎フレーム算出する照準ピッチ
    /// 補正量 = acos(clamp(fx^2+fy^2, DAT_00db38b8, 1.0)) ×
    /// (1 − 一人称/三人称ブレンド現在値) (下向きでは符号反転。
    /// f3blk_00760000_o2.cpp の FUN_007757e0 本体で同定、S17-2)。
    /// Looking 入力が無効な拘束区間では保持ピッチが 0 のため補正量も
    /// 常に 0 となり、省略はその区間では乖離にならない。一般の場合
    /// (保持ピッチ非 0 で拘束へ入る場合) は FUN_007757e0 側のブレンド
    /// 状態の再現が前提のため未実装のまま継ぎ目に残す。
    pub fn update_from_camera_nodes(
        &mut self,
        first: &CameraNodePose,
        third: Option<&CameraNodePose>,
        blend: f32,
        use_node_rotation: bool,
    ) {
        // 目位置: Camera1st ノード位置 (遷移中は Camera3rd 側へ寄せる)
        let mut eye = first.world_position;
        if let Some(tp) = third {
            let w = blend.clamp(0.0, 1.0);
            if w > 0.0 {
                eye += (tp.world_position - eye) * w;
            }
        }
        self.current_eye = eye;
        if use_node_rotation {
            // モデルの正面は +Y (player::actor の一人称腕回転で検証済みの
            // 約束事)。ノード回転で写した +Y が視線方向になる。
            // 保持角へは書かない (原典の分岐はフレーム局所の合成)。
            let fwd = first.world_rotation * Vec3::Y;
            if fwd.length_squared() > 1e-8 {
                let fwd = fwd.normalize();
                self.scripted_orientation = Some((
                    fwd.y.atan2(fwd.x),
                    fwd.z.clamp(-1.0, 1.0).asin(),
                ));
            }
        }
    }

    /// ビュー行列 (Z-up 右手系) を計算する。
    pub fn view_matrix(&self, player_pos: Vec3) -> Mat4 {
        let focal = self.focal_point(player_pos);
        match self.mode {
            CameraViewMode::FirstPerson => {
                let forward = self.forward_vector();
                // fo3_render::OrbitCamera と同じ FLICKER2 対策: eye + forward
                // は大きなワールド座標で視線方向を量子化するため、生の方向を
                // look_to_rh へ渡す。
                Mat4::look_to_rh(self.current_eye, forward, Vec3::Z)
            }
            CameraViewMode::ThirdPerson => {
                let forward = self.forward_vector();
                let right = self.right_vector();
                let shoulder_offset =
                    right * F_OVER_SHOULDER_POS_X + Vec3::Z * F_OVER_SHOULDER_POS_Z;
                let target = focal + shoulder_offset + forward * 1000.0;
                Mat4::look_at_rh(self.current_eye, target, Vec3::Z)
            }
            CameraViewMode::Vanity => Mat4::look_at_rh(self.current_eye, focal, Vec3::Z),
        }
    }

    /// 透視投影行列を計算する。
    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov_y, self.aspect, self.z_near, self.z_far)
    }

    /// ビュー射影行列 (Projection * View) を計算する。
    pub fn view_proj_matrix(&self, player_pos: Vec3) -> Mat4 {
        self.projection_matrix() * self.view_matrix(player_pos)
    }

    /// GPU シェーダー送信用 Uniform 構造体を生成する。
    pub fn build_uniform(&self, player_pos: Vec3) -> CameraUniform {
        let vp = self.view_proj_matrix(player_pos);
        CameraUniform {
            view_proj: vp.to_cols_array(),
            camera_pos: [self.current_eye.x, self.current_eye.y, self.current_eye.z, 1.0],
        }
    }
}

#[cfg(test)]
#[path = "camera_tests.rs"]
mod tests;
