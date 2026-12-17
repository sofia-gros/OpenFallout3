//! # キャラクター作成メニュー (Chargen & Message UI) の描画とキー変換 (殻側)
//!
//! 状態と遷移は中核 (`fo3_engine::chargen_menu`) が担い、本モジュールは
//! 物理キーから意味操作への変換と描画だけを行う (Phase 3 Step 8
//! S8-7 で分離)。
//!
//! 参照元:
//! - Fallout 3 実機メニュー (出荷データ Fallout - Misc.bsa 内):
//!   `menus\chargen\race_sex_menu.xml`,
//!   `menus\dialog\texteditmenu.xml` (名前入力 TextEditMenu)、
//!   `menus\message_menu.xml`
//! - GECK スクリプトコマンド: `ShowRaceMenu`, `GetPlayerName`, `ShowMessage`

use fo3_engine::chargen_menu::{ChargenMenu, ChargenMode, HAIRS, RACES};
use fo3_render::{TextBatch, UiRenderer};
use fo3_script::ScriptVm;
use winit::keyboard::KeyCode;

/// キーボード入力を処理する。消費した場合は true を返す。
/// 物理キーはここで中核の意味操作へ変換する。
pub fn handle_chargen_key(menu: &mut ChargenMenu, key: KeyCode, vm: &mut ScriptVm) -> bool {
    match &menu.mode {
        ChargenMode::None => false,
        ChargenMode::NameInput { .. } => match key {
            KeyCode::Backspace => {
                menu.input_backspace();
                true
            }
            KeyCode::Enter | KeyCode::NumpadEnter => {
                menu.input_confirm_name();
                true
            }
            _ => false,
        },
        ChargenMode::RaceSex { .. } => match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                menu.cursor_up();
                true
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                menu.cursor_down();
                true
            }
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                menu.value_left();
                true
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                menu.value_right();
                true
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                menu.activate(vm);
                true
            }
            _ => false,
        },
        // SPECIAL ブック / CharGenMenu 各ページ。操作子の対応は
        // specialbookmenu.xml のコントローラ割当 (index_up /
        // index_down = 項目選択、increase_value / decrease_value =
        // 増減、exit_menu = 確定) に倣う。CharGenMenu 各ページの
        // 提示はタイルレンダラー (char_gen_menu.xml 駆動、
        // `chargen_presenter`) が先行し、本ファイルの描画は
        // フォールバック。ブックの提示はレンダリング済み
        // メニュー (`book_presenter`、実モデル駆動) が先行し、
        // 本ファイルの描画はその失敗時フォールバック。
        ChargenMode::SpecialBook(_)
        | ChargenMode::CharGenSpecial(_)
        | ChargenMode::CharGenTags(_) => match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                menu.cursor_up();
                true
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                menu.cursor_down();
                true
            }
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                menu.value_left();
                true
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                menu.value_right();
                true
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                menu.activate(vm);
                true
            }
            _ => false,
        },
    }
}

/// 文字入力を処理する (テキストフィールド用)。
pub fn handle_chargen_char(menu: &mut ChargenMenu, c: char) -> bool {
    menu.push_input_char(c)
}

/// Pip-Boy 実機スタイルのメニュー画面を描画バッチに追加する。
pub fn render_chargen_menu(
menu: &ChargenMenu,
ui_renderer: &UiRenderer,
    batch: &mut TextBatch,
    screen_w: f32,
    screen_h: f32,
) {
    match &menu.mode {
        ChargenMode::None => {}
        ChargenMode::NameInput { name } => {
            let box_w = 480.0;
            let box_h = 220.0;
            let bx = (screen_w - box_w) * 0.5;
            let by = (screen_h - box_h) * 0.5;

            // 背景パネル (暗緑色半透明)
            batch.add_rect(bx, by, box_w, box_h, [0.02, 0.08, 0.03, 0.88]);
            // 外枠 (Pip-Boy グリーン)
            batch.add_rect(bx, by, box_w, 2.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by + box_h - 2.0, box_w, 2.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by, 2.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx + box_w - 2.0, by, 2.0, box_h, [0.2, 1.0, 0.4, 1.0]);

            // プロンプト文。根拠: 出荷データの TextEditMenu 定義
            // (menus\dialog\texteditmenu.xml) で textedit_prompt
            // (id 2) の文字列は &-sEnterName; で、英語文字列は
            // "Enter character name." (原典実機写真でも確認済み)。
            // 以前の "VAULT-TEC CITIZEN REGISTRATION" /
            // "ENTER NAME FOR YOUR BABY:" は根拠のない発明だった
            // ため撤去した (2026-12-16 GUI レーン)。枠の寸法・
            // 配置は近似のまま (シーム S-GUI-3)。
            batch.add_text(
                ui_renderer.font(),
                "Enter character name.",
                bx + 25.0,
                by + 25.0,
                1.2,
                [0.2, 1.0, 0.4, 1.0],
            );

            // テキスト入力枠
            let field_x = bx + 25.0;
            let field_y = by + 95.0;
            let field_w = box_w - 50.0;
            let field_h = 36.0;
            batch.add_rect(field_x, field_y, field_w, field_h, [0.05, 0.18, 0.08, 0.95]);
            batch.add_rect(field_x, field_y, field_w, 1.0, [0.3, 1.0, 0.5, 1.0]);
            batch.add_rect(
                field_x,
                field_y + field_h - 1.0,
                field_w,
                1.0,
                [0.3, 1.0, 0.5, 1.0],
            );

            let display_text = format!("{}_", name);
            batch.add_text(
                ui_renderer.font(),
                &display_text,
                field_x + 10.0,
                field_y + 8.0,
                1.25,
                [0.2, 1.0, 0.4, 1.0],
            );

            // OK ボタンラベル。根拠: 同 XML の textedit_button_ok
            // (id 1) の文字列は &-sOk; で、右下に右寄せ配置される。
            // 確定キーは Enter (殻側 handle_chargen_key)。
            batch.add_text(
                ui_renderer.font(),
                "OK",
                bx + box_w - 60.0,
                by + 160.0,
                1.1,
                [0.3, 1.0, 0.5, 1.0],
            );
        }
        ChargenMode::RaceSex {
            cursor,
            is_female,
            race_index,
            hair_index,
        } => {
            let box_w = 540.0;
            let box_h = 360.0;
            let bx = (screen_w - box_w) * 0.5;
            let by = (screen_h - box_h) * 0.5;

            // 背景パネル
            batch.add_rect(bx, by, box_w, box_h, [0.02, 0.08, 0.03, 0.92]);
            // 外枠
            batch.add_rect(bx, by, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by + box_h - 3.0, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx + box_w - 3.0, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);

            // タイトル
            batch.add_text(
                ui_renderer.font(),
                "GENE PROJECTION SIMULATOR (RACE & SEX)",
                bx + 30.0,
                by + 25.0,
                1.25,
                [0.2, 1.0, 0.4, 1.0],
            );
            batch.add_rect(
                bx + 30.0,
                by + 55.0,
                box_w - 60.0,
                1.0,
                [0.2, 1.0, 0.4, 0.6],
            );

            let items = [
                format!(
                    "SEX:         < {} >",
                    if *is_female { "FEMALE" } else { "MALE" }
                ),
                format!("RACE:        < {} >", RACES[*race_index]),
                format!("HAIR STYLE:  < {} >", HAIRS[*hair_index]),
                " [DONE - ACCEPT PROJECTION] ".to_string(),
            ];

            let mut cy = by + 85.0;
            for (idx, text) in items.iter().enumerate() {
                let is_selected = idx == *cursor;
                if is_selected {
                    // 反転選択ハイライト背景
                    batch.add_rect(
                        bx + 30.0,
                        cy - 4.0,
                        box_w - 60.0,
                        32.0,
                        [0.2, 0.8, 0.3, 0.35],
                    );
                    let label = format!("> {}", text);
                    batch.add_text(
                        ui_renderer.font(),
                        &label,
                        bx + 35.0,
                        cy,
                        1.2,
                        [1.0, 1.0, 0.4, 1.0],
                    );
                } else {
                    let label = format!("  {}", text);
                    batch.add_text(
                        ui_renderer.font(),
                        &label,
                        bx + 35.0,
                        cy,
                        1.15,
                        [0.2, 1.0, 0.4, 0.85],
                    );
                }
                cy += 48.0;
            }

            // ヘルプ操作説明
            batch.add_text(
                ui_renderer.font(),
                "W/S: Select Item    A/D: Change Value    ENTER: Confirm",
                bx + 40.0,
                by + box_h - 40.0,
                0.95,
                [0.6, 0.9, 0.6, 0.7],
            );
        }
        // SPECIAL 配分 (ブック / CharGenMenu SPECIAL ページ)。
        // CharGenMenu 側はタイル提示 (chargen_presenter) が、ブックは
        // レンダリング済み提示 (book_presenter) が先行し、本分岐は
        // どちらも失敗した場合のフォールバック。項目名は AVIF 由来の実名
        // (fo3_esm::actor_values の AV_INDEX_TABLE)、値は状態
        // モデルの現在値。
        ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
            let box_w = 540.0;
            let box_h = 460.0;
            let bx = (screen_w - box_w) * 0.5;
            let by = (screen_h - box_h) * 0.5;
            batch.add_rect(bx, by, box_w, box_h, [0.02, 0.08, 0.03, 0.92]);
            batch.add_rect(bx, by, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by + box_h - 3.0, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx + box_w - 3.0, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_text(
                ui_renderer.font(),
                "S.P.E.C.I.A.L.",
                bx + 30.0,
                by + 25.0,
                1.25,
                [0.2, 1.0, 0.4, 1.0],
            );
            let mut cy = by + 85.0;
            for (i, av) in fo3_esm::actor_values::SPECIAL_AV_INDICES.iter().enumerate() {
                let name = fo3_engine::chargen_points::av_display_name(*av).unwrap_or("?");
                let is_selected = i == dist.selected;
                let label = format!(
                    "{} {}: {}",
                    if is_selected { ">" } else { " " },
                    name,
                    dist.values[i]
                );
                batch.add_text(
                    ui_renderer.font(),
                    &label,
                    bx + 35.0,
                    cy,
                    1.2,
                    if is_selected {
                        [1.0, 1.0, 0.4, 1.0]
                    } else {
                        [0.2, 1.0, 0.4, 0.85]
                    },
                );
                cy += 42.0;
            }
            batch.add_text(
                ui_renderer.font(),
                &format!("POINTS REMAINING: {}", dist.remaining()),
                bx + 30.0,
                by + box_h - 70.0,
                1.1,
                [0.2, 1.0, 0.4, 1.0],
            );
            batch.add_text(
                ui_renderer.font(),
                "W/S: Select    A/D: Adjust    ENTER: Done",
                bx + 40.0,
                by + box_h - 40.0,
                0.95,
                [0.6, 0.9, 0.6, 0.7],
            );
        }
        // CharGenMenu タグページ。タイル提示 (chargen_presenter)
        // が先行し、本分岐はフォールバック。スキル名は
        // AV_INDEX_TABLE の実名。
        ChargenMode::CharGenTags(tags) => {
            let box_w = 540.0;
            let box_h = 560.0;
            let bx = (screen_w - box_w) * 0.5;
            let by = (screen_h - box_h) * 0.5;
            batch.add_rect(bx, by, box_w, box_h, [0.02, 0.08, 0.03, 0.92]);
            batch.add_rect(bx, by, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by + box_h - 3.0, box_w, 3.0, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_rect(bx + box_w - 3.0, by, 3.0, box_h, [0.2, 1.0, 0.4, 1.0]);
            batch.add_text(
                ui_renderer.font(),
                &format!(
                    "TAG SKILLS ({}/{})",
                    tags.selected.len(),
                    tags.required
                ),
                bx + 30.0,
                by + 25.0,
                1.25,
                [0.2, 1.0, 0.4, 1.0],
            );
            let mut cy = by + 75.0;
            for (row, av) in tags.skills.iter().enumerate() {
                let name = fo3_engine::chargen_points::av_display_name(*av).unwrap_or("?");
                let tagged = tags.selected.contains(av);
                let is_cursor = tags.cursor == row;
                let label = format!(
                    "{} [{}] {}",
                    if is_cursor { ">" } else { " " },
                    if tagged { "x" } else { " " },
                    name
                );
                batch.add_text(
                    ui_renderer.font(),
                    &label,
                    bx + 35.0,
                    cy,
                    1.05,
                    if is_cursor {
                        [1.0, 1.0, 0.4, 1.0]
                    } else {
                        [0.2, 1.0, 0.4, 0.85]
                    },
                );
                cy += 30.0;
            }
            let done_label = format!(
                "{} [DONE]",
                if tags.cursor_on_done() { ">" } else { " " }
            );
            batch.add_text(
                ui_renderer.font(),
                &done_label,
                bx + 35.0,
                cy + 6.0,
                1.1,
                [0.2, 1.0, 0.4, 1.0],
            );
            batch.add_text(
                ui_renderer.font(),
                "W/S: Select    ENTER: Tag / Done",
                bx + 40.0,
                by + box_h - 40.0,
                0.95,
                [0.6, 0.9, 0.6, 0.7],
            );
        }
    }
}
