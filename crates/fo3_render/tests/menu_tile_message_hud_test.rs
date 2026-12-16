//! MessageMenu / HUD タイル描画の測定ハーネス。
//!
//! 出荷 `menus/message_menu.xml` と `menus/main/hud_main_menu.xml` を
//! 実データ (Misc/Textures BSA) から読み、描画リストのタイル位置・
//! 寸法・色・順序を、XML の数値と独立 .fnt リーダから計算した
//! 期待値と照合する。実データが無い環境では graceful skip する。
//!
//! 期待値の根拠 (全て出荷 XML の式と実数。画面 1280×720):
//! MessageMenu:
//! - io() = root トレイト: _MinMenuWidth 200 / _MaxMenuWidth 700 /
//!   _horbuf 40 / _verbuf 20
//! - MM_MainRect.width は "Set in code": 提示器の合成規則
//!   (本文実測幅と最長ボタン幅+60 の大きい方 + 2×_horbuf を
//!   [200, 700] でクランプ。S-GUI-15) を本ハーネスでも再現する
//! - MM_MessageText: y = MainRect 原点 + (題字 y −10 + 題字高
//!   (font 6 の size) + _verbuf 20 − 5)、x = 原点 + _horbuf 40
//!   (アイコン時は +120 増し、wrapwidth は 620 → 500)
//! - MM_ButtonList: y = 本文 y − 10 + 本文高 + 30、
//!   height = min(Σ ボタン高, 420)、ボタン高 = ラベル高 + 20
//!   (_VerticalSpacing)、ListItemText のアンカー = MainRect 原点
//!   + リスト x + 32 (highlight x: scrollbar 幅) + ボタン幅/2
//!   (ボタン幅 = highlight 幅 = リスト幅 − 32 − 5)
//! - MM_Background: MainRect ×(1.1, 1.3) へ膨張、alpha 32
//! HUD:
//! - ルート visible は XML 既定で &false; → 描画リストは空
//! - template_reticle_center 実体: 64×64、glow_crosshair.dds
//!   (InterfaceShared アトラス)、位置は分岐 (63×75) を画面中央へ
//!   置いた合成 + テンプレート内オフセット (+2, +9) (S-GUI-16)
//! - 字幕実体 (template_justify_center_text): font 7、
//!   画面下部中央の分岐 (800×110、下端マージン 20) の中央へ
//!   アンカーし、行高ぶん積む (S-GUI-16)

use std::collections::HashMap;

use fo3_render::menu_tile::{DrawItem, FontSet, TileMenu, Value};
use fo3_render::TextureAtlas;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

const FONT_TABLE: [(u32, &str); 5] = [
    (1, "glow_monofonto_medium"),
    (2, "baked-in_monofonto_large"),
    (6, "glow_futura_caps_large"),
    (7, "monofonto_verylarge02_dialogs2"),
    (8, "glow_monofonto_large"),
];

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

fn load_vfs() -> Option<fo3_vfs::VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn load_menu(vfs: &mut fo3_vfs::VfsManager, path: &str) -> TileMenu {
    let mut prefabs: HashMap<String, String> = HashMap::new();
    for p in vfs.all_file_paths() {
        let norm = p.replace('\\', "/").to_lowercase();
        if norm.starts_with("menus/prefabs/") {
            let bytes = vfs.read(&p).expect("prefab read");
            prefabs.insert(norm, String::from_utf8_lossy(&bytes).to_string());
        }
    }
    let resolver = |src: &str| -> Option<String> {
        let norm = src.replace('\\', "/").to_lowercase();
        if let Some(s) = prefabs.get(&format!("menus/{norm}")) {
            return Some(s.clone());
        }
        let base = norm.rsplit('/').next().unwrap_or(&norm);
        prefabs.get(&format!("menus/prefabs/{base}")).cloned()
    };
    let menu_xml = String::from_utf8_lossy(&vfs.read(path).expect("menu xml")).to_string();
    let globals_xml =
        String::from_utf8_lossy(&vfs.read("menus/globals.xml").expect("globals xml"))
            .to_string();
    TileMenu::load(&menu_xml, &globals_xml, &resolver).expect("tile menu")
}

fn load_fonts(vfs: &mut fo3_vfs::VfsManager) -> FontSet {
    let mut fonts = FontSet {
        fonts: HashMap::new(),
        texture_paths: HashMap::new(),
        default_id: 1,
    };
    for (id, name) in FONT_TABLE {
        let bytes = vfs
            .read(&format!("textures/fonts/{name}.fnt"))
            .expect("fnt read");
        let font = fo3_render::menu_tile::fontset::parse_fnt(&bytes).expect("fnt parse");
        fonts
            .texture_paths
            .insert(id, FontSet::texture_path_for_name(&font.texture_name));
        fonts.fonts.insert(id, font);
    }
    fonts
}

fn load_atlas(vfs: &mut fo3_vfs::VfsManager) -> TextureAtlas {
    let tai = vfs
        .read("textures/interface/interfaceshared.tai")
        .expect("tai read");
    TextureAtlas::parse(&String::from_utf8_lossy(&tai))
}

fn fnt_bytes(vfs: &mut fo3_vfs::VfsManager, name: &str) -> Vec<u8> {
    vfs.read(&format!("textures/fonts/{name}.fnt"))
        .expect("fnt read")
}

/// .fnt ヘッダのフォントサイズ (独立読み)。
fn independent_font_size(fnt_bytes: &[u8]) -> f32 {
    f32::from_le_bytes(fnt_bytes[0..4].try_into().unwrap())
}

/// 独立 .fnt リーダによる送り幅合計
/// (規則: 送り幅 = 幅 + カーニング左 + カーニング右)。
fn independent_measure(fnt_bytes: &[u8], text: &str) -> f32 {
    let mut total = 0.0f32;
    for c in text.chars() {
        let b = (c as usize).min(255);
        let base = 296 + b * 56;
        let g = |k: usize| -> f32 {
            f32::from_le_bytes(
                fnt_bytes[base + k * 4..base + k * 4 + 4].try_into().unwrap(),
            )
        };
        total += g(9) + g(11) + g(12);
    }
    total
}

/// 独立の単語折り返し (fontset::layout と同じ貪欲規則を
/// 独立リーダの送り幅で再現)。(行数, 最大行幅) を返す。
fn independent_wrap(fnt_bytes: &[u8], text: &str, wrapwidth: f32) -> (usize, f32) {
    let space_w = independent_measure(fnt_bytes, " ");
    let mut lines: Vec<f32> = Vec::new();
    for paragraph in text.split('\n') {
        let mut cur_w = 0.0f32;
        let mut has_word = false;
        for word in paragraph.split_whitespace() {
            let word_w = independent_measure(fnt_bytes, word);
            let needed = if !has_word {
                word_w
            } else {
                cur_w + space_w + word_w
            };
            if wrapwidth > 0.0 && needed > wrapwidth && has_word {
                lines.push(cur_w);
                cur_w = word_w;
            } else {
                cur_w = needed;
            }
            has_word = true;
        }
        lines.push(cur_w);
    }
    let max_w = lines.iter().cloned().fold(0.0f32, f32::max);
    (lines.len(), max_w)
}

fn env<'a>(
    fonts: &'a FontSet,
    strings: &'a HashMap<String, String>,
    palette: &'a HashMap<String, [f32; 3]>,
    io: &'a HashMap<String, Value>,
) -> fo3_render::menu_tile::EvalEnv<'a> {
    fo3_render::menu_tile::EvalEnv {
        screen: fo3_render::menu_tile::ScreenEnv {
            width: 1280.0,
            height: 720.0,
            cropx: 0.0,
            cropy: 0.0,
            resolutionconverter: 1280.0 / 1024.0,
        },
        fonts,
        strings,
        palette,
        io,
    }
}

fn palette() -> HashMap<String, [f32; 3]> {
    let mut p = HashMap::new();
    p.insert("hudmain".to_string(), [0.2, 1.0, 0.4]);
    p
}

const SAMPLE_TEXT: &str = "THE RADIATION LEVELS IN THIS AREA ARE DANGEROUSLY HIGH. \
    SEEK SHELTER IMMEDIATELY AND AWAIT FURTHER INSTRUCTIONS FROM THE OVERSEER.";

/// MessagePresenter と同じデータフローをハーネス側で再現し、
/// (MainRect 矩形, 描画リスト) を返す。
fn drive_message(
    menu: &mut TileMenu,
    fonts: &FontSet,
    io: &HashMap<String, Value>,
    buttons: &[&str],
    icon: Option<&str>,
) -> ([f32; 4], Vec<DrawItem>) {
    let strings: HashMap<String, String> = HashMap::new();
    let pal = palette();
    let e = env(fonts, &strings, &pal, io);
    let font2 = fonts.get(2).expect("font2");
    let max_w = 700.0f32;
    let horbuf = 40.0f32;
    let text_wrap = max_w - 2.0 * horbuf - if icon.is_some() { 120.0 } else { 0.0 };
    let text_layout = font2.layout(SAMPLE_TEXT, text_wrap);
    let mut max_label_w = 0.0f32;
    let mut item_heights = Vec::new();
    for label in buttons {
        let l = font2.layout(label, text_wrap - 60.0);
        max_label_w = max_label_w.max(l.width);
        item_heights.push(l.height + 20.0);
    }
    let list_h: f32 = item_heights.iter().sum();
    let content_w = if buttons.is_empty() {
        text_layout.width
    } else {
        text_layout.width.max(max_label_w + 60.0)
    };
    let menu_w = (content_w + 2.0 * horbuf).clamp(200.0, max_w);
    let list_w = menu_w - 2.0 * horbuf;

    let mut instances = Vec::new();
    while instances.len() < buttons.len() {
        let roots = menu.instantiate("MM_ButtonTemplate", "MM_ButtonList");
        assert!(!roots.is_empty(), "button template instantiation");
        instances.extend(roots);
    }
    menu.clear_dynamics();
    menu.set_dynamic("MM_MainRect", "width", Value::Num(menu_w));
    menu.set_dynamic("MM_Title", "string", Value::Text(String::new()));
    menu.set_dynamic("MM_Title", "visible", Value::Num(0.0));
    menu.set_dynamic(
        "MM_MessageText",
        "string",
        Value::Text(SAMPLE_TEXT.to_string()),
    );
    if let Some(icon) = icon {
        menu.set_dynamic("MM_MessageIcon", "filename", Value::Text(icon.to_string()));
        menu.set_dynamic("MM_MessageIcon", "visible", Value::Num(1.0));
    }
    menu.set_dynamic("MM_ButtonList", "width", Value::Num(list_w));
    menu.set_dynamic("MM_ButtonList", "height", Value::Num(list_h));
    let mut y_acc = 0.0f32;
    for (i, &root) in instances.iter().enumerate() {
        menu.set_dynamic_at(root, "string", Value::Text(buttons[i].to_string()));
        menu.set_dynamic_at(root, "_y", Value::Num(y_acc));
        menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
        y_acc += item_heights[i];
    }
    let main = menu.tile_box(&e, "MM_MainRect").expect("main rect").rect;
    let items = menu.draw(&e, None, 1.0);
    (main, items)
}

#[test]
fn message_menu_layout_matches_xml() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut menu = load_menu(&mut vfs, "menus/message_menu.xml");
    let fonts = load_fonts(&mut vfs);
    let fnt2 = fnt_bytes(&mut vfs, "baked-in_monofonto_large");
    let fnt6 = fnt_bytes(&mut vfs, "glow_futura_caps_large");
    let font6_size = independent_font_size(&fnt6);
    assert!(approx(font6_size, 52.0), "font6 size from header");

    // io() = root トレイト (bootstrap: io 空で root を評価する)。
    let strings: HashMap<String, String> = HashMap::new();
    let pal = palette();
    let empty_io: HashMap<String, Value> = HashMap::new();
    let mut io: HashMap<String, Value> = HashMap::new();
    {
        let e = env(&fonts, &strings, &pal, &empty_io);
        for name in ["_MinMenuWidth", "_MaxMenuWidth", "_horbuf", "_verbuf"] {
            let v = menu.root_trait_num(&e, name);
            io.insert(name.to_string(), Value::Num(v));
        }
    }
    assert_eq!(io["_MinMenuWidth"].as_num(), 200.0);
    assert_eq!(io["_MaxMenuWidth"].as_num(), 700.0);
    assert_eq!(io["_horbuf"].as_num(), 40.0);
    assert_eq!(io["_verbuf"].as_num(), 20.0);

    // --- ボタン 2 件・アイコン無し ---
    let (lines620, text_w620) = independent_wrap(&fnt2, SAMPLE_TEXT, 620.0);
    assert!(lines620 >= 2, "sample text must wrap at 620");
    let (main, items) = drive_message(&mut menu, &fonts, &io, &["OK", "CANCEL"], None);
    // menu_w は合成規則 (S-GUI-15) を独立値で再現する:
    // max(本文最大行幅, 最長ラベル+60) + 2×_horbuf を [200, 700] で制限。
    let cancel_w = independent_measure(&fnt2, "CANCEL");
    let expect_w = (text_w620.max(cancel_w + 60.0) + 80.0).clamp(200.0, 700.0);
    let text_h = lines620 as f32 * 36.0;
    let text_y_rel = -10.0 + font6_size + 20.0 - 5.0;
    let list_y_rel = text_y_rel + text_h + 20.0;
    let expect_h = list_y_rel + 112.0 + 20.0;
    assert!(approx(main[2], expect_w), "MainRect width: {main:?}");
    assert!(
        approx(main[0], (1280.0 - expect_w) / 2.0),
        "MainRect x: {main:?}"
    );
    assert!(approx(main[3], expect_h), "MainRect height: {main:?}");
    assert!(
        approx(main[1], (720.0 - expect_h) / 2.0),
        "MainRect y: {main:?}"
    );

    // MM_MessageText の矩形: x = 原点+40、y = 原点+text_y_rel、
    // 幅 = 独立折り返しの最大行幅、高さ = 行数×36。
    let e = env(&fonts, &strings, &pal, &io);
    let mt = menu.tile_box(&e, "MM_MessageText").expect("message text");
    assert!(approx(mt.rect[0], main[0] + 40.0), "text x: {:?}", mt.rect);
    assert!(approx(mt.rect[1], main[1] + text_y_rel), "text y: {:?}", mt.rect);
    assert!(approx(mt.rect[2], text_w620), "text w: {:?}", mt.rect);
    assert!(approx(mt.rect[3], text_h), "text h: {:?}", mt.rect);

    // 描画順: 背景 → 本文 → ボタン。背景の alpha は globals の 32。
    let first = items.first().expect("first item");
    match first {
        DrawItem::Image { tile, color, .. } => {
            assert_eq!(tile, "MM_Background");
            assert!(approx(color[3], 32.0 / 255.0), "bg alpha: {color:?}");
            assert!(
                approx(color[1], 128.0 / 255.0),
                "bg green (hudmain × brightness 128): {color:?}"
            );
        }
        other => panic!("first item must be MM_Background image: {other:?}"),
    }
    let bg = match &items[0] {
        DrawItem::Image { rect, .. } => *rect,
        _ => unreachable!(),
    };
    assert!(approx(bg[2], expect_w * 1.1), "bg w: {bg:?}");
    assert!(approx(bg[3], expect_h * 1.3), "bg h: {bg:?}");
    assert!(approx(bg[0], main[0] - bg[2] * 0.04), "bg x: {bg:?}");
    assert!(approx(bg[1], main[1] - bg[3] * 0.1), "bg y: {bg:?}");

    let pos_of = |name: &str| {
        items.iter().position(|it| match it {
            DrawItem::Text { tile, .. } => tile == name,
            _ => false,
        })
    };
    let text_pos = pos_of("MM_MessageText").expect("message text item");
    let btn_pos = pos_of("ListItemText").expect("button text item");
    assert!(text_pos < btn_pos, "draw order text < buttons");

    // ボタン文字の開始位置: アンカー (MainRect 原点 + 30 (リスト x)
    // + 32 (highlight x) + 583/2 (ボタン幅/2)) − ラベル実測幅/2。
    // 先頭グリフの x はカーニング誤差が乗らない (パイロットの実績)。
    let btn_items: Vec<&DrawItem> = items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile, .. } if tile == "ListItemText"))
        .collect();
    assert_eq!(btn_items.len(), 2, "two button labels");
    let glyph_first = |it: &DrawItem| -> (f32, f32) {
        match it {
            DrawItem::Text { glyphs, .. } => {
                let first = glyphs.first().expect("glyph").rect;
                (first[0], first[1])
            }
            _ => unreachable!(),
        }
    };
    // リスト幅は種 (menu_w − 80) を XML の min 620 が制限した値。
    // highlight 幅 = リスト幅 − 32 (scrollbar 分) − 5、ボタン幅はその copy。
    let list_w = (expect_w - 80.0).min(620.0);
    let list_x = (expect_w - list_w) / 2.0 - 10.0;
    let anchor = main[0] + list_x + 32.0 + (list_w - 37.0) / 2.0;
    let (x0, y0) = glyph_first(btn_items[0]);
    let (x1, y1) = glyph_first(btn_items[1]);
    let ok_w = independent_measure(&fnt2, "OK");
    let cancel_w = independent_measure(&fnt2, "CANCEL");
    assert!(
        (x0 - (anchor - ok_w / 2.0)).abs() < 0.5,
        "button OK first glyph {x0} vs {}",
        anchor - ok_w / 2.0
    );
    assert!(
        (x1 - (anchor - cancel_w / 2.0)).abs() < 0.5,
        "button CANCEL first glyph {x1} vs {}",
        anchor - cancel_w / 2.0
    );
    assert!(approx(y1 - y0, 56.0), "button pitch {} vs 56", y1 - y0);
}

#[test]
fn message_menu_buttonless_and_icon_variants() {
    let Some(mut vfs) = load_vfs() else { return };
    let fonts = load_fonts(&mut vfs);
    let fnt2 = fnt_bytes(&mut vfs, "baked-in_monofonto_large");
    let fnt6 = fnt_bytes(&mut vfs, "glow_futura_caps_large");
    let font6_size = independent_font_size(&fnt6);
    let strings: HashMap<String, String> = HashMap::new();
    let pal = palette();
    let mut io: HashMap<String, Value> = HashMap::new();
    io.insert("_MinMenuWidth".to_string(), Value::Num(200.0));
    io.insert("_MaxMenuWidth".to_string(), Value::Num(700.0));
    io.insert("_horbuf".to_string(), Value::Num(40.0));
    io.insert("_verbuf".to_string(), Value::Num(20.0));

    // --- ボタン無し: リスト高 0 で MainRect が本文だけに縮む ---
    let mut menu = load_menu(&mut vfs, "menus/message_menu.xml");
    let (lines620, text_w620) = independent_wrap(&fnt2, SAMPLE_TEXT, 620.0);
    let text_h = lines620 as f32 * 36.0;
    let (main, items) = drive_message(&mut menu, &fonts, &io, &[], None);
    let expect_h = (-10.0 + font6_size + 20.0 - 5.0) + text_h + 20.0 + 0.0 + 20.0;
    assert!(approx(main[3], expect_h), "buttonless height: {main:?}");
    assert!(
        !items
            .iter()
            .any(|it| matches!(it, DrawItem::Text { tile, .. } if tile == "ListItemText")),
        "no button items when buttonless"
    );

    // --- アイコン有り: 本文 x が +120 寄り、wrapwidth 500 で
    // 折り返し幅が変わる (本サンプル文では行数は同数で最大行幅が縮む) ---
    let mut menu = load_menu(&mut vfs, "menus/message_menu.xml");
    let (lines500, text_w500) = independent_wrap(&fnt2, SAMPLE_TEXT, 500.0);
    assert!(text_w500 < text_w620, "narrower wrap shrinks lines");
    let icon_path = "Interface\\Icons\\MessageIcons\\TestIcon.dds";
    let (main, items) = drive_message(&mut menu, &fonts, &io, &["OK"], Some(icon_path));
    let e = env(&fonts, &strings, &pal, &io);
    let mt = menu.tile_box(&e, "MM_MessageText").expect("message text");
    assert!(approx(mt.rect[0], main[0] + 160.0), "icon text x: {:?}", mt.rect);
    assert!(
        approx(mt.rect[2], text_w500),
        "icon text w (wrapwidth 500): {:?}",
        mt.rect
    );
    assert!(
        approx(mt.rect[3], lines500 as f32 * 36.0),
        "icon text h: {:?}",
        mt.rect
    );
    assert!(
        items.iter().any(|it| matches!(it,
            DrawItem::Image { tile, texture, .. }
            if tile == "MM_MessageIcon"
                && texture == "textures/interface/icons/messageicons/testicon.dds")),
        "icon image item with record texture path"
    );
}

#[test]
fn hud_tiles_match_xml() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut menu = load_menu(&mut vfs, "menus/main/hud_main_menu.xml");
    let fonts = load_fonts(&mut vfs);
    let atlas = load_atlas(&mut vfs);
    let fnt7 = fnt_bytes(&mut vfs, "monofonto_verylarge02_dialogs2");
    let strings: HashMap<String, String> = HashMap::new();
    let pal = palette();
    let io: HashMap<String, Value> = HashMap::new();
    let e = env(&fonts, &strings, &pal, &io);

    // ルート visible は XML 既定で &false; → 描画リストは空。
    let items = menu.draw(&e, Some(&atlas), 1.0);
    assert!(items.is_empty(), "HUD hidden by default: {} items", items.len());

    // クロスヘア実体 (HudPresenter と同じ合成)。
    let roots = menu.instantiate("template_reticle_center", "ReticleCenter");
    assert_eq!(roots.len(), 1, "reticle instantiation");
    let reticle = roots[0];
    menu.set_dynamic("HUDMainMenu", "visible", Value::Num(1.0));
    let img_x = (1280.0 - 63.0) / 2.0 + 2.0;
    let img_y = (720.0 - 75.0) / 2.0 + 9.0;
    menu.set_dynamic_at(reticle, "x", Value::Num(img_x));
    menu.set_dynamic_at(reticle, "y", Value::Num(img_y));
    menu.set_dynamic_at(reticle, "visible", Value::Num(1.0));
    let items = menu.draw(&e, Some(&atlas), 1.0);
    let ret = items
        .iter()
        .find(|it| matches!(it, DrawItem::Image { tile, .. } if tile == "reticle_center"))
        .expect("reticle item");
    match ret {
        DrawItem::Image {
            rect,
            texture,
            color,
            ..
        } => {
            assert!(approx(rect[0], img_x), "reticle x: {rect:?}");
            assert!(approx(rect[1], img_y), "reticle y: {rect:?}");
            assert!(approx(rect[2], 64.0) && approx(rect[3], 64.0), "reticle size: {rect:?}");
            assert_eq!(texture, "textures/interface/interfaceshared0.dds");
            assert!(approx(color[3], 1.0), "reticle alpha: {color:?}");
        }
        _ => unreachable!(),
    }

    // クロスヘア消灯: 実体の visible 0 で項目が消える。
    menu.set_dynamic_at(reticle, "visible", Value::Num(0.0));
    // 動的値は後勝ちで評価されるよう、列の末尾に積まれている。
    let items = menu.draw(&e, Some(&atlas), 1.0);
    assert!(
        !items
            .iter()
            .any(|it| matches!(it, DrawItem::Image { tile, .. } if tile == "reticle_center")),
        "reticle hidden when rule is off"
    );

    // 字幕実体 2 件 (HudPresenter と同じ合成)。
    let sub_x = (1280.0 - 800.0) / 2.0;
    let sub_y = 720.0 - 110.0 - 20.0;
    let texts = ["FIRST LINE", "SECOND LINE IS LONGER"];
    let mut insts = Vec::new();
    while insts.len() < texts.len() {
        let roots = menu.instantiate("template_justify_center_text", "Subtitles");
        assert!(!roots.is_empty(), "subtitle instantiation");
        insts.extend(roots);
    }
    let mut y_acc = 0.0f32;
    for (i, &inst) in insts.iter().enumerate() {
        menu.set_dynamic_at(inst, "string", Value::Text(texts[i].to_string()));
        menu.set_dynamic_at(inst, "x", Value::Num(sub_x + 400.0));
        menu.set_dynamic_at(inst, "y", Value::Num(sub_y + y_acc));
        menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
        y_acc += 36.0;
    }
    let items = menu.draw(&e, Some(&atlas), 1.0);
    let sub_items: Vec<&DrawItem> = items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile, .. } if tile == "justify_center_text"))
        .collect();
    assert_eq!(sub_items.len(), 2, "two subtitle items");
    for (i, it) in sub_items.iter().enumerate() {
        match it {
            DrawItem::Text { glyphs, .. } => {
                // 先頭グリフ x = アンカー (640) − 実測幅/2 (中央寄せ)。
                let first_x = glyphs.first().expect("glyph").rect[0];
                let expect_w = independent_measure(&fnt7, texts[i]);
                assert!(
                    (first_x - (640.0 - expect_w / 2.0)).abs() < 0.5,
                    "subtitle {i} first glyph {first_x} vs {}",
                    640.0 - expect_w / 2.0
                );
            }
            _ => unreachable!(),
        }
    }
    let y_of = |it: &DrawItem| match it {
        DrawItem::Text { glyphs, .. } => glyphs.first().expect("glyph").rect[1],
        _ => unreachable!(),
    };
    assert!(
        approx(y_of(sub_items[1]) - y_of(sub_items[0]), 36.0),
        "subtitle pitch = font 7 line height"
    );

    // フェード 0: 全項目 alpha 0。
    menu.set_dynamic_at(reticle, "visible", Value::Num(1.0));
    let items = menu.draw(&e, Some(&atlas), 0.0);
    assert!(!items.is_empty());
    for it in &items {
        let a = match it {
            DrawItem::Image { color, .. } => color[3],
            DrawItem::Text { color, .. } => color[3],
        };
        assert!(approx(a, 0.0), "fade 0 forces alpha 0: {a}");
    }
}
