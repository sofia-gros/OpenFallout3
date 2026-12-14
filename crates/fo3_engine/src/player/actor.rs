//! プレイヤーアクター制御モジュール (S8-4 で `fo3_viewer` から移送)。
//! メッシュ・スケルトンの組み立て (`build_player_actor`) は GPU シーン
//! 構築のため殻側 (`fo3_viewer::player_build`) に残る。
//!
//! 参照元: Gamebryo 2.6 シーングラフ & `references/openmw/components/esm4/loadnpc.cpp`

use crate::camera::CameraViewMode;
use fo3_gamebryo_core::NiTransform;
use fo3_render::scene::actor::RenderActorInstance;
use fo3_render::RenderMesh;
use fo3_vfs::VfsManager;
use glam::{Quat, Vec3};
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
            scale: 1.0,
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

        // 一人称腕アクターの更新: 実機では一人称スケルトンはカメラノード
        // (Camera1st) に取り付けられ、カメラの目位置・Yaw・Pitch に追従する。
        // 足元に Yaw だけで置くと腕が体から切り離されて浮く。
        if let Some(arm_idx) = self.first_person_arms_actor_idx {
            if arm_idx < actors.len() {
                let arm_actor = &mut actors[arm_idx];
                let arm_transform = NiTransform {
                    rotation: glam::Mat3::from_quat(first_person_arms_rotation(
                        camera_yaw,
                        camera_pitch,
                    )),
                    translation: camera_eye,
                    scale: 1.0,
                };
                arm_actor.world_transform = arm_transform;
                arm_actor.update(dt, device, queue, meshes);
            }
        }
    }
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
pub fn first_person_arms_rotation(yaw: f32, pitch: f32) -> Quat {
    let right = Vec3::new(yaw.sin(), -yaw.cos(), 0.0);
    Quat::from_axis_angle(right, pitch)
        * Quat::from_rotation_z(yaw - std::f32::consts::FRAC_PI_2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_rotation_faces_camera_forward() {
        for &(yaw, pitch) in &[
            (0.0f32, 0.0f32),
            (1.1, 0.0),
            (0.0, 0.5),
            (-2.3, -0.4),
            (3.0, 1.2),
        ] {
            let q = first_person_arms_rotation(yaw, pitch);
            let model_fwd = q * Vec3::Y;
            let cam_fwd = Vec3::new(
                pitch.cos() * yaw.cos(),
                pitch.cos() * yaw.sin(),
                pitch.sin(),
            );
            assert!(
                (model_fwd - cam_fwd).length() < 1e-4,
                "yaw={} pitch={}: model fwd {:?} != camera fwd {:?}",
                yaw,
                pitch,
                model_fwd,
                cam_fwd
            );
        }
    }

    #[test]
    fn remap_index_shifts_and_drops() {
        // アクター 3 が除去された: 24 -> 23, 25 -> 24
        assert_eq!(remap_index(24, &[3]), Some(23));
        assert_eq!(remap_index(25, &[3]), Some(24));
        assert_eq!(remap_index(3, &[3]), None);
        assert_eq!(remap_index(2, &[3]), Some(2));
        // メッシュ 100, 105 が除去された
        assert_eq!(remap_index(110, &[100, 105]), Some(108));
        assert_eq!(remap_index(100, &[100, 105]), None);
        assert_eq!(remap_index(120, &[100, 105]), Some(118));
    }
}
