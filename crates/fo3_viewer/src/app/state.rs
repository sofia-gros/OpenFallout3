//! ビューアーの状態管理・セルスクリプト登録・UIバインド (`ViewerState`)。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp`

use fo3_esm::FormId;
use fo3_render::RenderContext;
use std::path::Path;
use winit::dpi::PhysicalSize;

use crate::ui::ViewerMode;
use super::ViewerState;

impl ViewerState {
    /// セル内の配置オブジェクトにアタッチされたスクリプトを抽出し、イベントディスパッチャーへ登録する。
    /// `cell_edid`: 現在ロード中のセルの EditorID (例: "Vault101Infirmary", "MegatonSaloon")
    /// 参照元: `AGENTS.md Rule 1` — ハードコード禁止 / `knowledge/new_game_and_quest_engine_architecture.md`
    pub fn setup_scripts_for_cell(&mut self, cell_edid: &str) {
        // 0. クエスト EditorID -> FormID マップを VM へ登録
        for (edid, form_id) in &self.game.master_context.quest_edid_map {
            self.game.vm.edid_map.insert(edid.clone(), *form_id);
        }

        // メッセージ (MESG) と サウンド (SOUN) のマップを登録
        for (edid, form_id) in &self.game.master_context.mesg_edid_map {
            self.game.vm.edid_map.insert(edid.clone(), *form_id);
        }
        for (edid, form_id) in &self.game.master_context.soun_edid_map {
            self.game.vm.edid_map.insert(edid.clone(), *form_id);
        }

        // パッケージ (PACK) とアイドル (IDLE) の EDID も VM で解決できるようにする
        for (form_id, pack) in &self.game.master_context.pack_map {
            if let Some(edid) = &pack.editor_id {
                self.game.vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
            }
        }
        for (form_id, idle) in &self.game.master_context.idle_map {
            if let Some(edid) = &idle.editor_id {
                self.game.vm.edid_map.insert(edid.to_ascii_uppercase(), *form_id);
            }
        }
        // 0.1 セル内の配置参照 (REFR / ACHR) の EditorID およびスクリプトを登録
        // 参照元: `references/openmw/components/esm4/loadrefr.cpp` — REFR スクリプトアタッチ
        let esm_path = Path::new(&self.game.data_dir).join("Fallout3.esm");
        if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
            if let Ok(Some(cells)) = reader.find_cell_and_neighbors(cell_edid, 0) {
                for (_, refrs, _) in cells {
                    for refr in refrs {
                        if !refr.edid.is_empty() {
                            self.game.vm
                                .edid_map
                                .insert(refr.edid.to_ascii_uppercase(), refr.form_id);
                            self.game.vm
                                .edid_map
                                .insert(refr.edid.clone(), refr.form_id);
                        }
                        if let Some(scpt_id) = refr.script {
                            self.game.dispatcher.attach_script(refr.form_id, scpt_id);
                            self.game.vm.attached_scripts.insert(refr.form_id, scpt_id);
                        }
                    }
                }
            }
        }

        // 1. master_context に存在する全スクリプトを dispatcher および VM に登録
        for scpt in self.game.master_context.script_map.values() {
            self.game.dispatcher.register_script(scpt.clone());
            self.game.vm.scripts.insert(scpt.form_id, scpt.clone());
        }

        // 2. セル内の配置オブジェクト (interactables / actors) のスクリプトをアタッチ
        for obj in &self.game.interactables {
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

        // シーン内のアクターに対してもベーススクリプトをアタッチ
        for actor in &self.scene.actors {
            let obj_id = fo3_esm::FormId(actor.form_id);
            let base_id = fo3_esm::FormId(actor.base_id);
            self.game.vm.refr_base_map.insert(obj_id, base_id);

            if let Some(npc) = self.game.master_context.npc_map.get(&base_id) {
                if let Some(script_id) = npc.script {
                    self.game.dispatcher.attach_script(obj_id, script_id);
                    self.game.vm.attached_scripts.insert(obj_id, script_id);
                }
            }
        }
    }

    /// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行。
    /// ドア (`XTEL`) の場合は遷移先セルを解決してロードしテレポートを行う。
    /// 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
    pub fn interact_or_teleport(&mut self) {
        crate::action::perform_interact(self);
    }

    /// フォーカス中アクターに対する攻撃アクション (`Use` / 左クリック)。
    /// ダメージ解決は `fo3_combat` のモデル経由で行う。
    /// 攻撃本体は `fo3_engine::action` へ移送済みで、コントローラが持つ
    /// 物理ワールド・カメラ視点・スニーク状態を明示引数で渡す (S8-3)。
    pub fn player_attack(&mut self) {
        let eye = self.controller.camera.eye_position();
        let aim = self.controller.camera.forward_vector();
        let crouched = self.controller.key_sneak;
        fo3_engine::action::perform_attack(
            &mut self.game,
            &self.controller.physics_world,
            eye,
            aim,
            crouched,
        );
    }

    /// セーブヘッダ用のメタ情報をランタイム状態から組み立てる。
    /// プラグイン列は初期化時と同じ `LoadOrder::discover` の結果
    /// (ファイル名列) を使う。探索に失敗した場合は空列で続行する。
    fn save_meta(&self) -> fo3_save::SaveMeta {
        let plugins = fo3_esm::LoadOrder::discover(Path::new(&self.game.data_dir))
            .map(|order| {
                order
                    .plugins()
                    .iter()
                    .map(|p| p.file_name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let cell = self
            .current_cell
            .as_ref()
            .map(|c| (c.full_name.as_deref(), c.edid.as_str()));
        crate::save::build_meta(
            &self.chargen_menu.player_name,
            cell,
            self.start_time.elapsed(),
            plugins,
        )
    }

    /// クイックセーブ用のプレイヤー配置をランタイム状態から組み立てる。
    /// 各項目の出所: 位置はキャラクタコントローラの足元座標 (実在)、
    /// 親セルは現在セルの formID (実在)、グリッドは現在セルの XCLC
    /// (実在。屋内セルでは XCLC が無いため 0 で、原典でもグリッドは
    /// 屋外でのみ意味を持つ)。ワールドスペースの formID はランタイムの
    /// どこにも保持されていないため 0 (シーム: 屋内セルでは原典でも
    /// 0 になるが、屋外でも現在は追跡の接続が無く 0 固定)。
    fn player_placement(&self) -> crate::save::PlayerPlacement {
        let feet = self.controller.character_controller.feet_position();
        let (parent_cell, grid_x, grid_y) = match &self.current_cell {
            Some(cell) => {
                // XCLC は i32 (負のグリッド座標あり)。u32 へはビット
                // パターンを保ったまま移す。
                let (gx, gy) = cell.grid.unwrap_or((0, 0));
                (cell.form_id.0, gx as u32, gy as u32)
            }
            None => (0, 0, 0),
        };
        crate::save::PlayerPlacement {
            position: [feet.x, feet.y, feet.z],
            parent_cell,
            worldspace: 0,
            grid_x,
            grid_y,
        }
    }

    /// クイックセーブ (`F5`): 現在の `ScriptVm` 状態とプレイヤー配置を
    /// `.fos` へ書き出す。往復する面と未接続の面は `crate::save` の冒頭参照。
    pub fn quick_save(&mut self) {
        let bytes = crate::save::save_game_with_placement(
            &self.game.vm,
            self.save_meta(),
            Some(self.player_placement()),
        );
        let path = crate::save::quicksave_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, &bytes) {
            Ok(()) => println!(
                "[QuickSave] F5: {} バイトを {} へ保存しました",
                bytes.len(),
                path.display()
            ),
            Err(e) => eprintln!("[QuickSave] F5: 保存に失敗しました: {:?}", e),
        }
    }

    /// クイックロード (`F9`): クイックセーブファイルを読み、
    /// `ScriptVm` 状態を保存時点へ復元し、保存されたプレイヤー配置が
    /// あれば位置を適用する (適用範囲は [`Self::apply_player_placement`])。
    pub fn quick_load(&mut self) {
        let path = crate::save::quicksave_path();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("[QuickLoad] F9: {} を読めません: {:?}", path.display(), e);
                return;
            }
        };
        match crate::save::load_game_with_placement(&bytes, &mut self.game.vm) {
            Ok((meta, placement)) => {
                println!(
                    "[QuickLoad] F9: 復元しました (プレイヤー名: {}, 現在地: {}, プレイ時間: {})",
                    meta.player_name, meta.location_name, meta.play_time
                );
                if let Some(placement) = placement {
                    self.apply_player_placement(&placement);
                }
            }
            Err(e) => eprintln!("[QuickLoad] F9: 読込に失敗しました: {:?}", e),
        }
    }

    /// ロードしたプレイヤー配置をランタイムへ適用する。
    /// 適用は位置のみ (コントローラ位置・出現点・カメラ目位置・
    /// プレイヤーアクター位置で、`action::teleport` のプレイヤー配置と
    /// 同じ面)。配置に回転は含まれないため姿勢角は変更しない。
    /// シーム: セルの切り替えは行わない。保存時と現在セルが異なる
    /// 場合でもセルはロードし直さず、位置だけを現在セルへ適用する
    /// (セル遷移経路はドア (XTEL) 単位で組み立てられており、formID
    /// だけからの流用先が無いため)。
    fn apply_player_placement(&mut self, placement: &crate::save::PlayerPlacement) {
        let feet = glam::Vec3::from_array(placement.position);
        let center = feet
            + glam::Vec3::new(
                0.0,
                0.0,
                self.controller.character_controller.feet_offset(),
            );
        self.controller.character_controller.position = center;
        self.controller.initial_spawn_point = center;
        self.controller.player_camera.current_eye = feet + glam::Vec3::new(0.0, 0.0, 60.0);
        if let Some(ref mut player) = self.controller.player_actor {
            player.position = feet;
        }
        let current_cell_id = self.current_cell.as_ref().map(|c| c.form_id.0).unwrap_or(0);
        if placement.parent_cell != current_cell_id {
            println!(
                "[QuickLoad] 保存時のセル (0x{:08X}) と現在セル (0x{:08X}) が異なるため、セルは切り替えず位置のみ適用しました",
                placement.parent_cell, current_cell_id
            );
        }
        println!("[QuickLoad] プレイヤー位置を {:?} へ復元しました", placement.position);
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.depth_view =
                RenderContext::create_depth_texture(&self.device, new_size.width, new_size.height);
            self.controller.camera.aspect = new_size.width as f32 / new_size.height as f32;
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
        for (mesh_idx, old_bind_group) in self.active_rtt_bindings.drain(..) {
            if let Some(mesh) = self.scene.meshes.get_mut(mesh_idx) {
                mesh.texture_bind_group = old_bind_group;
                println!(
                    "メッシュ (Index: {}) の元のテクスチャを復元しました",
                    mesh_idx
                );
            }
        }
    }

    pub fn set_viewer_mode(&mut self, mode: ViewerMode, form_id: Option<u32>) {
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
