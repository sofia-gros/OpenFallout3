//! # 物理バックエンドトレイト (Phase 3 Step 9)
//!
//! エンジン中核が物理ワールドへ要求する操作の境界。従来は
//! `fo3_physics::RapierPhysicsWorld` の具体型がエンジン各所の引数に
//! 直接現れていたが、本トレイトを挟むことで、エンジン側の操作
//! 呼び出しはバックエンド非依存の形になる。現行の実装は Rapier
//! のみで、後段の `impl PhysicsBackend for RapierPhysicsWorld` が
//! 各メソッドを既存の固有メソッドへそのまま転送する (挙動変更なし)。
//!
//! 注意: `fo3_physics::traits::PhysicsBackend` はバックエンド種別
//! (Rapier3D / HavokEmu / Bullet) を表す列挙型であり、本トレイト
//! とは別物である。本トレイトは「ワールドへの操作」そのものの
//! 境界を担う。
//!
//! ## トレイトに含めた操作の選定
//!
//! エンジン (本クレートおよび `GameState::update` 経路) が現行で
//! 実際に呼ぶワールド操作を全て含める。加えて `step` は現行の
//! フレーム経路から呼ばれていない (動的剛体の駆動は意味論レイヤー
//! の保留オペレーション経由で各操作時に適用される) が、ワールドの
//! 基本操作として境界に含める。呼び出し側が現れるまでは転送のみが
//! 存在し、挙動には影響しない。
//!
//! `GameState` 側からの操作は `PlayerController::physics()` /
//! `physics_mut()` が返すトレイトオブジェクト経由に統一した。
//! ローダー経路 (`load_scene` / `finish_cell_physics` /
//! `build_cell_physics` 等) とカメラ・攻撃の引数も
//! `&dyn PhysicsBackend` / `&mut dyn PhysicsBackend` で受ける。
//!
//! ## 継ぎ目 (抽象化せず残した箇所と理由)
//!
//! - **所有・生成は具体型のまま**: `PlayerController::physics_world`
//!   と `LoadedSceneResult::physics_world` は `RapierPhysicsWorld`
//!   を保持し、生成は `RapierPhysicsWorld::new()` が担う。本
//!   トレイトは操作の境界だけを担い、保管型の抽象化は第2
//!   バックエンドが現れた時点で一体に判断する。
//! - **ハンドル型は Rapier のまま**: `RigidBodyHandle` /
//!   `ColliderHandle` は rapier3d の型 (`fo3_physics` が再公開)。
//!   `RefrBinding` 等、エンジン内の保持状態がこのハンドルで
//!   構築済みのため、ハンドルの抽象化は保持状態の再設計と一体
//!   であり本ステップの範囲外とする。
//! - **キャラクタ本体型は Rapier のまま**: `RapierCharacterController`
//!   の `step_move` は Rapier の `RigidBodySet` / `ColliderSet` /
//!   `QueryPipeline` を直接消費する構造のため、本体型自体は
//!   抽象化せず、移動操作だけを本トレイトの `move_character`
//!   としてワールド側へ寄せた。本体の抽象化は KCC 実装の分離と
//!   一体で将来課題とする。
//! - **`set_entity_position` はトレイトに含めない**: エンジンから
//!   の呼び出しが現行存在しないため、Rapier 固有メソッドとして
//!   残置する (呼び出し側が現れた時点で境界への追加を判断する)。
//! - **検証用プローブは具体型のまま**: `fo3_game` の
//!   `playercam_probe` / `streaming_bench` と、`streaming_tests`
//!   の一部 (`rigid_body_set.len()` 等の直接フィールド参照) は、
//!   保管型が具体型であることに依存する検証コードであり、
//!   エンジンの更新経路ではないため対象外とする。

use fo3_nif::collision::NifCollisionData;
use fo3_physics::{
    CharacterState, ColliderHandle, InteractionRayHit, RagdollBoneDef, RagdollBuildParams,
    RagdollInstance, RapierCharacterController, RapierPhysicsWorld, RayIntersection,
    RigidBodyHandle,
};
use glam::Mat4;
use glam::{Quat, Vec3};
use std::collections::HashMap;

/// 物理ワールドへの操作境界。エンジンはこのトレイト越しにのみ
/// ワールドを操作する (所有・生成の継ぎ目はモジュール冒頭参照)。
pub trait PhysicsBackend {
    /// 物理シミュレーションを 1 ステップ進める。
    fn step(&mut self, dt: f32);

    /// NIF コリジョンデータを物理ワールドに登録する。
    fn add_nif_collision(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)>;

    /// NIF コリジョンデータをユーザーデータ (REFR FormID など)
    /// 付きで物理ワールドに登録する。
    fn add_nif_collision_with_user_data(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
        user_data: u128,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)>;

    /// 地形 (LAND) の 33x33 標高データから静的コライダーを
    /// 生成・登録する。
    fn add_land_collision(
        &mut self,
        heights: &[f32],
        grid_x: i32,
        grid_y: i32,
    ) -> Option<(RigidBodyHandle, ColliderHandle)>;

    /// ワールドストリーミング用: セルに属する剛体・コライダーを
    /// 所有権レジストリへ登録する。
    fn register_cell_objects(
        &mut self,
        cell_id: u32,
        rigid_bodies: &[RigidBodyHandle],
        colliders: &[ColliderHandle],
    );

    /// ワールドストリーミング用: 指定したセルの物理剛体・
    /// コライダーを全て破棄する。
    fn unload_cell_physics(&mut self, cell_id: u32);

    /// ワールドストリーミング用: セル所有権レジストリの現在長
    /// (剛体数, コライダー数) をセルごとに複写して返す。
    fn cell_registry_lengths(&self) -> HashMap<u32, (usize, usize)>;

    /// ワールドストリーミング用: 指定セルについて、レジストリ長が
    /// 保持分を超える分だけ剛体・コライダーを破棄し、リストを
    /// その長さへ切り戻す (差分ロードの二重登録の巻き戻し)。
    fn rollback_cell_objects(
        &mut self,
        cell_id: u32,
        keep_rigid_bodies: usize,
        keep_colliders: usize,
    );

    /// ワールドに対してレイキャストを実行する。
    fn cast_ray(&self, origin: Vec3, dir: Vec3, max_toi: f32) -> Option<RayIntersection>;

    /// インタラクション用レイキャストを実行し、最前面でヒットした
    /// コライダーのユーザーデータ (REFR FormID 等) を取得する。
    fn cast_ray_interaction(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_toi: f32,
    ) -> Option<InteractionRayHit>;

    /// 登録済み剛体のワールド位置・回転を更新する
    /// (アニメーション追従用)。
    fn set_rigid_body_transform(&mut self, handle: RigidBodyHandle, pos: Vec3, rot: Quat);

    /// 登録済み剛体および付属コライダーの有効/無効を切り替える (開扉時の通過確保用)。
    fn set_rigid_body_enabled(&mut self, handle: RigidBodyHandle, enabled: bool) {
        let _ = (handle, enabled);
    }

    /// 登録済み剛体および紐付くコライダーを物理ワールドから
    /// 完全に削除する (アイテム取得時用)。
    fn remove_rigid_body(&mut self, handle: RigidBodyHandle);

    /// 死亡アクターのスケルトンからラグドールを生成する
    /// (Step 18。原典 `bhkRagdollController` セットアップ
    /// FUN_008e7d40 の代替層接続点)。
    fn spawn_ragdoll(
        &mut self,
        bones: &[RagdollBoneDef],
        world_transforms: &[Mat4],
        params: RagdollBuildParams,
    ) -> RagdollInstance;

    /// ラグドール各剛体の現在のワールド変換を定義順に返す。
    fn ragdoll_body_transforms(&self, instance: &RagdollInstance) -> Vec<Mat4>;

    /// ラグドールを物理ワールドから除去する。
    fn remove_ragdoll(&mut self, instance: RagdollInstance);

    /// キャラクタの移動シミュレーションを 1 回実行し、接地状態と
    /// 実移動量を返す。本体型が Rapier のままである理由は
    /// モジュール冒頭の継ぎ目を参照。
    fn move_character(
        &self,
        character: &mut RapierCharacterController,
        dt: f32,
        desired_translation: Vec3,
    ) -> CharacterState;
}

/// Rapier 実装。各メソッドは `RapierPhysicsWorld` の固有メソッドへ
/// そのまま転送する (本ステップは構造の付け替えのみで、物理の
/// 挙動は一切変更しない)。
impl PhysicsBackend for RapierPhysicsWorld {
    fn step(&mut self, dt: f32) {
        RapierPhysicsWorld::step(self, dt);
    }

    fn add_nif_collision(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)> {
        RapierPhysicsWorld::add_nif_collision(self, nif_col, world_pos, world_rot)
    }

    fn add_nif_collision_with_user_data(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
        user_data: u128,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)> {
        RapierPhysicsWorld::add_nif_collision_with_user_data(
            self,
            nif_col,
            world_pos,
            world_rot,
            user_data,
        )
    }

    fn add_land_collision(
        &mut self,
        heights: &[f32],
        grid_x: i32,
        grid_y: i32,
    ) -> Option<(RigidBodyHandle, ColliderHandle)> {
        RapierPhysicsWorld::add_land_collision(self, heights, grid_x, grid_y)
    }

    fn register_cell_objects(
        &mut self,
        cell_id: u32,
        rigid_bodies: &[RigidBodyHandle],
        colliders: &[ColliderHandle],
    ) {
        RapierPhysicsWorld::register_cell_objects(self, cell_id, rigid_bodies, colliders);
    }

    fn unload_cell_physics(&mut self, cell_id: u32) {
        RapierPhysicsWorld::unload_cell_physics(self, cell_id);
    }

    fn cell_registry_lengths(&self) -> HashMap<u32, (usize, usize)> {
        RapierPhysicsWorld::cell_registry_lengths(self)
    }

    fn rollback_cell_objects(
        &mut self,
        cell_id: u32,
        keep_rigid_bodies: usize,
        keep_colliders: usize,
    ) {
        RapierPhysicsWorld::rollback_cell_objects(
            self,
            cell_id,
            keep_rigid_bodies,
            keep_colliders,
        );
    }

    fn cast_ray(&self, origin: Vec3, dir: Vec3, max_toi: f32) -> Option<RayIntersection> {
        RapierPhysicsWorld::cast_ray(self, origin, dir, max_toi)
    }

    fn cast_ray_interaction(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_toi: f32,
    ) -> Option<InteractionRayHit> {
        RapierPhysicsWorld::cast_ray_interaction(self, origin, dir, max_toi)
    }

    fn set_rigid_body_transform(&mut self, handle: RigidBodyHandle, pos: Vec3, rot: Quat) {
        RapierPhysicsWorld::set_rigid_body_transform(self, handle, pos, rot);
    }

    fn set_rigid_body_enabled(&mut self, handle: RigidBodyHandle, enabled: bool) {
        RapierPhysicsWorld::set_rigid_body_enabled(self, handle, enabled);
    }

    fn remove_rigid_body(&mut self, handle: RigidBodyHandle) {
        RapierPhysicsWorld::remove_rigid_body(self, handle);
    }

    fn spawn_ragdoll(
        &mut self,
        bones: &[RagdollBoneDef],
        world_transforms: &[Mat4],
        params: RagdollBuildParams,
    ) -> RagdollInstance {
        RapierPhysicsWorld::spawn_ragdoll(self, bones, world_transforms, params)
    }

    fn ragdoll_body_transforms(&self, instance: &RagdollInstance) -> Vec<Mat4> {
        RapierPhysicsWorld::ragdoll_body_transforms(self, instance)
    }

    fn remove_ragdoll(&mut self, instance: RagdollInstance) {
        RapierPhysicsWorld::remove_ragdoll(self, instance);
    }

    fn move_character(
        &self,
        character: &mut RapierCharacterController,
        dt: f32,
        desired_translation: Vec3,
    ) -> CharacterState {
        character.step_move(
            dt,
            desired_translation,
            &self.rigid_body_set,
            &self.collider_set,
            &self.query_pipeline,
        )
    }
}
