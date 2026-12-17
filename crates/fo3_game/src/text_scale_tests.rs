//! テキスト提示のフォント対応と寸法の実データ検証。
//!
//! 2026-12-17 実機報告 (build-0274f6a-wip): 字幕が過大に描かれ
//! 画面両側へ溢れる (".. Hi, there. I'm your daddy, sweetheart.
//! Daddy. You're going to..." が 1280px 幅へ収まらない)、
//! メッセージボックスの本文も過大。
//!
//! 根因 (実測で確定): 提示器群の共有読込 `load_tile_assets` が
//! 独自の暫定フォント対応表 (5 件、全 ID が正規表と不一致、
//! 3・4・5 欠落) を使っていた。正規対応表は Fallout.ini
//! [Fonts] sFontFile_1..8 の exe INI 既定値
//! (`fo3_render::menu_tile::FONT_FILE_MAP`、S-GUI-10 解消済み):
//! 字幕テンプレート (hudtemplates.xml
//! template_justify_center_text) の font 7 は正規では
//! Baked-in_Monofonto_Large (同文の実測幅 829px) であり、
//! 暫定表は Monofonto_VeryLarge02_Dialogs2 (font 4 の実体、
//! 実測幅 1247px) を割り当てていた。
//!
//! 本テストは本番の読込経路 (`load_tile_assets`) で得た
//! フォント一式とタイル評価が、出荷 XML のトレイトと実 .fnt
//! 実測に一致することを固定する。実データが無い環境では
//! graceful skip する。

use std::collections::HashMap;

use fo3_render::menu_tile::{DrawItem, Value};
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

/// CG00 初回のお父さんの字幕 (実機報告の当該行、画面表示分)。
const DAD_LINE: &str = "Hi, there. I'm your daddy, sweetheart. Daddy. You're going to";
/// DLC ラジオ受信メッセージ (実機報告の当該文)。
const RADIO_TEXT: &str = "A new radio broadcast has been heard across the Capital Wasteland. \
    It sounds like a distress call, but seems meant for certain ears only...";

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

/// 本番読込のフォント一式が正規対応表 (ID → .fnt ヘッダ名と
/// font_size 実測) と一致すること。暫定表では ID 7 が
/// Dialogs2 になり、ID 3・4・5 が欠落していた。
#[test]
fn tile_assets_fonts_match_canonical_map() {
    let Some(mut vfs) = load_vfs() else { return };
    let assets = load_tile_assets(&mut vfs, "menus/main/hud_main_menu.xml", HashMap::new())
        .expect("hud assets");
    assert_eq!(assets.fonts.fonts.len(), 8, "出荷フォントは 8 本全て載る");
    // (ID, .fnt ヘッダのテクスチャ名, font_size) は出荷データ実測。
    let expect: [(u32, &str, f32); 8] = [
        (1, "Glow_Monofonto_Large_0_Lod_A", 31.0),
        (2, "Monofonto_Large_0_Lod_A", 31.0),
        (3, "glow_Monofonto_Medium_0_Lod_A", 26.0),
        (4, "Monofonto_VeryLarge02_dialogs2_0_Lod_A", 36.0),
        (5, "Fixedsys_Comp_uniform_width_0_Lod_A", 25.0),
        (6, "Glow_Monofonto_VL_Dialogs_0_Lod_A", 34.0),
        (7, "Baked-in_Monofonto_Large_0_Lod_A", 36.0),
        (8, "Glow_Futura_Caps_Large_0_Lod_A", 52.0),
    ];
    for (id, tex_name, size) in expect {
        let f = assets.fonts.get(id).expect("font present");
        assert_eq!(f.texture_name, tex_name, "font {id} の実体");
        assert_eq!(f.size, size, "font {id} の font_size 実測");
    }
}

/// 字幕: font 7 (Baked-in) で CG00 の字幕行が 1280×720 の
/// 画面幅に収まること。あわせて HudPresenter と同じ合成で
/// タイル実体を描き、全グリフが画面内に収まることを固定する。
#[test]
fn subtitle_line_fits_screen_at_720p() {
    let Some(mut vfs) = load_vfs() else { return };
    let assets = load_tile_assets(&mut vfs, "menus/main/hud_main_menu.xml", HashMap::new())
        .expect("hud assets");
    let TileAssets {
        mut menu,
        fonts,
        atlas,
        strings,
        palette,
        io,
    } = assets;

    let f7 = fonts.get(7).expect("font 7");
    let lay = f7.layout(DAD_LINE, 0.0);
    assert_eq!(lay.lines.len(), 1, "字幕行は折り返しなしの 1 行");
    assert!(
        lay.width <= 1280.0,
        "字幕幅 {} が画面幅 1280 に収まること",
        lay.width
    );
    // 回帰対照: 暫定表が font 7 に割り当てていた Dialogs2
    // (正規では font 4) では同文が 1.5 倍近く広がり画面へ
    // 収まらなかった (実測 1247px)。
    let f4 = fonts.get(4).expect("font 4");
    assert!(
        f4.measure(DAD_LINE) > lay.width + 300.0,
        "Dialogs2 は Baked-in より大幅に広い ({} vs {})",
        f4.measure(DAD_LINE),
        lay.width
    );

    // HudPresenter と同じ合成: Subtitles 分岐 (800×110) を
    // 画面下部中央 (下端マージン 20) に置き、中央アンカーで供給。
    let env = eval_env(&fonts, &strings, &palette, &io, 1280.0, 720.0);
    menu.set_dynamic("HUDMainMenu", "visible", Value::Num(1.0));
    let roots = menu.instantiate("template_justify_center_text", "Subtitles");
    assert_eq!(roots.len(), 1, "字幕実体の複製");
    let inst = roots[0];
    menu.set_dynamic_at(inst, "string", Value::Text(DAD_LINE.to_string()));
    menu.set_dynamic_at(inst, "x", Value::Num(640.0));
    menu.set_dynamic_at(inst, "y", Value::Num(720.0 - 110.0 - 20.0));
    menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
    let items = menu.draw(&env, atlas.as_ref(), 1.0);
    let text_items: Vec<&DrawItem> = items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile, .. } if tile == "justify_center_text"))
        .collect();
    assert_eq!(text_items.len(), 1, "字幕テキストは 1 件描かれる");
    let DrawItem::Text { glyphs, .. } = text_items[0] else {
        unreachable!()
    };
    assert!(!glyphs.is_empty(), "字幕グリフが存在する");
    for g in glyphs {
        assert!(
            g.rect[0] >= 0.0 && g.rect[0] + g.rect[2] <= 1280.0,
            "グリフが画面幅内に収まる: {:?}",
            g.rect
        );
    }
    // 中央寄せ: 先頭グリフ x = 640 − 実測幅/2。
    let first_x = glyphs.first().expect("glyph").rect[0];
    assert!(
        (first_x - (640.0 - lay.width / 2.0)).abs() < 0.5,
        "字幕先頭 {first_x} vs {}",
        640.0 - lay.width / 2.0
    );
}

/// メッセージ本文: message_menu.xml の MM_MessageText
/// wrapwidth トレイト (XML の式) が 620 になり、font 2
/// (Monofonto_Large) でラジオ文がその幅へ折り返されること。
#[test]
fn message_text_extent_matches_xml_wrapwidth() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut assets = load_tile_assets(&mut vfs, "menus/message_menu.xml", HashMap::new())
        .expect("message assets");
    // MessagePresenter と同じ io bootstrap (root トレイト → io 表)。
    {
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            ..
        } = &mut assets;
        let empty_io: HashMap<String, Value> = HashMap::new();
        let env = eval_env(fonts, strings, palette, &empty_io, 0.0, 0.0);
        let mut io = HashMap::new();
        for name in ["_MinMenuWidth", "_MaxMenuWidth", "_horbuf", "_verbuf"] {
            let v = menu.root_trait_num(&env, name);
            io.insert(name.to_string(), Value::Num(v));
        }
        assets.io = io;
    }
    let TileAssets {
        mut menu,
        fonts,
        strings,
        palette,
        io,
        ..
    } = assets;
    let env = eval_env(&fonts, &strings, &palette, &io, 1280.0, 720.0);
    // wrapwidth = _MaxMenuWidth 700 − 2×_horbuf 40 = 620
    // (アイコン非表示時) は XML の式そのもの。
    let wrap = menu
        .tile_trait_num(&env, "MM_MessageText", "wrapwidth")
        .expect("wrapwidth trait");
    assert_eq!(wrap, 620.0, "MM_MessageText wrapwidth は XML の式どおり 620");

    let f2 = fonts.get(2).expect("font 2");
    let lay = f2.layout(RADIO_TEXT, wrap);
    assert_eq!(lay.lines.len(), 3, "ラジオ文は 3 行に折り返される (実測)");
    for w in &lay.line_widths {
        assert!(*w <= wrap, "各行が wrapwidth 内: {w} <= {wrap}");
    }
    assert_eq!(lay.height, 3.0 * 31.0, "本文高 = 3 行 × font 2 行高 31");
}
