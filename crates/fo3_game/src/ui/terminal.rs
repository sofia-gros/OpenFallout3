//! # ターミナル画面 (Terminal UI) の描画 (殻側)
//!
//! 状態と遷移は中核 (`fo3_engine::ui::terminal`) が担い、本モジュール
//! はテキストバッチ生成だけを行う (Phase 3 Step 8 S8-7 で分離)。
//!
//! 参照元: `menus/terminal/terminal_menu.xml`

use fo3_engine::ui::terminal::{TerminalScreen, TerminalState};

/// 実機 `terminal_menu.xml` 準拠のレトロ CRT 画面レンダリングバッチを生成。
///
/// 参照元: `menus/terminal/terminal_menu.xml`
pub fn render_to_batch(
state: &TerminalState,
    batch: &mut fo3_render::TextBatch,
    font: &fo3_render::BitmapFont,
    screen_w: f32,
    screen_h: f32,
) {
    use fo3_render::ui_colors;

    // 全面レトロ CRT 背景 (わずかに緑がかった黒)
    batch.add_rect(0.0, 0.0, screen_w, screen_h, [0.01, 0.04, 0.02, 0.95]);

    let pad_x = (screen_w * 0.08).max(30.0);
    let content_w = screen_w - pad_x * 2.0;

    // 1. CRT 上部ヘッダー
    let header_y = 40.0;
    batch.add_text(
        font,
        "ROBCO INDUSTRIES (TM) TERMLINK PROTOCOL",
        pad_x,
        header_y,
        1.2,
        ui_colors::TERMINAL_GREEN,
    );
    batch.add_text(
        font,
        &format!("SYSTEM: {}", state.title),
        pad_x,
        header_y + 25.0,
        1.1,
        ui_colors::TERMINAL_GREEN,
    );

    // 区切り線 (ベタ塗り矩形)
    batch.add_rect(
        pad_x,
        header_y + 55.0,
        content_w,
        2.0,
        ui_colors::TERMINAL_GREEN,
    );

    // 2. 画面コンテンツ
    let body_y = header_y + 75.0;

    match &state.screen {
        TerminalScreen::Menu => {
            // ウェルカムメッセージ
            batch.add_text(
                font,
                &state.welcome_text,
                pad_x,
                body_y,
                1.0,
                ui_colors::MUTED_GREEN,
            );

            // メニュー項目リスト
            let list_y = body_y + 60.0;
            let item_h = 28.0;

            for (i, item) in state.menu_items.iter().enumerate() {
                let cur_y = list_y + i as f32 * item_h;
                if cur_y + item_h > screen_h - 60.0 {
                    break;
                }

                let is_selected = i == state.selected_index;
                if is_selected {
                    // 選択中反転ハイライトバー
                    batch.add_rect(
                        pad_x - 5.0,
                        cur_y - 2.0,
                        content_w + 10.0,
                        item_h,
                        [0.1, 0.5, 0.2, 0.8],
                    );
                    let label = format!("> {}", item.item_text);
                    batch.add_text(font, &label, pad_x, cur_y, 1.1, ui_colors::HIGHLIGHT_WHITE);
                } else {
                    let label = format!("  {}", item.item_text);
                    batch.add_text(font, &label, pad_x, cur_y, 1.1, ui_colors::TERMINAL_GREEN);
                }
            }
        }
        TerminalScreen::TextView { title, body } => {
            // サブタイトル
            batch.add_text(
                font,
                &format!("-- {} --", title),
                pad_x,
                body_y,
                1.2,
                ui_colors::HIGHLIGHT_WHITE,
            );

            // 本文行
            let mut line_y = body_y + 35.0;
            for line in body.lines() {
                batch.add_text(font, line, pad_x, line_y, 1.0, ui_colors::TERMINAL_GREEN);
                line_y += 22.0;
                if line_y > screen_h - 80.0 {
                    break;
                }
            }

            // 下部案内
            batch.add_text(
                font,
                "[ E / T / Esc : 戻る ]",
                pad_x,
                screen_h - 50.0,
                1.0,
                ui_colors::MUTED_GREEN,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::TermMenuItem;

    #[test]
    fn test_terminal_render_batch() {
        let items = vec![
            TermMenuItem {
                item_text: "酒場の売上記録".to_string(),
                result_text: Some("今週の売上: 450 キャップ".to_string()),
                target_form_id: None,
                result_script_source: Some("player.additem 0x0000000F 25".to_string()),
                result_script_bytecode: None,
            },
            TermMenuItem {
                item_text: "ログアウト".to_string(),
                result_text: None,
                target_form_id: None,
                result_script_source: None,
                result_script_bytecode: None,
            },
        ];

        let term = TerminalState {
            title: "Moriarty's Saloon Terminal".to_string(),
            welcome_text: "ROBCO INDUSTRIES UNIFIED OPERATING SYSTEM".to_string(),
            menu_items: items,
            selected_index: 0,
            screen: TerminalScreen::Menu,
            is_closed: false,
            server: 0,
        };

        // レンダリングバッチ生成
        let font = fo3_render::BitmapFont::create_embedded_fallback();
        let mut batch = fo3_render::TextBatch::default();
        render_to_batch(&term, &mut batch, &font, 1280.0, 720.0);
        assert!(!batch.vertices.is_empty());
        assert!(!batch.indices.is_empty());
    }
}
