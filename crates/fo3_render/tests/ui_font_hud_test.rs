//! HUD 忠実度レーンのフォント検証。
//!
//! - 折り返し: `menus\message_menu.xml` の `MM_MessageText` (wrapwidth) の
//!   意味論 — 長文メッセージが枠の内幅に収まる行へ割れること。
//! - グリフ網羅: 本番 UI が使う組み込みフォールバックフォントで、
//!   印字可能 ASCII がプレースホルダ枠 (¤ 状の仮 glyph) に化けないこと。
//!   実例: 種族メニュー題字の `(`, `&`, `)`、字幕の引用符 `'`。

use fo3_render::BitmapFont;

/// フォールバックフォントのアトラスから 1 文字分の 5x7 点灯行列を取り出す。
/// 配置は `create_embedded_fallback` の実装 (16 列グリッド, セル 8x16,
/// 描画オフセット +1/+2) に従う。
fn lit_matrix(font: &BitmapFont, ch: u8) -> [[bool; 5]; 7] {
    let cell_x = (ch as u32 % 16) * 8;
    let cell_y = (ch as u32 / 16) * 16;
    let mut m = [[false; 5]; 7];
    for r in 0..7u32 {
        for c in 0..5u32 {
            let px = cell_x + c + 1;
            let py = cell_y + r + 2;
            let idx = ((py * font.texture_width + px) * 4 + 3) as usize;
            m[r as usize][c as usize] = font.texture_rgba[idx] > 0;
        }
    }
    m
}

/// プレースホルダ枠のパターン (render_simple_char のフォールバック)。
const PLACEHOLDER: [[bool; 5]; 7] = [
    [true, true, true, true, true],
    [true, false, false, false, true],
    [true, false, false, false, true],
    [true, false, false, false, true],
    [true, true, true, true, true],
    [false, false, false, false, false],
    [false, false, false, false, false],
];

#[test]
fn printable_ascii_never_renders_placeholder_box() {
    let font = BitmapFont::create_embedded_fallback();
    for ch in 33u8..=126 {
        let m = lit_matrix(&font, ch);
        assert_ne!(
            m, PLACEHOLDER,
            "char {:?} fell back to the placeholder box",
            ch as char
        );
        assert!(
            m.iter().flatten().any(|&lit| lit),
            "char {:?} renders blank",
            ch as char
        );
    }
}

#[test]
fn dlc_broadcast_message_wraps_within_box() {
    let font = BitmapFont::create_embedded_fallback();
    // オーナー実機写真の DLC ラジオ告知文 (枠右端からはみ出していた本文)。
    let text = "A NEW RADIO BROADCAST HAS BEEN HEARD ACROSS THE CAPITAL WASTELAND. IT SOUNDS LIKE A PRE-WAR MILITARY TRANSMISSION.";
    let lines = font.wrap_text_lines(text, 1.2, 400.0);
    assert!(lines.len() > 1, "long message must wrap: {:?}", lines);
    for line in &lines {
        let w = font.measure_text_width(line, 1.2);
        assert!(w <= 400.0, "line exceeds wrap width: {:?} = {}", line, w);
    }
    // 単語が欠落していないこと (行を空白で連結すると原文に戻る)。
    assert_eq!(lines.join(" "), text);
}

#[test]
fn wrap_preserves_explicit_newlines_and_short_lines() {
    let font = BitmapFont::create_embedded_fallback();
    let lines = font.wrap_text_lines("OK", 1.2, 400.0);
    assert_eq!(lines, vec!["OK".to_string()]);
    let lines = font.wrap_text_lines("LINE ONE\nLINE TWO", 1.2, 400.0);
    assert_eq!(
        lines,
        vec!["LINE ONE".to_string(), "LINE TWO".to_string()]
    );
}

#[test]
fn wrap_hard_breaks_overlong_word() {
    let font = BitmapFont::create_embedded_fallback();
    let word = "ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let lines = font.wrap_text_lines(word, 1.2, 100.0);
    assert!(lines.len() > 1);
    for line in &lines {
        assert!(font.measure_text_width(line, 1.2) <= 100.0);
    }
    assert_eq!(lines.concat(), word);
}
