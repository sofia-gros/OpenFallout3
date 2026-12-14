//! winit イベントハンドラおよびアプリケーションループ (`App`)。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & winit イベントループ

use pollster::FutureExt;
use std::sync::{mpsc, Arc};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::types::CameraMode;
use super::{App, PreloadedGameData, ViewerState};

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() && self.loading_window.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("OpenFallout3 Viewer - Loading game data")
                .with_inner_size(PhysicalSize::new(1280, 720));
            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
            let (sender, receiver) = mpsc::sync_channel(1);
            let data_dir = self.data_dir.clone();
            std::thread::spawn(move || {
                let vfs = crate::init::initialize_vfs(&data_dir);
                let master_context = Arc::new(crate::init::initialize_master_context(&data_dir));
                let _ = sender.send(PreloadedGameData { vfs, master_context });
            });
            self.loading_window = Some(window.clone());
            self.preload_receiver = Some(receiver);
            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if self.state.is_none() {
            if matches!(event, WindowEvent::CloseRequested) {
                event_loop.exit();
            }
            return;
        }
        let state = match self.state.as_mut() {
            Some(s) => s,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                state.resize(physical_size);
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                state.update();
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
                    Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                    Err(e) => eprintln!("レンダリングエラー: {:?}", e),
                }
            }
            WindowEvent::MouseInput {
                button,
                state: btn_state,
                ..
            } => {
                let pressed = btn_state == ElementState::Pressed;
                if pressed && button == MouseButton::Left && state.mode.is_ui_active() {
                    let _ = state
                        .mode
                        .handle_key_with_vm(winit::keyboard::KeyCode::Space, &mut state.game.vm);
                }
                // 実機デフォルトのマウス割当 (FalloutPrefs.ini [Controls]):
                // 左 = Use (使用/攻撃)、右 = Block、中 = TogglePOV。
                if pressed
                    && !state.mode.is_ui_active()
                    && state.controller.camera_mode == CameraMode::Standard
                {
                    match button {
                        MouseButton::Left => {
                            // 実機 Use (攻撃): Bink 再生中・戦闘操作禁止・
                            // キャラメイク中は発火しない (Activate と同じ
                            // ガード方針。fight は戦闘操作の可否フラグ)。
                            if state.bink_player.is_none()
                                && state.game.vm.player_controls.fight
                                && !state.game.vm.in_chargen
                            {
                                state.player_attack();
                            }
                        }
                        MouseButton::Right => {
                            println!("[Block] 右クリック");
                        }
                        MouseButton::Middle => {
                            crate::window_input::toggle_pov(state);
                        }
                        _ => {}
                    }
                }
                match button {
                    MouseButton::Left => state.controller.left_mouse_down = pressed,
                    MouseButton::Right => state.controller.right_mouse_down = pressed,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                // Standard モードの視線操作はポインタキャプチャ下の
                // device_event (MouseMotion) で処理する (実機準拠)。
                // ここはフリーオービット (F12 デバッグ) のドラッグ操作専用。
                if state.mode.is_ui_active() {
                    state.controller.last_mouse_pos = Some((position.x, position.y));
                    return;
                }
                if state.controller.camera_mode == CameraMode::FreeOrbit {
                    if let Some((last_x, last_y)) = state.controller.last_mouse_pos {
                        let dx = (position.x - last_x) as f32;
                        let dy = (position.y - last_y) as f32;
                        if state.controller.left_mouse_down {
                            state.controller.camera.rotate(dx, dy);
                            state.window.request_redraw();
                        } else if state.controller.right_mouse_down {
                            state.controller.camera.pan(dx, dy);
                            state.window.request_redraw();
                        }
                    }
                }
                state.controller.last_mouse_pos = Some((position.x, position.y));
            }
            WindowEvent::MouseWheel { .. } | WindowEvent::KeyboardInput { .. } => {
                crate::window_input::handle_input_event(state, event, event_loop);
            }
            _ => {}
        }
    }

    /// デバイスレベルのマウス移動 (ポインタキャプチャ時の生デルタ)。
    /// 実機準拠: 探索中はボタン押下なしで視線が回る。感度は実機の
    /// fMouseSensitivity = 0.0018 rad/count (FalloutPrefs.ini 実測)。
    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            if let Some(state) = self.state.as_mut() {
                if state.controller.camera_mode == CameraMode::Standard
                    && !state.mode.is_ui_active()
                    && state.bink_player.is_none()
                    && state.game.vm.player_controls.looking
                {
                    const MOUSE_SENSITIVITY: f32 = 0.0018;
                    // The original heading angle grows with rightward mouse
                    // motion (turn right). The port camera yaw obeys
                    // psi = PI/2 - theta, so the yaw delta is passed negated.
                    // Pitch keeps the original sign (mouse down looks down).
                    state.controller.player_camera.rotate(
                        -(dx as f32) * MOUSE_SENSITIVITY,
                        dy as f32 * MOUSE_SENSITIVITY,
                    );
                    state.window.request_redraw();
                }
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let preloaded = self
                .preload_receiver
                .as_ref()
                .and_then(|receiver| receiver.try_recv().ok());
            if let Some(preloaded) = preloaded {
                self.preload_receiver = None;
                if let Some(window) = self.loading_window.as_ref() {
                    let state = ViewerState::new_with_preloaded(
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
            let want_capture = state.controller.camera_mode == CameraMode::Standard
                && !state.mode.is_ui_active()
                && state.bink_player.is_none();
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
