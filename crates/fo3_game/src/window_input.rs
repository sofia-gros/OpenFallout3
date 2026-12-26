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

/// ワールド作動 (Activate キー) の入力を通すかの判定。
///
/// 通すのは「Bink 再生中でない」かつ「移動コントロール有効」の
/// ときだけ。chargen 状態 (SetInCharGen) は判定に入れない:
/// 原典の SetInCharGen はレベルアップ抑止専用 (CG00/CG01 の
/// 実スクリプトのコメント "no leveling during chargen" が明言)
/// で、DisablePlayerControls の 7 区分にも作動の区分は無い。
/// CG01 自身が chargen 中の作動を要求する
/// (CG01PlaypenGateSCRIPT / CG01SpecialBookSCRIPT の
/// OnActivate。SetInCharGen 0 は CG04 ステージ 200 の
/// Result Script の 1 箇所にしか現れない)。旧判定は
/// `!in_chargen` を含み、実機セッション
/// (evidence/2026-12-17/fo3_game-wip-2203.log) で CG01 の
/// プレイペンゲートが開かず進行停止するバグだった
/// (KeyE 入力多数に対し [インタラクト実行] が 0 件)。
pub(crate) fn world_activate_allowed(bink_active: bool, movement_enabled: bool) -> bool {
    !bink_active && movement_enabled
}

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
/// 解決規則は中核の `GameState::resolve_message` (EDID マップ →
/// 16 進 FormID → MESG マップ) に一本化した。解決できない場合は
/// None。
fn front_message_button_count(state: &GameSession) -> Option<usize> {
    let msg_id = state.game.vm.show_messages.first()?;
    state
        .game
        .resolve_message(msg_id)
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
            // V.A.T.S. 選択中はホイールで対象を切り替える
            // (出荷 vats_menu.xml の wheelable 契約)。
            if crate::vats_input::handle_vats_wheel(state, zoom_amount) {
                state.window.request_redraw();
                return;
            }
            // Pip-Boy 表示中はホイールでリスト選択を上下する。
            if state.pipboy.open {
                if zoom_amount > 0.0 {
                    state.pipboy.select_prev();
                } else if zoom_amount < 0.0 {
                    state.pipboy.select_next();
                }
                state.window.request_redraw();
                return;
            }
            // コンテナメニュー表示中はホイールでリスト選択／個数を上下する。
            if crate::container_input::handle_container_wheel(state, zoom_amount) {
                state.window.request_redraw();
                return;
            }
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
                    // 診断ダンプはモーダル UI (会話・メッセージ・Pip-Boy・ポーズ等) の
                    // 早期 return より前で捕捉し、どの状態でも必ずログ出力する。
                    if key == KeyCode::Insert {
                        dump_actor_diag(state);
                        state.window.request_redraw();
                        return;
                    }
                }
                // キャラクター作成メニュー (RaceSexMenu / NameMenu) のキー・テキスト入力
                // 表示中は全ての押下キーをメニュー側で消費する (原典の
                // MenuMode 契約: メニューが開いている間ワールド側の
                // 押下端アクションは発火しない)。以前は
                // handle_chargen_key が true を返したキーだけを
                // 消費していたため、名前入力中の通常文字 (例: V) が
                // 素通りして V.A.T.S. 入場などのワールド操作を
                // 誤発火させていた (SHELL-E2E run3 で実測)。
                if pressed && state.game.chargen_menu.is_active() {
                    if let Some(text) = &event.text {
                        for c in text.chars() {
                            crate::chargen_menu::handle_chargen_char(
                                &mut state.game.chargen_menu,
                                c,
                            );
                        }
                    }
                    crate::chargen_menu::handle_chargen_key(
                        &mut state.game.chargen_menu,
                        key,
                        &mut state.game.vm,
                    );
                    state.window.request_redraw();
                    return;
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
                                    activate_message_button(state, idx);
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
                            }
                        }
                    }
                    // メッセージ表示中はモーダル: 対象外のキーも
                    // ワールド側へ素通りさせない (キャラメイク側と
                    // 同じ契約。素通りすると V で V.A.T.S. が誤発火
                    // するなど同形の不整合になる)。
                    state.window.request_redraw();
                    return;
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

                // V.A.T.S. 選択中はキー操作を V.A.T.S. 側で全て消費する
                // (対象/部位切替・予約・確定・取消し。ワールドは静止)。
                if pressed && state.vats.is_selecting() {
                    crate::vats_input::handle_vats_key(state, key);
                    state.window.request_redraw();
                    return;
                }

                // コンテナメニュー表示中はキー操作をコンテナ側で
                // 全て消費する (受け渡しは GameState ごと処理する)。
                if pressed && matches!(state.mode, PlayMode::Container(_)) {
                    crate::container_input::handle_container_key(state, key);
                    crate::container_input::settle_container_close(state);
                    state.window.request_redraw();
                    return;
                }

                if pressed && state.mode.is_ui_active() {
                    let was_ui_active = state.mode.is_ui_active();
                    state.mode.handle_key_with_vm(key, &mut state.game.vm);
                    if was_ui_active && !state.mode.is_ui_active() {
                        state.unbind_ui();
                    }
                    // UI (会話・ターミナル等) 表示中はモーダル:
                    // ハンドラが使わないキーもワールド側の押下端
                    // アクションへ素通りさせない (同形の不整合の
                    // 予防。原典では UI 表示中に V.A.T.S. 等の
                    // ワールド操作は入らない)。
                    state.window.request_redraw();
                    return;
                }

                // ポーズメニュー表示中はキー操作をポーズ側で全て
                // 消費する (Pip-Boy 表示中と同じ契約)。セーブ／
                // ロード／終了の実行だけはセッション操作として
                // ここで結ぶ。
                if state.pause_menu.open {
                    if pressed {
                        let player_dead = fo3_engine::hud_state::player_vitals(&state.game)
                            .hp_fraction()
                            <= 0.0;
                        let action = crate::pause_menu::handle_pause_key(
                            &mut state.pause_menu,
                            &mut state.game,
                            key,
                            player_dead,
                        );
                        apply_pause_action(state, platform, action);
                    }
                    state.window.request_redraw();
                    return;
                }

                // キーマネージャーの押下状態更新
                state.input_manager.handle_key_event(key, pressed);

                // キャラクタ移動・姿勢入力の同期 (実機 DisablePlayerControls 反映)。
                // Pip-Boy 表示中は原典どおり移動入力を受け付けない。
                let can_move = state.game.vm.player_controls.movement
                    && !state.pipboy.open
                    && !state.pause_menu.open;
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
                // 戦闘入力の保持同期 (S-PLR-4/5/6)。攻撃駆動は中核が
                // 毎フレーム解釈するため、殻は保持状態だけを渡す。
                // ブロックはマウス右と LeftAlt の併用割当 (実機
                // FalloutPrefs) のため、キー側は key_block に分ける。
                state.input.key_block = can_move
                    && state
                        .input_manager
                        .is_action_down(crate::input::GameAction::Block);
                state.input.ready_weapon_down = state
                    .input_manager
                    .is_action_down(crate::input::GameAction::ReadyWeapon);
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
                                if world_activate_allowed(
                                    state.bink_player.is_some(),
                                    state.game.vm.player_controls.movement,
                                ) {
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
                                // V: V.A.T.S. の入場/取消しトグル。
                                // 選択中の V は選択中ブランチが消費する
                                // ため、ここへ来るのは非アクティブ時と
                                // 再生中のみ (再生中の取消しは原典に
                                // 無いため、再生中は何もしない)。
                                if !state.vats.is_active() {
                                    if !state
                                        .game
                                        .vats_enter(&mut state.vats)
                                    {
                                        println!("[V.A.T.S.] 対象が視界にいないため入場できません");
                                    }
                                }
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::Grab) => {
                                println!("[Grab] Z キー (つかみは未接続)");
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::Block) => {
                                // 保持状態は上の同期で中核へ渡る (S-PLR-6)。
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
                                // ホットキー: Pip-Boy で割り当てたアイテムを
                                // 装備/使用する (S-MF-1、配線層が実処理)。
                                let slot = match a {
                                    crate::input::GameAction::Hotkey1 => 0,
                                    crate::input::GameAction::Hotkey2 => 1,
                                    crate::input::GameAction::Hotkey3 => 2,
                                    crate::input::GameAction::Hotkey4 => 3,
                                    crate::input::GameAction::Hotkey5 => 4,
                                    crate::input::GameAction::Hotkey6 => 5,
                                    crate::input::GameAction::Hotkey7 => 6,
                                    _ => 7,
                                };
                                crate::pipboy_wiring::equip::activate_hotkey(
                                    &mut state.game,
                                    slot,
                                );
                            }
                            crate::input::InputCommand::Game(crate::input::GameAction::PipBoy) => {
                                // Tab: PlayMode の UI が開いていれば従来どおり
                                // それを閉じ、そうでなければ Pip-Boy を開く
                                // (閉じる側は表示中ブランチが処理する)。
                                // 開閉の許可判定と実データ供給は配線層が担う。
                                if state.mode.is_ui_active() {
                                    state.set_play_mode(PlayMode::Exploring, None);
                                } else {
                                    // Pip-Boy を開いた時点で、ボタン無しの Pip-Boy チュートリアルメッセージ
                                    // (CGTutorialPipboy = 0x0009871A 等) を即時消去する。
                                    state.game.vm.show_messages.retain(|id| {
                                        !id.eq_ignore_ascii_case("CGTutorialPipboy")
                                            && !id.eq_ignore_ascii_case("0009871A")
                                    });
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
                            crate::input::InputCommand::Debug(
                                crate::input::DebugAction::DumpActorDiag,
                            ) => {
                                dump_actor_diag(state);
                            }
                            _ => {}
                        }
                    } else if key == KeyCode::Escape {
                        // ESC: 探索中はポーズメニュー (PauseMenu) を
                        // 開く。それ以外の文脈では従来どおり終了する。
                        if matches!(state.mode, PlayMode::Exploring) {
                            state.pause_menu.set_open(&mut state.game, true);
                            println!("[PauseMenu] 開きました");
                            state.window.request_redraw();
                        } else {
                            platform.exit();
                        }
                    }
                }
            }
            state.window.request_redraw();
        }
        _ => {}
    }
}

/// Insert キーで実行中シーンのアクター・監督官メッシュ・トリガー距離をダンプする。
fn dump_actor_diag(state: &mut GameSession) {
    let cc = &state.game.player.character_controller;
    let feet = cc.feet_position();
    let height = 2.0 * cc.feet_offset();
    let radius = cc.radius;
    let yaw = state.game.player.player_camera.yaw;
    let cg02 = state.game.vm.quest_manager.get_stage(fo3_esm::FormId(0x00014E84));
    let mode_name = match &state.mode {
        PlayMode::Exploring => "Exploring",
        PlayMode::Dialog(_) => "Dialog",
        PlayMode::Terminal(_) => "Terminal",
        PlayMode::Lockpick(_) => "Lockpick",
        PlayMode::Hacking(_) => "Hacking",
        PlayMode::Container(_) => "Container",
    };
    let can_move = state.game.vm.player_controls.movement;
    let cell = state
        .game
        .current_cell
        .as_ref()
        .map(|c| format!("{} (0x{:08X})", c.edid, c.form_id.0))
        .unwrap_or_else(|| "None".to_string());
    println!(
        "\n[DiagDump] cell={cell} mode={mode_name} move={can_move} player_feet=({:.1}, {:.1}, {:.1}) h={height:.1} r={radius:.1} yaw={yaw:.3} ({:.1} deg) CG02={cg02}",
        feet.x, feet.y, feet.z, yaw.to_degrees()
    );
    for tv in &state.game.ai.trigger_volumes {
        let d = tv.center.distance(feet);
        if d <= 400.0 {
            let inside = tv.intersects(feet, height, radius);
            println!(
                "  [TV] 0x{:08X} center=({:.1},{:.1},{:.1}) dist={d:.1} inside={inside} shape={:?} stay={} enter={} leave={}",
                tv.refr.0, tv.center.x, tv.center.y, tv.center.z, tv.shape, tv.has_stay, tv.has_enter, tv.has_leave
            );
        }
    }
    for a in &state.scene.actors {
        let lower = a.name.to_ascii_lowercase();
        let d = a.world_transform.translation.distance(feet);
        let interesting = d <= 600.0
            || lower.contains("overseer")
            || lower.contains("dad")
            || lower.contains("butch")
            || lower.contains("jonas")
            || lower.contains("andy");
        if !interesting {
            continue;
        }
        let ai_st = state.game.ai.actors.get(&fo3_esm::FormId(a.form_id));
        let pack = ai_st.and_then(|s| s.current_package).map(|f| format!("0x{:08X}", f.0));
        let furn = ai_st.and_then(|s| s.furniture.as_ref()).map(|f| {
            format!("{:?}@0x{:08X}:m{}", f.phase, f.chair.0, f.marker_index)
        });
        let clip = a
            .anim_player
            .as_ref()
            .map(|p| format!("{} ({:.2}/{:.2}s cyc={})", p.clip.name, p.current_time, p.clip.duration, p.clip.cycle_type))
            .unwrap_or_else(|| "None".to_string());
        let p = a.world_transform.translation;
        println!(
            "  [ACT] 0x{:08X} {:?} pos=({:.1},{:.1},{:.1}) d={d:.1} s={:.2} pack={pack:?} furn={furn:?} clip={clip}",
            a.form_id, a.name, p.x, p.y, p.z, a.world_transform.scale
        );
        if lower.contains("overseer") {
            for sm in &a.anim_skin_meshes {
                let m = &state.scene.meshes[sm.mesh_index];
                println!(
                    "    [SKIN] [{}] {:?} vis={} trans={} ds={} blend={:?} c=({:.1},{:.1},{:.1})",
                    sm.mesh_index, m.name, m.is_visible, m.is_transparent, m.double_sided, m.blend_funcs,
                    m.world_center.x, m.world_center.y, m.world_center.z
                );
            }
            for rm in &a.anim_rigid_meshes {
                let m = &state.scene.meshes[rm.mesh_index];
                println!(
                    "    [RIGID] [{}] {:?} bone={:?} vis={} trans={} ds={} blend={:?} c=({:.1},{:.1},{:.1})",
                    rm.mesh_index, m.name, rm.bone_name, m.is_visible, m.is_transparent, m.double_sided, m.blend_funcs,
                    m.world_center.x, m.world_center.y, m.world_center.z
                );
            }
        }
    }
    let _ = std::io::Write::flush(&mut std::io::stdout());
    state.hud_notifications.enqueue(
        "[DiagDump] 診断ログを出力しました".to_string(),
        None,
        state.game.frame_count,
    );
}

/// ポーズ項目の実行結果をセッション操作へ結ぶ (キー経路と
/// マウス経路の共通処理)。
pub fn apply_pause_action(
    state: &mut GameSession,
    platform: &mut dyn PlatformBackend,
    action: crate::pause_menu::PauseAction,
) {
    match action {
        crate::pause_menu::PauseAction::Save => {
            state.quick_save();
        }
        crate::pause_menu::PauseAction::Load => {
            state.quick_load();
            state.pause_menu.set_open(&mut state.game, false);
            println!("[PauseMenu] 閉じました (ロード)");
        }
        crate::pause_menu::PauseAction::Settings => {
            println!("[PauseMenu] 設定は未接続です (S-GUI-24)");
        }
        crate::pause_menu::PauseAction::Quit => {
            platform.exit();
        }
        _ => {}
    }
}

/// 先頭メッセージのボタンを選ぶ (キー経路とマウス経路の
/// 共通処理)。メッセージを除去し、GetButtonPressed へ通知する。
pub fn activate_message_button(state: &mut GameSession, idx: usize) {
    state.game.vm.show_messages.remove(0);
    state.game.vm.set_button_pressed(idx as i32);
    println!("[MessageMenu] ボタン選択: {} -> GetButtonPressed", idx);
}

/// メニュー表示中のマウス移動 (ホバーで選択を合わせる)。
/// 対象は会話トピック・ポーズ項目・キャラメイク行。
/// メッセージには選択状態が無いため対象外。
/// キャラメイクのポインタ座標をクリックゾーンの座標空間へ写す。
/// 装置提示中はゾーンが原典キャンバス空間 (1280×1050) で登録され、
/// 実窓ピクセルとは一致しないため、提示器の逆引き (画面ジオメトリ
/// の UV 経由) で変換する。装置提示でない場合は従来どおり素通し。
fn chargen_pointer_pos(state: &GameSession, x: f32, y: f32) -> (f32, f32) {
    if let Some(presenter) = state.projector_presenter.as_ref() {
        let size = state.window.inner_size();
        if let Some(canvas) =
            presenter.canvas_from_window(x, y, size.width as f32, size.height as f32)
        {
            return canvas;
        }
    }
    (x, y)
}

pub fn handle_menu_mouse_move(state: &mut GameSession, x: f32, y: f32) {
    // Pip-Boy: ホバーしたリスト行へ選択を合わせる。
    if state.pipboy.open {
        let size = state.window.inner_size();
        if let Some(presenter) = state.pipboy_presenter.as_mut() {
            if let Some(crate::pipboy_presenter::PipBoyHit::Row(idx)) =
                presenter.hit_test(&state.pipboy, x, y, size.width as f32, size.height as f32)
            {
                state.pipboy.selection = idx;
            }
        }
        return;
    }
    // コンテナ: ホバーしたペイン・行へ選択を合わせる。
    if matches!(state.mode, PlayMode::Container(_)) {
        crate::container_input::handle_container_mouse_move(state, x, y);
        return;
    }
    // 会話: トピックのホバーで選択を移す (提示器の
    // ハイライトは選択行に追随する)。
    if matches!(state.mode, PlayMode::Dialog(_)) {
        if let Some(presenter) = state.dialog_presenter.as_mut() {
            if let Some(idx) = presenter.topic_at(x, y) {
                if let PlayMode::Dialog(dialog) = &mut state.mode {
                    dialog.selected_index = idx;
                }
            }
        }
        return;
    }
    // ポーズ: 項目のホバーで選択を移す。
    if state.pause_menu.open {
        let size = state.window.inner_size();
        if let Some(presenter) = state.pause_presenter.as_mut() {
            if let Some(idx) = presenter.entry_at(x, y, size.width as f32, size.height as f32) {
                state.pause_menu.selected = idx;
            }
        }
        return;
    }
    // キャラメイク: 提示器が登録した領域の行へフォーカスを
    // 移す (値の増減や決定はクリックでのみ行う)。
    if state.game.chargen_menu.is_active() {
        let (x, y) = chargen_pointer_pos(state, x, y);
        if let Some(zone) = state.game.chargen_menu.zone_at(x, y) {
            use fo3_engine::chargen_menu::ChargenClickAction;
            match zone.action {
                ChargenClickAction::Focus(row)
                | ChargenClickAction::Adjust(row, _)
                | ChargenClickAction::Activate(row) => {
                    state.game.chargen_menu.focus_row(row);
                }
                ChargenClickAction::Back => state.game.chargen_menu.focus_back(),
                ChargenClickAction::Next => state.game.chargen_menu.focus_next(),
            }
        }
    }
}

/// メニュー表示中の左クリック。いずれかのメニュー層が
/// 消費したら true を返す (ワールド側へ通さない)。
/// 優先順はキー経路と同じ: メッセージ → キャラメイク →
/// ポーズ → 会話。
pub fn handle_menu_mouse_click(
    state: &mut GameSession,
    platform: &mut dyn PlatformBackend,
) -> bool {
    let Some((x, y)) = state.input.last_mouse_pos else {
        return false;
    };
    let (x, y) = (x as f32, y as f32);

    // メッセージ: ボタンのクリックで選択。ボタンの無い
    // メッセージはクリックで閉じる (決定キーと同じ)。
    // ボタンがあるのに外れたクリックは何もしない。
    if !state.game.vm.show_messages.is_empty() {
        match front_message_button_count(state) {
            Some(buttons) if buttons > 0 => {
                let hit = state
                    .message_presenter
                    .as_mut()
                    .and_then(|p| p.button_at(x, y));
                if let Some(idx) = hit {
                    if idx < buttons {
                        activate_message_button(state, idx);
                    }
                }
            }
            _ => {
                state.game.vm.show_messages.remove(0);
                println!("[MessageMenu] メッセージを閉じました (クリック)");
            }
        }
        return true;
    }

    // キャラメイク: 提示器が登録した領域の動作を実行する。
    // 領域が無い (提示器が未対応) 場合は消費だけする
    // (ワールドへのクリック素通りを防ぐ)。
    if state.game.chargen_menu.is_active() {
        let (x, y) = chargen_pointer_pos(state, x, y);
        if let Some(zone) = state.game.chargen_menu.zone_at(x, y) {
            state
                .game
                .chargen_menu
                .apply_click(zone, &mut state.game.vm);
        }
        return true;
    }

    // Pip-Boy: 行クリックで選択＋装備/使用/選局、タブクリックでタブ切替、
    // 見出しクリックでページ循環。Pip-Boy 表示中はワールドへクリックを漏らさない。
    if state.pipboy.open {
        let size = state.window.inner_size();
        let hit = state
            .pipboy_presenter
            .as_mut()
            .and_then(|p| p.hit_test(&state.pipboy, x, y, size.width as f32, size.height as f32));
        if let Some(hit) = hit {
            use crate::pipboy_presenter::PipBoyHit;
            match hit {
                PipBoyHit::Row(idx) => {
                    state.pipboy.selection = idx;
                    crate::pipboy_wiring::activate_selection(&mut state.pipboy, &mut state.game);
                }
                PipBoyHit::Tab(tab_idx) => {
                    crate::pipboy_wiring::select_tab(&mut state.pipboy, tab_idx);
                }
                PipBoyHit::PageCycle => {
                    crate::pipboy_wiring::cycle_page(&mut state.pipboy, true);
                }
            }
        }
        return true;
    }

    // コンテナ: 行クリックで受け渡し、全取り/終了/個数指定ボタンをクリック実行。
    if matches!(state.mode, PlayMode::Container(_)) {
        crate::container_input::handle_container_mouse_click(state, x, y);
        crate::container_input::settle_container_close(state);
        return true;
    }

    // ポーズ: 項目のクリックで選択 + 決定。有効でない項目は
    // 選択だけ行い決定しない。
    if state.pause_menu.open {
        let size = state.window.inner_size();
        let hit = state
            .pause_presenter
            .as_mut()
            .and_then(|p| p.entry_at(x, y, size.width as f32, size.height as f32));
        if let Some(idx) = hit {
            state.pause_menu.selected = idx;
            let player_dead =
                fo3_engine::hud_state::player_vitals(&state.game).hp_fraction() <= 0.0;
            let entry = state.pause_menu.selected_entry();
            if crate::pause_menu::entry_enabled(entry, player_dead) {
                let action = crate::pause_menu::handle_pause_key(
                    &mut state.pause_menu,
                    &mut state.game,
                    KeyCode::Enter,
                    player_dead,
                );
                apply_pause_action(state, platform, action);
            }
        }
        return true;
    }

    // 会話: トピックのクリックで選択 + 決定。トピックの無い
    // 場所 (セリフ表示中を含む) のクリックは従来どおり
    // セリフ送り (Space と同じ)。
    if matches!(state.mode, PlayMode::Dialog(_)) {
        let hit = state
            .dialog_presenter
            .as_mut()
            .and_then(|p| p.topic_at(x, y));
        if let Some(idx) = hit {
            if let PlayMode::Dialog(dialog) = &mut state.mode {
                dialog.selected_index = idx;
            }
        }
        let was_ui_active = state.mode.is_ui_active();
        state
            .mode
            .handle_key_with_vm(KeyCode::Space, &mut state.game.vm);
        if was_ui_active && !state.mode.is_ui_active() {
            state.unbind_ui();
        }
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::world_activate_allowed;

    /// 実機ブロッカーの回帰固定: CG01 ステージ 10 の状態
    /// (Bink 終了、移動有効、chargen は立ったまま) で作動が
    /// 通ること。chargen は判定の入力に存在しない。
    #[test]
    fn activate_allowed_in_cg01_stage10_state() {
        assert!(world_activate_allowed(false, true));
    }

    /// Bink 再生中と移動無効時は従来どおり通さない。
    #[test]
    fn activate_blocked_by_bink_or_disabled_movement() {
        assert!(!world_activate_allowed(true, true));
        assert!(!world_activate_allowed(false, false));
        assert!(!world_activate_allowed(true, false));
    }
}
