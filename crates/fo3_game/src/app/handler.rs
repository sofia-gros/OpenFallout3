//! プラットフォーム境界越しのイベントハンドラ (`GameApp` の
//! `PlatformApp` 実装)。
//!
//! winit の `ApplicationHandler` 橋渡しは `crate::platform` が担い、
//! 本ファイルはイベントへの応答ロジックだけを持つ (Phase 3 Step 11)。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & winit イベントループ

use pollster::FutureExt;
use std::sync::{mpsc, Arc};
use winit::event::{DeviceEvent, ElementState, MouseButton, WindowEvent};
use winit::keyboard::PhysicalKey;
use winit::window::CursorGrabMode;

use crate::boot::BootAction;
use crate::platform::{PlatformApp, PlatformBackend};
use crate::types::CameraMode;
use super::{BootPreload, GameApp, PreloadedGameData, GameSession};

impl GameApp {
    /// 起動 UI の段階読込チャネルを取り込み、VFS 到着時に
    /// 起動 UI を構築する (メニュー起動時のみ)。
    fn poll_boot_channel(&mut self) {
        let mut messages = Vec::new();
        if let Some(receiver) = self.boot_receiver.as_ref() {
            while let Ok(msg) = receiver.try_recv() {
                messages.push(msg);
            }
        }
        for msg in messages {
            match msg {
                BootPreload::Vfs(vfs, load_screens) => {
                    if self.boot.is_none() {
                        if let Some(window) = self.loading_window.as_ref() {
                            let boot = crate::boot::BootUi::new(
                                window.clone(),
                                vfs,
                                load_screens,
                            )
                            .block_on();
                            self.boot = Some(boot);
                        }
                    }
                }
                BootPreload::Masters(masters) => {
                    self.boot_masters = Some(masters);
                }
            }
        }
    }

    /// メニューで決まった開始指示を実行する: 起動 UI を破棄して
    /// からセッションを構築する (同一ウィンドウへのサーフェス
    /// 競合回避)。Continue / Load は構築後にクイックロードする。
    fn start_session_from_boot(&mut self, load_quicksave: bool) {
        if self.boot.is_none() || self.boot_masters.is_none() || self.loading_window.is_none() {
            return;
        }
        let masters = self.boot_masters.take().expect("masters");
        let boot = self.boot.take().expect("boot");
        let window = self.loading_window.as_ref().expect("window").clone();
        let (vfs, load_screens) = boot.into_parts();
        // boot は into_parts で消費され、起動 UI の GPU リソースは
        // ここで破棄済み (セッションのサーフェスと競合しない)。
        let preloaded = PreloadedGameData {
            vfs,
            master_context: masters,
            load_screens,
        };
        let mut state =
            GameSession::new_with_preloaded(window, &self.data_dir, &self.target, preloaded)
                .block_on();
        if load_quicksave {
            state.quick_load();
        }
        self.state = Some(state);
    }

    /// 起動 UI の開始指示を確認し、実行できるものは実行する。
    /// 終了指示は true を返す (呼び出し側が platform.exit する)。
    fn service_boot_action(&mut self) -> bool {
        let action = match self.boot.as_ref().and_then(|b| b.action()) {
            Some(a) => a,
            None => return false,
        };
        match action {
            BootAction::Quit => true,
            BootAction::StartNewGame | BootAction::StartContinue => {
                if self.boot_masters.is_some() {
                    self.start_session_from_boot(action == BootAction::StartContinue);
                }
                false
            }
        }
    }
}

impl PlatformApp for GameApp {
    fn resumed(&mut self, platform: &mut dyn PlatformBackend) {
        if self.state.is_none() && self.loading_window.is_none() {
            if self.show_main_menu {
                // メニュー起動: VFS (+ LSCR) を先に届けて起動 UI
                // (スプラッシュ) を始め、マスター解析は後から
                // 合流させる二段読込。
                let window = platform.create_window("OpenFallout3", 1280, 720);
                let (sender, receiver) = mpsc::channel();
                let data_dir = self.data_dir.clone();
                std::thread::spawn(move || {
                    let vfs = fo3_engine::init::initialize_vfs(&data_dir);
                    let load_screens =
                        crate::load_screen_data::collect_load_screens(&data_dir);
                    let _ = sender.send(BootPreload::Vfs(vfs, load_screens));
                    let master_context =
                        Arc::new(fo3_engine::init::initialize_master_context(&data_dir));
                    let _ = sender.send(BootPreload::Masters(master_context));
                });
                self.loading_window = Some(window.clone());
                self.boot_receiver = Some(receiver);
                window.request_redraw();
                return;
            }
            let window = platform.create_window("OpenFallout3 - Loading game data", 1280, 720);
            let (sender, receiver) = mpsc::sync_channel(1);
            let data_dir = self.data_dir.clone();
            std::thread::spawn(move || {
                let vfs = fo3_engine::init::initialize_vfs(&data_dir);
                let master_context = Arc::new(fo3_engine::init::initialize_master_context(&data_dir));
                let load_screens = crate::load_screen_data::collect_load_screens(&data_dir);
                let _ = sender.send(PreloadedGameData {
                    vfs,
                    master_context,
                    load_screens,
                });
            });
            self.loading_window = Some(window.clone());
            self.preload_receiver = Some(receiver);
            window.request_redraw();
        }
    }

    fn window_event(&mut self, platform: &mut dyn PlatformBackend, event: WindowEvent) {
        if self.state.is_none() {
            if matches!(event, WindowEvent::CloseRequested) {
                platform.exit();
                return;
            }
            // 起動 UI (スプラッシュ / メインメニュー) のイベント
            // 処理。セッション構築前はここで完結する。
            if self.boot.is_some() {
                self.poll_boot_channel();
                let masters_ready = self.boot_masters.is_some();
                if let Some(boot) = self.boot.as_mut() {
                    boot.update(masters_ready);
                    match event {
                        WindowEvent::Resized(size) => boot.resize(size),
                        WindowEvent::RedrawRequested => boot.render(),
                        WindowEvent::KeyboardInput { event: key, .. }
                            if key.state == ElementState::Pressed =>
                        {
                            if let PhysicalKey::Code(code) = key.physical_key {
                                boot.handle_key(code);
                            }
                        }
                        WindowEvent::CursorMoved { position, .. } => {
                            boot.handle_cursor(position.x as f32, position.y as f32);
                        }
                        WindowEvent::MouseInput {
                            button: MouseButton::Left,
                            state: ElementState::Pressed,
                            ..
                        } => boot.handle_click(),
                        _ => {}
                    }
                }
                if self.service_boot_action() {
                    platform.exit();
                } else if let Some(window) = self.loading_window.as_ref() {
                    window.request_redraw();
                }
            }
            return;
        }
        let state = match self.state.as_mut() {
            Some(s) => s,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => {
                platform.exit();
            }
            WindowEvent::Resized(physical_size) => {
                state.resize(physical_size);
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                // ゲームパッドのポーリングはプラットフォーム境界が担い、
                // 取得した生状態をフレーム更新へ渡す (Step 11)。
                let pad = platform.poll_gamepad();
                state.update(pad.as_ref());
                match state.render() {
                    Ok(_) => {
                        state.window.request_redraw();
                    }
                    // サーフェスが再構成を要求している状態からの復帰。
                    // wgpu 仕様: Outdated / Lost は「ウィンドウリサイズや表示状態変化等により
                    // サーフェス構成が古くなった」ことを示し、`Surface::configure` の再実行で回復する。
                    // 放置すると毎フレーム失敗し続けるため、現在の実ウィンドウサイズで再構成して再描画を要求する。
                    Err(wgpu::SurfaceError::Outdated) | Err(wgpu::SurfaceError::Lost) => {
                        let live = state.window.inner_size();
                        if live.width > 0 && live.height > 0 {
                            state.resize(live);
                        }
                        state.window.request_redraw();
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => platform.exit(),
                    Err(e) => eprintln!("レンダリングエラー: {:?}", e),
                }
            }
            WindowEvent::MouseInput {
                button,
                state: btn_state,
                ..
            } => {
                let pressed = btn_state == ElementState::Pressed;
                // メニュー表示中の左クリックはメニュー側で消費
                // する (メッセージのボタン、キャラメイクの領域、
                // ポーズ項目、会話トピック)。
                if pressed && button == MouseButton::Left {
                    if crate::window_input::handle_menu_mouse_click(state, platform) {
                        state.window.request_redraw();
                        return;
                    }
                }
                // V.A.T.S. 選択中はマウスを V.A.T.S. 側で消費する
                // (左 = 部位予約、右 = 取消し 1 段)。
                if pressed && crate::vats_input::handle_vats_mouse(state, button) {
                    state.window.request_redraw();
                    return;
                }
                if pressed && button == MouseButton::Left && state.mode.is_ui_active() {
                    let _ = state
                        .mode
                        .handle_key_with_vm(winit::keyboard::KeyCode::Space, &mut state.game.vm);
                }
                // 実機デフォルトのマウス割当 (FalloutPrefs.ini [Controls]):
                // 左 = Use (使用/攻撃)、右 = Block、中 = TogglePOV。
                if pressed
                    && !state.mode.is_ui_active()
                    && state.camera_mode == CameraMode::Standard
                {
                    match button {
                        MouseButton::Left => {
                            // 攻撃は保持状態 (input.left_mouse_down) を
                            // 中核の攻撃駆動が毎フレーム解釈する
                            // (S-PLR-4/5/6)。クリックエッジでの即時
                            // 解決は廃止した。
                        }
                        MouseButton::Right => {
                            // ブロックも保持状態 (input.right_mouse_down)
                            // を攻撃駆動が解釈する (S-PLR-6)。
                        }
                        MouseButton::Middle => {
                            crate::window_input::toggle_pov(state);
                        }
                        _ => {}
                    }
                }
                match button {
                    MouseButton::Left => state.input.left_mouse_down = pressed,
                    MouseButton::Right => state.input.right_mouse_down = pressed,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                // V.A.T.S. 選択中はカーソル下の部位をフォーカスする
                // (原典のマウスオーバー選択)。
                if state.vats.is_selecting() {
                    state.input.last_mouse_pos = Some((position.x, position.y));
                    crate::vats_input::handle_vats_cursor(state);
                    state.window.request_redraw();
                    return;
                }
                // メニュー表示中はホバーで選択を合わせる
                // (会話トピック・ポーズ項目・キャラメイク行)。
                state.input.last_mouse_pos = Some((position.x, position.y));
                crate::window_input::handle_menu_mouse_move(
                    state,
                    position.x as f32,
                    position.y as f32,
                );
                // Standard モードの視線操作はポインタキャプチャ下の
                // device_event (MouseMotion) で処理する (実機準拠)。
                // ここはフリーオービット (F12 デバッグ) のドラッグ操作専用。
                if state.mode.is_ui_active() {
                    state.input.last_mouse_pos = Some((position.x, position.y));
                    return;
                }
                if state.camera_mode == CameraMode::FreeOrbit {
                    if let Some((last_x, last_y)) = state.input.last_mouse_pos {
                        let dx = (position.x - last_x) as f32;
                        let dy = (position.y - last_y) as f32;
                        if state.input.left_mouse_down {
                            state.camera.rotate(dx, dy);
                            state.window.request_redraw();
                        } else if state.input.right_mouse_down {
                            state.camera.pan(dx, dy);
                            state.window.request_redraw();
                        }
                    }
                }
                state.input.last_mouse_pos = Some((position.x, position.y));
            }
            WindowEvent::MouseWheel { .. } | WindowEvent::KeyboardInput { .. } => {
                crate::window_input::handle_input_event(state, event, platform);
            }
            _ => {}
        }
    }

    /// デバイスレベルのマウス移動 (ポインタキャプチャ時の生デルタ)。
    /// 実機準拠: 探索中はボタン押下なしで視線が回る。感度は実機の
    /// fMouseSensitivity = 0.0018 rad/count (FalloutPrefs.ini 実測)。
    fn device_event(&mut self, _platform: &mut dyn PlatformBackend, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            if let Some(state) = self.state.as_mut() {
                if state.camera_mode == CameraMode::Standard
                    && !state.mode.is_ui_active()
                    && !state.vats.is_active()
                    && state.bink_player.is_none()
                    && !state.game.chargen_menu.is_active()
                    && state.game.vm.show_messages.is_empty()
                    && !state.pipboy.open
                    && !state.pause_menu.open
                    && state.game.vm.player_controls.looking
                {
                    const MOUSE_SENSITIVITY: f32 = 0.0018;
                    // The original heading angle grows with rightward mouse
                    // motion (turn right). The port camera yaw obeys
                    // psi = PI/2 - theta, so the yaw delta is passed negated.
                    // Pitch keeps the original sign (mouse down looks down).
                    state.game.player.player_camera.rotate(
                        -(dx as f32) * MOUSE_SENSITIVITY,
                        dy as f32 * MOUSE_SENSITIVITY,
                    );
                    state.window.request_redraw();
                }
            }
        }
    }

    fn about_to_wait(&mut self, platform: &mut dyn PlatformBackend) {
        if self.state.is_none() && self.show_main_menu {
            // 起動 UI の進行: 読込チャネルの取り込み、段階遷移、
            // 開始指示の実行 (マスター到着後にセッション構築)。
            self.poll_boot_channel();
            let masters_ready = self.boot_masters.is_some();
            if let Some(boot) = self.boot.as_mut() {
                boot.update(masters_ready);
            }
            if self.service_boot_action() {
                platform.exit();
                return;
            }
        }
        if self.state.is_none() {
            let preloaded = self
                .preload_receiver
                .as_ref()
                .and_then(|receiver| receiver.try_recv().ok());
            if let Some(preloaded) = preloaded {
                self.preload_receiver = None;
                if let Some(window) = self.loading_window.as_ref() {
                    let state = GameSession::new_with_preloaded(
                        window.clone(),
                        &self.data_dir,
                        &self.target,
                        preloaded,
                    )
                    .block_on();
                    self.state = Some(state);
                }
            }
        }
        if let Some(ref state) = self.state {
            // ポインタキャプチャの同期: 探索中 (Standard・UI 非表示・動画なし)
            // のみキャプチャし、それ以外では解放してカーソルを出す。
            // メニュー層は PlayMode だけではない: キャラメイク・
            // メッセージ・Pip-Boy・ポーズ・V.A.T.S. 選択中も
            // カーソルを出す (実機では MenuMode 中は常に
            // ポインタが表示され、選択肢を指せる)。
            let want_capture = state.camera_mode == CameraMode::Standard
                && !state.mode.is_ui_active()
                && state.bink_player.is_none()
                && !state.game.chargen_menu.is_active()
                && state.game.vm.show_messages.is_empty()
                && !state.pipboy.open
                && !state.pause_menu.open
                && !state.vats.is_selecting();
            if want_capture != self.cursor_captured {
                if want_capture {
                    let grabbed = state
                        .window
                        .set_cursor_grab(CursorGrabMode::Locked)
                        .or_else(|_| state.window.set_cursor_grab(CursorGrabMode::Confined));
                    if grabbed.is_ok() {
                        state.window.set_cursor_visible(false);
                        self.cursor_captured = true;
                    }
                } else {
                    let _ = state.window.set_cursor_grab(CursorGrabMode::None);
                    state.window.set_cursor_visible(true);
                    self.cursor_captured = false;
                }
            }
            state.window.request_redraw();
        } else if let Some(window) = self.loading_window.as_ref() {
            window.request_redraw();
        }
    }
}
