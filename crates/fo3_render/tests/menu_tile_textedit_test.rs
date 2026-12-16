//! TextEditMenu タイル描画の測定ハーネス。
//!
//! 出荷 `menus/dialog/texteditmenu.xml` を実データ (Misc/Textures BSA)
//! から読み、描画リストのタイル位置・寸法・色・順序を、XML の数値から
//! 独立に計算した期待値と照合する (スクリーンショットの目視ではない)。
//! 実データが無い環境では graceful skip する。
//!
//! 期待値の根拠 (全て出荷 XML の実数):
//! - TEM_MainRect: 720×180、x=(画面幅−720)/2、y=(画面高−180)/2
//! - TEM_Background: MainRect 原点 + (−25, −25)、770×230、
//!   alpha = globals `_background_fill_alpha` = 32
//! - bracket の線厚 = globals `_line_thickness` = 2 × resolutionconverter
//! - textedit_prompt (id 2): アンカー (MainRect 原点 + (360, 32))、
//!   文字列は中央寄せ
//! - textedit_text (id 0): y = MainRect 原点 + (180 − 行高) / 2
//! - OK hotrect (id 1): _x = 720−16、_y = 180 − 高さ − 16、
//!   幅 = "OK" 実測幅 + _horbuf 20、高さ = 行高 + _verbuf 20、右寄せ

use std::collections::HashMap;

use fo3_render::menu_tile::{
    emit_batch, EvalEnv, FontSet, ScreenEnv, TileMenu, Value,
};
use fo3_render::{TextBatch, TextureAtlas};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

struct Fixture {
    menu: TileMenu,
    fonts: FontSet,
    atlas: TextureAtlas,
    strings: HashMap<String, String>,
    palette: HashMap<String, [f32; 3]>,
    io: HashMap<String, Value>,
}

fn load_fixture() -> Option<Fixture> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));

    let mut prefabs: HashMap<String, String> = HashMap::new();
    for path in vfs.all_file_paths() {
        // all_file_paths はバックスラッシュ区切りの原名を返す。
        let norm = path.replace('\\', "/").to_lowercase();
        if norm.starts_with("menus/prefabs/") {
            let bytes = vfs.read(&path).expect("prefab read");
            prefabs.insert(norm, String::from_utf8_lossy(&bytes).to_string());
        }
    }
    let resolver = |src: &str| -> Option<String> {
        // include src は `prefabs\...` 形式と裸名形式が混在する。
        let norm = src.replace('\\', "/").to_lowercase();
        if let Some(s) = prefabs.get(&format!("menus/{norm}")) {
            return Some(s.clone());
        }
        let base = norm.rsplit('/').next().unwrap_or(&norm);
        prefabs.get(&format!("menus/prefabs/{base}")).cloned()
    };
    let menu_xml = String::from_utf8_lossy(
        &vfs.read("menus/dialog/texteditmenu.xml").expect("menu xml"),
    )
    .to_string();
    let globals_xml =
        String::from_utf8_lossy(&vfs.read("menus/globals.xml").expect("globals xml"))
            .to_string();
    let menu = TileMenu::load(&menu_xml, &globals_xml, &resolver).expect("tile menu");

    let mut fonts = FontSet {
        fonts: HashMap::new(),
        texture_paths: HashMap::new(),
        default_id: 1,
    };
    for (id, name) in [(1u32, "glow_monofonto_medium"), (2, "baked-in_monofonto_large")] {
        let bytes = vfs
            .read(&format!("textures/fonts/{name}.fnt"))
            .expect("fnt read");
        let font = fo3_render::menu_tile::fontset::parse_fnt(&bytes).expect("fnt parse");
        fonts
            .texture_paths
            .insert(id, FontSet::texture_path_for_name(&font.texture_name));
        fonts.fonts.insert(id, font);
    }
    let tai = vfs
        .read("textures/interface/interfaceshared.tai")
        .expect("tai read");
    let atlas = TextureAtlas::parse(&String::from_utf8_lossy(&tai));

    let mut strings = HashMap::new();
    strings.insert("sEnterName".to_string(), "Enter character name.".to_string());
    strings.insert("sOk".to_string(), "OK".to_string());
    let mut palette = HashMap::new();
    palette.insert("hudmain".to_string(), [0.2, 1.0, 0.4]);
    Some(Fixture {
        menu,
        fonts,
        atlas,
        strings,
        palette,
        io: HashMap::new(),
    })
}

fn env<'a>(
    fonts: &'a FontSet,
    strings: &'a HashMap<String, String>,
    palette: &'a HashMap<String, [f32; 3]>,
    io: &'a HashMap<String, Value>,
    rc: f32,
) -> EvalEnv<'a> {
    EvalEnv {
        screen: ScreenEnv {
            width: 1280.0,
            height: 720.0,
            cropx: 0.0,
            cropy: 0.0,
            resolutionconverter: rc,
        },
        fonts,
        strings,
        palette,
        io,
    }
}

/// .fnt バイト列から独立に送り幅合計を計算する (fontset の実装と
/// 独立した検証用リーダ。規則: 送り幅 = 幅 + カーニング左 + カーニング右)。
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

fn fnt_bytes(name: &str) -> Vec<u8> {
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(
        fo3_bsa::BsaArchive::open(format!("{DATA_DIR}/Fallout - Textures.bsa"))
            .expect("textures bsa"),
    );
    vfs.read(&format!("textures/fonts/{name}.fnt"))
        .expect("fnt read")
}

#[test]
fn textedit_layout_matches_xml() {
    let Some(mut fx) = load_fixture() else { return };
    let e = env(&fx.fonts, &fx.strings, &fx.palette, &fx.io, 1.0);

    // TEM_MainRect: (1280−720)/2=280, (720−180)/2=270
    let main = fx.menu.tile_box(&e, "TEM_MainRect").expect("main rect");
    assert_eq!(main.rect, [280.0, 270.0, 720.0, 180.0]);

    // globals の実値: _background_fill_alpha = 32 (埋め込み 200 ではない)
    let bg_alpha = fx
        .menu
        .tile_trait_num(&e, "TEM_Background", "alpha")
        .expect("bg alpha");
    assert_eq!(bg_alpha, 32.0);

    // bracket の MainLine の高さ = globals _line_thickness
    // = 2 × resolutionconverter (=1.0) = 2
    let mainline = fx.menu.tile_box(&e, "MainLine").expect("mainline");
    assert_eq!(mainline.rect[3], 2.0);

    // プロンプトのアンカー: MainRect 原点 + (720/2, 32) = (640, 302)
    let prompt = fx.menu.tile_box(&e, "textedit_prompt").expect("prompt");
    assert_eq!(prompt.anchor, [640.0, 302.0]);

    // 入力テキスト: "Ava" を供給すると y は縦中央 (180−行高26)/2 → 347
    fx.menu.set_dynamic(
        "textedit_text",
        "string",
        Value::Text("Ava".to_string()),
    );
    let field = fx.menu.tile_box(&e, "textedit_text").expect("field");
    assert_eq!(field.rect[1], 270.0 + (180.0 - 26.0) / 2.0);
    // 幅は独立計測と一致する
    let expect_w = independent_measure(&fnt_bytes("glow_monofonto_medium"), "Ava");
    assert!(
        (field.rect[2] - expect_w).abs() < 0.01,
        "field width {} vs independent {}",
        field.rect[2],
        expect_w
    );

    // OK hotrect: 幅 = "OK"(font2) 実測 + 20、高さ = 行高 + 20
    let ok = fx
        .menu
        .tile_box(&e, "textedit_button_ok")
        .expect("ok button");
    let ok_text_w = independent_measure(&fnt_bytes("baked-in_monofonto_large"), "OK");
    let expect_ok_w = ok_text_w + 20.0;
    assert!(
        (ok.rect[2] - expect_ok_w).abs() < 0.01,
        "ok width {} vs {}",
        ok.rect[2],
        expect_ok_w
    );
    // font2 = baked-in_monofonto_large の行高 (.fnt ヘッダ実測 36) + _verbuf 20
    let font2_size = f32::from_le_bytes(
        fnt_bytes("baked-in_monofonto_large")[0..4].try_into().unwrap(),
    );
    let expect_ok_h = font2_size + 20.0;
    assert_eq!(ok.rect[3], expect_ok_h);
    // 右寄せ: 左端 = MainRect.x + (720−16) − 幅
    assert!((ok.rect[0] - (280.0 + 704.0 - expect_ok_w)).abs() < 0.01);
    // y = MainRect.y + (180 − 高さ − 16)
    assert_eq!(ok.rect[1], 270.0 + 180.0 - expect_ok_h - 16.0);
}

#[test]
fn textedit_draw_list_order_and_fade() {
    let Some(mut fx) = load_fixture() else { return };
    let e = env(&fx.fonts, &fx.strings, &fx.palette, &fx.io, 1.0);
    fx.menu.set_dynamic(
        "textedit_text",
        "string",
        Value::Text("Ava".to_string()),
    );

    // フェード t=0: 全項目の alpha が 0
    let items0 = fx.menu.draw(&e, Some(&fx.atlas), 0.0);
    assert!(!items0.is_empty());
    for item in &items0 {
        let a = match item {
            fo3_render::menu_tile::DrawItem::Image { color, .. } => color[3],
            fo3_render::menu_tile::DrawItem::Text { color, .. } => color[3],
        };
        assert_eq!(a, 0.0, "fade=0 では全て透明なはず: {item:?}");
    }

    // フェード完了: 順序と内容
    let items = fx.menu.draw(&e, Some(&fx.atlas), 1.0);
    // 先頭は背景 (depth −1)
    match &items[0] {
        fo3_render::menu_tile::DrawItem::Image {
            tile,
            rect,
            texture,
            color,
            ..
        } => {
            assert_eq!(tile.as_str(), "TEM_Background");
            assert_eq!(*rect, [255.0, 245.0, 770.0, 230.0]);
            assert!(texture.ends_with("solid_black.dds"), "{texture}");
            assert!((color[3] - 32.0 / 255.0).abs() < 0.001);
        }
        other => panic!("先頭は背景のはず: {other:?}"),
    }
    // bracket の MainLine: (280, 270, 720, 2)、アトラス UV は solid.dds
    let mainline = items.iter().find_map(|it| match it {
        fo3_render::menu_tile::DrawItem::Image { tile, rect, uv, .. }
            if tile.as_str() == "MainLine" =>
        {
            Some((*rect, *uv))
        }
        _ => None,
    });
    let (ml_rect, ml_uv) = mainline.expect("MainLine があるはず");
    assert_eq!(ml_rect, [280.0, 270.0, 720.0, 2.0]);
    let (_, sub) = fx.atlas.lookup("solid.dds").expect("solid entry");
    assert_eq!(ml_uv, [sub.u_min, sub.v_min, sub.u_max, sub.v_max]);

    // mouseover=0 では OK の box (線) は描かれない (出荷プレハブの規則)
    let has_box_line = items.iter().any(|it| matches!(
        it,
        fo3_render::menu_tile::DrawItem::Image { tile, .. } if tile.as_str() == "top" || tile.as_str() == "bottom"
    ));
    assert!(!has_box_line, "mouseover=0 で box が出てはいけない");

    // button_text は prompt より前に描かれる (depth: hotrect 0 < text 3)
    let idx_of = |name: &str| {
        items.iter().position(|it| match it {
            fo3_render::menu_tile::DrawItem::Text { tile, .. } => tile.as_str() == name,
            _ => false,
        })
    };
    let btn = idx_of("button_text").expect("button_text");
    let prm = idx_of("textedit_prompt").expect("prompt");
    assert!(btn < prm, "button_text({btn}) < prompt({prm}) のはず");

    // プロンプトのグリフ列: 中央寄せ開始位置と総幅
    let prompt_item = items.iter().find_map(|it| match it {
        fo3_render::menu_tile::DrawItem::Text { tile, glyphs, .. }
            if tile.as_str() == "textedit_prompt" =>
        {
            Some(glyphs)
        }
        _ => None,
    });
    let glyphs = prompt_item.expect("prompt glyphs");
    let expect_w =
        independent_measure(&fnt_bytes("glow_monofonto_medium"), "Enter character name.");
    let first_x = glyphs.first().expect("glyph").rect[0];
    let last = glyphs.last().expect("glyph");
    let run_w = (last.rect[0] + last.rect[2]) - first_x;
    // 注: 最終グリフの矩形幅は送り幅と異なる (ピリオド等) ため、
    // 開始位置は「アンカー − 実測幅/2」で検証する。
    assert!(
        (first_x - (640.0 - expect_w / 2.0)).abs() < 0.01,
        "prompt first glyph x {first_x} vs {}",
        640.0 - expect_w / 2.0
    );
    assert!(run_w > 0.0);

    // mouseover=1 で box の線が現れる
    fx.menu.set_dynamic(
        "textedit_button_ok",
        "mouseover",
        Value::Num(1.0),
    );
    let items_hover = fx.menu.draw(&e, Some(&fx.atlas), 1.0);
    let has_box_line = items_hover.iter().any(|it| matches!(
        it,
        fo3_render::menu_tile::DrawItem::Image { tile, .. } if tile.as_str() == "top"
    ));
    assert!(has_box_line, "mouseover=1 で box の線が出るはず");

    // TextBatch へ流しても頂点が生成される (描画経路の疎通)
    let mut batch = TextBatch::default();
    emit_batch(&items, &mut batch);
    assert!(!batch.vertices.is_empty());
    assert!(!batch.commands.is_empty());
}

#[test]
fn line_thickness_scales_with_resolutionconverter() {
    let Some(mut fx) = load_fixture() else { return };
    let e2 = env(&fx.fonts, &fx.strings, &fx.palette, &fx.io, 2.0);
    let mainline = fx.menu.tile_box(&e2, "MainLine").expect("mainline");
    assert_eq!(mainline.rect[3], 4.0);
}
