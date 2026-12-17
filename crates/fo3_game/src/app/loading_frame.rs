//! セッション中のロード画面 1 フレーム提示 (`GameSession`)。
//!
//! セル遷移・ロード再構築はいずれも同期的に世界を組み替えるため、
//! 組み替えの直前にロード画面を 1 フレーム提示して確定させ、
//! 処理中はそのフレームが画面に残るようにする (従来は処理の間
//! 前フレームの凍結か黒画面だった)。提示そのものは出荷
//! `menus/loading_menu.xml` のタイル提示 (`crate::loading_presenter`)
//! で、素材は LSCR レコード (`crate::load_screen_data`)。
//!
//! 参照元: 出荷 `menus/loading_menu.xml` (LoadingMenu) と
//! INI [Loading] の更新間隔 (背景・テキスト各 10 秒。本経路は
//! 同期処理の直前の 1 フレーム提示のため、回転は提示器側の
//! 間隔規則に従い長時間表示時のみ進む)。

use super::GameSession;

impl GameSession {
    /// ロード画面を 1 フレーム描いて提示する。`dest_form_id` は
    /// 遷移先セルの全体空間 FormID (場所固有画面の照合用、
    /// 不明な場合は None)。失敗しても遷移処理は止めない。
    pub fn render_loading_frame(&mut self, dest_form_id: Option<u32>) {
        let (w, h) = (self.size.width as f32, self.size.height as f32);
        let mut batch = fo3_render::TextBatch::default();
        let presenter = self
            .loading_presenter
            .get_or_insert_with(crate::loading_presenter::LoadingPresenter::new);
        let screens = self.load_screens.clone();
        if !presenter.render(&screens, dest_form_id, &mut batch, &mut self.game.vfs, w, h) {
            eprintln!("[Loading] ロード画面のタイル提示に失敗しました");
            return;
        }
        let output = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[Loading] サーフェス取得に失敗: {e:?}");
                return;
            }
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.ui_renderer.update_resolution(&self.queue, w, h);
        self.ui_renderer
            .upload_batch(&self.device, &self.queue, &batch, &mut self.game.vfs);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Loading Frame Encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Loading Frame Pass"),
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
    }
}
