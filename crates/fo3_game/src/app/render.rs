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
        self.mode.populate_batch(
            &mut ui_batch,
            self.ui_renderer.font(),
            self.size.width as f32,
            self.size.height as f32,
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
            let menu_open = self.game.open_menu_type().is_some();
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
            let frame = crate::hud_presenter::HudFrame {
                crosshair_visible: crosshair,
                subtitles_visible,
                notifications_visible: chrome_visible,
                meters_visible: chrome_visible,
                subtitles: &subtitle_texts,
                new_notifications: &new_notifications,
                vitals,
                interact_focused: self.game.focused_interactable.is_some(),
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
                    self.ui_renderer
                        .font()
                        .wrap_text_lines(&mesg.text, 1.2, box_w - 60.0)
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
        // CharGenMenu の SPECIAL / タグページは出荷 XML
        // (char_gen_menu.xml) のタイル提示を先行させる。
        // 読み込み失敗時のみ従来の手描き提示へフォールバックする。
        // SPECIAL ブックと RaceSex は XML に見開き / 画面の
        // レイアウトが無いため対象外 (シーム S-GUI-18 / S-GUI-4 (d))。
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
        if !tile_handled {
            crate::chargen_menu::render_chargen_menu(
                &self.game.chargen_menu,
                &self.ui_renderer,
                &mut ui_batch,
                screen_w,
                screen_h,
            );
        }

        // Pip-Boy 画面の描画 (開いているときだけ描く)
        crate::pipboy_render::render_pipboy(
            &self.pipboy,
            &self.game,
            &self.ui_renderer,
            &mut ui_batch,
            screen_w,
            screen_h,
        );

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
