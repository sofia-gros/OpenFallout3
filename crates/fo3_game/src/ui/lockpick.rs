//! # ロックピック画面 (LockPickMenu) の描画 (殻側)
//!
//! 状態と遷移は中核 (`fo3_engine::ui::lockpick`) が担い、本モジュール
//! はテキストバッチ生成だけを行う (Phase 3 Step 8 S8-7 で分離)。

use fo3_engine::ui::lockpick::LockpickUiState;

/// 画面をテキストバッチへ描画する。
pub fn render_to_batch(
state: &LockpickUiState,
    batch: &mut fo3_render::TextBatch,
    font: &fo3_render::BitmapFont,
    screen_w: f32,
    screen_h: f32,
) {
    use fo3_render::ui_colors;

    batch.add_rect(0.0, 0.0, screen_w, screen_h, [0.02, 0.02, 0.03, 0.92]);

    let pad_x = (screen_w * 0.08).max(30.0);
    let top = 60.0;
    batch.add_text(
        font,
        "LOCKPICK",
        pad_x,
        top,
        1.4,
        ui_colors::TERMINAL_GREEN,
    );
    batch.add_text(
        font,
        &format!("TARGET: {}", state.target_name),
        pad_x,
        top + 35.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );
    let level_label = match fo3_ui::lock_band(state.lock_level as i32, &state.settings) {
        0 => "VERY EASY",
        1 => "EASY",
        2 => "AVERAGE",
        3 => "HARD",
        4 => "VERY HARD",
        _ => "IMPOSSIBLE",
    };
    batch.add_text(
        font,
        &format!(
            "LOCK LEVEL: {} [{}]  SKILL: {}",
            state.lock_level, level_label, state.player_skill
        ),
        pad_x,
        top + 65.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );
    batch.add_text(
        font,
        &format!("PICK HEALTH: {}%", state.session.pick_health_percent()),
        pad_x,
        top + 95.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );
    batch.add_text(
        font,
        &format!("BOBBY PINS: {}", state.pins_remaining),
        pad_x,
        top + 125.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );
    // ピック位置とシリンダ角の簡易ゲージ
    let gauge_y = top + 170.0;
    let gauge_w = (screen_w - pad_x * 2.0).max(100.0);
    batch.add_rect(pad_x, gauge_y, gauge_w, 10.0, [0.15, 0.2, 0.15, 1.0]);
    let pick_x = pad_x + gauge_w * state.session.pick_position.clamp(0.0, 1.0);
    batch.add_rect(pick_x - 2.0, gauge_y - 6.0, 4.0, 22.0, [0.9, 0.9, 0.6, 1.0]);
    batch.add_text(
        font,
        &format!(
            "CYLINDER: {:.0} DEG  FORCE LOCK [{}%]",
            state.session.cylinder_deg,
            state.force_lock_chance_percent()
        ),
        pad_x,
        gauge_y + 30.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );
    batch.add_text(
        font,
        "A/D: MOVE PICK   E: TORQUE   F: FORCE LOCK   ESC: EXIT",
        pad_x,
        gauge_y + 65.0,
        1.0,
        ui_colors::TERMINAL_GREEN,
    );
}
