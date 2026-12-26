//! # コンテナメニューのキー入力 (殻側、S-GUI-22)
//!
//! 物理キーを中核 (`fo3_engine::ui::ContainerUiState`) の意味操作へ
//! 変換する。受け渡しはプレイヤー所持品とスクリプト VM の両方を
//! 要するため、`PlayMode::handle_key_with_vm` (VM のみ) では完結
//! せず、Pip-Boy と同じく入力ディスパッチ側で横取りして
//! `GameState` ごと処理する。
//!
//! キー対応の根拠: 出荷 `menus/container_menu.xml` の PC ボタン
//! 対応は `_PCButton_A = CM_TakeAllButton` (全取り) と
//! `_PCButton_E = CM_ExitButton` (終了)。項目の作動は原典では
//! リスト項目のクリック (タイル ID 15) であり、キーボードでは
//! 既存メニュー群と同じ Enter / Space を作動に充てる。個数指定中
//! (出荷 `menus/quantity_menu.xml`) は左右矢印が増減
//! (QM_DecreaseArrow / QM_IncreaseArrow)、A ボタン相当 (Enter) が
//! 確定 (QM_OKButton)、E ボタン相当 (Escape) が取消
//! (QM_CancelButton)。ペイン切替は Tab / 左右キーに充てる
//! (提示層の慣行。XML に PC キーの対応付けは無い)。

use winit::keyboard::KeyCode;

use fo3_engine::ui::container::ContainerPane;

use crate::app::GameSession;
use crate::ui::PlayMode;

/// コンテナメニュー表示中のキー 1 件を処理する。
/// 呼び出し側はモードが `PlayMode::Container` のときにだけ呼ぶ。
pub fn handle_container_key(state: &mut GameSession, key: KeyCode) {
    let PlayMode::Container(ref mut c) = state.mode else {
        return;
    };
    let game = &mut state.game;

    if c.pending.is_some() {
        match key {
            KeyCode::ArrowLeft | KeyCode::KeyA => c.adjust_quantity(-1),
            KeyCode::ArrowRight | KeyCode::KeyD => c.adjust_quantity(1),
            KeyCode::Enter | KeyCode::Space | KeyCode::KeyE => {
                c.confirm_quantity(&mut game.inventory, &mut game.vm);
            }
            KeyCode::Escape | KeyCode::KeyT => c.cancel_quantity(),
            _ => {}
        }
        return;
    }

    match key {
        KeyCode::KeyW | KeyCode::ArrowUp => c.select_up(&game.inventory),
        KeyCode::KeyS | KeyCode::ArrowDown => c.select_down(&game.inventory),
        KeyCode::Tab | KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::KeyD => {
            c.pane = match c.pane {
                ContainerPane::Player => ContainerPane::Container,
                ContainerPane::Container => ContainerPane::Player,
            };
        }
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
            let ctx = game.master_context.clone();
            c.activate_selected(&mut game.inventory, &mut game.vm, &ctx);
        }
        // 原典 XML _PCButton_A (A) および標準操作の R の両方で全取りを受け付ける。
        KeyCode::KeyA | KeyCode::KeyR => {
            let total = c.take_all(&mut game.inventory, &mut game.vm);
            println!("[コンテナ] 全取り: {total} 個を所持品へ移動しました");
        }
        // XML の _PCButton_E = 終了。
        KeyCode::Escape | KeyCode::KeyE => c.close(),
        _ => {}
    }
}

/// コンテナメニュー表示中のマウスホイール入力を処理する。
pub fn handle_container_wheel(state: &mut GameSession, delta: f32) -> bool {
    let PlayMode::Container(ref mut c) = state.mode else {
        return false;
    };
    let game = &mut state.game;
    if c.pending.is_some() {
        if delta > 0.0 {
            c.adjust_quantity(1);
        } else if delta < 0.0 {
            c.adjust_quantity(-1);
        }
    } else if delta > 0.0 {
        c.select_up(&game.inventory);
    } else if delta < 0.0 {
        c.select_down(&game.inventory);
    }
    true
}

/// コンテナメニュー表示中のマウスホバー (カーソル下のペインと行へフォーカスを合わせる)。
pub fn handle_container_mouse_move(state: &mut GameSession, x: f32, y: f32) {
    let PlayMode::Container(ref c) = state.mode else {
        return;
    };
    let feed = crate::container_presenter::build_feed(c, &state.game);
    let size = state.window.inner_size();
    let hit = state
        .container_presenter
        .as_mut()
        .and_then(|p| p.hit_test(&feed, x, y, size.width as f32, size.height as f32));
    if let PlayMode::Container(ref mut c) = state.mode {
        match hit {
            Some(crate::container_presenter::ContainerHit::PlayerRow(i)) => {
                c.pane = ContainerPane::Player;
                c.player_sel = i;
            }
            Some(crate::container_presenter::ContainerHit::ContainerRow(i)) => {
                c.pane = ContainerPane::Container;
                c.container_sel = i;
            }
            _ => {}
        }
    }
}

/// コンテナメニュー表示中の左クリック (行の受け渡し・全取り・終了・個数指定ボタン)。
pub fn handle_container_mouse_click(state: &mut GameSession, x: f32, y: f32) {
    let PlayMode::Container(ref c) = state.mode else {
        return;
    };
    let feed = crate::container_presenter::build_feed(c, &state.game);
    let size = state.window.inner_size();
    let hit = state
        .container_presenter
        .as_mut()
        .and_then(|p| p.hit_test(&feed, x, y, size.width as f32, size.height as f32));
    let Some(hit) = hit else {
        return;
    };
    let PlayMode::Container(ref mut c) = state.mode else {
        return;
    };
    let game = &mut state.game;
    use crate::container_presenter::ContainerHit;
    match hit {
        ContainerHit::PlayerRow(i) => {
            c.pane = ContainerPane::Player;
            c.player_sel = i;
            let ctx = game.master_context.clone();
            c.activate_selected(&mut game.inventory, &mut game.vm, &ctx);
        }
        ContainerHit::ContainerRow(i) => {
            c.pane = ContainerPane::Container;
            c.container_sel = i;
            let ctx = game.master_context.clone();
            c.activate_selected(&mut game.inventory, &mut game.vm, &ctx);
        }
        ContainerHit::TakeAll => {
            let total = c.take_all(&mut game.inventory, &mut game.vm);
            println!("[コンテナ] 全取り (クリック): {total} 個を所持品へ移動しました");
        }
        ContainerHit::Exit => c.close(),
        ContainerHit::QuantityDecrease => c.adjust_quantity(-1),
        ContainerHit::QuantityIncrease => c.adjust_quantity(1),
        ContainerHit::QuantityOk => {
            c.confirm_quantity(&mut game.inventory, &mut game.vm);
        }
        ContainerHit::QuantityCancel => c.cancel_quantity(),
    }
}

/// メニューが閉じていたら中身を保持して探索モードへ戻す。
/// キー処理の後に呼び出し側が毎回呼ぶ。
pub fn settle_container_close(state: &mut GameSession) {
    let closed = matches!(&state.mode, PlayMode::Container(c) if c.is_closed);
    if !closed {
        return;
    }
    if let PlayMode::Container(c) = std::mem::take(&mut state.mode) {
        let entries = c
            .items
            .into_iter()
            .map(|s| (s.form_id, s.count, s.name))
            .collect();
        state
            .game
            .vm
            .container_inventories
            .insert(c.refr_id, entries);
        println!("[コンテナ] メニューを閉じました");
    }
}
