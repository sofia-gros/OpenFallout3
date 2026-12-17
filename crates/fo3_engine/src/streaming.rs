//! ワールドストリーミングのマージ／アンロード手順 (Phase 3 Step 8 S8-8
//! で旧ビューアーの `app/update.rs` から移送)。
//!
//! 差分ロード結果の取り込み ([`GameState::merge_streamed_grid`]) と、
//! セル単位の一括除去 ([`GameState::unload_streamed_cells`]) は、シーン
//! (提示側所有) と中核の登録簿 (AI・スクリプト・バインディング・
//! マーカー・物理) を一体で操作する手順であり、フレーム更新
//! ([`crate::GameState::update`]) とヘッドレス検証の双方から実物を
//! 呼べるよう中核のメソッドとして置く。
//!
//! 参照元: Gamebryo 2.6 セルロード／アンロード、原典
//! `ExteriorCellLoaderTask` 相当の差分ロード

use std::collections::HashMap;

use fo3_esm::FormId;
use fo3_render::{ImageSpaceState, PlacedPointLight};

use crate::interactive_anim::{InteractiveAnimator, RefrBinding};
use crate::loader::LoadedSceneResult;
use crate::renderer_backend::RendererBackend;
use crate::GameState;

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

impl GameState {
    /// 1 グリッド分のロード結果を既存シーンへマージする。従来の同期ロードと
    /// バックグラウンドロード (Phase 12-H) の共通処理。物理が未構築の結果は、
    /// ここで実ワールドへ構築してから取り込む。
    ///
    /// `registry_before` はこのグリッドのロードが始まる前に控えたセル別
    /// 物理レジストリ長。共有セルの二重登録分はこの長さまで巻き戻す
    /// (元からあった当たり判定まで消す `unload_cell_physics` は使わない)。
    pub fn merge_streamed_grid(
        &mut self,
        scene: &mut dyn RendererBackend,
        grid: (i32, i32),
        mut loaded: LoadedSceneResult,
        registry_before: &HashMap<u32, (usize, usize)>,
        placed_lights: &mut Vec<PlacedPointLight>,
        image_space: &mut ImageSpaceState,
    ) {
        if loaded.physics_input.is_some() {
            crate::loader::finish_cell_physics(&mut loaded, Some(self.player.physics_mut()));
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
        let newly: Vec<u32> = match &mut self.streamer {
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
            self.player.physics_mut().rollback_cell_objects(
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

        // スクリプト登録 (S19-5): ローダーが記録した全配置分の台帳へ
        // 初期ロードと同じ登録規則を適用する。初期無効の配置は描画・
        // インタラクト対象に現れないため、下のアクター / interactables /
        // SCRI 経路だけでは Enable 後もスクリプトが走らなかった。
        let script_registrations: Vec<crate::loader::ScriptRegistration> = loaded
            .script_registrations
            .iter()
            .filter(|r| newly_set.contains(&r.cell_id))
            .cloned()
            .collect();
        self.apply_script_registrations(&script_registrations);

        // マップマーカー登録 (S-TP-1): スクリプト登録と同じ新規セル
        // 絞り込みで、XMRK 配置の静的情報を VM へ登録する。
        // update.rs の同期・非同期どちらの取り込みも本メソッドを
        // 通るため、接続点はここ 1 点で足りる。
        let map_marker_builds: Vec<crate::map_markers::MapMarkerBuild> = loaded
            .map_markers
            .iter()
            .filter(|b| newly_set.contains(&b.cell_id))
            .cloned()
            .collect();
        self.apply_map_marker_builds(&map_marker_builds);

        // 新規アクターの AI 登録とスクリプト接続 (初期ロードと同等の処理)
        for actor in &loaded.scene.actors {
            self.ai.register_actor(
                FormId(actor.form_id),
                FormId(actor.base_id),
                &self.master_context,
            );
            let obj_id = FormId(actor.form_id);
            let base_id = FormId(actor.base_id);
            self.vm.refr_base_map.insert(obj_id, base_id);
            if let Some(npc) = self.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
        for obj in &loaded.interactables {
            let obj_id = FormId(obj.form_id);
            let base_id = FormId(obj.base_id);
            self.vm.refr_base_map.insert(obj_id, base_id);
            if let Some(base_info) = self.master_context.model_map.get(&base_id) {
                if let Some(script_id) = base_info.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            } else if let Some(npc) = self.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.dispatcher.attach_script(obj_id, script_id);
                    self.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
        for (_, refr_form, script_form) in &loaded.script_attachments {
            self.dispatcher
                .attach_script(FormId(*refr_form), FormId(*script_form));
            self.vm
                .attached_scripts
                .insert(FormId(*refr_form), FormId(*script_form));
        }

        // バインディングのメッシュインデックスをマージ先末尾へオフセットしてから連結
        let mesh_offset = scene.meshes().len();
        if mesh_offset != 0 {
            for binding in loaded.refr_bindings.values_mut() {
                offset_binding_indices(binding, mesh_offset);
            }
        }
        self.refr_bindings.extend(loaded.refr_bindings);
        for (cell_id, keys) in loaded.markers_by_cell {
            self.markers_by_cell
                .entry(cell_id)
                .or_default()
                .extend(keys);
        }
        for (cell_id, ids) in loaded.refrs_by_cell {
            self.refrs_by_cell.entry(cell_id).or_default().extend(ids);
        }
        // 配置の静的位置を AI の目標解決表へ取り込む (パッケージの
        // 移動目標はマーカー等の配置参照が普通であり、シーンアクター
        // の位置だけでは引けない)。
        self.ai.absorb_refr_positions(&loaded.refr_positions);
        // 配置詳細 (向き・ベース) も同じ点で取り込む (家具着席
        // S-NPC-4 の椅子解決用)。
        self.ai.absorb_refr_details(&loaded.refr_placements);
        self.markers.extend(loaded.markers);
        // 内装セルのストリーミングロードなら現在セルを更新する
        // (屋外グリッドロードでは主セルがプレイヤー位置と一致しない)
        if let Some(pc) = &loaded.primary_cell {
            if pc.is_interior() {
                self.current_cell = loaded.primary_cell.clone();
            }
        }
        scene.append(loaded.scene);
        if let Some(fid) = loaded.image_space {
            if let Some(imgs) = self.master_context.imgs_map.get(&fid) {
                image_space.base = Some(imgs.clone());
            }
        }
        placed_lights.extend(loaded.placed_lights);
        self.interactables.extend(loaded.interactables);
    }

    /// セル単位の一括除去: シーン・物理・インタラクト対象・配置光源・
    /// マーカー・バインディング・アニメーター・AI 登録・スクリプト実行を
    /// まとめて除去する (一部だけ残すとダングリング参照とリークになる)。
    ///
    /// RTT バインドは生のメッシュインデックスを持つため、提示側の
    /// `unbind_ui` コールバックで除去前に解除する。
    pub fn unload_streamed_cells(
        &mut self,
        scene: &mut dyn RendererBackend,
        cells: &[u32],
        placed_lights: &mut Vec<PlacedPointLight>,
        unbind_ui: &mut (dyn FnMut(&mut dyn RendererBackend) + '_),
    ) {
        if cells.is_empty() {
            return;
        }
        unbind_ui(scene);
        for &cell_id in cells {
            // アクターの AI 登録解除とスクリプト停止 (シーン除去前に FormID を拾う)。
            // スクリプトは停止のみで、インスタンス状態は再ロード時に復帰する。
            let actor_ids: Vec<u32> = scene
                .actors()
                .iter()
                .filter(|a| a.cell_id == Some(cell_id))
                .map(|a| a.form_id)
                .collect();
            for fid in actor_ids {
                self.ai.actors.remove(&FormId(fid));
                self.dispatcher.suspend_script(FormId(fid));
            }
            for obj in self
                .interactables
                .iter()
                .filter(|o| o.cell_id == Some(cell_id))
            {
                self.dispatcher.suspend_script(FormId(obj.form_id));
            }
            if let Some(focused) = &self.focused_interactable {
                if focused.cell_id == Some(cell_id) {
                    self.focused_interactable = None;
                }
            }
            let removed_actors: Vec<usize> = scene
                .actors()
                .iter()
                .enumerate()
                .filter(|(_, a)| a.cell_id == Some(cell_id))
                .map(|(i, _)| i)
                .collect();
            let removed = scene.unload_cell(cell_id);
            self.player.physics_mut().unload_cell_physics(cell_id);
            // プレイヤーアクターの保持インデックスも同じ圧縮に追随させる
            if let Some(player) = &mut self.player.player_actor {
                player.remap_after_unload(&removed, &removed_actors);
            }
            self.interactables.retain(|o| o.cell_id != Some(cell_id));
            placed_lights.retain(|l| l.cell_id != Some(cell_id));
            if let Some(keys) = self.markers_by_cell.remove(&cell_id) {
                for key in keys {
                    self.markers.remove(&key);
                }
            }
            // そのセルのバインディングは台帳で確実に除去する
            // (メッシュを持たないバインディングは再マップ判定だけでは落ちない)
            if let Some(ids) = self.refrs_by_cell.remove(&cell_id) {
                let id_set: std::collections::HashSet<u32> =
                    ids.iter().copied().collect();
                self.refr_bindings.retain(|fid, _| !id_set.contains(fid));
                // AI の目標解決表からもそのセルの配置位置を除去する
                for id in &ids {
                    self.ai.refr_positions.remove(&FormId(*id));
                    self.ai.refr_details.remove(&FormId(*id));
                }
            }
            // 残存セルのバインディング／アニメーターのメッシュ参照を再マップし、
            // アンロードセルに属していたものは破棄する。
            if !removed.is_empty() {
                self.refr_bindings
                    .retain(|_, b| remap_binding_indices(b, &removed));
                self.animators
                    .retain(|_, a| remap_animator_indices(a, &removed));
            }
        }
    }
}
