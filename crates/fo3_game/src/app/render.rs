//! ゲームのフレーム描画パイプライン (`GameSession::render`)。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & wgpu パス

use fo3_render::{LightingUniform, PlacedPointLight};

use crate::ui::PlayMode;
use super::GameSession;

impl GameSession {
    /// 3D シーン、コリジョン、HUD、全画面フェード、2D UI、字幕、メッセージボックスの描画を行う。
    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // V.A.T.S. カメラ (ポーズカメラ FUN_0077d670 のモード 4
        // 分岐): 有効な間は描画カメラの視点と注視を V.A.T.S.
        // カメラ状態で上書きする。view_matrix は override_eye +
        // yaw/pitch から前方を引くため、注視方向を yaw/pitch へ
        // 変換して供給する (forward = (cos p cos y, cos p sin y,
        // sin p) の逆写像)。
        if self.vats.camera.active {
            let eye = self.vats.camera.eye;
            let look_at = self.vats.camera.look_at;
            let dir = (look_at - eye).normalize_or_zero();
            if dir.length_squared() > 0.0 {
                self.camera.override_eye = Some(eye);
                self.camera.target = look_at;
                self.camera.yaw = dir.y.atan2(dir.x);
                self.camera.pitch = dir.z.clamp(-1.0, 1.0).asin();
            }
        }

        // カメラ／ライティング Uniform の書き込み (S8-8 で更新本体から
        // 描画側へ移した。消費するのは本メソッドのシャドウ／メインパス
        // のみで、フレーム内の値は更新後の提示状態から決まる)。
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

        // Phase 10c: パーティクル更新 + ビルボード/LOD フェード更新
        let frame_dt = self.last_frame.elapsed().as_secs_f32().min(0.1);
        self.last_frame = std::time::Instant::now();
        self.scene.update_particles(frame_dt);
        let eye_pos = self.camera.eye_position();
        self.scene.update_dynamic_uniforms(&self.queue, eye_pos);

        // Phase 10c: HDR ポストチェーンの遅延初期化 / リサイズ
        match &mut self.post_chain {
            None => {
                self.post_chain = Some(fo3_render::PostChain::new(
                    &self.device,
                    self.config.format,
                    self.size.width,
                    self.size.height,
                ));
            }
            Some(chain) => {
                chain.resize(&self.device, self.size.width, self.size.height);
            }
        }
        let main_view = match &self.post_chain {
            Some(chain) => &chain.hdr_view,
            None => &view,
        };

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // Phase 10c: 指向性光シャドウマップパス (メインパスの前に深度を記録)
        {
            let center = self.camera.target;
            self.scene.render_shadow(
                &mut encoder,
                &self.context,
                &self.queue,
                self.dir_light_dir,
                center,
                2800.0,
            );
        }

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: main_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            self.scene.render_with_camera_pos(
                &mut render_pass,
                &self.context,
                Some(self.camera.eye_position()),
            );

            if self.show_collision {
                self.scene.render_collision(&mut render_pass, &self.context);
            }

            // Phase 10c: パーティクル描画 (半透明の後段)
            {
                let vp = glam::Mat4::from_cols_array(
                    &self.camera.build_uniform().view_proj,
                );
                self.scene
                    .draw_particles(&mut render_pass, &self.queue, vp, eye_pos);
            }

            // クロスヘアは HUD メニュー (hud_main_menu.xml) のタイル提示
            // へ移行済み (2D UI パス側で描く)。表示可否の正典ルール
            // (hud::crosshair_visible) はそちらへ渡す。

            // 全画面フェードエフェクト (暗転・ホワイトアウト・視界開放)
            if self.game.screen_fade_alpha > 0.001 {
                self.hud.render_rect(
                    &mut render_pass,
                    &self.queue,
                    0.0,
                    0.0,
                    self.size.width as f32,
                    self.size.height as f32,
                    [
                        self.game.screen_fade_color[0],
                        self.game.screen_fade_color[1],
                        self.game.screen_fade_color[2],
                        self.game.screen_fade_alpha,
                    ],
                    self.size.width as f32,
                    self.size.height as f32,
                );
            }

            // Bink ムービー再生中: 動画フレームテクスチャをゲームウィンドウ全面に描画する。
            // 参照元: Gamebryo 2.6 BinkVideo — ゲームウィンドウ内描画仕様
            // 3D シーン描画の上に重ねて表示し、スクリーンフェードの下に位置する。
            if let Some(ref bg) = self.bink_video_bind_group {
                self.hud.render_video_frame(
                    &mut render_pass,
                    &self.queue,
                    bg,
                    self.size.width as f32,
                    self.size.height as f32,
                );
            }
        }

        // Phase 10c: イメージスペース合成 (HDR -> スワップチェーン)。
        // UI パスはこの後にスワップチェーンへ直接描かれる。
        // Bink ムービー提示中のフレームはイメージスペースでグレーディング
        // しない。原典の映画提示は BGSMoviePlayer の 2D 経路であり、
        // セルの TESImageSpace と結び付かない (Step 18A 調査報告 §1a・§2)。
        if let Some(chain) = &self.post_chain {
            if self.bink_video_bind_group.is_some() {
                chain.composite_movie(&self.device, &mut encoder, &view);
            } else {
                let params = self.image_space.evaluate();
                chain.composite(&self.device, &mut encoder, &self.queue, &view, &params);
            }
        }

        // Phase 9: 最前面 2D UI (会話テキスト・選択肢・ターミナル画面) の描画パス
        let mut ui_batch = fo3_render::TextBatch::default();
        // DialogMenu は出荷 XML のタイル提示を先行させる。読み込み
        // 失敗時のみ従来の手描き提示へフォールバックする
        // (populate_batch の dialog_tiled で手描き側を抑止する)。
        let dialog_state = match &self.mode {
            PlayMode::Dialog(state) => Some(state.clone()),
            _ => None,
        };
        let dialog_tiled = match &dialog_state {
            Some(state) => {
                let presenter = self
                    .dialog_presenter
                    .get_or_insert_with(crate::dialog_presenter::DialogPresenter::new);
                presenter.render(
                    state,
                    &mut ui_batch,
                    &mut self.game.vfs,
                    self.size.width as f32,
                    self.size.height as f32,
                )
            }
            None => false,
        };
        // ComputersMenu / LockPickMenu も出荷 XML のタイル提示を
        // 先行させ、読み込み失敗時のみ手描き提示へフォールバック
        // する (populate_batch の各 tiled フラグで手描き側を抑止)。
        let terminal_state = match &self.mode {
            PlayMode::Terminal(state) => Some(state.clone()),
            _ => None,
        };
        let terminal_tiled = match &terminal_state {
            Some(state) => {
                let presenter = self
                    .terminal_presenter
                    .get_or_insert_with(crate::terminal_presenter::TerminalPresenter::new);
                presenter.render(
                    state,
                    &mut ui_batch,
                    &mut self.game.vfs,
                    self.size.width as f32,
                    self.size.height as f32,
                )
            }
            None => false,
        };
        let lockpick_state = match &self.mode {
            PlayMode::Lockpick(state) => Some(state.clone()),
            _ => None,
        };
        let lockpick_tiled = match &lockpick_state {
            Some(state) => {
                let presenter = self
                    .lockpick_presenter
                    .get_or_insert_with(crate::lockpick_presenter::LockpickPresenter::new);
                presenter.render(
                    state,
                    &mut ui_batch,
                    &mut self.game.vfs,
                    self.size.width as f32,
                    self.size.height as f32,
                )
            }
            None => false,
        };
        self.mode.populate_batch(
            &mut ui_batch,
            self.ui_renderer.font(),
            self.size.width as f32,
            self.size.height as f32,
            dialog_tiled,
            terminal_tiled,
            lockpick_tiled,
        );

        // RTT Render Pass
        if !ui_batch.indices.is_empty() && !self.active_rtt_bindings.is_empty() {
            self.ui_renderer
                .update_resolution(&self.queue, 1024.0, 1024.0);
            self.ui_renderer
                .upload_batch(&self.device, &self.queue, &ui_batch, &mut self.game.vfs);

            let mut rtt_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RTT Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.ui_rtt.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.ui_renderer.render(&mut rtt_pass);

            // RTT用に構築したので一旦クリア
            ui_batch.clear();
        }

        // HUD (hud_main_menu.xml) のタイル提示: クロスヘア + 字幕 +
        // コーナー通知 + 体力/AP メーター。表示可否は分岐ごとの正典
        // ルールに従う: クロスヘアとメーター/通知は
        // hud::crosshair_visible / hud::hud_chrome_visible
        // (探索モード かつ モーダルメニュー無し かつ プレイヤー移動が
        // 有効な通常プレイ中のみ。CG00 出生シーン (操作無効・
        // Looking のみ) では原典同様に表示されない)、字幕は
        // hud::hud_subtitles_visible (操作可否には従わず、出生
        // シーンでも出る)。描画機構はタイル提示器が持つ。
        // 字幕は台詞本文のみで話者名の接頭辞は付けない (原典実機の
        // 出生シーン字幕で確認。話者名は dialog_menu.xml 側の提示物)。
        // 字幕の並びは FormID 順で決定的にする (S-HUD-3 の一部是正:
        // 従来は HashMap 走査順で非決定的だった)。
        {
            let screen_w = self.size.width as f32;
            let screen_h = self.size.height as f32;
            // HUD 各分岐の表示可否は正典ルール (hud モジュール) で決める。
            // HUDMainMenu はルートごと出し分ける単一メニューであり、
            // ムービー再生中は原典でも映像のみが画面を占めるため、
            // クロスヘア規則にもムービー条件を重ねる。
            let exploring = matches!(self.mode, PlayMode::Exploring);
            // V.A.T.S. 選択中も原典では HUD クロームは出ない
            // (VATSMenu 自身が AP/HP 分岐を持つ)。
            let menu_open = self.game.open_menu_type().is_some() || self.vats.is_selecting();
            let movement = self.game.vm.player_controls.movement;
            let full_fade = self.game.screen_fade_alpha >= 0.99;
            let movie_playing = self.bink_video_bind_group.is_some();
            let crosshair = crate::hud::crosshair_visible(
                exploring,
                menu_open,
                movement,
                full_fade,
            ) && !movie_playing;
            let chrome_visible = crate::hud::hud_chrome_visible(
                exploring,
                menu_open,
                movement,
                full_fade,
                movie_playing,
            );
            let subtitles_visible = crate::hud::hud_subtitles_visible(
                exploring,
                menu_open,
                full_fade,
                movie_playing,
            );
            let mut subs: Vec<(u32, String)> = self
                .game
                .sound_engine
                .active_subtitles
                .iter()
                .map(|(fid, (sub, _))| (fid.0, sub.text.clone()))
                .collect();
            subs.sort();
            let subtitle_texts: Vec<String> =
                subs.into_iter().map(|(_, t)| t).collect();
            // コーナー通知は中核が継ぎ目経由で積んだキューから
            // 表示順に取り出し、体力 / AP は VM の AV ストアから
            // 実値を読む (いずれも S-HUD-1 の配線)。
            let new_notifications = self.hud_notifications.drain_new();
            let vitals = fo3_engine::hud_state::player_vitals(&self.game);
            // 分岐群 (S-HUD-1 (b)(d)(e)(m)): コンパスはシーンの
            // アクター位置と中核の状態から、Info / EnemyHealth /
            // SneakMeter は中核の状態供給関数から毎フレーム得る。
            let actor_positions: Vec<(u32, glam::Vec3)> = self
                .scene
                .actors
                .iter()
                .map(|a| (a.form_id, a.world_transform.translation))
                .collect();
            let compass = fo3_engine::hud_state::hud_compass(&self.game, &actor_positions);
            let info = fo3_engine::hud_state::hud_info_prompt(&self.game);
            let enemy_health = fo3_engine::hud_state::hud_enemy_health(&self.game);
            let sneak = fo3_engine::hud_state::hud_sneak(&self.game);
            // Info 分岐の _PCButtonText: 起動キーの表示名を入力
            // 管理の逆引きで得る (S-HUD-1 (b) の未接続点の解消)。
            let activate_key_label = self
                .input_manager
                .key_for_action(crate::input::GameAction::Activate)
                .map(crate::input::key_display_name)
                .unwrap_or_default();
            let frame = crate::hud_presenter::HudFrame {
                crosshair_visible: crosshair,
                subtitles_visible,
                notifications_visible: chrome_visible,
                meters_visible: chrome_visible,
                subtitles: &subtitle_texts,
                new_notifications: &new_notifications,
                vitals,
                interact_focused: self.game.focused_interactable.is_some(),
                compass: &compass,
                info: info.as_ref(),
                enemy_health: enemy_health.as_ref(),
                sneak: &sneak,
                branches_visible: chrome_visible,
                activate_key_label: &activate_key_label,
            };
            let presenter = self
                .hud_presenter
                .get_or_insert_with(crate::hud_presenter::HudPresenter::new);
            let hud_handled = presenter.render(
                &frame,
                &mut ui_batch,
                &mut self.game.vfs,
                screen_w,
                screen_h,
            );
            if !hud_handled && subtitles_visible {
                // フォールバック: 従来の手描き字幕のみ
                // (クロスヘアの手描きはタイル提示への移行で廃止)。
                // タイル提示と同じ字幕規則 (hud::hud_subtitles_visible)
                // に従い、隠れる場面では手描きも出さない。
                let mut y_offset = screen_h - 100.0;
                for text in &subtitle_texts {
                    ui_batch.add_text(
                        self.ui_renderer.font(),
                        text,
                        screen_w * 0.1,
                        y_offset,
                        1.2,
                        [0.2, 1.0, 0.4, 1.0],
                    );
                    y_offset -= 30.0;
                }
            }
        }

        // V.A.T.S. メニュー (VATSMenu) のタイル提示: 部位ブラケットは
        // 部位ノードの画面投影点へ置く。投影は現在の描画カメラ
        // (V.A.T.S. カメラで上書き済み) とシーンのボーン FK から算出する。
        if self.vats.is_active() {
            let screen_w = self.size.width as f32;
            let screen_h = self.size.height as f32;
            let (limb_anchors, head_anchor) = match self.vats.current_target() {
                Some(target) => {
                    let anchors = vats_limb_anchors(&self.scene, &self.camera, target, screen_w, screen_h);
                    let head = project_to_screen(
                        &self.camera,
                        target.position + glam::Vec3::new(0.0, 0.0, target.height),
                        screen_w,
                        screen_h,
                    );
                    (anchors, head)
                }
                None => (Vec::new(), None),
            };
            let vitals = fo3_engine::hud_state::player_vitals(&self.game);
            let ap_fraction = if self.vats.ap_max > 0.0 {
                (self.vats.ap_override / self.vats.ap_max).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let view = crate::vats_presenter::VatsView {
                targets: &self.vats.targets,
                current_target: self.vats.current_target,
                current_part: self.vats.current_part,
                queue: &self.vats.queue,
                ap_fraction,
                hp_fraction: vitals.hp_fraction(),
                limb_anchors: &limb_anchors,
                target_head_anchor: head_anchor,
                playing: self.vats.is_playback(),
            };
            let presenter = self
                .vats_presenter
                .get_or_insert_with(crate::vats_presenter::VatsPresenter::new);
            presenter.render(&view, &mut ui_batch, &mut self.game.vfs, screen_w, screen_h);
        } else if let Some(p) = &mut self.vats_presenter {
            p.notify_closed();
        }

        // 実機メッセージメニュー (MESG / ShowMessage) の描画
        if let Some(msg_id) = self.game.vm.show_messages.first() {
            let mesg_opt = self
                .game.master_context
                .mesg_edid_map
                .get(&msg_id.to_ascii_uppercase())
                .and_then(|fid| self.game.master_context.mesg_map.get(fid))
                .or_else(|| {
                    let hex_str = msg_id.trim_start_matches("0x").trim_start_matches("0X");
                    if let Ok(val) = u32::from_str_radix(hex_str, 16) {
                        self.game.master_context.mesg_map.get(&fo3_esm::FormId(val))
                    } else {
                        None
                    }
                });

            if let Some(mesg) = mesg_opt {
                // MessageMenu は出荷 XML のタイル提示を先行させる。
                // 読み込み失敗時のみ従来の手描き提示へフォールバックする。
                let tile_handled = {
                    let presenter = self
                        .message_presenter
                        .get_or_insert_with(crate::message_presenter::MessagePresenter::new);
                    presenter.render(
                        mesg,
                        &mut ui_batch,
                        &mut self.game.vfs,
                        self.size.width as f32,
                        self.size.height as f32,
                    )
                };
                if !tile_handled {
                let screen_w = self.size.width as f32;
                let screen_h = self.size.height as f32;
                let box_w = 460.0;
                // 本文は枠の内幅で折り返す。根拠: message_menu.xml の
                // MM_MessageText は wrapwidth を持ち、枠は折り返した本文に
                // 合わせて伸びるのが原典の意味論。最終的な枠寸法・装飾は
                // タイルレンダラー (XML 駆動) へ移るが、折り返し自体は
                // 提示意味論としてこの手描き提示でも満たす。
                let text_lines = if mesg.text.is_empty() {
                    Vec::new()
                } else {
                    // 操作名トークンの表示時置換 (タイル提示側と同一規則)。
                    let text = crate::control_text::substitute_control_names(&mesg.text);
                    self.ui_renderer
                        .font()
                        .wrap_text_lines(&text, 1.2, box_w - 60.0)
                };
                let text_block_h = if text_lines.is_empty() {
                    0.0
                } else {
                    26.0 * text_lines.len() as f32 + 19.0
                };
                let box_h = 95.0 + text_block_h + (mesg.buttons.len() as f32 * 36.0);
                let bx = (screen_w - box_w) * 0.5;
                let by = (screen_h - box_h) * 0.5;

                // Pip-Boy ウィンドウ背景 & 外枠
                ui_batch.add_rect(bx, by, box_w, box_h, [0.02, 0.08, 0.03, 0.92]);
                ui_batch.add_rect(bx, by, box_w, 2.0, [0.2, 1.0, 0.4, 1.0]);
                ui_batch.add_rect(bx, by + box_h - 2.0, box_w, 2.0, [0.2, 1.0, 0.4, 1.0]);
                ui_batch.add_rect(bx, by, 2.0, box_h, [0.2, 1.0, 0.4, 1.0]);
                ui_batch.add_rect(bx + box_w - 2.0, by, 2.0, box_h, [0.2, 1.0, 0.4, 1.0]);

                let mut cy = by + 25.0;
                for line in &text_lines {
                    ui_batch.add_text(
                        self.ui_renderer.font(),
                        line,
                        bx + 30.0,
                        cy,
                        1.2,
                        [1.0, 0.9, 0.2, 1.0],
                    );
                    cy += 26.0;
                }
                if !text_lines.is_empty() {
                    cy += 19.0;
                }

                for (idx, btn_text) in mesg.buttons.iter().enumerate() {
                    let btn_y = cy;
                    ui_batch.add_rect(
                        bx + 30.0,
                        btn_y - 2.0,
                        box_w - 60.0,
                        28.0,
                        [0.05, 0.18, 0.08, 0.85],
                    );
                    let label = format!("  [{}] {}", idx + 1, btn_text);
                    ui_batch.add_text(
                        self.ui_renderer.font(),
                        &label,
                        bx + 35.0,
                        btn_y + 3.0,
                        1.15,
                        [0.2, 1.0, 0.4, 1.0],
                    );
                    cy += 34.0;
                }
                }
            }
        }

        // キャラクター作成画面 (RaceSexMenu / NameMenu) の描画
        let screen_w = self.size.width as f32;
        let screen_h = self.size.height as f32;
        // 名前入力 (TextEditMenu) は出荷 XML のタイル提示を先行させる。
        // 読み込み失敗時のみ従来の手描き提示へフォールバックする。
        let name_input = match &self.game.chargen_menu.mode {
            fo3_engine::chargen_menu::ChargenMode::NameInput { name } => Some(name.clone()),
            _ => None,
        };
        let mut tile_handled = match &name_input {
            Some(name) => {
                let presenter = self
                    .textedit_presenter
                    .get_or_insert_with(crate::menu_presenter::TextEditPresenter::new);
                presenter.render(name, &mut ui_batch, &mut self.game.vfs, screen_w, screen_h)
            }
            None => {
                if let Some(p) = &mut self.textedit_presenter {
                    p.deactivate();
                }
                false
            }
        };
        // SPECIAL ブック (種別 1060) はレンダリング済みメニュー
        // 提示 (実モデル babybook02.nif のオフスクリーン描画) が
        // 唯一の提示。XML に見開きレイアウトは無い (実測) ため
        // タイル提示の対象ではなく、モデルの状態駆動が提示になる。
        // 失敗時も手描きモックへは落とさない (オーナー規則
        // 2026-12-17「絶対にモックにしない」): 無表示 + ログ。
        if !tile_handled {
            let book = match &self.game.chargen_menu.mode {
                fo3_engine::chargen_menu::ChargenMode::SpecialBook(d) => Some(d.clone()),
                _ => None,
            };
            if let Some(dist) = book {
                let presenter = self
                    .book_presenter
                    .get_or_insert_with(crate::book_presenter::BookPresenter::new);
                tile_handled = presenter.render(
                    &dist,
                    &self.device,
                    &self.queue,
                    &self.context,
                    &mut self.game.vfs,
                    self.config.format,
                    &mut self.ui_renderer,
                    &mut ui_batch,
                    screen_w,
                    screen_h,
                );
                if !tile_handled {
                    eprintln!(
                        "SPECIALBookMenu: レンダリング済み提示に失敗 (モックへは落とさない)"
                    );
                    tile_handled = true;
                }
            }
        }
        // CharGenMenu の SPECIAL / タグページは出荷 XML
        // (char_gen_menu.xml) のタイル提示を先行させる。
        // 読み込み失敗時のみ従来の手描き提示へフォールバックする。
        if !tile_handled {
            let page = match &self.game.chargen_menu.mode {
                fo3_engine::chargen_menu::ChargenMode::CharGenSpecial(d) => {
                    Some(crate::chargen_presenter::CharGenPage::Special(d))
                }
                fo3_engine::chargen_menu::ChargenMode::CharGenTags(t) => {
                    Some(crate::chargen_presenter::CharGenPage::Tags(t))
                }
                _ => None,
            };
            if let Some(page) = page {
                let presenter = self
                    .chargen_presenter
                    .get_or_insert_with(crate::chargen_presenter::CharGenPresenter::new);
                tile_handled = presenter.render(
                    page,
                    &self.game.vm,
                    &self.game.master_context,
                    &mut ui_batch,
                    &mut self.game.vfs,
                    screen_w,
                    screen_h,
                );
            }
        }
        // RaceSexMenu のコントロール (選択行・ボタン) は出荷
        // XML (race_sex_menu.xml) のタイル提示を正とする。原典
        // 提示は Gene Projector 装置 (RaceSexInterface01.NIF)
        // の画面へメニューテクスチャを載せる形のため、タイルは
        // 専用バッチへ描き、装置提示器が顔合成とテクスチャ化を
        // 行う。装置提示に失敗した場合のみ従来の平置き提示へ
        // 戻す。読み込み失敗時も手描きモックへは落とさない
        // (SPECIAL ブックと同じ扱い)。
        let mut racesex_projected = false;
        if !tile_handled {
            let in_racesex = matches!(
                self.game.chargen_menu.mode,
                fo3_engine::chargen_menu::ChargenMode::RaceSex { .. }
            );
            if in_racesex {
                // 完全な状態のセッションを実データで開始する
                // (初回のみ。以後の操作は状態モデルが正本)。
                if !self.game.chargen_menu.racesex.session_started {
                    let is_female = self.game.vm.player_is_female;
                    let race = self.game.vm.player_race;
                    self.game.chargen_menu.racesex.begin_session(
                        &self.game.master_context,
                        is_female,
                        race,
                    );
                }
                let mut menu_batch = fo3_render::TextBatch::default();
                let tiles_ok = {
                    let presenter = self.racesex_presenter.get_or_insert_with(
                        crate::racesex_presenter::RaceSexPresenter::new,
                    );
                    let ok = presenter.render(
                        &self.game.chargen_menu.racesex,
                        &mut menu_batch,
                        &mut self.game.vfs,
                        screen_w,
                        screen_h,
                    );
                    if ok {
                        // マウスクリック領域を殻のマウス経路へ
                        // 供給する (提示器が描画ごとに登録した
                        // 矩形。座標は原典キャンバス空間)。
                        self.game.chargen_menu.click_zones =
                            presenter.click_zones().to_vec();
                    }
                    ok
                };
                if tiles_ok {
                    let projector = self.projector_presenter.get_or_insert_with(
                        crate::face_presenter::ProjectorPresenter::new,
                    );
                    racesex_projected = projector.render(
                        &self.game.chargen_menu.racesex,
                        &self.game.master_context,
                        &self.device,
                        &self.queue,
                        &self.context,
                        &mut self.game.vfs,
                        self.config.format,
                        &mut self.ui_renderer,
                        &mut menu_batch,
                        &mut ui_batch,
                        screen_w,
                        screen_h,
                    );
                }
                if racesex_projected {
                    tile_handled = true;
                } else {
                    // 平置きフォールバック: タイルを画面バッチへ
                    // 描き直し、顔は後段の face_presenter が合成
                    // する。
                    let presenter = self.racesex_presenter.get_or_insert_with(
                        crate::racesex_presenter::RaceSexPresenter::new,
                    );
                    tile_handled = presenter.render(
                        &self.game.chargen_menu.racesex,
                        &mut ui_batch,
                        &mut self.game.vfs,
                        screen_w,
                        screen_h,
                    );
                }
                if !tile_handled {
                    eprintln!(
                        "RaceSexMenu: タイル提示に失敗 (モックへは落とさない)"
                    );
                    tile_handled = true;
                }
            }
        }
        if !tile_handled {
            crate::chargen_menu::render_chargen_menu(
                &self.game.chargen_menu,
                &self.ui_renderer,
                &mut ui_batch,
                screen_w,
                screen_h,
            );
        }

        // RaceSexMenu の顔領域 (レンダリング済みメニュー): 出荷
        // XML の RSM_Face_Grab 矩形へプレイヤー頭部のライブ描画を
        // 重ねる。矩形の内容はテクスチャ要素ではなく頭部そのもの
        // (S-GUI-4 (d))。装置提示が成立したフレームでは顔は
        // メニューテクスチャ側へ合成済みのため重ねない。
        {
            let in_racesex = matches!(
                self.game.chargen_menu.mode,
                fo3_engine::chargen_menu::ChargenMode::RaceSex { .. }
            );
            if in_racesex
                && !racesex_projected
                && self.game.chargen_menu.racesex.session_started
            {
                let presenter = self
                    .face_presenter
                    .get_or_insert_with(crate::face_presenter::FacePresenter::new);
                presenter.render(
                    &self.game.chargen_menu.racesex,
                    &self.game.master_context,
                    &self.device,
                    &self.queue,
                    &self.context,
                    &mut self.game.vfs,
                    self.config.format,
                    &mut self.ui_renderer,
                    &mut ui_batch,
                    screen_w,
                    screen_h,
                );
            }
        }

        // コンテナメニュー (S-GUI-22): 出荷 XML のタイル提示を
        // 正とし、読み込み失敗時のみ最小の手描き一覧へ
        // フォールバックする。
        if let crate::ui::PlayMode::Container(state) = &self.mode {
            let feed = crate::container_presenter::build_feed(state, &self.game);
            let presenter = self
                .container_presenter
                .get_or_insert_with(crate::container_presenter::ContainerPresenter::new);
            let tile_handled = presenter.render(
                &feed,
                &mut ui_batch,
                &mut self.game.vfs,
                screen_w,
                screen_h,
            );
            if !tile_handled {
                let font = self.ui_renderer.font();
                let mut cy = screen_h * 0.5 - 160.0;
                ui_batch.add_rect(
                    screen_w * 0.5 - 320.0,
                    cy - 30.0,
                    640.0,
                    380.0,
                    [0.02, 0.08, 0.03, 0.92],
                );
                ui_batch.add_text(
                    font,
                    &feed.title,
                    screen_w * 0.5 - 300.0,
                    cy,
                    1.2,
                    [0.2, 1.0, 0.4, 1.0],
                );
                cy += 28.0;
                for row in feed.container_rows.iter().chain(feed.player_rows.iter()) {
                    ui_batch.add_text(
                        font,
                        &crate::container_presenter::format_row_label(&row.name, row.count),
                        screen_w * 0.5 - 300.0,
                        cy,
                        1.0,
                        [0.9, 0.95, 0.9, 1.0],
                    );
                    cy += 22.0;
                    if cy > screen_h * 0.5 + 160.0 {
                        break;
                    }
                }
            }
        }

        // Pip-Boy 画面の描画 (開いているときだけ描く)。
        // 出荷 XML のタイル提示を正とし、読み込み失敗時のみ
        // 従来の手描き提示へフォールバックする。
        let mut pipboy_handled = false;
        if self.pipboy.open {
            let feed = crate::pipboy_presenter::build_feed(&self.pipboy, &self.game);
            let presenter = self
                .pipboy_presenter
                .get_or_insert_with(crate::pipboy_presenter::PipBoyPresenter::new);
            pipboy_handled = presenter.render(
                &self.pipboy,
                &feed,
                &mut ui_batch,
                &mut self.game.vfs,
                screen_w,
                screen_h,
            );
        }
        if !pipboy_handled {
            crate::pipboy_render::render_pipboy(
                &self.pipboy,
                &self.game,
                &self.ui_renderer,
                &mut ui_batch,
                screen_w,
                screen_h,
            );
        }

        // ポーズメニュー (PauseMenu) の描画 (開いているときだけ
        // 描く)。出荷 pause_menu.xml のタイル提示のみで、手描きの
        // 代替提示は無い (読み込み失敗時は描画を省略する)。
        if self.pause_menu.open {
            let player_dead =
                fo3_engine::hud_state::player_vitals(&self.game).hp_fraction() <= 0.0;
            let presenter = self
                .pause_presenter
                .get_or_insert_with(crate::pause_presenter::PausePresenter::new);
            presenter.render(
                self.pause_menu.selected,
                player_dead,
                &mut ui_batch,
                &mut self.game.vfs,
                screen_w,
                screen_h,
            );
        }

        // 通常の画面UI描画 (RTTに描画しなかったもの、またはRTT描画後のメッセージ等)
        if !ui_batch.indices.is_empty() {
            self.ui_renderer.update_resolution(
                &self.queue,
                self.size.width as f32,
                self.size.height as f32,
            );
            self.ui_renderer
                .upload_batch(&self.device, &self.queue, &ui_batch, &mut self.game.vfs);

            let mut ui_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("2D UI Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.ui_renderer.render(&mut ui_pass);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

/// ワールド座標を画面ピクセル (左上原点) へ投影する。
/// カメラ背後は None。
fn project_to_screen(
    camera: &fo3_render::OrbitCamera,
    world: glam::Vec3,
    screen_w: f32,
    screen_h: f32,
) -> Option<(f32, f32)> {
    let clip = camera.view_proj_matrix() * world.extend(1.0);
    if clip.w <= 0.0 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    Some((
        (ndc.x * 0.5 + 0.5) * screen_w,
        (0.5 - ndc.y * 0.5) * screen_h,
    ))
}

/// V.A.T.S. 対象の部位ごとの画面投影点を算出する。
///
/// アンカーは BPTD のノード名 (BPNN) をシーンアクターの
/// スケルトン FK (ボーン名 → ワールド変換) で引き当てた位置。
/// アクターがシーンに無い、またはノード名が一致しない部位は
/// 対象の幾何中心へ落とす。
fn vats_limb_anchors(
    scene: &fo3_render::RenderScene,
    camera: &fo3_render::OrbitCamera,
    target: &fo3_engine::vats::VatsTargetInfo,
    screen_w: f32,
    screen_h: f32,
) -> Vec<Option<(f32, f32)>> {
    let center = target.position + glam::Vec3::new(0.0, 0.0, target.height * 0.5);
    let fallback = project_to_screen(camera, center, screen_w, screen_h);
    let actor = scene.actors.iter().find(|a| a.form_id == target.ref_id);
    let Some(actor) = actor else {
        return target.parts.iter().map(|_| fallback).collect();
    };
    let mut idx_map = std::collections::HashMap::new();
    let mut name_map = std::collections::HashMap::new();
    fo3_render::recompute_bone_world_maps_with_pose(
        &actor.skeleton_nif,
        &actor.anim_pose,
        &mut idx_map,
        &mut name_map,
    );
    let actor_world = actor.world_transform.to_mat4();
    target
        .parts
        .iter()
        .map(|part| {
            if part.node_name.is_empty() {
                return fallback;
            }
            match name_map.get(&part.node_name) {
                Some(bone) => {
                    let world = (actor_world * *bone).transform_point3(glam::Vec3::ZERO);
                    project_to_screen(camera, world, screen_w, screen_h).or(fallback)
                }
                None => fallback,
            }
        })
        .collect()
}
