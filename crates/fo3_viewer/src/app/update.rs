//! ビューアーの毎フレーム更新処理 (`ViewerState::update`)。
//!
//! 参照元: Gamebryo 2.6 `NiAVObject::Update` / レンダリングパイプライン & スクリプト駆動

use fo3_esm::FormId;
use fo3_render::{LightingUniform, PlacedPointLight};
use fo3_engine::interact::{
    find_focused_by_raycast, find_focused_interactable, F_ACTIVATE_PICK_LENGTH,
};
use fo3_engine::interactive_anim::{InteractiveAnimator, RefrBinding};
use crate::types::CameraMode;
use super::ViewerState;

/// メッシュインデックス一覧を削除集合に対して再マップする
/// (削除されたインデックスは取り除く)。
fn remap_index_list(indices: &mut Vec<usize>, removed: &[usize]) {
    indices.retain_mut(|idx| {
        match fo3_render::scene::remap_mesh_index(removed, *idx) {
            Some(new_index) => {
                *idx = new_index;
                true
            }
            None => false,
        }
    });
}

fn binding_has_indices(binding: &RefrBinding) -> bool {
    !binding.static_mesh_indices.is_empty()
        || binding
            .moving_parts
            .iter()
            .any(|p| !p.mesh_indices.is_empty())
}

/// バインディングのメッシュ参照を再マップする。
/// 戻り値が false の場合、そのバインディングは除去されたセルに属していた
/// (インデックスを持っていたが全て失われた) ため破棄すべきである。
fn remap_binding_indices(binding: &mut RefrBinding, removed: &[usize]) -> bool {
    let had = binding_has_indices(binding);
    remap_index_list(&mut binding.static_mesh_indices, removed);
    for part in &mut binding.moving_parts {
        remap_index_list(&mut part.mesh_indices, removed);
    }
    !had || binding_has_indices(binding)
}

/// アニメーターのメッシュ参照を再マップする (意味は `remap_binding_indices` と同じ)。
fn remap_animator_indices(animator: &mut InteractiveAnimator, removed: &[usize]) -> bool {
    let had = !animator.static_mesh_indices.is_empty()
        || animator
            .moving_parts
            .iter()
            .any(|p| !p.mesh_indices.is_empty());
    remap_index_list(&mut animator.static_mesh_indices, removed);
    for part in &mut animator.moving_parts {
        remap_index_list(&mut part.mesh_indices, removed);
    }
    let has = !animator.static_mesh_indices.is_empty()
        || animator
            .moving_parts
            .iter()
            .any(|p| !p.mesh_indices.is_empty());
    !had || has
}

/// バインディングのメッシュインデックスへ一括オフセットを加える (シーン連結用)。
fn offset_binding_indices(binding: &mut RefrBinding, offset: usize) {
    for idx in &mut binding.static_mesh_indices {
        *idx += offset;
    }
    for part in &mut binding.moving_parts {
        for idx in &mut part.mesh_indices {
            *idx += offset;
        }
    }
}

impl ViewerState {
    /// 毎フレームのワールド状態、物理、スクリプト、アニメーション、カメラの更新を行う。
    /// 1 グリッド分のロード結果を既存シーンへマージする。従来の同期ロードと
    /// バックグラウンドロード (Phase 12-H) の共通処理。物理が未構築の結果は、
    /// ここで実ワールドへ構築してから取り込む。
    ///
    /// `registry_before` はこのグリッドのロードが始まる前に控えたセル別
    /// 物理レジストリ長。共有セルの二重登録分はこの長さまで巻き戻す
    /// (元からあった当たり判定まで消す `unload_cell_physics` は使わない)。
    fn merge_streamed_grid(
        &mut self,
        grid: (i32, i32),
        mut loaded: fo3_engine::loader::LoadedSceneResult,
        registry_before: &std::collections::HashMap<u32, (usize, usize)>,
    ) {
        if loaded.physics_input.is_some() {
            fo3_engine::loader::finish_cell_physics(
                &mut loaded,
                Some(&mut self.game.player.physics_world),
            );
        }
        // このグリッドのセルを登録し、新規セルだけをマージ対象にする。
        // 既登録の共有セルはサブシーン側から取り除く (二重登録防止)。
        // 物理はロード時に実ワールドへ登録済みのため、共有セルについては
        // 差分ロードが追加した分だけを巻き戻す (セル全体を解除すると
        // 元からあった当たり判定まで消え、床をすり抜ける)。
        let grid_cells: Vec<u32> = loaded
            .cells_by_grid
            .iter()
            .find(|(g, _)| *g == grid)
            .map(|(_, ids)| ids.clone())
            .unwrap_or_else(|| loaded.cell_ids.clone());
        let newly: Vec<u32> = match &mut self.game.streamer {
            Some(s) => s.register_grid_cells(grid, &grid_cells),
            None => return,
        };
        let newly_set: std::collections::HashSet<u32> =
            newly.iter().copied().collect();
        for cell_id in loaded
            .cell_ids
            .iter()
            .filter(|c| !newly_set.contains(c))
        {
            let removed = loaded.scene.unload_cell(*cell_id);
            if !removed.is_empty() {
                loaded
                    .refr_bindings
                    .retain(|_, b| remap_binding_indices(b, &removed));
            }
            let (keep_bodies, keep_colliders) = registry_before
                .get(cell_id)
                .copied()
                .unwrap_or((0, 0));
            self.game.player.physics_world.rollback_cell_objects(
                *cell_id,
                keep_bodies,
                keep_colliders,
            );
        }
        loaded
            .interactables
            .retain(|o| o.cell_id.map_or(true, |c| newly_set.contains(&c)));
        loaded
            .placed_lights
            .retain(|l| l.cell_id.map_or(true, |c| newly_set.contains(&c)));
        loaded
            .script_attachments
            .retain(|(c, _, _)| newly_set.contains(c));
        loaded
            .markers_by_cell
            .retain(|c, _| newly_set.contains(c));
        loaded
            .refrs_by_cell
            .retain(|c, _| newly_set.contains(c));
        let kept_marker_keys: std::collections::HashSet<&String> = loaded
            .markers_by_cell
            .values()
            .flatten()
            .collect();
        loaded
            .markers
            .retain(|k, _| kept_marker_keys.contains(k));

        // 新規アクターの AI 登録とスクリプト接続 (初期ロードと同等の処理)
        for actor in &loaded.scene.actors {
            self.game.ai.register_actor(
                FormId(actor.form_id),
                FormId(actor.base_id),
                &self.game.master_context,
            );
            let obj_id = FormId(actor.form_id);
            let base_id = FormId(actor.base_id);
            self.game.vm.refr_base_map.insert(obj_id, base_id);
            if let Some(npc) = self.game.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.game.dispatcher.attach_script(obj_id, script_id);
                    self.game.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
        for obj in &loaded.interactables {
            let obj_id = FormId(obj.form_id);
            let base_id = FormId(obj.base_id);
            self.game.vm.refr_base_map.insert(obj_id, base_id);
            if let Some(base_info) = self.game.master_context.model_map.get(&base_id) {
                if let Some(script_id) = base_info.script {
                    self.game.dispatcher.attach_script(obj_id, script_id);
                    self.game.vm.attached_scripts.insert(obj_id, script_id);
                }
            } else if let Some(npc) = self.game.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.game.dispatcher.attach_script(obj_id, script_id);
                    self.game.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
        for (_, refr_form, script_form) in &loaded.script_attachments {
            self.game.dispatcher
                .attach_script(FormId(*refr_form), FormId(*script_form));
            self.game.vm
                .attached_scripts
                .insert(FormId(*refr_form), FormId(*script_form));
        }

        // バインディングのメッシュインデックスをマージ先末尾へオフセットしてから連結
        let mesh_offset = self.scene.meshes.len();
        if mesh_offset != 0 {
            for binding in loaded.refr_bindings.values_mut() {
                offset_binding_indices(binding, mesh_offset);
            }
        }
        self.game.refr_bindings.extend(loaded.refr_bindings);
        for (cell_id, keys) in loaded.markers_by_cell {
            self.game.markers_by_cell
                .entry(cell_id)
                .or_default()
                .extend(keys);
        }
        for (cell_id, ids) in loaded.refrs_by_cell {
            self.game.refrs_by_cell.entry(cell_id).or_default().extend(ids);
        }
        self.game.markers.extend(loaded.markers);
        // 内装セルのストリーミングロードなら現在セルを更新する
        // (屋外グリッドロードでは主セルがプレイヤー位置と一致しない)
        if let Some(pc) = &loaded.primary_cell {
            if pc.is_interior() {
                self.game.current_cell = loaded.primary_cell.clone();
            }
        }
        self.scene.append(loaded.scene);
        if let Some(fid) = loaded.image_space {
            if let Some(imgs) = self.game.master_context.imgs_map.get(&fid) {
                self.image_space.base = Some(imgs.clone());
            }
        }
        self.placed_lights.extend(loaded.placed_lights);
        self.game.interactables.extend(loaded.interactables);
    }
    /// 中核のプレイヤーカメラからオービットカメラ (レンダリング
    /// Uniform 生成用) へ視点を同期する。射影パラメータ (FOV・
    /// ニアクリップ) も PlayerCamera 側の実機値に合わせる — 同期
    /// しないと描画は OrbitCamera 既定の FOV 60° のままになる。
    /// 旧 `Controller::update` の提示側処理 (S8-4 で殻側へ分離)。
    fn sync_orbit_camera_from_player(&mut self) {
        let player_camera = &self.game.player.player_camera;
        let feet_pos = self.game.player.character_controller.feet_position();
        let eye = player_camera.current_eye;
        let target = player_camera.focal_point(feet_pos);
        let yaw = player_camera.yaw;
        let pitch = player_camera.pitch;
        let fov_y = player_camera.fov_y;
        let z_near = player_camera.z_near;
        let z_far = player_camera.z_far;
        self.camera.override_eye = Some(eye);
        self.camera.target = target;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.fov_y = fov_y;
        self.camera.z_near = z_near;
        self.camera.z_far = z_far;
    }

    pub fn update(&mut self) {
        self.input_manager.update_frame();
        // Phase 11c: XInput ゲームパッドをポーリングして統合する
        // (未接続時は poll() が None を返し、何も起きない)。
        if let Some(pad) = crate::gamepad::poll() {
            self.input_manager.apply_pad_state(&pad);
        }
        // 移動操作が無効化されている間は自動移動を維持しない
        // (スクリプトによる無効化はキーイベントを経由しないため毎フレーム落とす。
        // PlayerController::update は auto_move をキー状態と独立に消費する)。
        if !self.game.vm.player_controls.movement {
            self.input.auto_move = false;
        }
        // 入力は殻側の保持状態からスナップショットで中核へ渡す (S8-4)。
        // Standard モードでは移動シミュレーションを進め、描画用
        // オービットカメラへ視点を同期する。フリーオービット中は
        // シミュレーションを止め、フレーム時刻だけを進める。
        let input_snapshot = self.input.snapshot();
        let dt = if self.camera_mode == CameraMode::Standard {
            let dt = self.game.player.update(&input_snapshot);
            self.sync_orbit_camera_from_player();
            dt
        } else {
            self.camera.override_eye = None;
            self.game.player.advance_clock()
        };

        self.game.frame_count += 1;
        if self.game.frame_count <= 5 || self.game.frame_count % 30 == 0 {
            println!("[ENGINE:HEARTBEAT] Frame {} (dt: {:.3}s, bink: {})", self.game.frame_count, dt, self.bink_player.is_some());
        }

        // 0. スクリプトからの動画再生要求の消化
        // playBink コマンドはファイル名のみを渡すため、data_dir/Video/ パスに解決する。
        // 参照元: Fallout 3 実機 `playBink "1 year later.bik"` — Data/Video/ フォルダ基準
        // 別ウィンドウは生成せず、ゲームウィンドウ内テクスチャとして描画する。
        while !self.game.vm.play_bink_queue.is_empty() {
            let bink_name = self.game.vm.play_bink_queue.remove(0);
            let bink_path = if std::path::Path::new(&bink_name).is_absolute() {
                bink_name.clone()
            } else {
                std::path::Path::new(&self.game.data_dir)
                    .join("Video")
                    .join(&bink_name)
                    .to_string_lossy()
                    .to_string()
            };
            // 現在再生中のムービーを停止して新しいムービーを開始
            self.bink_video_bind_group = None;
            self.bink_player = crate::bink_player::BinkPlayer::open(
                &bink_path,
                self.size.width,
                self.size.height,
                &self.device,
                self.audio_output.output_handle(),
            );
            // バインドグループを生成してキャッシュ
            if let Some(ref player) = self.bink_player {
                let bg = self
                    .hud
                    .create_video_bind_group(&self.device, &player.texture_view);
                self.bink_video_bind_group = Some(bg);
            }
        }

        // 再生中の Bink ムービーの次フレームを取得 (終了したら bink_player をクリア)
        if let Some(ref mut player) = self.bink_player {
            if !player.advance_frame(&self.queue) {
                println!("[BinkPlayer] ムービー再生終了");
                self.bink_player = None;
                self.bink_video_bind_group = None;
            }
        }

        // ムービー再生中はゲームワールドのシミュレーションを進めない。
        // 旧 play_bink_video (ffplay 外部ウィンドウ・ブロッキング) と同等の
        // 「動画再生中はゲーム進行を停止」する動作を維持する。
        if self.bink_player.is_some() {
            return;
        }

        // 0.1 スクリプトからのテレポート移動要求 (MoveTo) の消化
        // 本体は fo3_engine 側。プレイヤー分は配置要求として戻り、
        // 中核の PlayerController (game.player) への適用はここで行う
        // (S8-3 の継ぎ目、適用先は S8-4 で移設)。
        {
            let mut player_teleports = Vec::new();
            fo3_engine::action::process_teleport_requests(
                &mut self.game,
                &mut self.scene,
                &mut player_teleports,
            );
            for tp in player_teleports {
                let pos = tp.position;
                // マーカー座標は足元 (床面) の位置。カプセル中心は +64。
                self.game.player.character_controller.position =
                    pos + glam::Vec3::new(0.0, 0.0, 64.0);
                self.game.player.initial_spawn_point =
                    pos + glam::Vec3::new(0.0, 0.0, 64.0);
                self.game.player.player_camera.current_eye =
                    pos + glam::Vec3::new(0.0, 0.0, 60.0);
                // The original sets the heading directly from the marker
                // Rot.z; the port camera yaw is psi = PI/2 - theta.
                let dest_yaw = std::f32::consts::FRAC_PI_2 - tp.rotation.z;
                self.game.player.player_camera.yaw = dest_yaw;
                self.camera.yaw = dest_yaw;
                if let Some(ref mut player) = self.game.player.player_actor {
                    player.position = pos;
                }
                println!(
                    "[MoveTo] プレイヤーをマーカー \"{}\" (pos={:?}) へテレポート完了",
                    tp.marker, pos
                );
            }
        }

        // 0.2 スクリプトからの AI パッケージ操作要求 (AddScriptPackage / evp) を処理
        // 本体は fo3_engine 側。シーンとプレイヤーの三人称アクター
        // インデックスを明示引数で渡す (S8-3 の継ぎ目)。
        {
            let player_actor_index = self
                .game
                .player
                .player_actor
                .as_ref()
                .map(|p| p.third_person_actor_idx);
            fo3_engine::action::process_package_requests(
                &mut self.game,
                &mut self.scene,
                player_actor_index,
            );
        }
        fo3_engine::action::process_playgroup_requests(&mut self.game, &mut self.scene);

        // 0.2.5 差分ロード (WorldStreaming) の処理
        // プレイヤーの現在位置からグリッドを再計算し、ロード／アンロード対象を検出する。
        // 所有権は WorldStreamer の参照数管理に従う: 複数グリッドから参照される
        // 共有セル (グリッド座標を持たないパーシステントセル等) は、最後の参照が
        // 外れるまで破棄しない。
        let mut load_grids: Vec<(i32, i32)> = Vec::new();
        let mut unload_cells: Vec<u32> = Vec::new();
        if let Some(streamer) = &mut self.game.streamer {
            let player_pos = self.camera.target;
            if let Some((to_load, to_unload)) = streamer.check_update(player_pos) {
                println!(
                    "[WorldStreamer] ストリーミング更新 (ロード: {} グリッド, アンロード: {} グリッド)",
                    to_load.len(),
                    to_unload.len()
                );
                for g in &to_unload {
                    unload_cells.extend(streamer.unregister_grid(g));
                }
                load_grids = to_load;
            }
        }

        // アンロードの実行: シーン・物理・インタラクト対象・配置光源・マーカー・
        // バインディング・アニメーター・AI 登録・スクリプト実行をセル単位で
        // 一括除去する (一部だけ残すとダングリング参照とリークになる)。
        if !unload_cells.is_empty() {
            // RTT バインドは生のメッシュインデックスを持つため、除去前に解除する
            if !self.active_rtt_bindings.is_empty() {
                self.unbind_ui();
            }
            for cell_id in &unload_cells {
                let cell_id = *cell_id;
                // アクターの AI 登録解除とスクリプト停止 (シーン除去前に FormID を拾う)。
                // スクリプトは停止のみで、インスタンス状態は再ロード時に復帰する。
                let actor_ids: Vec<u32> = self
                    .scene
                    .actors
                    .iter()
                    .filter(|a| a.cell_id == Some(cell_id))
                    .map(|a| a.form_id)
                    .collect();
                for fid in actor_ids {
                    self.game.ai.actors.remove(&FormId(fid));
                    self.game.dispatcher.suspend_script(FormId(fid));
                }
                for obj in self
                    .game
                    .interactables
                    .iter()
                    .filter(|o| o.cell_id == Some(cell_id))
                {
                    self.game.dispatcher.suspend_script(FormId(obj.form_id));
                }
                if let Some(focused) = &self.game.focused_interactable {
                    if focused.cell_id == Some(cell_id) {
                        self.game.focused_interactable = None;
                    }
                }
                let removed_actors: Vec<usize> = self
                    .scene
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.cell_id == Some(cell_id))
                    .map(|(i, _)| i)
                    .collect();
                let removed = self.scene.unload_cell(cell_id);
                self.game.player.physics_world.unload_cell_physics(cell_id);
                // プレイヤーアクターの保持インデックスも同じ圧縮に追随させる
                if let Some(player) = &mut self.game.player.player_actor {
                    player.remap_after_unload(&removed, &removed_actors);
                }
                self.game.interactables.retain(|o| o.cell_id != Some(cell_id));
                self.placed_lights.retain(|l| l.cell_id != Some(cell_id));
                if let Some(keys) = self.game.markers_by_cell.remove(&cell_id) {
                    for key in keys {
                        self.game.markers.remove(&key);
                    }
                }
                // そのセルのバインディングは台帳で確実に除去する
                // (メッシュを持たないバインディングは再マップ判定だけでは落ちない)
                if let Some(ids) = self.game.refrs_by_cell.remove(&cell_id) {
                    let id_set: std::collections::HashSet<u32> =
                        ids.iter().copied().collect();
                    self.game.refr_bindings.retain(|fid, _| !id_set.contains(fid));
                }
                // 残存セルのバインディング／アニメーターのメッシュ参照を再マップし、
                // アンロードセルに属していたものは破棄する。
                if !removed.is_empty() {
                    self.game.refr_bindings
                        .retain(|_, b| remap_binding_indices(b, &removed));
                    self.game.animators
                        .retain(|_, a| remap_animator_indices(a, &removed));
                }
            }
        }

        // ロードの実行: 原典 (ExteriorCellLoaderTask / 出荷 INI の
        // [BackgroundLoad] bBackgroundCellLoads=1) と同様、屋外セルの準備は
        // ワーカースレッドへ委譲し、フレームを止めない (Phase 12-H)。
        // ローダーが無い状態では従来どおり同期ロードする。
        if self.game.streamer.is_some() && self.game.stream_loader.is_none() {
            self.game.stream_loader = Some(fo3_engine::stream_loader::StreamLoader::spawn(
                self.device.clone(),
                self.queue.clone(),
                self.context.clone(),
                self.game.data_dir.clone(),
                self.game.master_context.clone(),
            ));
        }
        if self.game.stream_loader.is_some() {
            let world_edid = self.game.streamer.as_ref().map(|s| s.world_edid.clone());
            if let (Some(loader), Some(world_edid)) = (&mut self.game.stream_loader, world_edid) {
                for grid in &load_grids {
                    loader.request(&world_edid, *grid);
                }
            }
        } else {
            for grid in load_grids {
                let world_edid = match &self.game.streamer {
                    Some(s) => s.world_edid.clone(),
                    None => break,
                };
                // 差分ロードは既ロードセル分も共有物理ワールドへ再登録する。
                // ロード前のレジストリ長を控え、マージ時に追加分だけを巻き戻す。
                let registry_before = self.game.player.physics_world.cell_registry_lengths();
                let loaded = fo3_engine::loader::load_scene(
                    &self.device,
                    &self.queue,
                    &self.context,
                    &self.game.data_dir,
                    &fo3_engine::types::ViewerTarget::WorldGrids(world_edid, vec![grid]),
                    &mut self.game.vfs,
                    &self.game.master_context,
                    &mut self.nif_cache,
                    &mut self.texture_cache,
                    Some(&mut self.game.player.physics_world),
                );
                self.merge_streamed_grid(grid, loaded, &registry_before);
            }
        }

        // バックグラウンドロードの完了取り込み (非ブロッキング)。現在の
        // ワールドと一致し、今も対象範囲内にあるグリッドだけをマージする。
        // 範囲外になったグリッドの結果は破棄され、再入場時に再要求される。
        if self.game.stream_loader.is_some() {
            let done = self.game.stream_loader.as_mut().unwrap().poll();
            for item in done {
                let still_wanted = match &self.game.streamer {
                    Some(s) => s.world_edid == item.world_edid && s.wants_grid(item.grid),
                    None => false,
                };
                if still_wanted {
                    let registry_before =
                        self.game.player.physics_world.cell_registry_lengths();
                    self.merge_streamed_grid(item.grid, item.result, &registry_before);
                }
            }
        }

        // AI Package Evaluator を更新
        let mut actor_positions = std::collections::HashMap::new();
        for actor in &self.scene.actors {
            actor_positions.insert(FormId(actor.form_id), actor.world_transform.translation);
        }
        self.game.ai.update(
            &mut self.game.vm,
            &self.game.master_context,
            &self.game.nav_graph,
            &actor_positions,
        );

        // アクティブパッケージの Idle をアクターへ適用する
        // (パッケージ評価だけではアニメーションが割り当てられず、
        //  NPC がバインドポーズのままになるため)
        fo3_engine::action::apply_active_package_idles(&mut self.game, &mut self.scene);

        // 0.3 サウンドエンジンを更新 (音声 DIAL/INFO/SOUN 再生)
        self.game.vm.chargen_menu_active = self.game.chargen_menu.is_active();
        self.game.sound_engine.update(
            dt,
            &mut self.game.vm,
            &self.game.master_context,
            &mut self.game.vfs,
            &mut self.audio_output,
        );

        // 0.3b ラジオ放送 (Phase 11b: DIAL type 7) → 音楽 (MUSC) の順で更新。
        // ラジオ再生中は原典同様 BGM を止めるため、音楽へは radio_playing を渡す。
        self.game.radio_manager.update(
            dt,
            &self.game.master_context,
            &mut self.game.sound_engine,
            &mut self.game.vm,
            &mut self.game.vfs,
            &mut self.audio_output,
        );
        let in_combat = self
            .game.vm
            .locals
            .iter()
            .any(|(k, v)| k.ends_with(".in_combat") && *v != 0.0);
        let music_input = fo3_engine::music::MusicInput {
            // 屋外ストリーミング中は現在セルレコードを保持しないため
            // 文脈デフォルト (Explore) に委ねる。内装では current_cell を使う。
            cell: if self.game.streamer.is_some() {
                None
            } else {
                self.game.current_cell.as_ref()
            },
            in_combat,
            radio_playing: self.game.radio_manager.is_playing(),
        };
        self.game.music_manager.update(
            dt,
            &music_input,
            &self.game.master_context,
            &mut self.audio_output,
            &mut self.game.vfs,
        );

        // 0.4 キャラクター作成イベント (GetPlayerName / ShowRaceMenu) のポーリング
        self.game.chargen_menu.poll_events(&mut self.game.vm);

        // 開閉アニメーションの進行および物理剛体・GPUメッシュの追従更新
        // 参照元: Gamebryo 2.6 `bhkRigidBody` (MO_SYS_KEYFRAMED) 追従
        for (_form_id, animator) in self.game.animators.iter_mut() {
            if animator.is_animating() {
                animator.update(dt);
                let part_transforms = animator.compute_part_transforms();
                for (mesh_indices, rigid_bodies, world_mat, pos, rot) in part_transforms {
                    // 1. 可動パーツの物理剛体の位置・回転を同期
                    for rb in rigid_bodies {
                        self.game
                            .player
                            .physics_world
                            .set_rigid_body_transform(*rb, pos, rot);
                    }
                    // 2. 可動パーツの GPU 描画メッシュのワールド行列を同期
                    let model_mat = world_mat.to_cols_array_2d();
                    for &mesh_idx in mesh_indices {
                        if let Some(mesh) = self.scene.meshes.get(mesh_idx) {
                            self.queue.write_buffer(
                                &mesh.model_uniform_buffer,
                                0,
                                bytemuck::cast_slice(&[model_mat]),
                            );
                        }
                    }
                }
            }
        }

        let uniform = self.camera.build_uniform();
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&[uniform]));

        let mut current_lighting = self.cell_lighting.clone();
        if !self.enable_fog {
            if let Some(ref mut cl) = current_lighting {
                cl.fog_far = 0.0;
            }
        }

        let mut lights = self.placed_lights.clone();
        // Phase 10c: NIF 内蔵ライトも合成する (セル単位で出し入れ済み)
        lights.extend(self.scene.nif_lights.iter().copied());
        if self.headlight {
            lights.push(PlacedPointLight {
                position: self.camera.eye_position(),
                radius: self.camera.distance * 2.0 + 2000.0,
                color: [1.0, 0.98, 0.95],
                falloff: 1.0,
                cell_id: None,
            });
        }

        let light_uniform = LightingUniform::from_cell_lighting_with_focus(
            current_lighting.as_ref(),
            &lights,
            self.camera.eye_position(),
            Some(self.camera.target),
        );
        self.queue.write_buffer(
            &self.lighting_buffer,
            0,
            bytemuck::cast_slice(&[light_uniform]),
        );
        // Phase 10c: シャドウマップ用に現在の指向性光方向を保持する
        self.dir_light_dir = glam::Vec3::new(
            light_uniform.dir_light_dir[0],
            light_uniform.dir_light_dir[1],
            light_uniform.dir_light_dir[2],
        );

        // プレイヤーアクター (三人称・一人称) の姿勢・位置・ロコモーション・GPUスキニング更新
        if let Some(ref mut player) = self.game.player.player_actor {
            let feet_pos = self.game.player.character_controller.feet_position();
            let cam_yaw = self.game.player.player_camera.yaw;
            let is_moving = self.input.key_forward
                || self.input.key_backward
                || self.input.key_left
                || self.input.key_right;
            let fwd = glam::Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0).normalize();
            let rgt = glam::Vec3::new(cam_yaw.sin(), -cam_yaw.cos(), 0.0).normalize();
            let mut m_dir = glam::Vec3::ZERO;
            if self.input.key_forward {
                m_dir += fwd;
            }
            if self.input.key_backward {
                m_dir -= fwd;
            }
            if self.input.key_right {
                m_dir += rgt;
            }
            if self.input.key_left {
                m_dir -= rgt;
            }
            let move_opt = if is_moving {
                Some(m_dir.normalize())
            } else {
                None
            };

            let cam_pitch = self.game.player.player_camera.pitch;
            let cam_eye = self.game.player.player_camera.current_eye;
            player.update(
                dt,
                feet_pos,
                cam_yaw,
                cam_pitch,
                cam_eye,
                is_moving,
                move_opt,
                &self.device,
                &self.queue,
                &mut self.scene.actors,
                &mut self.scene.meshes,
            );
        }

        // 単体 Anim / Actor モード時のスキニング・アニメーション更新
        self.game
            .anim
            .update(dt, &self.device, &self.queue, &mut self.scene);

        // 全 NPC アクターのアニメーション・ボーン姿勢・メッシュ更新と NavPath に沿った移動。
        // このループが全アクターの唯一の更新箇所である。前段で同じ actor.update を
        // 呼ぶと CPU スキニングと GPU バッファ書き込みを一フレームに二重実行する。
        let walk_speed = 60.0; // 簡易的な歩行速度 (units/sec)

        for actor in &mut self.scene.actors {
            if let Some(ai_state) = self.game.ai.actors.get_mut(&FormId(actor.form_id)) {
                if let Some(path) = &ai_state.current_path {
                    if ai_state.path_target_index < path.points.len() {
                        let target_pos = path.points[ai_state.path_target_index];
                        let current_pos = actor.world_transform.translation;
                        let dir = target_pos - current_pos;
                        let dist = dir.length();

                        if dist < 10.0 {
                            ai_state.path_target_index += 1;
                        } else {
                            let move_dist = (walk_speed * dt).min(dist);
                            let move_dir = dir / dist;
                            actor.world_transform.translation += move_dir * move_dist;
                            // Yaw (Z軸回転) を進行方向に向ける
                            // The original heading for travel direction d is
                            // theta = atan2(d.x, d.y), facing (sin, cos). A
                            // +Y-forward model under rotation_z(a) faces
                            // (-sin a, cos a), so a = atan2(d.y, d.x) - PI/2.
                            let yaw = move_dir.y.atan2(move_dir.x)
                                - std::f32::consts::FRAC_PI_2;
                            actor.world_transform.rotation = glam::Mat3::from_rotation_z(yaw);
                        }
                    } else {
                        ai_state.current_path = None;
                    }
                }
            }

            actor.update(dt, &self.device, &self.queue, &mut self.scene.meshes);
            // KF アニメーション完了時、OnAnimationEnd を 1 回だけ発行する
            // 参照元: `references/openmw/apps/openmw/mwlua/engineevents.hpp:63` (OnAnimationEnded)
            if let Some(ref mut player) = actor.anim_player {
                if player.is_finished() && !player.end_dispatched {
                    player.end_dispatched = true;
                    self.game.dispatcher
                        .push_event(fo3_script::GameEvent::OnAnimationEnd {
                            actor: fo3_esm::types::FormId(actor.form_id),
                        });
                }
            }
        }

        // キャラクター作成・拘束中の固定視点カメラ (SetInCharGen 1 かつ Looking 無効時)
        // 固定するのは視点回転 (Looking) が無効な間だけ。CG01 のように
        // Looking のみ有効化された区間では視点移動が可能でなければならない
        // (実スクリプト: `EnablePlayerControls 0 0 0 0 1 ; enable looking`)。
        // 全体可否 (player_controls_enabled) で判定すると Looking 単独有効の
        // 区間でも毎フレーム固定値へ上書きされてしまうため、カテゴリ別
        // フラグ player_controls.looking を参照する。
        if self.game.vm.in_chargen && !self.game.vm.player_controls.looking {
            let feet = self.game.player.character_controller.feet_position();
            let eye = feet + glam::Vec3::new(0.0, 0.0, 22.0);
            self.game.player.player_camera.current_eye = eye;
            self.game.player.player_camera.yaw = -2.15;
            self.game.player.player_camera.pitch = 0.52;
            self.camera.override_eye = Some(eye);
            self.camera.yaw = -2.15;
            self.camera.pitch = 0.52;
        }

        // 毎フレームごとのスクリプト評価 (GameMode 駆動)
        self.game.vm.delta_time = dt;

        let events: Vec<_> = self.game.vm.pending_events.drain(..).collect();
        for ev in events {
            self.game.dispatcher.push_event(ev);
        }
        let var_updates: Vec<_> = self.game.vm.pending_var_updates.drain(..).collect();
        for (form_id, var_name, value) in var_updates {
            if let Some(instance) = self.game.dispatcher.get_instance_mut(form_id) {
                instance.local_vars.insert(var_name.clone(), value as f64);
            }
        }

        self.game.dispatcher.push_event(fo3_script::GameEvent::GameMode);
        let _ = self.game.dispatcher.process_queue(&mut self.game.vm);

        // 画面エフェクト (Image Space Modifier) — Phase 10c でレコード駆動化。
        // 旧実装は EDID 名の部分文字列 ("birth"/"white"/"black" 等) で
        // フェード色を決める偽物だった。現在は VM の active_imods (EDID) を
        // IMAD レコードへ解決し、ImageSpaceState のスタックで持続時間を
        // 評価する。フェード/ティント/ブラーの適用はポストチェーン
        // (render.rs の composite) が行う。
        {
            let active_names: Vec<String> = self.game.vm.active_imods.clone();
            self.image_space.active.retain(|a| {
                active_names
                    .iter()
                    .any(|n| a.record.edid.eq_ignore_ascii_case(n))
            });
            for name in &active_names {
                let already = self
                    .image_space
                    .active
                    .iter()
                    .any(|a| a.record.edid.eq_ignore_ascii_case(name));
                if !already {
                    if let Some(rec) = self
                        .game.master_context
                        .imad_edid_map
                        .get(&name.to_ascii_uppercase())
                        .and_then(|fid| self.game.master_context.imad_map.get(fid))
                    {
                        self.image_space.push_imad(rec.clone());
                    }
                }
            }
            self.image_space.update(dt);
            // 旧フェード矩形は NewGame イントロの初期暗転専用として減衰のみ残す
            if self.game.screen_fade_alpha > 0.0 {
                self.game.screen_fade_alpha = (self.game.screen_fade_alpha - dt * 1.0).max(0.0);
            }
        }

        // クエスト通知の出力
        for notif in self.game.vm.quest_manager.notifications.drain(..) {
            println!("[HUD通知] {}", notif);
        }

        // プレイヤー正面の視線レイキャスト & オブジェクト検知
        // 参照元: Gamebryo 2.6 NiPick, FO3 実機インタラクト判定 (GMST fActivatePickLength = 180.0)
        let eye = self.camera.eye_position();
        let forward = self.camera.forward_vector();
        let prev_focus = self.game.focused_interactable.as_ref().map(|o| o.form_id);

        // 1. 画面中央（クロスヘア）からの物理レイキャストによる精密判定
        let ray_hit = self.game.player.physics_world.cast_ray_interaction(
            eye,
            forward,
            F_ACTIVATE_PICK_LENGTH,
        );
        let mut new_focus = find_focused_by_raycast(ray_hit, &self.game.interactables).cloned();

        // 2. コライダーを持たない一部アイテム/NPCに対する幾何フォールバック (手前に遮蔽壁がない場合のみ)
        if new_focus.is_none() && ray_hit.is_none() {
            new_focus = find_focused_interactable(
                eye,
                forward,
                &self.game.interactables,
                F_ACTIVATE_PICK_LENGTH,
            )
            .cloned();
        }

        if let Some(ref focused) = new_focus {
            if prev_focus != Some(focused.form_id) {
                println!("[インタラクト検知] {}", focused.prompt_text());
            }
        }
        self.game.focused_interactable = new_focus;
    }
}
