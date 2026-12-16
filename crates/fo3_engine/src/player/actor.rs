//! プレイヤーアクター制御モジュール (S8-4 で `fo3_viewer` から移送)。
//! メッシュ・スケルトンの組み立て (`build_player_actor`) は GPU シーン
//! 構築のため本クレートの `player_build` モジュールに置く。
//!
//! 参照元: Gamebryo 2.6 シーングラフ & `references/openmw/components/esm4/loadnpc.cpp`

use crate::camera::{CameraNodePose, CameraViewMode, F_1ST_PERSON_CAMERA_HEIGHT};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::SkeletonPose;
use fo3_render::scene::actor::RenderActorInstance;
use fo3_render::scene::bones::recompute_bone_world_maps_with_pose;
use fo3_render::RenderMesh;
use fo3_vfs::VfsManager;
use glam::{Mat3, Quat, Vec3};
use std::collections::HashMap;
use std::f32::consts::PI;
use super::locomotion::LocomotionStateMachine;

/// プレイヤーアクター制御構造体
pub struct PlayerActor {
    /// プレイヤーの位置 (ワールド座標)
    pub position: Vec3,
    /// プレイヤーの水平向き (Yaw - ラジアン)
    pub yaw: f32,
    /// 目標水平向き (滑らかな旋回用)
    pub target_yaw: f32,
    /// ロコモーションステートマシン
    pub state_machine: LocomotionStateMachine,
    /// 三人称全身アクターの Scene Actors インデックス
    pub third_person_actor_idx: usize,
    /// 一人称腕アクターの Scene Actors インデックス
    pub first_person_arms_actor_idx: Option<usize>,
    /// 三人称全身モデルに属するメッシュインデックス一覧
    pub third_person_mesh_indices: Vec<usize>,
    /// 一人称腕モデルに属するメッシュインデックス一覧
    pub first_person_mesh_indices: Vec<usize>,
    /// 現在の視点モード
    pub view_mode: CameraViewMode,
    /// 一人称モデルの Camera1st ノードのバインドポーズ・ワールド Z。
    /// 原典がモデルロード時に保持する cameraHeight そのもの
    /// (Player76::FUN_0076f560)。組み立て時に実スケルトンから確定し、
    /// 未確定の間は成人実測値で初期化される。
    pub camera_height: f32,
    /// 直近フレームの一人称モデル Camera1st ノードのポーズ済み
    /// ワールド変換 (アクター基準で合成したもの)。
    pub posed_camera_first: Option<CameraNodePose>,
    /// 直近フレームの三人称モデル Camera3rd ノードのポーズ済み
    /// ワールド変換。
    pub posed_camera_third: Option<CameraNodePose>,
    /// アクターのワールド変換スケール (SetScale 適用値、既定 1.0)。
    /// 原典ではスクリプトの SetScale がアクターのスケールになり、
    /// モデルのワールド変換と GetScale (FUN_004e6d80) に反映される。
    pub scale: f32,
    /// Camera1st ノードのバインドポーズ・ワールド Z (スケール適用前)。
    /// cameraHeight は原典ではノードのワールド Z そのもの
    /// (FUN_0076f560) で、ルートスケールを含むため、実効の
    /// camera_height はこの値 × scale で導出する。
    pub camera_bind_height: f32,
    /// 若年フラグ (SetPCYoung)。true の間、実効種族は基本種族の
    /// 年少リンク (RACE の YNAM) 先になる。
    pub young: bool,
    /// 幼児フラグ (SetPCToddler)。原典のセッター FUN_0076e040 は
    /// 変更時にアニメーションリセットを伴う。
    pub toddler: bool,
    /// 基本種族 (プレイヤー NPC 0x00000007 の RACE から初期化される)。
    pub base_race: Option<fo3_esm::FormId>,
    /// 実効種族 (young / AgeRace 適用後の現在のモデル種族)。
    pub effective_race: Option<fo3_esm::FormId>,
    /// 現在の三人称モデルを構成するパーツ NIF パス一覧 (組立時に記録)。
    pub model_part_paths: Vec<String>,
}

impl PlayerActor {
    /// 新しいプレイヤーアクターを作成する。
    pub fn new(
        position: Vec3,
        yaw: f32,
        vfs: &mut VfsManager,
        third_person_actor_idx: usize,
        first_person_arms_actor_idx: Option<usize>,
        third_person_mesh_indices: Vec<usize>,
        first_person_mesh_indices: Vec<usize>,
    ) -> Self {
        let state_machine = LocomotionStateMachine::new(vfs);
        Self {
            position,
            yaw,
            target_yaw: yaw,
            state_machine,
            third_person_actor_idx,
            first_person_arms_actor_idx,
            third_person_mesh_indices,
            first_person_mesh_indices,
            view_mode: CameraViewMode::FirstPerson,
            camera_height: F_1ST_PERSON_CAMERA_HEIGHT,
            posed_camera_first: None,
            posed_camera_third: None,
            scale: 1.0,
            camera_bind_height: F_1ST_PERSON_CAMERA_HEIGHT,
            young: false,
            toddler: false,
            base_race: None,
            effective_race: None,
            model_part_paths: Vec::new(),
        }
    }

    /// アクターのスケールを設定し、実効カメラ高を再導出する。
    ///
    /// 原典の cameraHeight はロード済みモデルの Camera1st ノードの
    /// ワールド Z (FUN_0076f560) で、アクタールートのスケールを含む。
    /// よって目線の高さは バインド Z × scale になる (CG01 の幼児区間:
    /// 118.0 × 0.4 = 47.2)。
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
        self.camera_height = self.camera_bind_height * scale;
    }

    /// 旧アクターから年齢・人種・スケールの状態を引き継ぐ。
    ///
    /// シーン再構築 (ドア遷移・ロード時の世界再構築) ではアクターを
    /// 新規に組み立てるため、引き継がなければ SetPCYoung /
    /// SetPCToddler で設定された年齢状態と人種が失われる。スケールは
    /// スクリプト VM 側の保持値 (FormID 0x14 の scale) から再適用
    /// される経路もあるが、年齢フラグと人種にはその回復経路が無い
    /// (S19-7)。原典ではプレイヤーアクター自体がセル遷移を跨いで
    /// 存続するため、この引き継ぎが原典の意味論に一致する。
    /// モデルパーツの選択は呼び出し側 (再構築側) の責務で、本関数は
    /// 状態値とカメラ高・移動状態機械の幼児フラグだけを移す。
    pub fn inherit_age_state_from(&mut self, old: &PlayerActor) {
        self.young = old.young;
        self.toddler = old.toddler;
        self.base_race = old.base_race;
        self.effective_race = old.effective_race;
        self.set_scale(old.scale);
        if old.toddler {
            self.state_machine.set_toddler(true);
        }
    }

    /// このアクターの全メッシュを不可視化して引退させる。
    ///
    /// モデル差し替え (年齢状態の変更) で旧アクターをシーンに残す際に
    /// 使う。シーン側に cell_id を持たないアクターの除去 API が無いため、
    /// 旧アクターは不可視のまま残る (player_age の台帳コメント参照)。
    pub fn retire(&self, meshes: &mut [RenderMesh]) {
        for &idx in self
            .third_person_mesh_indices
            .iter()
            .chain(self.first_person_mesh_indices.iter())
        {
            if idx < meshes.len() {
                meshes[idx].is_visible = false;
            }
        }
    }

    /// セルのアンロードでシーン配列が圧縮された後、保持している生インデックスを
    /// 再マップする。プレイヤーアクター自身はセルに所属しない (cell_id = None)
    /// ため除去されることはなく、位置がずれるだけである。再マップしないと
    /// 別アクター (NPC) へプレイヤーの変換・姿勢を書き込み続け、画面上では
    /// 「カメラに張り付く他人の体と余分な腕」として現れる。
    pub fn remap_after_unload(&mut self, removed_meshes: &[usize], removed_actors: &[usize]) {
        if let Some(new_idx) = remap_index(self.third_person_actor_idx, removed_actors) {
            self.third_person_actor_idx = new_idx;
        }
        if let Some(arm_idx) = self.first_person_arms_actor_idx {
            self.first_person_arms_actor_idx = remap_index(arm_idx, removed_actors);
        }
        self.third_person_mesh_indices = self
            .third_person_mesh_indices
            .iter()
            .filter_map(|&i| remap_index(i, removed_meshes))
            .collect();
        self.first_person_mesh_indices = self
            .first_person_mesh_indices
            .iter()
            .filter_map(|&i| remap_index(i, removed_meshes))
            .collect();
    }

    /// カメラ視点モードを切り替え、メッシュの可視性を設定する。
    pub fn set_view_mode(&mut self, mode: CameraViewMode, meshes: &mut [RenderMesh]) {
        self.view_mode = mode;
        self.apply_mesh_visibility(meshes);
    }

    /// 現在の視点モードに応じてメッシュの表示・非表示を適用する。
    /// 一人称時: 三人称全身モデルを非表示、一人称腕を表示。
    /// 三人称時: 三人称全身モデルを表示、一人称腕を非表示。
    pub fn apply_mesh_visibility(&self, meshes: &mut [RenderMesh]) {
        match self.view_mode {
            CameraViewMode::FirstPerson => {
                // 三人称全身メッシュを不可視化 (非表示)
                for &idx in &self.third_person_mesh_indices {
                    if idx < meshes.len() {
                        meshes[idx].is_visible = false;
                    }
                }
                // 一人称腕メッシュを可視化
                for &idx in &self.first_person_mesh_indices {
                    if idx < meshes.len() {
                        meshes[idx].is_visible = true;
                    }
                }
            }
            CameraViewMode::ThirdPerson | CameraViewMode::Vanity => {
                // 三人称全身メッシュを可視化
                for &idx in &self.third_person_mesh_indices {
                    if idx < meshes.len() {
                        meshes[idx].is_visible = true;
                    }
                }
                // 一人称腕メッシュを不可視化
                for &idx in &self.first_person_mesh_indices {
                    if idx < meshes.len() {
                        meshes[idx].is_visible = false;
                    }
                }
            }
        }
    }

    /// 毎フレームの更新処理。
    /// 位置、旋回角、アニメーション姿勢、および GPU スキニングバッファを同期更新する。
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        new_pos: Vec3,
        camera_yaw: f32,
        camera_pitch: f32,
        camera_eye: Vec3,
        is_moving: bool,
        move_dir: Option<Vec3>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        actors: &mut [RenderActorInstance],
        meshes: &mut [RenderMesh],
    ) {
        self.position = new_pos;

        // アクターの旋回角制御
        match self.view_mode {
            CameraViewMode::FirstPerson => {
                // 一人称: カメラの向きに完全同期
                self.yaw = camera_yaw;
                self.target_yaw = camera_yaw;
            }
            CameraViewMode::ThirdPerson | CameraViewMode::Vanity => {
                // 三人称: 移動中は移動方向へスムーズに旋回
                if is_moving {
                    if let Some(dir) = move_dir {
                        if dir.length_squared() > 1e-4 {
                            self.target_yaw = dir.y.atan2(dir.x);
                        }
                    }
                }
                // 角度差を -π 〜 +π に収めて補間 (Lerp)
                let diff = (self.target_yaw - self.yaw + PI).rem_euclid(2.0 * PI) - PI;
                self.yaw += diff * (10.0 * dt).min(1.0);
            }
        }

        // ワールド変換行列の構築 (Z-up, Z軸回転)
        // 参照元: Gamebryo 2.6 座標系 (Right=+X, Forward=+Y, Up=+Z)
        // カメラおよび移動方向の基準軸 (+X) とモデルの正面 (+Y) を一致させるため、
        // 水平向きに -90度 (-π/2) の回転オフセットを合成する。
        let model_yaw = self.yaw - std::f32::consts::FRAC_PI_2;
        let world_rot = Quat::from_rotation_z(model_yaw);
        let world_transform = NiTransform {
            rotation: glam::Mat3::from_quat(world_rot),
            translation: self.position,
            scale: self.scale,
        };

        // 三人称アクターの更新
        if self.third_person_actor_idx < actors.len() {
            let actor = &mut actors[self.third_person_actor_idx];
            actor.world_transform = world_transform.clone();

            if actor.anim_player.is_some() {
                // スクリプトパッケージ等の専用アニメーション再生中
                actor.update(dt, device, queue, meshes);
            } else {
                // 通常時: ステートマシンからボーン姿勢をサンプリング
                self.state_machine.sample_pose(dt, &mut actor.anim_pose);
                actor.update(0.0, device, queue, meshes);
            }
        }

        // カメラノードのポーズ済みワールド変換の読み出し。原典の
        // プレイヤーカメラは Camera1st / Camera3rd ノードのワールド
        // 変換から視点を決める (PlayerCharacter::FUN_0077d670)。
        // 三人称モデルはアクターのワールド変換がそのまま基準になる。
        if self.third_person_actor_idx < actors.len() {
            let actor = &actors[self.third_person_actor_idx];
            self.posed_camera_third = camera_node_pose(
                &actor.skeleton_nif,
                &actor.anim_pose,
                &actor.world_transform,
                "Camera3rd",
            );
        }

        // 一人称腕アクターの更新: 原典の一人称モデルはアクターに
        // 従属し (ルート = アクターの位置と水平向き)、カメラはその
        // Camera1st ノードのワールド変換を「読む」側である
        // (PlayerCharacter::FUN_0077d670 / FUN_0076f560)。
        // 以前は腕ルートをカメラの目位置へ置き Yaw・Pitch に剛体追従
        // させていたため、肩・上腕のメッシュが目の周囲に張り付いて
        // 巨大に描画された (Step 17 スライス1 所見 D5)。描画変換も
        // 下の posed_camera_first 合成と同じアクター基準変換を使う。
        if let Some(arm_idx) = self.first_person_arms_actor_idx {
            if arm_idx < actors.len() {
                let arm_actor = &mut actors[arm_idx];
                arm_actor.world_transform = world_transform.clone();
                arm_actor.update(dt, device, queue, meshes);
            }
        }

        // 一人称モデルの Camera1st 読み出し。原典の一人称モデルは
        // アクターに従属する (ルート = アクターの位置と水平向き) ため、
        // 腕描画用のカメラ追従変換ではなくアクター基準の変換で合成する。
        if let Some(arm_idx) = self.first_person_arms_actor_idx {
            if arm_idx < actors.len() {
                let arm_actor = &actors[arm_idx];
                let root = NiTransform {
                    rotation: glam::Mat3::from_quat(world_rot),
                    translation: self.position,
                    scale: self.scale,
                };
                self.posed_camera_first = camera_node_pose(
                    &arm_actor.skeleton_nif,
                    &arm_actor.anim_pose,
                    &root,
                    "Camera1st",
                );
            }
        }
    }
}

/// スケルトン NIF とポーズから、指定名ノードのワールド変換を合成する。
///
/// 合成はレンダラの FK 再計算 ([`recompute_bone_world_maps_with_pose`])
/// をそのまま使い、基準変換 (アクターのワールド変換) を前から掛ける。
/// Gamebryo のノード・ワールド変換の読み出し (原典 FUN_0076f560 の
/// Find + GetWorldTranslate、FUN_0077d670 の視点決定) に対応する。
pub fn camera_node_pose(
    skeleton: &NifFile,
    pose: &SkeletonPose,
    root: &NiTransform,
    node_name: &str,
) -> Option<CameraNodePose> {
    let mut by_index = HashMap::new();
    let mut by_name = HashMap::new();
    recompute_bone_world_maps_with_pose(skeleton, pose, &mut by_index, &mut by_name);
    let local = by_name.get(node_name)?;
    let world = root.to_mat4() * *local;
    Some(CameraNodePose {
        world_position: world.col(3).truncate(),
        world_rotation: Mat3::from_cols(
            world.x_axis.truncate().normalize(),
            world.y_axis.truncate().normalize(),
            world.z_axis.truncate().normalize(),
        ),
    })
}

/// 昇順の除去インデックス一覧に対して生インデックスを再マップする。
/// 除去された要素自身は None、そうでなければ前方に詰めた位置を返す。
pub fn remap_index(idx: usize, removed: &[usize]) -> Option<usize> {
    match removed.binary_search(&idx) {
        Ok(_) => None,
        Err(pos) => Some(idx - pos),
    }
}

/// 一人称腕スケルトンのワールド回転。モデルの正面 (+Y) をカメラ視線方向へ
/// 合わせる: まず -90° オフセット付きの Yaw 回転で水平視線に合わせ、
/// カメラの右軸まわりの Pitch 回転を合成する。
///
/// かつて腕アクターの描画配置に使った回転だが、原典の一人称モデルは
/// アクター従属であり目位置へは置かない (Step 17 スライス2 で配置を
/// アクター基準へ是正)。本関数は Camera1st ノード回転の導出約束事
/// (camera.rs) と単体テストが参照する数学として残す。
#[allow(dead_code)]
pub fn first_person_arms_rotation(yaw: f32, pitch: f32) -> Quat {
    let right = Vec3::new(yaw.sin(), -yaw.cos(), 0.0);
    Quat::from_axis_angle(right, pitch)
        * Quat::from_rotation_z(yaw - std::f32::consts::FRAC_PI_2)
}

#[cfg(test)]
#[path = "actor_tests.rs"]
mod tests;
