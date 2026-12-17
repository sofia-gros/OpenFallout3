//! RaceSexMenu コントロール提示の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) から race_sex_menu.xml を読み、本番の
//! 提示器 (`RaceSexPresenter::render`) へ実データ (Fallout3.esm の
//! RACE) を流し、次を固定する:
//! - パネル (RSM_Background) と顔領域 (RSM_Face_Grab) の矩形が
//!   XML の値どおりで、顔提示との合成が壊れていない
//! - スライダー実体 3 行 (Sex / Race / Hair Style) が表示帯
//!   (_top_bound 80 / _bot_bound 336) の内側に XML の寸法で並ぶ
//! - ラベル・表示値が正規文字列テーブルと RACE レコード FULL
//!   から供給される
//! - キー入力 → 状態モデル → タイル供給の E2E (性別切替・
//!   種族送り・フォーカス移動・Done 確定で VM へ反映)
//!
//! 実データが無い環境では graceful skip する。

use fo3_engine::chargen_menu::{ChargenMenu, ChargenMode};
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;
use winit::keyboard::KeyCode;

use crate::chargen_menu::handle_chargen_key;
use crate::racesex_presenter::RaceSexPresenter;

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

/// 状態モデルの現在値で提示器を描く。
fn render(
    presenter: &mut RaceSexPresenter,
    menu: &ChargenMenu,
    vm: &ScriptVm,
    ctx: &EsmMasterContext,
    vfs: &mut VfsManager,
) -> bool {
    let ChargenMode::RaceSex {
        cursor,
        is_female,
        race_index,
        hair_index,
    } = menu.mode
    else {
        panic!("RaceSex モードで描く");
    };
    let mut batch = TextBatch::default();
    presenter.render(
        cursor, is_female, race_index, hair_index, vm, ctx, &mut batch, vfs, W, H,
    )
}

fn text_count(items: &[DrawItem], tile: &str) -> usize {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile: t, .. } if t == tile))
        .count()
}

#[test]
fn racesex_controls_from_shipped_xml() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&ctx);

    let mut menu = ChargenMenu::new();
    menu.mode = ChargenMode::RaceSex {
        cursor: 0,
        is_female: false,
        race_index: 0,
        hair_index: 0,
    };
    let mut presenter = RaceSexPresenter::new();
    assert!(render(&mut presenter, &menu, &vm, &ctx, &mut vfs), "タイル提示が成功する");
    assert_eq!(presenter.slider_instances().len(), 3, "スライダー実体は 3 行");

    // パネルと顔領域の矩形は出荷 XML の値そのもの (顔提示との合成)。
    let bg = presenter.tile_box("RSM_Background", W, H).expect("RSM_Background").rect;
    assert_eq!(bg, [930.0, 550.0, 340.0, 500.0], "パネル矩形: {bg:?}");
    let face = presenter.tile_box("RSM_Face_Grab", W, H).expect("RSM_Face_Grab").rect;
    assert_eq!(face, [150.0, 50.0, 680.0, 620.0], "顔領域は従来実測と一致: {face:?}");

    // スライダー 3 行: パネル原点 + (x 10, _top_bound 80 から 64 ピッチ)。
    let roots: Vec<usize> = presenter.slider_instances().to_vec();
    for (i, root) in roots.iter().enumerate() {
        let b = presenter.tile_box_at(*root, W, H).expect("slider box").rect;
        assert_eq!(
            b,
            [940.0, 630.0 + 64.0 * i as f32, 320.0, 64.0],
            "スライダー {i} の矩形: {b:?}"
        );
        let visible = presenter.tile_trait_num_at(*root, "visible", W, H).expect("visible");
        assert_eq!(visible, 1.0, "スライダー {i} は表示される");
        let pos = presenter.tile_trait_num_at(*root, "_position", W, H).expect("_position");
        assert_eq!(pos, 0.0, "スライダー {i} は表示帯の内側");
    }

    // ラベルと表示値は正規文字列テーブル / RACE FULL から。
    let label0 = presenter.tile_trait_string_at(roots[0], "string", W, H).expect("label0");
    assert_eq!(label0, "Sex");
    let value0 = presenter.tile_trait_string_at(roots[0], "user5", W, H).expect("value0");
    assert_eq!(value0, "Male");
    let label1 = presenter.tile_trait_string_at(roots[1], "string", W, H).expect("label1");
    assert_eq!(label1, "Race");
    let value1 = presenter.tile_trait_string_at(roots[1], "user5", W, H).expect("value1");
    assert_eq!(value1, "Caucasian", "種族表示は RACE レコード FULL");
    let label2 = presenter.tile_trait_string_at(roots[2], "string", W, H).expect("label2");
    assert_eq!(label2, "Hair Style");

    // 下部ボタンの文字列はコード供給 (プレハブ既定 "Button Text"
    // ではない)。
    let next = presenter
        .tile_trait_string("RSM_next_button", "string", W, H)
        .expect("next string");
    assert_eq!(next, "Done");
    let back = presenter
        .tile_trait_string("RSM_back_button", "string", W, H)
        .expect("back string");
    assert_eq!(back, "Back");

    // 描画リスト: ラベルと値のテキスト、パネル画像が出る。
    let items = presenter.draw_items();
    assert_eq!(text_count(items, "RSM_slider_label"), 3, "ラベル 3 行が描かれる");
    assert_eq!(text_count(items, "RSM_slider_value"), 3, "表示値 3 行が描かれる");
    assert!(
        items.iter().any(|it| matches!(it, DrawItem::Image { tile, .. } if tile == "RSM_Background")),
        "パネル画像が描かれる"
    );
}

#[test]
fn racesex_controls_follow_state_model() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&ctx);

    let mut menu = ChargenMenu::new();
    menu.mode = ChargenMode::RaceSex {
        cursor: 0,
        is_female: false,
        race_index: 0,
        hair_index: 0,
    };
    let mut presenter = RaceSexPresenter::new();
    assert!(render(&mut presenter, &menu, &vm, &ctx, &mut vfs));
    let roots: Vec<usize> = presenter.slider_instances().to_vec();

    // D キー: Sex 行の値を右へ (Male → Female)。
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyD, &mut vm));
    assert!(render(&mut presenter, &menu, &vm, &ctx, &mut vfs));
    let sex = presenter.tile_trait_num_at(roots[0], "user1", W, H).expect("sex user1");
    assert_eq!(sex, 1.0, "性別スライダーが女性側へ");
    let sex_text = presenter.tile_trait_string_at(roots[0], "user5", W, H).expect("sex user5");
    assert_eq!(sex_text, "Female");
    let over0 = presenter.tile_trait_num_at(roots[0], "mouseover", W, H).expect("over0");
    assert_eq!(over0, 1.0, "フォーカス行へ mouseover が供給される");

    // S → D: Race 行へ移動して種族を送る。
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyS, &mut vm));
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyD, &mut vm));
    assert!(render(&mut presenter, &menu, &vm, &ctx, &mut vfs));
    let race = presenter.tile_trait_num_at(roots[1], "user1", W, H).expect("race user1");
    assert_eq!(race, 1.0);
    let race_text = presenter.tile_trait_string_at(roots[1], "user5", W, H).expect("race user5");
    assert_eq!(race_text, "African American", "種族表示は RACE レコード FULL");
    let over0 = presenter.tile_trait_num_at(roots[0], "mouseover", W, H).expect("over0");
    let over1 = presenter.tile_trait_num_at(roots[1], "mouseover", W, H).expect("over1");
    assert_eq!((over0, over1), (0.0, 1.0), "フォーカスが Race 行へ移る");

    // S, S: Done 行へ。Next ボタンがハイライトされる。
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyS, &mut vm));
    assert!(handle_chargen_key(&mut menu, KeyCode::KeyS, &mut vm));
    assert!(render(&mut presenter, &menu, &vm, &ctx, &mut vfs));
    let next_over = presenter
        .tile_trait_num("RSM_next_button", "mouseover", W, H)
        .expect("next mouseover");
    assert_eq!(next_over, 1.0, "Done 行で Next ボタンがハイライト");

    // Enter: 確定して閉じ、性別と種族が VM へ反映される。
    assert!(handle_chargen_key(&mut menu, KeyCode::Enter, &mut vm));
    assert_eq!(menu.mode, ChargenMode::None, "確定でメニューが閉じる");
    assert!(vm.player_is_female, "性別が VM へ反映される");
    assert_ne!(
        vm.player_race,
        fo3_esm::FormId(0),
        "種族が VM へ反映される"
    );
}
