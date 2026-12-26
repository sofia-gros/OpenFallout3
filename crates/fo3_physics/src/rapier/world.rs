//! # Rapier 物理ワールドマネージャー
//!
//! 剛体シミュレーション、NIF コリジョンの追加、レイキャスト、シミュレーションステップ実行を統括。
//!
//! 参照元: `knowledge/physics_engine_evaluation_and_architecture.md`

use crate::rapier::adapter::rigid_body_data_to_rapier;
use crate::traits::RayIntersection;
use fo3_nif::collision::NifCollisionData;
use glam::{Quat, Vec3};
use rapier3d::na::{Point3, Vector3};
use rapier3d::prelude::*;

/// ワールド重力の Z 成分 (ゲーム単位/s^2)。
/// 原典 `hkpWorldCinfo` の既定 `(0, -9.8, 0)` (Havok 単位) を
/// 原典係数 `6.999040126800537` (`FUN_00432ce0`, `f3blk_004a0000_o2.cpp:46943`) で
/// ゲーム単位へ変換した `-68.5906 units/s^2`。
/// 物理ワールドとキャラクタコントローラーは必ずこの値を共有する。
pub const WORLD_GRAVITY_Z: f32 = -68.5906;

/// Rapier3D 物理ワールド。
pub struct RapierPhysicsWorld {
    pub gravity: Vector3<Real>,
    pub integration_parameters: IntegrationParameters,
    pub physics_pipeline: PhysicsPipeline,
    pub island_manager: IslandManager,
    pub broad_phase: DefaultBroadPhase,
    pub narrow_phase: NarrowPhase,
    pub rigid_body_set: RigidBodySet,
    pub collider_set: ColliderSet,
    pub impulse_joint_set: ImpulseJointSet,
    pub multibody_joint_set: MultibodyJointSet,
    pub ccd_solver: CCDSolver,
    pub query_pipeline: QueryPipeline,
    /// ワールド意味論レイヤー (重力、遅延オペレーション、追加/削除の意味論)
    pub core: crate::world_core::WorldCore,
    /// ワールドラッパーの保留追加/保留削除キュー
    pub pending_adds: crate::world_core::GamebryoPendingAdds,
    /// 意味論エンティティ ID から剛体ハンドルへの対応
    pub entity_handles: std::collections::HashMap<u64, RigidBodyHandle>,
    /// 32 レイヤ hkpGroupFilter 互換の衝突フィルタ表 (`b050_group_filter::GroupCollisionFilter`)
    pub group_filter: crate::b050_group_filter::GroupCollisionFilter,
    /// 剛体ハンドルから意味論エンティティ ID への対応
    pub handle_entities: std::collections::HashMap<RigidBodyHandle, u64>,
    /// 意味論エンティティ ID からコライダーハンドルへの対応
    pub entity_colliders: std::collections::HashMap<u64, ColliderHandle>,
    /// 実行待ちの剛体/コライダービルダー (ロック中の追加で使う)
    deferred_bodies: std::collections::HashMap<
        u64,
        (RigidBodyBuilder, ColliderBuilder),
    >,
    /// 次に割り当てる意味論エンティティ ID
    next_entity_id: u64,
    /// Worldstreaming 用: セルごとの生成コライダーハンドルリスト
    pub cell_colliders: std::collections::HashMap<u32, Vec<ColliderHandle>>,
    /// Worldstreaming 用: セルごとの生成剛体ハンドルリスト。
    /// コライダーだけを消すと剛体が残留するため、所有権は剛体側でも追跡する。
    pub cell_rigid_bodies: std::collections::HashMap<u32, Vec<RigidBodyHandle>>,
}

impl Default for RapierPhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RapierPhysicsWorld {
    /// 新しい物理ワールドを初期化する。
    ///
    /// Fallout 3 の重力 (生成情報の既定 (0, -9.8, 0) Havok 単位を
    /// 原典の変換係数 6.999040126800537 でゲーム単位へ変換した
    /// (0, 0, -68.5906) units/s^2、`WORLD_GRAVITY_Z` 参照)
    pub fn new() -> Self {
        // 重力はワールド意味論レイヤーが保持する (生成情報の既定 (0, -9.8, 0)
        // Y-up Havok 単位を Z-up ゲーム単位へ変換した (0, 0, -68.5906) units/s^2)
        let core = crate::world_core::WorldCore::new();
        let g = core.gravity_in_game_units();
        let gravity = Vector3::new(g.x, g.y, g.z);
        // 06節 M9 是正: WorldSettings の原典ソルバ反復回数を Rapier へ反映する。
        let mut integration_parameters = IntegrationParameters::default();
        if let Some(iters) = std::num::NonZeroUsize::new(core.settings.solver_iterations as usize) {
            integration_parameters.num_solver_iterations = iters;
        }

        Self {
            gravity,
            core,
            group_filter: crate::collision_layers::default_group_collision_filter(),
            pending_adds: crate::world_core::GamebryoPendingAdds::new(),
            entity_handles: std::collections::HashMap::new(),
            handle_entities: std::collections::HashMap::new(),
            entity_colliders: std::collections::HashMap::new(),
            deferred_bodies: std::collections::HashMap::new(),
            next_entity_id: 1,
            integration_parameters,
            physics_pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            rigid_body_set: RigidBodySet::new(),
            collider_set: ColliderSet::new(),
            impulse_joint_set: ImpulseJointSet::new(),
            multibody_joint_set: MultibodyJointSet::new(),
            ccd_solver: CCDSolver::new(),
            query_pipeline: QueryPipeline::new(),
            cell_colliders: std::collections::HashMap::new(),
            cell_rigid_bodies: std::collections::HashMap::new(),
        }
    }

    /// 物理シミュレーションを 1 ステップ進める。
    ///
    /// 順序: ラッパーの保留追加処理 → 遅延オペレーションの実行 (ロックが
    /// 解けている場合) → パイプラインのステップ → ラッパーの保留削除フラッシュ。
    pub fn step(&mut self, dt: f32) {
        let processed_adds = self.pending_adds.process_pending_adds();
        for entity in processed_adds {
            self.core.add_entity(entity, 1);
        }
        self.core.execute_pending_operations_if_unlocked();
        self.apply_executed_operations();

        self.integration_parameters.dt = dt;
        let g = self.core.gravity_in_game_units();
        self.gravity = Vector3::new(g.x, g.y, g.z);

        let hooks = crate::collision_layers::GroupFilterHooks(&self.group_filter);
        self.physics_pipeline.step(
            &self.gravity,
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.rigid_body_set,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            &mut self.ccd_solver,
            Some(&mut self.query_pipeline),
            &hooks,
            &(),
        );

        // クエリパイプラインの更新
        self.query_pipeline.update(&self.collider_set);

        self.core.advance_simulation_time(dt);

        let flushed_removals = self.pending_adds.flush_removals();
        if !flushed_removals.is_empty() {
            self.core.remove_entities(&flushed_removals);
            self.core.execute_pending_operations_if_unlocked();
            self.apply_executed_operations();
        }
    }

    /// 意味論レイヤーが実行したオペレーションをバックエンドへ反映する。
    fn apply_executed_operations(&mut self) {
        for operation in self.core.take_executed_operations() {
            match operation {
                crate::world_core::PendingOperation::AddEntity { entity, .. } => {
                    if let Some((rb_builder, col_builder)) =
                        self.deferred_bodies.remove(&entity)
                    {
                        let rb_handle = self.rigid_body_set.insert(rb_builder);
                        let col_handle = self.collider_set.insert_with_parent(
                            col_builder,
                            rb_handle,
                            &mut self.rigid_body_set,
                        );
                        self.entity_handles.insert(entity, rb_handle);
                        self.handle_entities.insert(rb_handle, entity);
                        self.entity_colliders.insert(entity, col_handle);
                    }
                }
                crate::world_core::PendingOperation::RemoveEntity { entity } => {
                    self.remove_rapier_body_for_entity(entity);
                }
                crate::world_core::PendingOperation::RemoveEntities { entities } => {
                    for entity in entities {
                        self.remove_rapier_body_for_entity(entity);
                    }
                }
                crate::world_core::PendingOperation::SetEntityPosition {
                    entity,
                    position,
                } => {
                    if let Some(&handle) = self.entity_handles.get(&entity) {
                        if let Some(rb) = self.rigid_body_set.get_mut(handle) {
                            let rotation = rb.position().rotation;
                            let iso = nalgebra::Isometry3::from_parts(
                                nalgebra::Translation3::new(
                                    position[0], position[1], position[2],
                                ),
                                rotation,
                            );
                            rb.set_position(iso, true);
                        }
                    }
                }
                _ => {}
            }
        }
        // SetEntityPosition で動かした剛体も、コライダー位置の
        // 伝播なしではクエリへ反映されない (set_rigid_body_
        // transform と同じ契約)。
        self.rigid_body_set
            .propagate_modified_body_positions_to_colliders(&mut self.collider_set);
        self.query_pipeline.update(&self.collider_set);
    }

    /// 意味論エンティティに対応する剛体をバックエンドから外す。
    fn remove_rapier_body_for_entity(&mut self, entity: u64) {
        if let Some(handle) = self.entity_handles.remove(&entity) {
            self.handle_entities.remove(&handle);
            self.entity_colliders.remove(&entity);
            if self.rigid_body_set.get(handle).is_some() {
                self.rigid_body_set.remove(
                    handle,
                    &mut self.island_manager,
                    &mut self.collider_set,
                    &mut self.impulse_joint_set,
                    &mut self.multibody_joint_set,
                    true,
                );
            }
        }
        self.deferred_bodies.remove(&entity);
    }

    /// NIF コリジョンデータを物理ワールドに登録する。
    pub fn add_nif_collision(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)> {
        self.add_nif_collision_with_user_data(nif_col, world_pos, world_rot, 0)
    }

    /// NIF コリジョンデータをユーザーデータ（REFR FormID など）付きで物理ワールドに登録する。
    /// 参照元: Gamebryo 2.6 `NiPick::PickObjects`, Fallout 3 実機インタラクション
    pub fn add_nif_collision_with_user_data(
        &mut self,
        nif_col: &NifCollisionData,
        world_pos: Vec3,
        world_rot: Quat,
        user_data: u128,
    ) -> Vec<(RigidBodyHandle, ColliderHandle)> {
        let mut entity_ids = Vec::new();

        for body_data in &nif_col.bodies {
            if let Some((rb_builder, col_builder)) =
                rigid_body_data_to_rapier(body_data, world_pos, world_rot)
            {
                let col_builder = col_builder.user_data(user_data);
                let entity = self.next_entity_id;
                self.next_entity_id += 1;
                // 質量 0 (adapter の fixed 判定と同じ基準) は固定アイランドへ
                // (根拠は adapter 側コメント参照: 質量ちょうど 0.0 = FIXED)
                let is_fixed = body_data.mass <= 0.0;
                if is_fixed {
                    self.core.mark_entity_fixed(entity);
                }
                self.deferred_bodies.insert(entity, (rb_builder, col_builder));
                let activation_state = if is_fixed { 0 } else { 1 };
                self.core.add_entity(entity, activation_state);
                self.core.set_entity_has_shape(entity, true);
                entity_ids.push(entity);
            }
        }

        // ロックされていなければ即時に反映され、ハンドルが確定する
        self.apply_executed_operations();

        entity_ids
            .iter()
            .filter_map(|entity| {
                let rb_handle = self.entity_handles.get(entity)?;
                let col_handle = self.entity_colliders.get(entity)?;
                Some((*rb_handle, *col_handle))
            })
            .collect()
    }

    /// Worldstreaming 用: セルに属する剛体・コライダーを所有権レジストリへ登録する。
    ///
    /// セル単位のロードで生成した全ハンドルをここへ登録し、
    /// `unload_cell_physics` で一括破棄できるようにする。
    pub fn register_cell_objects(
        &mut self,
        cell_id: u32,
        rigid_bodies: &[RigidBodyHandle],
        colliders: &[ColliderHandle],
    ) {
        self.cell_rigid_bodies
            .entry(cell_id)
            .or_default()
            .extend_from_slice(rigid_bodies);
        self.cell_colliders
            .entry(cell_id)
            .or_default()
            .extend_from_slice(colliders);
    }

    /// Worldstreaming用: 指定したセルの物理剛体・コライダーを全て破棄する。
    ///
    /// 剛体を削除すると付随コライダーも連動して削除される。剛体を残して
    /// コライダーだけ消す旧実装は剛体リークになったため、剛体→コライダーの
    /// 順で処理し、個別に削除済みのハンドル (アイテム取得等) は無視する。
    pub fn unload_cell_physics(&mut self, cell_id: u32) {
        if let Some(bodies) = self.cell_rigid_bodies.remove(&cell_id) {
            for handle in bodies {
                if self.rigid_body_set.get(handle).is_some() {
                    self.remove_rigid_body(handle);
                }
            }
        }
        if let Some(handles) = self.cell_colliders.remove(&cell_id) {
            for handle in handles {
                if self.collider_set.get(handle).is_some() {
                    self.collider_set.remove(
                        handle,
                        &mut self.island_manager,
                        &mut self.rigid_body_set,
                        true,
                    );
                }
            }
        }
        self.query_pipeline.update(&self.collider_set);
    }

    /// Worldstreaming 用: セル所有権レジストリの現在長 (剛体数, コライダー数)
    /// をセルごとに複写して返す。グリッド差分ロード前のスナップショットとして
    /// `rollback_cell_objects` と組み合わせて使う。
    pub fn cell_registry_lengths(&self) -> std::collections::HashMap<u32, (usize, usize)> {
        let mut out = std::collections::HashMap::new();
        for (cell, bodies) in &self.cell_rigid_bodies {
            let cols = self.cell_colliders.get(cell).map(|v| v.len()).unwrap_or(0);
            out.insert(*cell, (bodies.len(), cols));
        }
        for (cell, cols) in &self.cell_colliders {
            out.entry(*cell).or_insert((0, cols.len()));
        }
        out
    }

    /// Worldstreaming 用: 指定セルについて、レジストリ長が
    /// `(keep_rigid_bodies, keep_colliders)` を超える分だけ剛体・コライダーを
    /// 破棄し、リストをその長さへ切り戻す。
    ///
    /// 差分ロードは既ロードセルを含むセル集合を共有物理ワールドへ再登録する
    /// ため、既ロードセルのオブジェクトが二重登録される。従来は重複排除に
    /// `unload_cell_physics` を使っていたが、それは元からあったオブジェクト
    /// まで全て破棄し、セルが「ロード済みだが当たり判定なし」になっていた
    /// (Megaton で床をすり抜けて落下する不具合の根本原因)。本メソッドは
    /// ロード前に存在した分を保持し、差分ロードが追加した分だけを戻す。
    pub fn rollback_cell_objects(
        &mut self,
        cell_id: u32,
        keep_rigid_bodies: usize,
        keep_colliders: usize,
    ) {
        if let Some(mut bodies) = self.cell_rigid_bodies.remove(&cell_id) {
            if bodies.len() > keep_rigid_bodies {
                for handle in bodies.drain(keep_rigid_bodies..) {
                    if self.rigid_body_set.get(handle).is_some() {
                        self.remove_rigid_body(handle);
                    }
                }
            }
            if !bodies.is_empty() {
                self.cell_rigid_bodies.insert(cell_id, bodies);
            }
        }
        if let Some(mut colliders) = self.cell_colliders.remove(&cell_id) {
            if colliders.len() > keep_colliders {
                for handle in colliders.drain(keep_colliders..) {
                    if self.collider_set.get(handle).is_some() {
                        self.collider_set.remove(
                            handle,
                            &mut self.island_manager,
                            &mut self.rigid_body_set,
                            true,
                        );
                    }
                }
            }
            if !colliders.is_empty() {
                self.cell_colliders.insert(cell_id, colliders);
            }
        }
        self.query_pipeline.update(&self.collider_set);
    }

    /// 地形 (LAND) の 33x33 標高データから静的コライダー (TriMesh) を生成・登録する。
    ///
    /// 参照元: `fo3_esm::LAND_VERTS_PER_SIDE = 33`, `fo3_esm::LAND_REAL_SIZE = 4096.0`
    pub fn add_land_collision(
        &mut self,
        heights: &[f32],
        grid_x: i32,
        grid_y: i32,
    ) -> Option<(RigidBodyHandle, ColliderHandle)> {
        const VERTS_PER_SIDE: usize = 33;
        const REAL_SIZE: f32 = 4096.0;
        if heights.len() < VERTS_PER_SIDE * VERTS_PER_SIDE {
            return None;
        }

        let step = REAL_SIZE / (VERTS_PER_SIDE - 1) as f32; // 128.0
        let origin_x = grid_x as f32 * REAL_SIZE;
        let origin_y = grid_y as f32 * REAL_SIZE;

        let mut points = Vec::with_capacity(VERTS_PER_SIDE * VERTS_PER_SIDE);
        for y in 0..VERTS_PER_SIDE {
            for x in 0..VERTS_PER_SIDE {
                let idx = y * VERTS_PER_SIDE + x;
                let wx = origin_x + x as f32 * step;
                let wy = origin_y + y as f32 * step;
                let wz = heights[idx];
                points.push(Point3::new(wx, wy, wz));
            }
        }

        let num_quads = VERTS_PER_SIDE - 1; // 32
        let mut indices = Vec::with_capacity(num_quads * num_quads * 2);
        for y in 0..num_quads {
            for x in 0..num_quads {
                let i0 = (y * VERTS_PER_SIDE + x) as u32;
                let i1 = (y * VERTS_PER_SIDE + x + 1) as u32;
                let i2 = ((y + 1) * VERTS_PER_SIDE + x) as u32;
                let i3 = ((y + 1) * VERTS_PER_SIDE + x + 1) as u32;

                indices.push([i0, i2, i1]);
                indices.push([i1, i2, i3]);
            }
        }

        let shape = SharedShape::trimesh(points, indices);
        let rb_builder = RigidBodyBuilder::fixed();
        let col_builder = ColliderBuilder::new(shape).collision_groups(
            crate::collision_layers::layer_to_interaction_groups(
                fo3_nif::blocks::Fallout3Layer::Static,
            ),
        );

        let entity = self.next_entity_id;
        self.next_entity_id += 1;
        self.core.mark_entity_fixed(entity);
        self.deferred_bodies.insert(entity, (rb_builder, col_builder));
        self.core.add_entity(entity, 0);
        self.core.set_entity_has_shape(entity, true);
        self.apply_executed_operations();

        let rb_handle = *self.entity_handles.get(&entity)?;
        let col_handle = *self.entity_colliders.get(&entity)?;
        Some((rb_handle, col_handle))
    }

    /// ワールドに対してレイキャストを実行する。
    pub fn cast_ray(&self, origin: Vec3, dir: Vec3, max_toi: f32) -> Option<RayIntersection> {
        let ray_origin = Point3::new(origin.x, origin.y, origin.z);
        let ray_dir = Vector3::new(dir.x, dir.y, dir.z);
        let ray = Ray::new(ray_origin, ray_dir);

        // 原典 Havok: Trigger / AcousticSpace / CloudTrap (GROUP_5) や NonCollidable (Group::NONE) は
        // 弾丸・V.A.T.S. 視線・インタラクトのレイキャストを遮蔽しない。
        let filter = QueryFilter::default().groups(InteractionGroups::new(
            Group::GROUP_6,
            Group::GROUP_1 | Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_6,
        ));

        if let Some((_, hit)) = self.query_pipeline.cast_ray_and_get_normal(
            &self.rigid_body_set,
            &self.collider_set,
            &ray,
            max_toi,
            true,
            filter,
        ) {
            let hit_point = origin + dir * hit.time_of_impact;
            let normal = Vec3::new(hit.normal.x, hit.normal.y, hit.normal.z);
            Some(RayIntersection {
                point: hit_point,
                normal,
                distance: hit.time_of_impact,
            })
        } else {
            None
        }
    }

    /// インタラクション用レイキャストを実行し、最前面でヒットしたコライダーのユーザーデータ（REFR FormID 等）を取得する。
    ///
    /// 参照元: Gamebryo 2.6 `NiPick::PickObjects`, Fallout 3 GMST `fActivatePickLength`
    pub fn cast_ray_interaction(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_toi: f32,
    ) -> Option<crate::traits::InteractionRayHit> {
        let ray_origin = Point3::new(origin.x, origin.y, origin.z);
        let ray_dir = Vector3::new(dir.x, dir.y, dir.z);
        let ray = Ray::new(ray_origin, ray_dir);

        // 原典 Havok: Trigger / AcousticSpace / CloudTrap (GROUP_5) や NonCollidable (Group::NONE) は
        // 弾丸・V.A.T.S. 視線・インタラクトのレイキャストを遮蔽しない。
        let filter = QueryFilter::default().groups(InteractionGroups::new(
            Group::GROUP_6,
            Group::GROUP_1 | Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_6,
        ));

        if let Some((col_handle, hit)) = self.query_pipeline.cast_ray_and_get_normal(
            &self.rigid_body_set,
            &self.collider_set,
            &ray,
            max_toi,
            true,
            filter,
        ) {
            let user_data = self
                .collider_set
                .get(col_handle)
                .map(|c| c.user_data)
                .unwrap_or(0);

            let hit_point = origin + dir * hit.time_of_impact;
            let normal = Vec3::new(hit.normal.x, hit.normal.y, hit.normal.z);
            Some(crate::traits::InteractionRayHit {
                point: hit_point,
                normal,
                distance: hit.time_of_impact,
                user_data,
            })
        } else {
            None
        }
    }

    /// 登録済み剛体のワールド位置・回転を更新し、コライダーの空間構造を再構築する（アニメーション追従用）。
    /// 参照元: Gamebryo 2.6 `bhkRigidBody` (`MO_SYS_KEYFRAMED`) 位置同期
    pub fn set_rigid_body_transform(
        &mut self,
        handle: RigidBodyHandle,
        pos: Vec3,
        rot: glam::Quat,
    ) {
        if let Some(rb) = self.rigid_body_set.get_mut(handle) {
            let nalgebra_rot = nalgebra::UnitQuaternion::new_normalize(nalgebra::Quaternion::new(
                rot.w, rot.x, rot.y, rot.z,
            ));
            let nalgebra_pos = nalgebra::Isometry3::from_parts(
                nalgebra::Translation3::new(pos.x, pos.y, pos.z),
                nalgebra_rot,
            );
            rb.set_position(nalgebra_pos, true);
        }
        // Rapier 0.22 の契約: RigidBody::set_position は剛体自身の
        // 位置と変更フラグだけを更新し、付属コライダーのワールド
        // 位置は propagate_modified_body_positions_to_colliders
        // (通常は PhysicsPipeline::step 内) で伝播する。本ポートは
        // step を常時回さないため、ここで伝播しないと移動した
        // 剛体 (開いたドア等) がクエリにもキャラクタ制御にも
        // 旧位置のまま残る (SHELL-E2E / door_physics_follow_test
        // で実測: 開いたゲートのレイ当たりが不変だった)。
        self.rigid_body_set
            .propagate_modified_body_positions_to_colliders(&mut self.collider_set);
        self.query_pipeline.update(&self.collider_set);
    }

    /// 登録済み剛体と付属コライダーの有効/無効を切り替える（開扉時の通過確保用）。
    pub fn set_rigid_body_enabled(&mut self, handle: RigidBodyHandle, enabled: bool) {
        if let Some(rb) = self.rigid_body_set.get_mut(handle) {
            if rb.is_enabled() == enabled {
                return;
            }
            rb.set_enabled(enabled);
            let colliders: Vec<ColliderHandle> = rb.colliders().to_vec();
            for ch in colliders {
                if let Some(col) = self.collider_set.get_mut(ch) {
                    col.set_enabled(enabled);
                }
            }
        }
        self.query_pipeline.update(&self.collider_set);
    }

    /// 登録済み剛体の位置だけを設定する (回転は一切触らない)。
    /// ワールドがロックされている間は遅延オペレーションとして積まれ、
    /// ロック解除時に位置の3成分だけが適用される。
    pub fn set_entity_position(&mut self, handle: RigidBodyHandle, pos: Vec3) {
        if let Some(&entity) = self.handle_entities.get(&handle) {
            self.core.set_entity_position(entity, pos);
            self.apply_executed_operations();
        }
    }

    /// 登録済み剛体および紐付くコライダーを物理ワールドから完全に削除する（アイテム取得時用）。
    /// 意味論レイヤーに登録がある場合は一括削除の意味論を経由する。
    pub fn remove_rigid_body(&mut self, handle: RigidBodyHandle) {
        if let Some(&entity) = self.handle_entities.get(&handle) {
            self.core.remove_entities(&[entity]);
            self.core.execute_pending_operations_if_unlocked();
            self.apply_executed_operations();
            return;
        }
        self.rigid_body_set.remove(
            handle,
            &mut self.island_manager,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            true,
        );
        self.query_pipeline.update(&self.collider_set);
    }
}
