//! CharGenMenu タイル提示の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) から char_gen_menu.xml を読み、本番の
//! 提示器 (`CharGenPresenter::render`) へ実データ (Fallout3.esm の
//! AVIF) を流し、次を固定する:
//! - MainRect / 背景の矩形が XML の式どおり (1280×720)
//! - 属性行のピッチ = フォント 2 の行高 + _VerticalSpacing
//!   (list_box_template.xml の規約。期待値は独立 .fnt リーダで算出)
//! - 値テキストが XML のアンカー (x=325、中央寄せ) に実測幅で置かれる
//! - 矢印の表示が状態モデルの増減可否と一致し、満配分で Done の
//!   _line_alpha が 127 → 255 へ変わる (XML の eq 条件)
//! - 選択説明が AVIF DESC そのものになる
//! - キー入力 → 状態モデル → タイル提示 → 確定書き込みの E2E
//! - タグページ: 14 行と選択マーカー、[DONE] 行でハイライト消去
//!
//! 実データが無い環境では graceful skip する。

use fo3_engine::chargen_menu::{ChargenMenu, ChargenMode};
use fo3_engine::chargen_points::{SpecialDistribution, TagSelection};
use fo3_esm::actor_values::av_index_of;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::menu_tile::{DrawItem, TileFont};
use fo3_render::TextBatch;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use winit::keyboard::KeyCode;

use crate::chargen_menu::handle_chargen_key;
use crate::chargen_presenter::{CharGenPage, CharGenPresenter};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const W: f32 = 1280.0;
const H: f32 = 720.0;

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

fn load_ctx() -> Option<EsmMasterContext> {
    if !std::path::Path::new(ESM_PATH).exists() {
        eprintln!("skip: Fallout3.esm not present");
        return None;
    }
    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

/// フォント 2 (正規対応表の monofonto_large) を独立に読む。
fn font2(vfs: &mut VfsManager) -> TileFont {
    let bytes = vfs
        .read("textures/fonts/monofonto_large.fnt")
        .expect("font2 bytes");
    fo3_render::menu_tile::fontset::parse_fnt(&bytes).expect("parse font2")
}

/// テキスト描画項目のグリフ列幅 (先頭左端 → 末尾右端)。
fn glyph_span(item: &DrawItem) -> (f32, f32) {
    let DrawItem::Text { glyphs, .. } = item else {
        panic!("text item expected");
    };
    let first = glyphs.first().expect("glyphs").rect;
    let last = glyphs.last().expect("glyphs").rect;
    (first[0], last[0] + last[2] - first[0])
}

fn text_items<'a>(items: &'a [DrawItem], tile: &str) -> Vec<&'a DrawItem> {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile: t, .. } if t == tile))
        .collect()
}

fn image_items<'a>(items: &'a [DrawItem], tile: &str) -> Vec<&'a DrawItem> {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Image { tile: t, .. } if t == tile))
        .collect()
}

#[test]
fn special_page_matches_shipped_xml() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let font = font2(&mut vfs);
    let vm = ScriptVm::default();
    let dist = SpecialDistribution::from_vm(&vm, 40);
    assert_eq!(dist.values, [5; 7]);

    let mut presenter = CharGenPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(
        CharGenPage::Special(&dist),
        &vm,
        &ctx,
        &mut batch,
        &mut vfs,
        W,
        H
    ));
    assert!(!batch.vertices.is_empty(), "描画項目がバッチへ出る");

    // MainRect: XML の中央寄せ式 (1280−1024)/2, (720−800)/2。
    let main = presenter.tile_box("CGM_MainRect", W, H).expect("mainrect");
    assert_eq!(main.rect, [128.0, -40.0, 1024.0, 800.0]);
    // 背景: MainRect から (−50, −125)、1144×1070、alpha は
    // globals の _background_fill_alpha = 32。
    let bg = presenter.tile_box("CGM_Background", W, H).expect("bg");
    assert_eq!(bg.rect, [78.0, -165.0, 1144.0, 1070.0]);
    let bg_item = image_items(presenter.draw_items(), "CGM_Background");
    assert_eq!(bg_item.len(), 1);
    let DrawItem::Image { color, .. } = bg_item[0] else {
        unreachable!()
    };
    assert!((color[3] - 32.0 / 255.0).abs() < 0.01, "背景 alpha: {}", color[3]);

    // 行ピッチ = 行高 (独立実測) + _VerticalSpacing (XML 実測)。
    let vspace = presenter
        .tile_trait_num("CGM_Attribute", "_VerticalSpacing", W, H)
        .expect("vspace");
    let pitch = font.layout("Strength", 0.0).line_height + vspace;
    let row0 = presenter.row_root(true, 0).expect("row0");
    let row3 = presenter.row_root(true, 3).expect("row3");
    let b0 = presenter.tile_box_at(row0, W, H).expect("row0 box");
    let b3 = presenter.tile_box_at(row3, W, H).expect("row3 box");
    assert!(
        (b3.rect[1] - b0.rect[1] - 3.0 * pitch).abs() < 0.01,
        "行ピッチ: {} vs {}",
        b3.rect[1] - b0.rect[1],
        3.0 * pitch
    );

    // 項目名: 先頭行のグリフ列は行頭 +15 から実測幅で置かれる。
    let names = text_items(presenter.draw_items(), "ListItemText");
    assert_eq!(names.len(), 7, "属性行は 7 行");
    let expected_name = "Strength";
    let (nx, _nw) = glyph_span(names[0]);
    assert!((nx - (b0.rect[0] + 15.0)).abs() < 0.01, "名前 x: {nx}");
    let DrawItem::Text { glyphs, .. } = names[0] else {
        unreachable!()
    };
    assert_eq!(glyphs.len(), expected_name.len(), "名前のグリフ数");

    // 値テキスト: アンカーは行頭 +325、中央寄せで実測幅ぶん引く。
    let values = text_items(presenter.draw_items(), "CGM_Template_ItemValue");
    assert_eq!(values.len(), 7);
    let (vx, _vw) = glyph_span(values[0]);
    let five_w = font.layout("5", 0.0).width;
    assert!(
        (vx - (b0.rect[0] + 325.0 - five_w / 2.0)).abs() < 0.01,
        "値 x (中央寄せアンカー): {vx}"
    );

    // 矢印: 全行で増減とも表示 (値 5、基礎未満への減少も可、
    // 残点あり)。テクスチャは XML の _Filename_1。
    let left = image_items(presenter.draw_items(), "CGM_Template_LeftArrow");
    let right = image_items(presenter.draw_items(), "CGM_Template_RightArrow");
    assert_eq!(left.len(), 7, "左矢印 (減少) が全行に出る");
    assert_eq!(right.len(), 7, "右矢印 (増加) が全行に出る");
    for it in left.iter().chain(right.iter()) {
        let DrawItem::Image { texture, .. } = it else {
            unreachable!()
        };
        assert!(
            texture.ends_with("adjust_decrease.dds") || texture.ends_with("adjust_increase.dds"),
            "矢印テクスチャ: {texture}"
        );
    }

    // 未配分: Done は暗く (_line_alpha 127)、カウンタは残 5。
    let alpha = presenter
        .tile_trait_num("CGM_DoneButton", "_line_alpha", W, H)
        .expect("done alpha");
    assert!((alpha - 127.0).abs() < 0.01, "Done alpha: {alpha}");
    assert_eq!(
        presenter.tile_trait_string("CGM_PointCounter", "string", W, H),
        Some("5".to_string())
    );

    // 選択説明は AVIF DESC そのもの (実レコードから独立に引く)。
    let strength_desc = ctx
        .actor_value_map
        .values()
        .find(|r| av_index_of(&r.edid) == Some(5))
        .and_then(|r| r.description.clone())
        .expect("Strength AVIF DESC");
    assert!(!strength_desc.is_empty());
    assert_eq!(
        presenter.tile_trait_string("CGM_SelectionText", "string", W, H),
        Some(strength_desc)
    );

    // 満配分 (Strength 10): 右矢印が消え、Done が明るくなる。
    let mut dist2 = dist.clone();
    for _ in 0..5 {
        dist2.increase();
    }
    assert!(dist2.is_complete());
    let mut batch2 = TextBatch::default();
    assert!(presenter.render(
        CharGenPage::Special(&dist2),
        &vm,
        &ctx,
        &mut batch2,
        &mut vfs,
        W,
        H
    ));
    let right2 = image_items(presenter.draw_items(), "CGM_Template_RightArrow");
    assert_eq!(
        right2.len(),
        0,
        "満配分では全行の右矢印が消える (XML の _CurrPoints < _MaxPoints 条件)"
    );
    let alpha2 = presenter
        .tile_trait_num("CGM_DoneButton", "_line_alpha", W, H)
        .expect("done alpha2");
    assert!((alpha2 - 255.0).abs() < 0.01, "Done alpha 満配分: {alpha2}");
    assert_eq!(
        presenter.tile_trait_string("CGM_PointCounter", "string", W, H),
        Some("0".to_string())
    );
}

#[test]
fn special_page_interaction_end_to_end() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let mut vm = ScriptVm::default();
    let dist = SpecialDistribution::from_vm(&vm, 40);
    let mut menu = ChargenMenu {
        mode: ChargenMode::CharGenSpecial(dist),
        ..Default::default()
    };
    let mut presenter = CharGenPresenter::new();
    let render = |presenter: &mut CharGenPresenter,
                  menu: &ChargenMenu,
                  vm: &ScriptVm,
                  vfs: &mut VfsManager| {
        let ChargenMode::CharGenSpecial(d) = &menu.mode else {
            panic!("special page expected");
        };
        let mut batch = TextBatch::default();
        assert!(presenter.render(CharGenPage::Special(d), vm, &ctx, &mut batch, vfs, W, H));
    };

    // D キーで Strength 5 → 6。提示の _ValueString が追随する。
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyD, &mut vm));
    render(&mut presenter, &menu, &vm, &mut vfs);
    let row0 = presenter.row_root(true, 0).expect("row0");
    assert_eq!(
        presenter.tile_trait_string_at(row0, "_ValueString", W, H),
        Some("6".to_string())
    );

    // 残り 4 点を Strength へ。満配分で Done が有効化される。
    for _ in 0..4 {
        assert!(handle_chargen_key(&mut menu, KeyCode::KeyD, &mut vm));
    }
    render(&mut presenter, &menu, &vm, &mut vfs);
    let alpha = presenter
        .tile_trait_num("CGM_DoneButton", "_line_alpha", W, H)
        .expect("done alpha");
    assert!((alpha - 255.0).abs() < 0.01);

    // Enter で確定し、AV ストアへ Strength 10 が書かれる。
    assert!(handle_chargen_key(&mut menu, KeyCode::Enter, &mut vm));
    assert_eq!(menu.mode, ChargenMode::None);
    let player = FormId(0x0000_0014);
    assert_eq!(
        vm.actor_values_by_index[&player][&5],
        10.0,
        "確定値が AV ストアへ届く"
    );
}

#[test]
fn tags_page_rows_marker_and_highlight() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let vm = ScriptVm::default();
    let mut tags = TagSelection::from_vm(&vm, 3);
    assert_eq!(tags.skills.len(), 14);
    tags.toggle_current(); // 先頭行 (Barter) を指定

    let mut presenter = CharGenPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(
        CharGenPage::Tags(&tags),
        &vm,
        &ctx,
        &mut batch,
        &mut vfs,
        W,
        H
    ));
    let names = text_items(presenter.draw_items(), "ListItemText");
    assert_eq!(names.len(), 14, "スキル行は 14 行");
    let markers = image_items(presenter.draw_items(), "CGM_Template_ItemMarker");
    assert_eq!(markers.len(), 1, "マーカーは指定行のみ");
    let DrawItem::Image { texture, .. } = markers[0] else {
        unreachable!()
    };
    // texatlas 指定のためテクスチャはアトラス実体へ解決される。
    assert!(texture.ends_with("interfaceshared0.dds"), "マーカー: {texture}");

    // ハイライトはカーソル行 (高さ = 行高 − 1、list_box の式)。
    // 行高 = font 2 の行高 + _VerticalSpacing 20 であり、正規
    // font 2 (Monofonto_Large、行高 31) では 51 − 1 = 50。
    let f2 = font2(&mut vfs);
    let expect_hl = f2.size + 20.0 - 1.0;
    let hl = presenter.tile_box("lb_highlight_box", W, H).expect("hl");
    let row0 = presenter.row_root(false, 0).expect("row0");
    let b0 = presenter.tile_box_at(row0, W, H).expect("row0 box");
    assert!((hl.rect[1] - b0.rect[1]).abs() < 0.01, "ハイライト y");
    assert!(
        (hl.rect[3] - expect_hl).abs() < 0.01,
        "ハイライト高: {} (期待 {expect_hl})",
        hl.rect[3]
    );

    // [DONE] 行ではハイライトが消え、選択説明も空になる。
    let mut tags2 = tags.clone();
    while !tags2.cursor_on_done() {
        tags2.cursor_down();
    }
    let mut batch2 = TextBatch::default();
    assert!(presenter.render(
        CharGenPage::Tags(&tags2),
        &vm,
        &ctx,
        &mut batch2,
        &mut vfs,
        W,
        H
    ));
    assert_eq!(
        presenter.tile_trait_num("CGM_ItemList", "_selected_height", W, H),
        Some(0.0)
    );
    assert_eq!(
        presenter.tile_trait_string("CGM_SelectionText", "string", W, H),
        Some(String::new())
    );
}
