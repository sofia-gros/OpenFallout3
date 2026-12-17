//! BootUi の描画 (段階ごとの 1 フレーム提示)。
//!
//! スプラッシュはウェルカム画面テクスチャの全面表示、
//! メインメニューは静止画面機構の背景 (INI sMainMenuBackground
//! 初期 + LSCR プールの回転) の上にタイル提示を重ねる。
//! ロード段階は LoadingMenu のタイル提示そのもの。

use std::time::Instant;

use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use winit::dpi::PhysicalSize;
use winit::keyboard::KeyCode;

use super::{
    BootAction, BootPhase, BootUi, MAIN_MENU_BACKGROUND, MAIN_MENU_BG_POOL,
    MAIN_MENU_BG_UPDATE_SECS, STATIC_SCREEN_WAIT_SECS, WELCOME_SCREENS,
};
use crate::main_menu_presenter::{MainMenuEntry, MainMenuState};

impl BootUi {
    /// 現在のスプラッシュ画像 (段階が Splash のとき)。
    fn splash_texture(&self) -> Option<String> {
        if self.phase != BootPhase::Splash {
            return None;
        }
        let idx = (self.phase_started.elapsed().as_secs_f32() / STATIC_SCREEN_WAIT_SECS)
            as usize;
        let name = WELCOME_SCREENS.get(idx)?;
        Some(format!("textures/interface/loading/{name}.dds"))
    }

    /// 現在のメインメニュー背景 (切替間隔で LSCR プールを回す)。
    fn menu_background(&mut self) -> String {
        if self.bg_started.elapsed().as_secs_f32() >= MAIN_MENU_BG_UPDATE_SECS
            && !self.load_screens.is_empty()
        {
            self.bg_started = Instant::now();
            self.bg_index += 1;
        }
        if self.bg_index == 0 || self.load_screens.is_empty() {
            return MAIN_MENU_BACKGROUND.to_string();
        }
        let pool = self.load_screens.len().min(MAIN_MENU_BG_POOL);
        let screen = &self.load_screens[(self.bg_index - 1) % pool];
        format!(
            "textures/{}",
            screen.image.replace('\\', "/").to_lowercase()
        )
    }

    /// 項目の決定 (キーボード・マウス共通の入口)。
    fn activate(&mut self, entry: MainMenuEntry) {
        match entry {
            MainMenuEntry::New => {
                self.action = Some(BootAction::StartNewGame);
                self.phase = BootPhase::StartPending;
            }
            MainMenuEntry::Continue | MainMenuEntry::Load => {
                if self.has_save {
                    self.action = Some(BootAction::StartContinue);
                    self.phase = BootPhase::StartPending;
                }
            }
            MainMenuEntry::Settings | MainMenuEntry::Crew => {
                // 設定・スタッフロールは options 系メニューの
                // 領分 (未配線 = S-GUI-20 の継ぎ目)。原典でも
                // 別メニューへ遷移するだけなので、ここでは
                // メニューに留まる。
                println!("[MainMenu] {entry:?} は options 系メニュー側の継ぎ目です");
            }
            MainMenuEntry::Quit => {
                self.action = Some(BootAction::Quit);
            }
        }
    }

    /// キー入力 (押下のみ処理)。
    pub fn handle_key(&mut self, code: KeyCode) {
        if self.phase != BootPhase::MainMenu {
            return;
        }
        let state = MainMenuState {
            has_save: self.has_save,
        };
        match code {
            KeyCode::ArrowUp | KeyCode::KeyW => self.main_menu.move_selection(&state, -1),
            KeyCode::ArrowDown | KeyCode::KeyS => self.main_menu.move_selection(&state, 1),
            KeyCode::Enter | KeyCode::KeyE | KeyCode::Space => {
                let selected = self.main_menu.selected;
                self.activate(selected);
            }
            _ => {}
        }
    }

    /// マウス移動 (ホバーで選択を合わせる)。
    pub fn handle_cursor(&mut self, x: f32, y: f32) {
        self.last_cursor = (x, y);
        if self.phase != BootPhase::MainMenu {
            return;
        }
        let (w, h) = (self.config.width as f32, self.config.height as f32);
        if let Some(entry) = self.main_menu.entry_at(x, y, w, h) {
            self.main_menu.selected = entry;
        }
    }

    /// マウスクリック (左ボタン押下、直近のカーソル位置で判定)。
    pub fn handle_click(&mut self) {
        if self.phase != BootPhase::MainMenu {
            return;
        }
        let (x, y) = self.last_cursor;
        let (w, h) = (self.config.width as f32, self.config.height as f32);
        if let Some(entry) = self.main_menu.entry_at(x, y, w, h) {
            self.main_menu.selected = entry;
            self.activate(entry);
        }
    }

    /// ウィンドウリサイズへの追随。
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// 現在の段階を 1 フレーム描く。
    pub fn render(&mut self) {
        let output = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[Boot] サーフェス取得に失敗: {e:?}");
                return;
            }
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let (w, h) = (self.config.width as f32, self.config.height as f32);
        let mut batch = TextBatch::default();
        match self.phase {
            BootPhase::Splash => {
                if let Some(tex) = self.splash_texture() {
                    let items = [DrawItem::Image {
                        tile: "welcome_screen".to_string(),
                        rect: [0.0, 0.0, w, h],
                        texture: tex,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        color: [1.0, 1.0, 1.0, 1.0],
                    }];
                    fo3_render::menu_tile::emit_batch(&items, &mut batch);
                }
            }
            BootPhase::Loading | BootPhase::StartPending => {
                self.loading
                    .render(&self.load_screens, None, &mut batch, &mut self.vfs, w, h);
            }
            BootPhase::MainMenu => {
                let bg = self.menu_background();
                let items = [DrawItem::Image {
                    tile: "main_menu_background".to_string(),
                    rect: [0.0, 0.0, w, h],
                    texture: bg,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    color: [1.0, 1.0, 1.0, 1.0],
                }];
                fo3_render::menu_tile::emit_batch(&items, &mut batch);
                let state = MainMenuState {
                    has_save: self.has_save,
                };
                self.main_menu
                    .render(&state, &mut batch, &mut self.vfs, w, h);
            }
        }
        self.ui_renderer
            .update_resolution(&self.queue, w, h);
        self.ui_renderer
            .upload_batch(&self.device, &self.queue, &batch, &mut self.vfs);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Boot UI Encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Boot UI Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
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
            self.ui_renderer.render(&mut pass);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        self.window.request_redraw();
    }
}
