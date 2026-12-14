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

use fo3_engine::renderer_backend::RendererBackend;
use fo3_render::RenderContext;
use winit::dpi::PhysicalSize;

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
            &self.queue,
            player_pos,
        );
        self.apply_interact_request(request);
    }

    /// 中核のフォーカス作動から戻った遷移要求を適用する。
    /// 適用方法は移送前の直接操作と同一に保つ: 会話はモードへの
    /// 直接代入、それ以外は `set_play_mode` (RTT バインド連動)。
    fn apply_interact_request(&mut self, request: fo3_engine::action::InteractRequest) {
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
            InteractRequest::OpenLockpick(state) => {
                self.set_play_mode(PlayMode::Lockpick(state), None);
            }
            InteractRequest::OpenHacking { state, form_id } => {
                self.set_play_mode(PlayMode::Hacking(state), Some(form_id));
            }
        }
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
    /// からはセッション経過だけを渡す (プレイヤー名・現在セルは
    /// 中核側の保持物が正本)。
    pub fn quick_save(&mut self) {
        let elapsed = self.start_time.elapsed();
        self.game.quick_save(elapsed);
    }

    /// クイックロード (`F9` キー取得は殻側): 状態の復元と配置の
    /// 適用は中核 (`GameState::quick_load`) が担う。
    pub fn quick_load(&mut self) {
        self.game.quick_load();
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
