//! ゲームの状態管理・UIバインド (`GameSession`)。
//!
//! セルスクリプト登録とセーブ／ロードのランタイム適用は Step 8
//! S8-6 で `fo3_engine` へ移送した (`fo3_engine::script_setup` /
//! `fo3_engine::save_state`)。本ファイルに残るのは、セッション経過
//! だけを中核へ渡す薄いクイックセーブ／クイックロードのラッパと、
//! 中核から戻る遷移要求 (`InteractRequest`) の適用、提示側の操作で
//! ある。プレイヤー名と現在セルは S8-7 で中核側の保持物が正本に
//! なった。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp`

use fo3_engine::anim::AnimState;
use fo3_engine::loader::load_scene;
use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::types::GameTarget;
use fo3_render::RenderContext;
use winit::dpi::PhysicalSize;

use crate::types::update_window_title;
use crate::ui::PlayMode;
use super::GameSession;

/// RTT バインドを全て解除し、各メッシュの元のテクスチャバインドを復元する。
///
/// 中核のストリーミングアンロードからも `FrameSeams::unbind_ui`
/// コールバック経由で呼ばれる (バインドは生のメッシュインデックスを
/// 持つため、シーン除去前に解除する必要がある)。
pub fn unbind_ui_bindings(
    scene: &mut dyn RendererBackend,
    bindings: &mut Vec<(usize, wgpu::BindGroup)>,
) {
    for (mesh_idx, old_bind_group) in bindings.drain(..) {
        if let Some(mesh) = scene.meshes_mut().get_mut(mesh_idx) {
            mesh.texture_bind_group = old_bind_group;
            println!(
                "メッシュ (Index: {}) の元のテクスチャを復元しました",
                mesh_idx
            );
        }
    }
}

impl GameSession {
    /// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行。
    /// ドア (`XTEL`) の場合は遷移先セルを解決してロードしテレポートを行う。
    /// 作動本体は中核 (`fo3_engine::action::perform_interact`) が担い、
    /// 殻はプレイヤー視点位置を渡し、戻ってきた遷移要求を適用する。
    /// 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
    pub fn interact_or_teleport(&mut self) {
        let player_pos = self.camera.target;
        let request = fo3_engine::action::perform_interact(
            &mut self.game,
            &mut self.scene,
            Some(&self.queue),
            player_pos,
        );
        self.apply_interact_request(request);
    }

    /// 中核のフォーカス作動から戻った遷移要求を適用する。
    /// 適用方法は移送前の直接操作と同一に保つ: 会話はモードへの
    /// 直接代入、それ以外は `set_play_mode` (RTT バインド連動)。
    pub(crate) fn apply_interact_request(&mut self, request: fo3_engine::action::InteractRequest) {
        use fo3_engine::action::InteractRequest;
        match request {
            InteractRequest::None => {}
            InteractRequest::DoorTransition(tp) => {
                crate::action::handle_door_transition(self, &tp);
            }
            InteractRequest::OpenDialog(state) => {
                self.mode = PlayMode::Dialog(state);
            }
            InteractRequest::OpenTerminal { state, form_id } => {
                self.set_play_mode(PlayMode::Terminal(state), Some(form_id));
            }
            InteractRequest::OpenLockpick(mut state) => {
                // タイル空間セットアップ + ピック移動ドライブ供給
                // (VDD-1 解消)。タイル幅は LPM_DetectMeter の幅特性
                // で、出荷 XML の評価ではウィンドウ幅に等しい。
                use fo3_ui::UiRng;
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0x2545F4914F6CDD1D)
                    | 1;
                let mut rng = fo3_ui::XorShiftRng::new(seed);
                let draw = rng.next_u32();
                state.setup_pick_drive(self.size.width as f32, draw);
                self.set_play_mode(PlayMode::Lockpick(state), None);
            }
            InteractRequest::OpenHacking { state, form_id } => {
                self.set_play_mode(PlayMode::Hacking(state), Some(form_id));
            }
            InteractRequest::OpenContainer(state) => {
                self.set_play_mode(PlayMode::Container(state), None);
            }
        }
    }

    /// クイックセーブ (`F5` キー取得は殻側): 状態の読み書きと
    /// ファイル出力は中核 (`GameState::quick_save`) が担う。殻側
    /// からはセッション経過だけを渡す (プレイヤー名・現在セルは
    /// 中核側の保持物が正本)。
    pub fn quick_save(&mut self) {
        let elapsed = self.start_time.elapsed();
        self.game.quick_save(elapsed);
    }

    /// クイックロード (`F9` キー取得は殻側): 状態の復元は中核
    /// (`GameState::quick_load`) が担う。復元配置の所属セルへ
    /// 世界を再構築する必要がある場合は中核が要求を返すので、
    /// [`Self::apply_load_rebuild`] で世界を置換してから配置を
    /// 適用する。再構築が不要な場合 (配置なし／対象を解決でき
    /// ない場合) は中核側で位置の適用まで完了している。
    pub fn quick_load(&mut self) {
        if let Some(request) = self.game.quick_load() {
            self.apply_load_rebuild(request);
        }
    }

    /// ロード時の世界再構築: 保存セルのシーンを構築して現在世界と
    /// 置換し、保存位置へプレイヤーを配置する。
    ///
    /// 置換の面はドア遷移 (`crate::action::handle_door_transition`)
    /// と同一に保つ。相違点は配置だけ: 遷移先マーカーではなく保存
    /// 位置そのものを使い、回転は保存形式 (タイプ 1) に含まれない
    /// ため現在の姿勢角を維持する (原典のタイプ 1 読込
    /// `FUN_006d1490` が現在回転を移動関数へ渡すのと同じ)。
    fn apply_load_rebuild(&mut self, request: fo3_engine::save_state::LoadRebuildRequest) {
        // 再構築の前にロード画面を 1 フレーム提示し、同期処理の
        // 間そのフレームが残るようにする (LoadingMenu)。
        self.render_loading_frame(None);
        let target = request.target;
        println!("  - [QuickLoad] 保存セルへ世界を再構築中: {:?}...", target);

        // 離脱側の後始末 (ドア遷移と同一の面、S19-6): 置換前に現
        // セルのスクリプトを停止し、シーンアクターの AI 登録を
        // 解除する。旧シーンアクターの ID は置換前に拾う。
        let old_scene_actor_ids: Vec<u32> =
            self.scene.actors.iter().map(|a| a.form_id).collect();
        self.game.suspend_departed_cell_scripts(&old_scene_actor_ids);
        let loaded = load_scene(
            &self.device,
            &self.queue,
            &self.context,
            &self.game.data_dir,
            &target,
            &mut self.game.vfs,
            &self.game.master_context,
            &mut self.nif_cache,
            &mut self.texture_cache,
            None,
        );

        // シーンおよびワールド状態の置換 (ドア遷移と同一の面)
        self.scene = loaded.scene;
        self.cell_lighting = loaded.cell_lighting;
        self.game.current_cell = loaded.primary_cell;
        self.placed_lights = loaded.placed_lights;
        self.clear_color = loaded.clear_color;
        self.game.interactables = loaded.interactables;
        self.game.refr_bindings = loaded.refr_bindings;
        self.game.animators.clear();
        self.game.focused_interactable = None;
        // マーカーは前セルのものが残らないよう丸ごと置換する
        self.game.markers = loaded.markers;
        self.game.markers_by_cell = loaded.markers_by_cell;
        self.game.refrs_by_cell = loaded.refrs_by_cell;
        // 実体化の保持・非実体化状態もドア遷移と同じ面で置換する
        self.materialization.replace_builds(&loaded.disabled_builds);
        // AI の目標解決表 (配置の静的位置) も同じ面で置換する
        self.game.ai.replace_refr_positions(&loaded.refr_positions);
        self.game.ai.replace_refr_details(&loaded.refr_placements);
        self.game.anim = AnimState::new(&target, &mut self.game.vfs);
        // イメージスペースは新しい主セルのものへ差し替える (初期化時と同じ)
        self.image_space.base = loaded
            .image_space
            .and_then(|fid| self.game.master_context.imgs_map.get(&fid).cloned());

        // プレイヤー配置: 保存位置が足元。コントローラ位置は
        // カプセル中心 (足元 + feet_offset) へ寄せる
        // (`GameState::apply_player_placement` と同じ面)。
        let feet = glam::Vec3::from_array(request.placement.position);
        let center = feet
            + glam::Vec3::new(0.0, 0.0, self.game.player.character_controller.feet_offset());
        self.game.player.character_controller.position = center;
        self.game.player.initial_spawn_point = center;
        self.game.player.player_camera.current_eye = feet + glam::Vec3::new(0.0, 0.0, 60.0);
        // 回転は保存されないため現在の姿勢角を維持し、提示側カメラへも同期する
        let yaw = self.game.player.player_camera.yaw;
        self.camera.yaw = yaw;
        self.camera.pitch = self.game.player.player_camera.pitch;

        // シーンを丸ごと置換したため、旧シーンの生インデックスを持つ
        // プレイヤーアクターは無効 (別アクターを指す) になる。
        // 新シーンへ組み立て直す (ドア遷移と同じ)。年齢・人種・
        // スケールの引き継ぎもドア遷移と同じ (S19-7)。
        let old_actor = self.game.player.player_actor.take();
        let rebuilt = match old_actor
            .as_ref()
            .filter(|a| !a.model_part_paths.is_empty())
        {
            Some(old) => fo3_engine::player_build::build_player_actor_with_form_parts(
                &self.device,
                &self.queue,
                &self.context,
                &mut self.game.vfs,
                &mut self.nif_cache,
                &mut self.texture_cache,
                &mut self.scene,
                feet,
                yaw,
                &old.model_part_paths,
                &old.model_first_person_part_paths,
            ),
            None => fo3_engine::player_build::build_player_actor(
                &self.device,
                &self.queue,
                &self.context,
                &mut self.game.vfs,
                &mut self.nif_cache,
                &mut self.texture_cache,
                &mut self.scene,
                feet,
                yaw,
            ),
        };
        match rebuilt {
            Some(mut p) => {
                if let Some(old) = old_actor.as_ref() {
                    p.inherit_age_state_from(old);
                }
                p.set_view_mode(self.game.player.player_camera.mode, &mut self.scene.meshes);
                self.game.player.player_actor = Some(p);
            }
            None => {
                self.game.player.player_actor = None;
            }
        }

        // 物理ワールドの置換
        self.game.player.physics_world = loaded.physics_world;

        // バックグラウンドロードの保留状態は再構築前の世界のもの
        // なので破棄する (ドア遷移と同じ)。
        if let Some(loader) = &mut self.game.stream_loader {
            loader.reset();
        }

        // ストリーマー状態の再構築 (ドア遷移と同じ): ワールドへ
        // 出た場合はロード済みセルを登録し直し、インテリアへ
        // 入った場合は無効化する (室内ではグリッド判定を行わない)。
        match &target {
            GameTarget::World(world_edid, _) => {
                let mut streamer = fo3_engine::streamer::WorldStreamer::new(
                    world_edid.clone(),
                    fo3_engine::streamer::EXTERIOR_LOAD_RADIUS,
                );
                for (grid, cells) in &loaded.cells_by_grid {
                    streamer.register_grid_cells(*grid, cells);
                }
                self.game.streamer = Some(streamer);
            }
            _ => {
                self.game.streamer = None;
            }
        }

        // 再構築先セルのスクリプト登録 (ドア遷移と同一の面、S19-6)。
        // 登録対象セルの決め方は初期ロードと同一。
        let dest_cell_edid = match &target {
            GameTarget::NewGame { .. } => "Vault101d",
            GameTarget::Cell(edid) => edid.as_str(),
            _ => "",
        };
        self.game
            .setup_scripts_for_cell(dest_cell_edid, &self.scene.actors);
        self.game.register_interactable_actors_ai();

        // ロード前に開いていた一時 UI / 会話 / Pip-Boy / VATS 状態を解除し、
        // 探索操作へ確実に復帰させる (セーブデータから VATS シーンへロードした際の操作不能防止)。
        self.pipboy.open = false;
        self.vats.reset();
        self.set_play_mode(PlayMode::Exploring, None);
        self.game.vm.player_controls_enabled = true;

        println!("  - [QuickLoad] 世界の再構築が完了しました");
        update_window_title(&self.window, &target);
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.depth_view =
                RenderContext::create_depth_texture(&self.device, new_size.width, new_size.height);
            self.camera.aspect = new_size.width as f32 / new_size.height as f32;
        }
    }

    pub fn bind_ui_to_refr(&mut self, form_id: u32) {
        self.unbind_ui();
        if let Some(binding) = self.game.refr_bindings.get(&form_id) {
            for &mesh_idx in &binding.static_mesh_indices {
                if let Some(mesh) = self.scene.meshes.get_mut(mesh_idx) {
                    let name = mesh.name.to_lowercase();
                    if name.contains("screen")
                        || name.contains("projector")
                        || name.contains("terminal")
                        || name.contains("monitor")
                    {
                        println!(
                            "RTT をメッシュ {} (Index: {}) にバインドします",
                            mesh.name, mesh_idx
                        );

                        let rtt_bind_group =
                            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                                label: Some("RTT Texture Bind Group"),
                                layout: &self.context.texture_bind_group_layout,
                                entries: &[
                                    wgpu::BindGroupEntry {
                                        binding: 0,
                                        resource: wgpu::BindingResource::TextureView(
                                            &self.ui_rtt.view,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 1,
                                        resource: wgpu::BindingResource::Sampler(
                                            &self.ui_rtt.sampler,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 2,
                                        resource: wgpu::BindingResource::TextureView(
                                            &self.ui_rtt.view,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 3,
                                        resource: wgpu::BindingResource::Sampler(
                                            &self.ui_rtt.sampler,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 4,
                                        resource: wgpu::BindingResource::TextureView(
                                            &self.ui_rtt.view,
                                        ),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 5,
                                        resource: wgpu::BindingResource::Sampler(
                                            &self.ui_rtt.sampler,
                                        ),
                                    },
                                ],
                            });

                        let old_bind_group =
                            std::mem::replace(&mut mesh.texture_bind_group, rtt_bind_group);
                        self.active_rtt_bindings.push((mesh_idx, old_bind_group));
                    }
                }
            }
        }
    }

    pub fn unbind_ui(&mut self) {
        unbind_ui_bindings(&mut self.scene, &mut self.active_rtt_bindings);
    }

    pub fn set_play_mode(&mut self, mode: PlayMode, form_id: Option<u32>) {
        self.mode = mode;
        if self.mode.is_ui_active() {
            if let Some(fid) = form_id {
                self.bind_ui_to_refr(fid);
            }
        } else {
            self.unbind_ui();
        }
    }
}
