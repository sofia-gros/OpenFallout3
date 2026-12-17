//! V.A.T.S. 選択中の入力配線 (殻側)。
//!
//! 原典の PC 操作 (出荷 vats_menu.xml の契約から):
//! - ホイール: 対象切替 (メニューが wheelable、対象フォーカスの
//!   矢印が両端に出る)。
//! - 部位の左クリック: その部位への攻撃を予約する。
//! - E: 確定 (accept_button の _PCButtonText = &-sPCMenuHintE;、
//!   ルート _PCButton_E が対応)。
//! - 右クリック: 取消し (return_button の _PCButtonText =
//!   &-sPCMenuHintRMB;、ルート _PCButton_B が対応)。中核側の
//!   規則は「予約があれば最後の 1 件を戻し、無ければ出る」。
//! - V: V.A.T.S. 自体のトグル (入場/取消し)。
//!
//! キーボードのみの等価操作 (ポートのメニュー規約に合わせた
//! 追加割当): A/D と ←/→ = 対象切替、W/S と ↑/↓ = 部位切替、
//! Space = 現在の部位を予約 (会話メニューの左クリック = Space
//! 送信と同じ規約)。

use crate::app::GameSession;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// V.A.T.S. 選択中のキー処理。処理したら true。
/// 選択中でなければ何もしない (false)。
pub fn handle_vats_key(state: &mut GameSession, key: KeyCode) -> bool {
    if !state.vats.is_selecting() {
        return false;
    }
    match key {
        KeyCode::KeyV => {
            state.game.vats_exit(&mut state.vats);
        }
        KeyCode::KeyE | KeyCode::Enter | KeyCode::NumpadEnter => {
            state.game.vats_accept(&mut state.vats);
        }
        KeyCode::KeyA | KeyCode::ArrowLeft => {
            state.game.vats_cycle_target(&mut state.vats, -1);
        }
        KeyCode::KeyD | KeyCode::ArrowRight => {
            state.game.vats_cycle_target(&mut state.vats, 1);
        }
        KeyCode::KeyW | KeyCode::ArrowUp => {
            state.game.vats_cycle_part(&mut state.vats, -1);
        }
        KeyCode::KeyS | KeyCode::ArrowDown => {
            state.game.vats_cycle_part(&mut state.vats, 1);
        }
        KeyCode::Space => {
            state.game.vats_queue_current(&mut state.vats);
        }
        _ => {}
    }
    true
}

/// V.A.T.S. 選択中のホイール処理 (対象切替)。処理したら true。
pub fn handle_vats_wheel(state: &mut GameSession, delta_y: f32) -> bool {
    if !state.vats.is_selecting() || delta_y == 0.0 {
        return false;
    }
    let dir = if delta_y > 0.0 { -1 } else { 1 };
    state.game.vats_cycle_target(&mut state.vats, dir);
    true
}

/// カーソル位置から部位ブラケットを引く (提示器が直近フレームで
/// 描いた矩形)。ヒットした部位 index を返す。
fn limb_at_cursor(state: &GameSession) -> Option<usize> {
    let (mx, my) = state.input.last_mouse_pos?;
    let (mx, my) = (mx as f32, my as f32);
    let presenter = state.vats_presenter.as_ref()?;
    presenter
        .limb_screen_rects
        .iter()
        .position(|&(x, y, w, h)| mx >= x && mx < x + w && my >= y && my < y + h)
}

/// V.A.T.S. 選択中のマウスボタン処理。処理したら true。
///
/// 左クリック: カーソル下の部位を選んで予約する (原典の
/// 部位クリック)。右クリック: 取消し 1 段 (中核の
/// `vats_cancel_step`)。
pub fn handle_vats_mouse(state: &mut GameSession, button: MouseButton) -> bool {
    if !state.vats.is_selecting() {
        return false;
    }
    match button {
        MouseButton::Left => {
            if let Some(idx) = limb_at_cursor(state) {
                state.vats.current_part = idx;
                state.game.vats_queue_current(&mut state.vats);
            }
        }
        MouseButton::Right => {
            state.game.vats_cancel_step(&mut state.vats);
        }
        _ => {}
    }
    true
}

/// V.A.T.S. 選択中のカーソル移動: カーソル下の部位を
/// フォーカス部位にする (原典のマウスオーバー選択)。
pub fn handle_vats_cursor(state: &mut GameSession) {
    if !state.vats.is_selecting() {
        return;
    }
    if let Some(idx) = limb_at_cursor(state) {
        if idx != state.vats.current_part {
            state.vats.current_part = idx;
        }
    }
}
