//! プレイヤーアクター制御モジュール (S8-4 で `fo3_viewer` から移送)。
//! メッシュ・スケルトンの組み立て (`build_player_actor`) は GPU シーン
//! 構築のため本クレートの `player_build` モジュールに置く。
//!
//! 参照元: Gamebryo 2.6 シーングラフ & `references/openmw/components/esm4/loadnpc.cpp`

use crate::camera::{CameraNodePose, CameraViewMode, F_1ST_PERSON_CAMERA_HEIGHT};
use fo3_gamebryo_core::NiTransform;
use fo3_render::scene::actor::RenderActorInstance;
use fo3_render::RenderMesh;
use fo3_vfs::VfsManager;
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::PI;
use super::locomotion::LocomotionStateMachine;
pub use super::pose::{camera_node_pose, first_person_arms_rotation, remap_index};

/// プレイヤーアクター制御構造体
pub struct PlayerActor {
    /// プレイヤーの位置 (ワールド座標)
    pub position: Vec3,
    /// プレイヤーの水平向き (Yaw - ラジアン)
    pub yaw: f32,
    /// 目標水平向き (滑らかな旋回用)
    pub target_yaw: f32,
    /// ロコモーションステートマシン (三人称体用)
    pub state_machine: LocomotionStateMachine,
    /// 一人称腕用ロコモーションステートマシン (S-PLR-2)。
    /// 体の状態へ追随し、武器クラス別の一人称セットを腕へ
    /// サンプルする。
    pub arms_state_machine: LocomotionStateMachine,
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
    /// アクターの実効ワールド変換スケール = script_scale × race_scale。
    /// 原典の実効スケール取得 Ref::FUN_004e6d80 は「REFR スケール ×
    /// ベースフォーム係数」で、モデルのワールド変換と GetScale に
    /// 反映される。本フィールドはその積を保持する (読み取り専用扱い、
    /// 書き換えは set_scale / set_race_scale 経由)。
    pub scale: f32,
    /// REFR スケール係数 (スクリプト SetScale の適用値、既定 1.0)。
    pub script_scale: f32,
    /// ベースフォーム係数 (既定 1.0)。原典では NPC フォームの保持値
    /// (NpcForm::FUN_00944300) で、実効種族の RACE DATA 身長倍率が源。
    /// プレイヤーでは実効種族の変更に追随して player_age が更新する。
    pub race_scale: f32,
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
    /// 現在の一人称モデルを構成するパーツ NIF パス一覧 (組立時に記録)。
    /// 遷移時の組み立て直しが形態別の一人称解決を保持するために使う。
    pub model_first_person_part_paths: Vec<String>,
    /// 現在のメッシュ組み立てに反映済みの装備武器 (スナップショット)。
    /// 現在の装備状態と食い違えば `item_use` がモデルを再構築する。
    pub built_equipment_weapon: Option<fo3_esm::FormId>,
    /// 現在のメッシュ組み立てに反映済みの装備防具列 (スナップショット)。
    pub built_equipment_armor: Vec<fo3_esm::FormId>,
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
        let arms_state_machine = LocomotionStateMachine::new_first_person(vfs);
        Self {
            position,
            yaw,
            target_yaw: yaw,
            state_machine,
            arms_state_machine,
            third_person_actor_idx,
            first_person_arms_actor_idx,
            third_person_mesh_indices,
            first_person_mesh_indices,
            view_mode: CameraViewMode::FirstPerson,
            camera_height: F_1ST_PERSON_CAMERA_HEIGHT,
            posed_camera_first: None,
            posed_camera_third: None,
            scale: 1.0,
            script_scale: 1.0,
            race_scale: 1.0,
            camera_bind_height: F_1ST_PERSON_CAMERA_HEIGHT,
            young: false,
            toddler: false,
            base_race: None,
            effective_race: None,
            model_part_paths: Vec::new(),
            model_first_person_part_paths: Vec::new(),
            built_equipment_weapon: None,
            built_equipment_armor: Vec::new(),
        }
    }

    /// スクリプト SetScale の係数を設定し、実効スケールと実効カメラ高を
    /// 再導出する。
    ///
    /// 原典の cameraHeight はロード済みモデルの Camera1st ノードの
    /// ワールド Z (FUN_0076f560) で、アクタールートの実効スケールを
    /// 含む。よって目線の高さは バインド Z × 実効スケールになる
    /// (CG02 の若年区間: 118.0 × 種族係数 0.8 = 94.4。CG01 の幼児区間は
    /// SetScale 0.4 と種族係数 0.8 の積で 118.0 × 0.32 = 37.76)。
    pub fn set_scale(&mut self, scale: f32) {
        self.script_scale = scale;
        self.refresh_effective_scale();
    }

    /// ベースフォーム係数 (実効種族の身長倍率) を設定し、実効スケールと
    /// 実効カメラ高を再導出する。導出経路は原典 Ref::FUN_004e6d80
    /// (REFR スケール × ベースフォーム係数) に対応する。
    pub fn set_race_scale(&mut self, factor: f32) {
        self.race_scale = factor;
        self.refresh_effective_scale();
    }

    /// 実効スケール (= 2 係数の積) と camera_height を再導出する。
    fn refresh_effective_scale(&mut self) {
        self.scale = self.script_scale * self.race_scale;
        self.camera_height = self.camera_bind_height * self.scale;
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
        // 装備スナップショットは旧アクターから引き継ぐ。再構築の
        // 供給元パーツに装備モデルが含まれるかどうかは呼び出し側で
        // 異なるため、実パーツとの整合は item_use の再構築判定が
        // モデルパスの実在チェックで担保する。
        self.built_equipment_weapon = old.built_equipment_weapon;
        self.built_equipment_armor = old.built_equipment_armor.clone();
        // スケールは 2 係数を別々に引き継ぐ (実効値だけを移すと
        // SetScale ポーリングが係数の内訳を取り違える)。
        self.script_scale = old.script_scale;
        self.race_scale = old.race_scale;
        self.refresh_effective_scale();
        if old.toddler {
            self.state_machine.set_toddler(true);
            self.arms_state_machine.set_toddler(true);
        }
    }

    /// 年齢フラグ (young / toddler) を両状態機械のセット選択へ
    /// 同期する (S-PLR-3)。構成が変わった機械だけがクリップを
    /// 読み直すため、毎フレーム呼んでも安い。再構築直後の
    /// アクターにも同じ入口で反映できる。
    pub fn sync_locomotion_age(&mut self, vfs: &mut VfsManager) {
        self.state_machine.set_young(self.young);
        self.state_machine.set_toddler(self.toddler);
        self.arms_state_machine.set_toddler(self.toddler);
        self.state_machine.reload_clips(vfs);
        self.arms_state_machine.reload_clips(vfs);
    }

    /// 装備武器の DNAM アニメーション種別を一人称腕の
    /// ロコモーションへ同期する (S-PLR-2)。クラスが変わった
    /// ときだけ腕のクリップ集合を読み直す。
    pub fn set_weapon_anim_type(&mut self, anim_type: u32, vfs: &mut VfsManager) {
        self.arms_state_machine.set_weapon_class(anim_type);
        self.arms_state_machine.reload_clips(vfs);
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
                if arm_actor.anim_player.is_some() {
                    // パッケージ等の専用クリップ再生中はアクター基準変換で腕を所有する
                    arm_actor.world_transform = world_transform.clone();
                    arm_actor.update(dt, device, queue, meshes);
                } else {
                    // 通常の一人称操作時: Camera1st の目位置をピボットとしてカメラ Pitch を
                    // 腕スケルトンへ回転適用し、上下視線に武器・両腕が追従するようにする。
                    // これにより BB ガン等の武器が画面下へ沈んで指先しか見えない問題を解消する。
                    let pitch_rot = first_person_arms_rotation(self.yaw, camera_pitch);
                    let eye_pivot = camera_eye;
                    let rel_from_eye = self.position - eye_pivot;
                    let pitch_only = Quat::from_axis_angle(
                        Vec3::new(self.yaw.sin(), -self.yaw.cos(), 0.0),
                        camera_pitch,
                    );
                    let pitched_translation = eye_pivot + pitch_only * rel_from_eye;
                    arm_actor.world_transform = NiTransform {
                        rotation: glam::Mat3::from_quat(pitch_rot),
                        translation: pitched_translation,
                        scale: self.scale,
                    };
                    // 通常時: 体のロコモーション状態へ追随し、一人称
                    // セットを腕へサンプルする (S-PLR-2)
                    self.arms_state_machine
                        .follow_state(self.state_machine.current_state);
                    self.arms_state_machine
                        .sample_pose(dt, &mut arm_actor.anim_pose);
                    arm_actor.update(0.0, device, queue, meshes);
                }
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

#[cfg(test)]
#[path = "actor_tests.rs"]
mod tests;
