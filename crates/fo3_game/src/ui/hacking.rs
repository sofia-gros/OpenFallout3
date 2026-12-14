//! # ハッキング画面 (HackingMenu) の描画 (殻側)
//!
//! 状態と遷移は中核 (`fo3_engine::ui::hacking`) が担い、本モジュール
//! はテキストバッチ生成だけを行う (Phase 3 Step 8 S8-7 で分離)。

use fo3_engine::ui::hacking::HackingUiState;

/// 画面をテキストバッチへ描画する。
pub fn render_to_batch(
state: &HackingUiState,
    batch: &mut fo3_render::TextBatch,
    font: &fo3_render::BitmapFont,
    screen_w: f32,
    screen_h: f32,
) {
    use fo3_render::ui_colors;

    batch.add_rect(0.0, 0.0, screen_w, screen_h, [0.02, 0.03, 0.02, 0.92]);

    let pad_x = (screen_w * 0.08).max(30.0);
    let top = 60.0;
    batch.add_text(font, "HACKING", pad_x, top, 1.4, ui_colors::TERMINAL_GREEN);
    let target_line = format!("TARGET: {}", state.target_name);
    batch.add_text(font, &target_line, pad_x, top + 35.0, 1.1, ui_colors::TERMINAL_GREEN);
    let tier_label = match state.tier {
        0 => "VERY EASY",
        1 => "EASY",
        2 => "AVERAGE",
        3 => "HARD",
        _ => "VERY HARD",
    };
    let status_line = format!(
        "DIFFICULTY: {}  ATTEMPTS REMAINING: {}",
        tier_label, state.session.attempts_left
    );
    batch.add_text(font, &status_line, pad_x, top + 65.0, 1.1, ui_colors::TERMINAL_GREEN);

    // パスワード候補 (2 列表示)
    let list_top = top + 110.0;
    let row_h = 26.0;
    let col_w = ((screen_w - pad_x * 2.0) / 2.0).max(120.0);
    for (i, word) in state.session.words.iter().enumerate() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let x = pad_x + col * col_w;
        let y = list_top + row * row_h;
        let marker = if i == state.selected_index { "> " } else { "  " };
        batch.add_text(
            font,
            &format!("{}{}", marker, word),
            x,
            y,
            1.1,
            ui_colors::TERMINAL_GREEN,
        );
    }

    // 推測ログ (末尾 5 行)
    let log_top = list_top + ((state.session.words.len() + 1) / 2) as f32 * row_h + 20.0;
    let log_start = state.log.len().saturating_sub(5);
    for (i, line) in state.log[log_start..].iter().enumerate() {
        batch.add_text(
            font,
            line,
            pad_x,
            log_top + i as f32 * row_h,
            1.0,
            ui_colors::TERMINAL_GREEN,
        );
    }

    batch.add_text(
        font,
        "W/S: SELECT   E: ENTER PASSWORD   F: BRACKET TRICK   ESC: EXIT",
        pad_x,
        screen_h - 60.0,
        1.0,
        ui_colors::TERMINAL_GREEN,
    );
}
