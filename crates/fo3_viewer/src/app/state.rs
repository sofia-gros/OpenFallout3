//! ビューアーの状態管理・UIバインド (`ViewerState`)。
//!
//! セルスクリプト登録とセーブ／ロードのランタイム適用は Step 8
//! S8-6 で `fo3_engine` へ移送した (`fo3_engine::script_setup` /
//! `fo3_engine::save_state`)。本ファイルに残るのは、殻側の保持物
//! (プレイヤー名・現在セル・セッション経過) を中核へ渡す薄い
//! クイックセーブ／クイックロードのラッパと、提示側の操作である。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp`

use fo3_render::RenderContext;
use winit::dpi::PhysicalSize;

use crate::ui::ViewerMode;
use super::ViewerState;

impl ViewerState {
    /// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行。
    /// ドア (`XTEL`) の場合は遷移先セルを解決してロードしテレポートを行う。
    /// 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
    pub fn interact_or_teleport(&mut self) {
        crate::action::perform_interact(self);
    }

    /// フォーカス中アクターに対する攻撃アクション (`Use` / 左クリック)。
    /// ダメージ解決は `fo3_combat` のモデル経由で行う。
    /// 攻撃本体は `fo3_engine::action` へ移送済み (S8-3)。物理ワールドは
    /// S8-4 で `game.player` へ編入されたため、借用分離は engine 側の
    /// `perform_player_attack` が担う。ここではカメラ視点 (eye/aim) と
    /// スニーク状態だけを殻側から供給する。
    pub fn player_attack(&mut self) {
        let eye = self.camera.eye_position();
        let aim = self.camera.forward_vector();
        let crouched = self.input.key_sneak;
        fo3_engine::action::perform_player_attack(&mut self.game, eye, aim, crouched);
    }

    /// クイックセーブ (`F5` キー取得は殻側): 状態の読み書きと
    /// ファイル出力は中核 (`GameState::quick_save`) が担う。殻側
    /// からはプレイヤー名・現在セル・セッション経過だけを渡す。
    pub fn quick_save(&mut self) {
        let player_name = self.chargen_menu.player_name.clone();
        let elapsed = self.start_time.elapsed();
        self.game
            .quick_save(&player_name, self.current_cell.as_ref(), elapsed);
    }

    /// クイックロード (`F9` キー取得は殻側): 状態の復元と配置の
    /// 適用は中核 (`GameState::quick_load`) が担う。殻側からは
    /// 現在セル (セル不一致の判定用) だけを渡す。
    pub fn quick_load(&mut self) {
        self.game.quick_load(self.current_cell.as_ref());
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
