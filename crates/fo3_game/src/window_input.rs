//! # ウィンドウ入力イベント処理サブモジュール
//!
//! Winit ウィンドウイベント (キーボード、マウスホイール、Pip-Boy メニュー、
//! キャラメイク入力、デバッグキー) の処理を担当する。
//!
//! 参照元: `Gamebryo 2.6 NiInputSystem`, `app.rs:WindowEvent`

use crate::app::{GameSession, PlayMode};
use crate::platform::PlatformBackend;
use crate::types::CameraMode;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

/// 一人称 ⇄ 三人称の視点切替 (F キー / マウス中ボタン共通)。
pub fn toggle_pov(state: &mut GameSession) {
    if state.game.vm.player_controls.pov {
        state.game.player.player_camera.toggle_view_mode();
        if let Some(ref mut player) = state.game.player.player_actor {
            player.set_view_mode(state.game.player.player_camera.mode, &mut state.scene.meshes);
        }
        println!(
            "[視点切替] 現在の視点モード: {:?}",
            state.game.player.player_camera.mode
        );
    }
}

/// 表示中メッセージ (`vm.show_messages` の先頭) のボタン数を解決する。
///
/// スクリプトからの積まれ方は経路で異なる: SCDA 経由は FormID の
/// 16 進文字列、テキスト経路は EDID。描画側 (`app/render.rs`) と
/// 同じ解決規則 (EDID マップ → 16 進 FormID → MESG マップ) で引く。
/// 解決できない場合は None。
fn front_message_button_count(state: &GameSession) -> Option<usize> {
    let msg_id = state.game.vm.show_messages.first()?;
    state
        .game
        .master_context
        .mesg_edid_map
        .get(&msg_id.to_ascii_uppercase())
        .and_then(|fid| state.game.master_context.mesg_map.get(fid))
        .or_else(|| {
            let hex_str = msg_id.trim_start_matches("0x").trim_start_matches("0X");
            u32::from_str_radix(hex_str, 16)
                .ok()
                .and_then(|val| state.game.master_context.mesg_map.get(&fo3_esm::FormId(val)))
        })
        .map(|mesg| mesg.buttons.len())
}

/// ウィンドウの入力イベント (マウスホイール、キーボード) をディスパッチ処理する。
/// 終了要求はプラットフォーム境界 (`PlatformBackend::exit`) 経由で行う。
pub fn handle_input_event(state: &mut GameSession, event: WindowEvent, platform: &mut dyn PlatformBackend) {
    match event {
        WindowEvent::MouseWheel { delta, .. } => {
            let zoom_amount = match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.05,
            };
            if state.camera_mode == CameraMode::Standard {
                if state.game.vm.player_controls.pov {
                    state.game.player.player_camera.zoom(zoom_amount);
                    if let Some(ref mut player) = state.game.player.player_actor {
                        player.set_view_mode(
                            state.game.player.player_camera.mode,
                            &mut state.scene.meshes,
                        );
                    }
                }
            } else {
                state.camera.zoom(zoom_amount);
            }
            state.window.request_redraw();
        }
        WindowEvent::KeyboardInput { event, .. } => {
            let pressed = event.state == ElementState::Pressed;
            if let PhysicalKey::Code(key) = event.physical_key {
                if pressed {
                    println!("[INPUT:KEY] {:?}", key);
                }
                // キャラクター作成メニュー (RaceSexMenu / NameMenu) のキー・テキスト入力
                if pressed && state.game.chargen_menu.is_active() {
                    if let Some(text) = &event.text {
                        for c in text.chars() {
                            crate::chargen_menu::handle_chargen_char(
                                &mut state.game.chargen_menu,
                                c,
                            );
                        }
                    }
                    if crate::chargen_menu::handle_chargen_key(
                        &mut state.game.chargen_menu,
                        key,
                        &mut state.game.vm,
                    ) {
                        state.window.request_redraw();
                        return;
                    }
                }

                // 実機メッセージダイアログ (MESG / ShowMessage) のボタン選択
                if pressed && !state.game.vm.show_messages.is_empty() {
                    match front_message_button_count(state) {
                        Some(buttons) if buttons > 0 => {
                            let btn_idx = match key {
                                KeyCode::Digit1 | KeyCode::Numpad1 => Some(0),
                                KeyCode::Digit2 | KeyCode::Numpad2 => Some(1),
                                KeyCode::Digit3 | KeyCode::Numpad3 => Some(2),
                                KeyCode::Digit4 | KeyCode::Numpad4 => Some(3),
                                _ => None,
                            };
                            if let Some(idx) = btn_idx {
                                if idx < buttons {
                                    state.game.vm.show_messages.remove(0);
                                    state.game.vm.set_button_pressed(idx as i32);
                                    println!(
                                        "[MessageMenu] ボタン選択: {} -> GetButtonPressed",
                                        idx
                                    );
                                    state.window.request_redraw();
                                    return;
                                }
                            }
                        }
                        _ => {
                            // ボタンの無いメッセージ (および解決できない
                            // メッセージ) は決定キーで閉じる。ボタン押下と
                            // しては数えないため GetButtonPressed へは
                            // 通知しない (未押下 = -1 のまま)。
                            if matches!(
                                key,
                                KeyCode::Enter
                                    | KeyCode::NumpadEnter
                                    | KeyCode::Space
                                    | KeyCode::KeyE
                            ) {
                                state.game.vm.show_messages.remove(0);
                                println!("[MessageMenu] メッセージを閉じました");
                                state.window.request_redraw();
                                return;
                            }
                        }
                    }
                }

                // Pip-Boy 表示中はキー操作を Pip-Boy 側で全て消費する
                // (原典では Pip-Boy が開いている間ワールド操作は入らない)。
                // 閉じる操作 (Tab) もこの経路で処理する。
                if pressed && state.pipboy.open {
                    crate::pipboy_wiring::handle_pipboy_key(
                        &mut state.pipboy,
                        &mut state.game,
                        key,
                    );
                    state.window.request_redraw();
                    return;
                }

                if pressed && state.mode.is_ui_active() {
                    let was_ui_active = state.mode.is_ui_active();
                    let handled = state.mode.handle_key_with_vm(key, &mut state.game.vm);
                    if was_ui_active && !state.mode.is_ui_active() {
                        state.unbind_ui();
                    }
                    if handled {
                        state.window.request_redraw();
                        return;
                    }
                }

                // キーマネージャーの押下状態更新
                state.input_manager.handle_key_event(key, pressed);

                // キャラクタ移動・姿勢入力の同期 (実機 DisablePlayerControls 反映)。
                // Pip-Boy 表示中は原典どおり移動入力を受け付けない。
                let can_move =
                    state.game.vm.player_controls.movement && !state.pipboy.open;
                state.input.key_forward = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::Forward);
                state.input.key_backward = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::Backward);
                state.input.key_left = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::StrafeLeft);
                state.input.key_right = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::StrafeRight);
                state.input.key_jump = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::Jump);
                // しゃがみは移動カテゴリに加えて Sneaking カテゴリ
                // (DisablePlayerControls 第6引数) でも遮断される。
                state.input.key_sneak = can_move
                    && state.game.vm.player_controls.sneaking
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::Sneak);
                // 移動が無効化されたら自動移動は即座に解除する
                // (PlayerController::update は auto_move をキー状態と独立に消費するため)。
                if !can_move && state.input.auto_move {
                    state.input.auto_move = false;
                    println!("[AutoMove] 解除 (移動操作の無効化)");
                }
                // 実機の走行規則: 実効走行 = 常時走行 (CapsLock, 既定 ON) XOR Shift。
                // 既定では走り、Shift を押すと歩く。常時走行 OFF では逆になる。
                let shift_down = state
                    .input_manager
                    .is_action_down(crate::input::GameAction::Run);
                state.input.key_run = state.input.always_run ^ shift_down;
                // 自動移動は後退入力で解除する (実機準拠)
                if state.input.auto_move
                    && state
                        .input_manager
                        .is_action_just_pressed(crate::input::GameAction::Backward)
                {
                    state.input.auto_move = false;
                    println!("[AutoMove] 解除 (後退入力)");
                }

                if pressed {
                    // Bink ムービー再生中: Esc / Space でスキップ (実機 BinkVideo は任意キーでスキップ可能)
                    if state.bink_player.is_some() {
                        if key == KeyCode::Escape || key == KeyCode::Space {
                            // BinkPlayer Drop が映像・音声 ffmpeg プロセスを終了する
                            state.bink_player = None;
                            state.bink_video_bind_group = None;
                            println!("[BinkPlayer] ムービーをスキップしました (Esc / Space)");
                            state.window.request_redraw();
                            return;
                        }
                    }

                    if let Some(action) = state.input_manager.get_action(key) {
                        match action {
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::Activate,
                            ) => {
                                // Bink ムービー再生中はワールド操作 (OnActivate 発火 / テレポート) を禁止する。
                                // ムービーは update() のシミュレーションと独立してウィンドウイベントで処理されるため、
                                // 再生中に E キーでゲーム状態が進むのを防ぐ。
                                if state.bink_player.is_none()
                                    && state.game.vm.player_controls.movement
                                    && !state.game.vm.in_chargen
                                {
                                    state.interact_or_teleport();
                                }
                            }
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::TogglePOV,
                            ) => {
                                toggle_pov(state);
                            }
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::AlwaysRun,
                            ) => {
                                state.input.always_run = !state.input.always_run;
                                println!(
                                    "[AlwaysRun] 常時走行: {}",
                                    if state.input.always_run { "ON" } else { "OFF" }
                                );
                            }
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::AutoMove,
                            ) => {
                                // 自動移動は移動操作の一部: DisablePlayerControls で
                                // 移動が無効化されている間はトグル自体を受け付けない。
                                if state.game.vm.player_controls.movement {
                                    state.input.auto_move = !state.input.auto_move;
                                    println!(
                                        "[AutoMove] 自動移動: {}",
                                        if state.input.auto_move { "ON" } else { "OFF" }
                                    );
                                }
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::Vats) => {
                                println!("[V.A.T.S.] V キー (ビューア側の VATS 画面は未接続)");
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::Grab) => {
                                println!("[Grab] Z キー (つかみは未接続)");
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::Block) => {
                                println!("[Block] 左Alt");
                            }
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::QuickSave,
                            ) => {
                                state.quick_save();
                            }
                            crate::input::InputCommand::Game(
                                crate::input::GameAction::QuickLoad,
                            ) => {
                                state.quick_load();
                            }
                            crate::input::InputCommand::Game(
                                a @ (crate::input::GameAction::Hotkey1
                                | crate::input::GameAction::Hotkey2
                                | crate::input::GameAction::Hotkey3
                                | crate::input::GameAction::Hotkey4
                                | crate::input::GameAction::Hotkey5
                                | crate::input::GameAction::Hotkey6
                                | crate::input::GameAction::Hotkey7
                                | crate::input::GameAction::Hotkey8),
                            ) => {
                                println!("[Hotkey] {:?} (ホットキー装備は未接続)", a);
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::PipBoy) => {
                                // Tab: PlayMode の UI が開いていれば従来どおり
                                // それを閉じ、そうでなければ Pip-Boy を開く
                                // (閉じる側は表示中ブランチが処理する)。
                                // 開閉の許可判定と実データ供給は配線層が担う。
                                if state.mode.is_ui_active() {
                                    state.set_play_mode(PlayMode::Exploring, None);
                                } else {
                                    crate::pipboy_wiring::toggle_pipboy(
                                        &mut state.pipboy,
                                        &mut state.game,
                                    );
                                }
                            }
                            crate::input::InputCommand::Debug(crate::input::DebugAction::Help) => {
                                println!("{}", state.input_manager.get_guide_text());
                            }
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::ToggleCollision,
                            ) => {
                                state.show_collision = !state.show_collision;
                                println!(
                                    "Havok コリジョン表示 [F2]: {}",
                                    if state.show_collision { "ON" } else { "OFF" }
                                );
                            }
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::ToggleFog,
                            ) => {
                                state.enable_fog = !state.enable_fog;
                                println!(
                                    "セル環境フォグ [F3]: {}",
                                    if state.enable_fog { "ON" } else { "OFF" }
                                );
                            }
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::ToggleHeadlight,
                            ) => {
                                state.headlight = !state.headlight;
                                println!(
                                    "ビューア補助ヘッドライト [F4]: {}",
                                    if state.headlight { "ON" } else { "OFF" }
                                );
                            }
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::ResetCamera,
                            ) => {
                                state
                                    .camera
                                    .focus(state.scene.bounds_center, state.scene.bounds_radius);
                                state.game.player.character_controller.position =
                                    state.scene.bounds_center + glam::Vec3::new(0.0, 0.0, 64.0);
                                state.game.player.vertical_velocity = 0.0;
                                println!("カメラ・スポーン位置再フォーカス [F7]");
                            }
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::ToggleFreeOrbit,
                            ) => {
                                state.camera_mode = match state.camera_mode {
                                    CameraMode::Standard => {
                                        println!("\n[カメラモード] F12: フリーオービットカメラ (全体俯瞰・回転周回) に切り替えました。");
                                        println!("  左ドラッグ: 回転, 右ドラッグ: 平行移動, ホイール: ズーム, F12: 実機カメラへ復帰");
                                        state.camera.target =
                                            state.game.player.character_controller.position;
                                        CameraMode::FreeOrbit
                                    }
                                    CameraMode::FreeOrbit => {
                                        println!("\n[カメラモード] F12: Fallout 3 実機標準プレイヤーカメラに復帰しました。");
                                        println!("  WASD: 移動, Space: ジャンプ, Ctrl: しゃがみ, E: 調べる, F / 中クリック: 視点切替, V: V.A.T.S.");
                                        state.game.player.character_controller.position =
                                            state.game.player.initial_spawn_point;
                                        state.game.player.vertical_velocity = 0.0;
                                        CameraMode::Standard
                                    }
                                };
                            }
                            _ => {}
                        }
                    } else if key == KeyCode::Escape {
                        platform.exit();
                    }
                }
            }
            state.window.request_redraw();
        }
        _ => {}
    }
}
