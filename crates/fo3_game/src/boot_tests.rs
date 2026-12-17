//! 起動フロー (スプラッシュ / メインメニュー / ロード画面) の
//! 実データ検証ハーネス。
//!
//! 実データ (BSA / ESM) が無い環境では読み飛ばす (既存ハーネスと
//! 同じ規則)。検証内容:
//! 1. LSCR 収集: 出荷マスター群からロード画面素材が集まること
//!    (Fallout3.esm 単体で 150 件が実測値、全マスター合算では
//!    それ以上)。場所固有画面の照合が LNAM で効くこと。
//! 2. メインメニュー幾何: 出荷 XML の宣言どおりボタンが
//!    60 間隔で並ぶこと、タイトルロゴと版表示が出ること。
//! 3. ヘッドレス起動フロー: メニュー到達 → 項目の選択移動
//!    (無効項目のスキップ) → 座標ヒット判定で New を指せること
//!    (ニューゲーム開始の決定点までを CPU 側で駆動する)。
//! 4. ロード画面: LSCR のアートと豆知識がタイルへ供給されること。
//! 5. ウェルカム画面 4 枚とメインメニュー背景の実在。

use std::path::Path;

use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;

use crate::load_screen_data::{collect_load_screens, pick_load_screen, LoadScreen};
use crate::loading_presenter::LoadingPresenter;
use crate::main_menu_presenter::{MainMenuEntry, MainMenuPresenter, MainMenuState};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";

fn data_available() -> bool {
    Path::new(DATA_DIR).join("Fallout - Misc.bsa").exists()
        && Path::new(ESM_DIR).join("Fallout3.esm").exists()
}

#[test]
fn lscr_collection_from_shipped_masters() {
    if !data_available() {
        eprintln!("実データが無いため読み飛ばし");
        return;
    }
    let screens = collect_load_screens(ESM_DIR);
    // Fallout3.esm 単体で 150 件 (2026-12-17 センサス)。
    // DLC 合算では増えるため下限で見る。
    assert!(
        screens.len() >= 150,
        "LSCR 収集件数: {}",
        screens.len()
    );
    assert!(screens
        .iter()
        .all(|s| !s.image.is_empty() && !s.text.is_empty()));
    let general = screens.iter().filter(|s| !s.is_location_specific()).count();
    let specific = screens.iter().filter(|s| s.is_location_specific()).count();
    assert!(general > 0 && specific > 0, "一般 {general} / 場所固有 {specific}");

    // 場所照合: 場所固有画面の LNAM を遷移先に渡すと、その画面が
    // 候補に含まれるものを返す。
    let probe = screens
        .iter()
        .find(|s| s.is_location_specific())
        .expect("場所固有画面");
    let dest = probe.locations[0];
    let picked = pick_load_screen(&screens, Some(dest), 0).expect("選択");
    assert!(picked.locations.contains(&dest));
    // 一般画面の回転: 遷移先なしでは一般画面から選ばれる。
    let g = pick_load_screen(&screens, None, 0).expect("選択");
    assert!(!g.is_location_specific());
}

#[test]
fn main_menu_geometry_and_headless_boot_flow() {
    if !data_available() {
        eprintln!("実データが無いため読み飛ばし");
        return;
    }
    let mut vfs = fo3_engine::init::initialize_vfs(DATA_DIR);
    let mut presenter = MainMenuPresenter::new();
    let no_save = MainMenuState { has_save: false };
    let mut batch = TextBatch::default();
    assert!(presenter.render(&no_save, &mut batch, &mut vfs, 1024.0, 768.0));

    // 幾何: 6 項目全ての矩形が取れ、宣言順に 60 間隔で並ぶ
    // (1024 幅では resolutionconverter = 1.0)。
    let mut boxes = Vec::new();
    for entry in MainMenuEntry::all() {
        let b = presenter
            .entry_box(entry, 1024.0, 768.0)
            .unwrap_or_else(|| panic!("{entry:?} の矩形がありません"));
        boxes.push(b.rect);
    }
    for pair in boxes.windows(2) {
        let pitch = pair[1][1] - pair[0][1];
        assert!((pitch - 60.0).abs() < 0.5, "ボタン間隔: {pitch}");
    }
    // 右寄せ配置: 全ボタンが画面右半分に収まる。
    for r in &boxes {
        assert!(r[0] > 400.0 && r[0] + r[2] <= 1024.5, "矩形: {r:?}");
    }

    // 描画物: タイトルロゴ (Interface\shared\title.dds) と
    // 版表示テキストが出ている。
    let items = presenter.draw_items();
    assert!(
        items.iter().any(|i| matches!(i, DrawItem::Image { texture, .. } if texture.ends_with("title.dds"))),
        "タイトルロゴがありません"
    );
    assert!(
        items.iter().any(|i| matches!(i, DrawItem::Text { tile, .. } if tile == "version")),
        "版表示がありません"
    );
    let button_texts = items
        .iter()
        .filter(|i| matches!(i, DrawItem::Text { tile, .. } if tile == "button_text"))
        .count();
    assert!(button_texts >= 6, "ボタンテキスト数: {button_texts}");

    // 起動フロー (CPU 駆動): 既定選択は New。セーブ無しでは
    // 上移動は Continue (無効) を飛ばして Quit へ回る。
    assert_eq!(presenter.selected, MainMenuEntry::New);
    presenter.move_selection(&no_save, -1);
    assert_eq!(presenter.selected, MainMenuEntry::Quit);
    presenter.move_selection(&no_save, 1);
    assert_eq!(presenter.selected, MainMenuEntry::New);
    // セーブ有りでは Continue へ移れる。
    let with_save = MainMenuState { has_save: true };
    presenter.move_selection(&with_save, -1);
    assert_eq!(presenter.selected, MainMenuEntry::Continue);

    // 座標ヒット: New の矩形中心が New を指す (開始決定点)。
    let new_box = presenter
        .entry_box(MainMenuEntry::New, 1024.0, 768.0)
        .expect("New の矩形");
    let (cx, cy) = (
        new_box.rect[0] + new_box.rect[2] / 2.0,
        new_box.rect[1] + new_box.rect[3] / 2.0,
    );
    assert_eq!(
        presenter.entry_at(cx, cy, 1024.0, 768.0),
        Some(MainMenuEntry::New)
    );
}

#[test]
fn loading_screen_supplies_lscr_art_and_text() {
    if !data_available() {
        eprintln!("実データが無いため読み飛ばし");
        return;
    }
    let screens = collect_load_screens(ESM_DIR);
    assert!(!screens.is_empty());
    let mut vfs = fo3_engine::init::initialize_vfs(DATA_DIR);
    let mut presenter = LoadingPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(&screens, None, &mut batch, &mut vfs, 1024.0, 768.0));
    let items = presenter.draw_items();
    // 全面アート: LSCR の ICON のいずれかが全面矩形で出る。
    let art = items.iter().find_map(|i| match i {
        DrawItem::Image { rect, texture, .. }
            if *rect == [0.0, 0.0, 1024.0, 768.0] =>
        {
            Some(texture.clone())
        }
        _ => None,
    });
    let art = art.expect("全面アートがありません");
    assert!(
        screens.iter().any(|s| art
            == format!(
                "textures/{}",
                s.image.replace('\\', "/").to_lowercase()
            )),
        "アートが LSCR の ICON と一致しません: {art}"
    );
    // 豆知識: loading_info_text タイルにグリフが出る。
    let info_glyphs: usize = items
        .iter()
        .map(|i| match i {
            DrawItem::Text { tile, glyphs, .. } if tile == "loading_info_text" => {
                glyphs.len()
            }
            _ => 0,
        })
        .sum();
    assert!(info_glyphs > 20, "豆知識のグリフ数: {info_glyphs}");
}

#[test]
fn welcome_screens_and_menu_background_exist() {
    if !data_available() {
        eprintln!("実データが無いため読み飛ばし");
        return;
    }
    let mut vfs = fo3_engine::init::initialize_vfs(DATA_DIR);
    // INI [Loading] sWelcomeScreen1〜4 (原典既定)。
    for name in [
        "loading_screen01",
        "loading_screen_bethsoft",
        "loading_screen_BGS",
        "loading_screen_legal",
    ] {
        let path = format!("textures/interface/loading/{name}.dds");
        assert!(vfs.read(&path).is_ok(), "{path} がありません");
    }
    // INI [Loading] sMainMenuBackground の解決先。
    assert!(
        vfs.read("textures/interface/main/main_background.dds").is_ok(),
        "メインメニュー背景がありません"
    );
    // 合成データでも選択規則が壊れないこと (単体規則の確認)。
    let screens = vec![
        LoadScreen {
            form_id: 1,
            edid: "A".to_string(),
            image: "Interface\\Loading\\a.dds".to_string(),
            text: "tip a".to_string(),
            locations: vec![],
        },
        LoadScreen {
            form_id: 2,
            edid: "B".to_string(),
            image: "Interface\\Loading\\b.dds".to_string(),
            text: "tip b".to_string(),
            locations: vec![0x1234],
        },
    ];
    assert_eq!(pick_load_screen(&screens, None, 0).unwrap().edid, "A");
    assert_eq!(
        pick_load_screen(&screens, Some(0x1234), 0).unwrap().edid,
        "B"
    );
    assert!(pick_load_screen(&[], None, 0).is_none());
}
