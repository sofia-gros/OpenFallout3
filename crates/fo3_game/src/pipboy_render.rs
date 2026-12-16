//! # Pip-Boy 画面の描画 (Step 16 提示層・配線証明用の簡易提示)
//!
//! [`crate::pipboy::PipBoyState`] の内容を既存のテキストバッチで
//! 描く。**最終見た目は本モジュールの責務ではない**: 出荷メニュー
//! XML (Fallout - Misc.bsa の `menus\main\stats_menu.xml` /
//! `inventory_menu.xml` / `map_menu.xml`) から描くタイルレンダラー
//! (別レーン) が提示の正本になり、本モジュールは「実データが
//! ページへ流れていること」を証明する最小提示に徹する。
//!
//! 引き継ぐ要素 (XML 実測):
//! - 描画域は Pip-Boy 論理寸法 1024x768 (`menus\globals.xml` の
//!   `_pipboy_width` / `_pipboy_height`) を画面へ収めた矩形。
//! - ページ構成: Stats = stats_menu.xml (user0 の注記「current
//!   visible tab page (0-4)」= Status/Special/Skills/Perks/General)、
//!   Items = inventory_menu.xml (カテゴリタブ)、Data =
//!   map_menu.xml (MM_QuestsList / MM_NotesList /
//!   MM_RadioStationList を内包する 5 タブ)。
//! - 見出し・ラベルの文字列 ID: sStats / sInventoryItems / sData、
//!   ステータス略記は sStatsLVLAbbrev / sStatsHP / sStatsAP 等。
//!   英語文字列テーブル自体は VM 上に無いため、表示文言は
//!   Step 16 監査済みデータモデル側の呼称に従う。
//! - 配色は既存メニュー提示 (メッセージ/キャラメイク) と同じ
//!   Pip-Boy グリーン系。

use fo3_engine::GameState;
use fo3_esm::records::note::NoteContent;
use fo3_render::{TextBatch, UiRenderer};

use crate::pipboy::{DataTab, ItemCategory, ObjectiveState, PipBoyState, PipPage, StatsTab};

const GREEN: [f32; 4] = [0.2, 1.0, 0.4, 1.0];
const DIM: [f32; 4] = [0.12, 0.5, 0.22, 1.0];
const YELLOW: [f32; 4] = [1.0, 0.9, 0.2, 1.0];
const RED: [f32; 4] = [1.0, 0.4, 0.35, 1.0];
const PANEL_BG: [f32; 4] = [0.02, 0.08, 0.03, 0.94];
const SELECT_BG: [f32; 4] = [0.05, 0.18, 0.08, 0.9];

/// 1 行分の表示内容。
struct Line {
    text: String,
    color: [f32; 4],
    selected: bool,
}

impl Line {
    fn new(text: String, color: [f32; 4]) -> Self {
        Self {
            text,
            color,
            selected: false,
        }
    }
}

/// Pip-Boy が開いているときだけ画面を描く。
pub fn render_pipboy(
    state: &PipBoyState,
    game: &GameState,
    ui_renderer: &UiRenderer,
    batch: &mut TextBatch,
    screen_w: f32,
    screen_h: f32,
) {
    if !state.open {
        return;
    }
    let font = ui_renderer.font();

    // Pip-Boy 論理寸法 1024x768 を画面へ収める (globals.xml)。
    let s = (screen_w / 1024.0).min(screen_h / 768.0);
    let pw = 1024.0 * s;
    let ph = 768.0 * s;
    let bx = (screen_w - pw) * 0.5;
    let by = (screen_h - ph) * 0.5;
    let pad = 36.0 * s;
    let text_scale = 1.15 * s.max(0.75);
    let line_h = 27.0 * s.max(0.75);

    // パネルと外枠 (既存メニュー提示と同じ流儀)。
    batch.add_rect(bx, by, pw, ph, PANEL_BG);
    batch.add_rect(bx, by, pw, 2.0, GREEN);
    batch.add_rect(bx, by + ph - 2.0, pw, 2.0, GREEN);
    batch.add_rect(bx, by, 2.0, ph, GREEN);
    batch.add_rect(bx + pw - 2.0, by, 2.0, ph, GREEN);

    // 見出し: ページ名 (左) + ページ固有の要約 (右)。
    let title = match state.page {
        PipPage::Stats => "STATS",
        PipPage::Items => "ITEMS",
        PipPage::Data => "DATA",
    };
    batch.add_text(font, title, bx + pad, by + pad * 0.7, text_scale * 1.25, GREEN);
    let summary = match state.page {
        PipPage::Stats => game.chargen_menu.player_name.clone(),
        PipPage::Items => format!(
            "CAPS {}   WG {:.1}/{:.0}",
            state.stats.caps,
            state.total_carried_weight(),
            state.stats.carry_max
        ),
        PipPage::Data => {
            let hour = game.vm.globals.get("GameHour").copied().unwrap_or(0.0);
            let day = game.vm.globals.get("GameDaysPassed").copied().unwrap_or(0.0);
            format!("DAY {:.0}  {:02.0}:{:02.0}", day, hour, (hour.fract() * 60.0))
        }
    };
    if !summary.is_empty() {
        let w = font.measure_text_width(&summary, text_scale);
        batch.add_text(font, &summary, bx + pw - pad - w, by + pad * 0.7, text_scale, DIM);
    }

    // サブタブ行: 現在ページのタブを横に並べ、選択中を強調する。
    let tabs: Vec<&str> = match state.page {
        PipPage::Stats => vec!["STATUS", "S.P.E.C.I.A.L.", "SKILLS", "PERKS", "GENERAL"],
        PipPage::Items => vec!["WEAPONS", "APPAREL", "AID", "MISC", "AMMO"],
        PipPage::Data => vec!["LOCAL MAP", "WORLD MAP", "QUESTS", "NOTES", "RADIO"],
    };
    let active_tab = match state.page {
        PipPage::Stats => state.stats_tab as usize,
        PipPage::Items => state.items_tab as usize,
        PipPage::Data => state.data_tab as usize,
    };
    let tab_y = by + pad * 0.7 + line_h * 1.5;
    let mut tx = bx + pad;
    for (i, label) in tabs.iter().enumerate() {
        let text = if i == active_tab {
            format!("[ {label} ]")
        } else {
            format!("  {label}  ")
        };
        let color = if i == active_tab { YELLOW } else { DIM };
        batch.add_text(font, &text, tx, tab_y, text_scale, color);
        tx += font.measure_text_width(&text, text_scale) + 14.0 * s;
    }
    batch.add_rect(bx + pad, tab_y + line_h, pw - pad * 2.0, 1.5, DIM);

    // 本文行。
    let lines = content_lines(state, game, font, pw - pad * 2.0, text_scale);
    let body_y = tab_y + line_h * 1.8;
    let max_rows = ((by + ph - pad - body_y) / line_h).floor().max(0.0) as usize;
    for (i, line) in lines.iter().take(max_rows).enumerate() {
        let y = body_y + i as f32 * line_h;
        if line.selected {
            batch.add_rect(bx + pad * 0.6, y - 3.0, pw - pad * 1.2, line_h, SELECT_BG);
        }
        batch.add_text(font, &line.text, bx + pad, y, text_scale, line.color);
    }

    // 操作ヒント (提示層の案内。キーの意味論は pipboy_wiring 参照)。
    let hint = "TAB: CLOSE   W/S: SELECT   A/D: TAB   Q/E: PAGE   ENTER: CONFIRM";
    batch.add_text(font, hint, bx + pad, by + ph - pad * 0.9, text_scale * 0.85, DIM);
}

/// 現在のページ/タブの本文行を組む。
fn content_lines(
    state: &PipBoyState,
    game: &GameState,
    font: &fo3_render::BitmapFont,
    wrap_w: f32,
    text_scale: f32,
) -> Vec<Line> {
    let st = &state.stats;
    match state.page {
        PipPage::Stats => match state.stats_tab {
            StatsTab::Status => {
                let mut lines = Vec::new();
                let name = &game.chargen_menu.player_name;
                if !name.is_empty() {
                    lines.push(Line::new(name.clone(), GREEN));
                }
                lines.push(Line::new(format!("LVL {}", st.level), GREEN));
                lines.push(Line::new(
                    format!("HP {:.0}/{:.0}", st.hp_current, st.hp_max),
                    GREEN,
                ));
                lines.push(Line::new(
                    format!("AP {:.0}/{:.0}", st.ap_current, st.ap_max),
                    GREEN,
                ));
                lines.push(Line::new(format!("XP {:.0}", st.xp), GREEN));
                lines.push(Line::new(format!("CAPS {}", st.caps), GREEN));
                lines.push(Line::new(format!("KARMA {:.0}", st.karma), GREEN));
                lines
            }
            StatsTab::Special => SPECIAL_AV_INDICES_NAMES
                .iter()
                .enumerate()
                .map(|(i, name)| Line::new(format!("{name}  {:.0}", st.special[i]), GREEN))
                .collect(),
            StatsTab::Skills => st
                .skill_names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let mut line = Line::new(format!("{name}  {:.0}", st.skills[i]), GREEN);
                    line.selected = i == state.selection;
                    line
                })
                .collect(),
            StatsTab::Perks => st
                .perks
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let mut line = Line::new(name.clone(), GREEN);
                    line.selected = i == state.selection;
                    line
                })
                .collect(),
            StatsTab::General => {
                let mut lines = vec![
                    Line::new(format!("LEVEL {}", st.level), GREEN),
                    Line::new(format!("XP {:.0}", st.xp), GREEN),
                    Line::new(format!("CAPS {}", st.caps), GREEN),
                    Line::new(format!("KARMA {:.0}", st.karma), GREEN),
                    Line::new(
                        format!("WG {:.1}/{:.0}", st.carry_current, st.carry_max),
                        GREEN,
                    ),
                ];
                for (label, value) in &st.derived_rows {
                    lines.push(Line::new(format!("{label}  {value:.0}"), GREEN));
                }
                lines
            }
        },
        PipPage::Items => state
            .item_rows
            .iter()
            .filter(|r| r.category == state.items_tab)
            .enumerate()
            .map(|(i, row)| {
                let count = if row.count > 1 {
                    format!(" x{}", row.count)
                } else {
                    String::new()
                };
                let mut line = Line::new(
                    format!(
                        "{}{}    WG {:.1}  VAL {}",
                        row.name,
                        count,
                        row.total_weight(),
                        row.total_value()
                    ),
                    GREEN,
                );
                line.selected = i == state.selection;
                line
            })
            .collect(),
        PipPage::Data => match state.data_tab {
            DataTab::LocalMap => Vec::new(),
            DataTab::WorldMap => state
                .world_markers
                .iter()
                .filter(|m| m.discovered)
                .enumerate()
                .map(|(i, m)| {
                    let mut line = Line::new(m.name.clone(), GREEN);
                    line.selected = i == state.selection;
                    line
                })
                .collect(),
            DataTab::Quests => {
                let mut lines = Vec::new();
                for (i, quest) in state.quest_rows.iter().enumerate() {
                    let color = if quest.completed { DIM } else { GREEN };
                    let mut line = Line::new(quest.name.clone(), color);
                    line.selected = i == state.selection;
                    lines.push(line);
                    if i == state.selection {
                        for (_, text, obj_state) in &quest.objectives {
                            let color = match obj_state {
                                ObjectiveState::Displayed => GREEN,
                                ObjectiveState::Completed => DIM,
                                ObjectiveState::Failed => RED,
                            };
                            lines.push(Line::new(format!("    {text}"), color));
                        }
                    }
                }
                lines
            }
            DataTab::Notes => {
                let mut lines = Vec::new();
                for (i, fid) in state.notes.iter().enumerate() {
                    let rec = game.master_context.note_map.get(fid);
                    let name = rec
                        .and_then(|n| n.full_name.clone())
                        .unwrap_or_else(|| format!("{fid:?}"));
                    let mut line = Line::new(name, GREEN);
                    line.selected = i == state.selection;
                    lines.push(line);
                    if i == state.selection {
                        if let Some(NoteContent::Text(text)) =
                            rec.and_then(|n| n.content.as_ref())
                        {
                            for wrapped in font.wrap_text_lines(text, text_scale, wrap_w) {
                                lines.push(Line::new(wrapped, DIM));
                            }
                        }
                    }
                }
                lines
            }
            DataTab::Radio => state
                .radio_stations
                .iter()
                .enumerate()
                .map(|(i, station)| {
                    let color = if state.radio_active == Some(i) {
                        YELLOW
                    } else if station.in_range {
                        GREEN
                    } else {
                        DIM
                    };
                    let mut line = Line::new(station.name.clone(), color);
                    line.selected = i == state.selection;
                    line
                })
                .collect(),
        },
    }
}

/// S.P.E.C.I.A.L. の表示名 (AV インデックス表の正規名)。
const SPECIAL_AV_INDICES_NAMES: [&str; 7] = [
    "Strength",
    "Perception",
    "Endurance",
    "Charisma",
    "Intelligence",
    "Agility",
    "Luck",
];
