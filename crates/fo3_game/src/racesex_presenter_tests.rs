//! RaceSexMenu コントロール提示 (全リスト) の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) から race_sex_menu.xml を読み、本番の
//! 提示器 (`RaceSexPresenter::render`) へ完全な状態モデル
//! (`RaceSexState`、実マスターでセッション開始) を流し、次を固定する:
//! - パネル (RSM_Background) と顔領域 (RSM_Face_Grab) の矩形が
//!   XML の値どおりで、顔提示との合成が壊れていない
//! - リスト 0 (Sex) はタイトル + Male / Female の項目タイルで
//!   並び、選択状態 (_selected) とラベルが状態と一致する
//! - キー入力 → 状態モデル → タイル供給の E2E: 全リストへの
//!   到達 (Sex → Race → Face → Customize → Shape/Tone/Eye →
//!   Hair → Hair Style / Hair Color / Facial Hair)、スライダー
//!   調整の差分書き戻し、確定での VM 反映 (player_face 含む)
//!
//! 実データが無い環境では graceful skip する。

use fo3_engine::chargen_menu::race_sex::list;
use fo3_engine::chargen_menu::{ChargenClickAction, ChargenMenu, ChargenMode};
use fo3_esm::{EsmMasterContext, EsmReader};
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

/// セッション開始済みの RaceSex メニューと VM を用意する。
fn begin_menu(ctx: &EsmMasterContext) -> (ChargenMenu, ScriptVm) {
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(ctx);
    let mut menu = ChargenMenu::new();
    menu.mode = ChargenMode::RaceSex {
        cursor: 0,
        is_female: vm.player_is_female,
        race_index: 0,
        hair_index: 0,
    };
    menu.racesex
        .begin_session(ctx, vm.player_is_female, vm.player_race);
    (menu, vm)
}

fn render(
    presenter: &mut RaceSexPresenter,
    menu: &ChargenMenu,
    vfs: &mut VfsManager,
) -> bool {
    let mut batch = TextBatch::default();
    presenter.render(&menu.racesex, &mut batch, vfs, W, H)
}

fn key(menu: &mut ChargenMenu, vm: &mut ScriptVm, code: KeyCode) {
    assert!(handle_chargen_key(menu, code, vm), "キー {code:?} が消費される");
}

fn key_n(menu: &mut ChargenMenu, vm: &mut ScriptVm, code: KeyCode, n: usize) {
    for _ in 0..n {
        key(menu, vm, code);
    }
}

#[test]
fn racesex_controls_from_shipped_xml() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let (menu, _vm) = begin_menu(&ctx);
    assert_eq!(menu.racesex.active_list, list::SEX);
    // カタログ: プレイ可能種族は 4 件 (Caucasian / Hispanic /
    // Asian / AfricanAmerican、FormID 順)。
    let race_names: Vec<&str> = menu
        .racesex
        .catalog
        .races
        .iter()
        .map(|r| r.full_name.as_str())
        .collect();
    assert_eq!(
        race_names,
        ["Caucasian", "Hispanic", "Asian", "African American"],
        "プレイ可能種族のカタログ"
    );

    let mut presenter = RaceSexPresenter::new();
    assert!(render(&mut presenter, &menu, &mut vfs), "タイル提示が成功する");

    // パネルと顔領域の矩形は出荷 XML の値そのもの (顔提示との合成)。
    let bg = presenter.tile_box("RSM_Background", W, H).expect("RSM_Background").rect;
    assert_eq!(bg, [930.0, 550.0, 340.0, 500.0], "パネル矩形: {bg:?}");
    let face = presenter.tile_box("RSM_Face_Grab", W, H).expect("RSM_Face_Grab").rect;
    assert_eq!(face, [150.0, 50.0, 680.0, 620.0], "顔領域は従来実測と一致: {face:?}");

    // リスト 0 は項目タイルのみ (タイトル + Male + Female)。
    assert_eq!(presenter.slider_instances().len(), 0, "リスト 0 にスライダーは無い");
    let roots: Vec<usize> = presenter.item_instances().to_vec();
    assert_eq!(roots.len(), 3, "タイトル + 2 項目");
    let root_user0 = presenter
        .tile_trait_num("RaceSexMenu", "user0", W, H)
        .expect("root user0");
    assert_eq!(root_user0, 0.0, "アクティブリスト = 0 (Sex)");
    let title = presenter
        .tile_trait_string_at(roots[0], "string", W, H)
        .expect("title");
    assert_eq!(title, "1. Sex", "タイトルは番号接頭辞付き");
    let male = presenter
        .tile_trait_string_at(roots[1], "string", W, H)
        .expect("male label");
    assert_eq!(male, "Male");
    let male_sel = presenter
        .tile_trait_num_at(roots[1], "_selected", W, H)
        .expect("male _selected");
    assert_eq!(male_sel, 2.0, "男性が選択中");
    let female_sel = presenter
        .tile_trait_num_at(roots[2], "_selected", W, H)
        .expect("female _selected");
    assert_eq!(female_sel, 1.0, "女性は非選択");
    for (i, root) in roots.iter().enumerate() {
        let b = presenter.tile_box_at(*root, W, H).expect("item box").rect;
        assert_eq!(
            b,
            [940.0, 630.0 + 36.0 * i as f32, 320.0, 36.0],
            "項目 {i} の矩形: {b:?}"
        );
        let visible = presenter.tile_trait_num_at(*root, "visible", W, H).expect("visible");
        assert_eq!(visible, 1.0, "項目 {i} は表示される");
    }
    // 下部ボタン: リスト 0 では Next = Done、Back は空 (戻り先なし)。
    let next = presenter
        .tile_trait_string("RSM_next_button", "string", W, H)
        .expect("next string");
    assert_eq!(next, "Done");
    let back = presenter
        .tile_trait_string("RSM_back_button", "string", W, H)
        .expect("back string");
    assert_eq!(back, "", "リスト 0 に Back は無い");
}

#[test]
fn racesex_full_navigation_and_commit() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let (mut menu, mut vm) = begin_menu(&ctx);
    let st = &menu.racesex;
    assert_eq!(st.catalog.presets.len(), 80, "CGPreset は 80 件 (4 種族 × 2 性別 × 10)");
    println!("Caucasian 男性の髪型候補: {}", st.hair_style_choices().len());
    assert!(st.hair_style_choices().len() >= 15, "髪型候補が並ぶ");
    assert_eq!(st.eye_choices().len(), 4, "Caucasian の目の候補");
    let mut presenter = RaceSexPresenter::new();

    // リスト 0 (Sex): D で女性へ、D でもう一度男性へ戻る。
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert!(menu.racesex.is_female, "D で女性へ");
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert!(!menu.racesex.is_female, "D で男性へ戻る");

    // Next (項目 2 件 + Next) へ進んで Race リストへ。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 2);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::RACE);
    // D: 種族を次へ (Caucasian → Hispanic)。従来フィールドへも同期。
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert_eq!(menu.racesex.current_race().map(|r| r.full_name.as_str()), Some("Hispanic"));
    let ChargenMode::RaceSex { race_index, .. } = menu.mode else { panic!("RaceSex") };
    assert_eq!(race_index, 1, "従来フィールドへ同期される");
    key(&mut menu, &mut vm, KeyCode::KeyA);
    assert_eq!(menu.racesex.race_index, 0, "A で戻る");

    // Race → Face (項目 4 + Back + Next: S×5 で Next)。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 5);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::FACE);
    assert!(render(&mut presenter, &menu, &mut vfs));
    let sliders: Vec<usize> = presenter.slider_instances().to_vec();
    assert_eq!(sliders.len(), 1, "Face リストのスライダーはプリセット 1 件");
    let v = presenter.tile_trait_num_at(sliders[0], "user1", W, H).expect("preset user1");
    let hi = presenter.tile_trait_num_at(sliders[0], "user3", W, H).expect("preset user3");
    assert_eq!((v, hi), (1.0, 20.0), "プリセットスライダーは 1..=20");

    // Customize → Tone: 色調スライダー (FGTS 29) を動かす。
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::TONE);
    let tone_before = menu.racesex.delta_tone[29];
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert_ne!(menu.racesex.delta_tone[29], tone_before, "色調スライダーが差分を書き戻す");
    // Back → Customize → Eye Color: 目を選ぶ。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 12);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);
    // Customize のフォーカスは Tone の位置 (項目 1) に残っている。
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::EYE_COLOR);
    let eye1 = menu.racesex.eye_choices()[1].form_id;
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.eyes, Some(eye1), "目が選択される");
    // Back → Customize → Shape → Nose: 形状スライダー (FGGS 41)。
    // Eye Color のフォーカスは項目 1、Back は位置 4 のため S×3。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 3);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);
    // フォーカスは Eye Color の位置 (項目 2) に残っている。
    key_n(&mut menu, &mut vm, KeyCode::KeyW, 2);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::SHAPE);
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 4);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::NOSE);
    let shape_before = menu.racesex.delta_shape[41];
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert_ne!(menu.racesex.delta_shape[41], shape_before, "形状スライダーが差分を書き戻す");
    assert!(render(&mut presenter, &menu, &mut vfs));
    let sliders: Vec<usize> = presenter.slider_instances().to_vec();
    assert_eq!(sliders.len(), 6, "Nose リストのスライダーは 6 件");

    // Back 連鎖で Face へ戻り、Next で Hair リストへ。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 6);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::SHAPE);
    // Shape のフォーカスは Nose の位置 (項目 4)。Back は項目 9 件
    // の後ろ (位置 9) のため S×5。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 5);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 3);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::FACE);
    // Face のフォーカスは Customize の位置 (項目 1)。Next は
    // 項目 3 + Back の後ろ (位置 4) のため S×3。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 3);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR);

    // Hair Style: 現在の次の髪型を選ぶ。
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR_STYLE);
    let choices = menu.racesex.hair_style_choices();
    let n_hair = choices.len();
    let cur_pos = choices
        .iter()
        .position(|h| Some(h.form_id) == menu.racesex.hair)
        .expect("現在の髪が候補内にある");
    let next_hair = choices[(cur_pos + 1) % n_hair].form_id;
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.hair, Some(next_hair), "髪型が選択される");
    // Back → Hair → Hair Color: プリセットと RGB。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, n_hair - cur_pos - 1);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR);
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR_COLOR);
    key(&mut menu, &mut vm, KeyCode::KeyD);
    assert_eq!(menu.racesex.hair_preset_slider, 1);
    assert_eq!(
        menu.racesex.hair_color,
        fo3_engine::chargen_menu::race_sex::HAIR_COLOR_PRESETS[1],
        "プリセット 1 (Brown) の RGB が入る"
    );
    assert!(menu.racesex.hair_preset_named, "プリセット名表示になる");
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::KeyA);
    assert!(!menu.racesex.hair_preset_named, "RGB を触ると Custom 表示へ戻る");
    // Back → Hair → Facial Hair (男性のみ): 先頭を選ぶ。
    // Hair Color のフォーカスは R スライダー (項目 1)。Back は
    // 項目 4 件の後ろ (位置 4) のため S×3。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 3);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR);
    // Hair のフォーカスは Hair Color の位置 (項目 1)。
    key(&mut menu, &mut vm, KeyCode::KeyS);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::FACIAL_HAIR);
    let n_facial = menu.racesex.facial_hair_choices().len();
    assert!(n_facial > 0);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert!(menu.racesex.facial_hair.is_some(), "顔の髪が選択される");

    // Back → Hair → Next = 確定。VM へ容姿一式が反映される。
    let face_hair = menu.racesex.facial_hair;
    let hair = menu.racesex.hair;
    key_n(&mut menu, &mut vm, KeyCode::KeyS, n_facial);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.racesex.active_list, list::HAIR);
    // Hair のフォーカスは Facial Hair の位置 (項目 2)。Next は
    // 項目 3 + Back の後ろ (位置 4) のため S×2。
    key_n(&mut menu, &mut vm, KeyCode::KeyS, 2);
    key(&mut menu, &mut vm, KeyCode::Enter);
    assert_eq!(menu.mode, ChargenMode::None, "確定でメニューが閉じる");
    assert!(!vm.player_is_female);
    let face = vm.player_face.expect("player_face が書かれる");
    assert_eq!(face.hair, hair);
    assert_eq!(face.facial_hair, face_hair);
    assert_eq!(face.eyes, Some(eye1));
    assert_eq!(face.fg_geometry_symmetric.len(), 50);
    assert_eq!(face.fg_texture_symmetric.len(), 50);
}

/// クリック領域の中心点を引く (テスト用)。
fn zone_center(
    presenter: &RaceSexPresenter,
    action: ChargenClickAction,
) -> Option<(f32, f32)> {
    presenter
        .click_zones()
        .iter()
        .find(|z| z.action == action)
        .map(|z| {
            let r = z.rect;
            (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
        })
}

/// 殻のマウス経路と同じ消費手順 (zone_at → apply_click) で
/// クリックする。
fn click(
    presenter: &RaceSexPresenter,
    menu: &mut ChargenMenu,
    vm: &mut ScriptVm,
    action: ChargenClickAction,
) {
    let (x, y) = zone_center(presenter, action).expect("クリック領域がある");
    menu.click_zones = presenter.click_zones().to_vec();
    let zone = menu.zone_at(x, y).expect("中心点が領域に当たる");
    assert_eq!(zone.action, action, "中心点の領域が期待動作と一致する");
    menu.apply_click(zone, vm);
}

#[test]
fn racesex_click_zones_cover_rows_and_buttons() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let (menu, _vm) = begin_menu(&ctx);
    let mut presenter = RaceSexPresenter::new();
    assert!(render(&mut presenter, &menu, &mut vfs));
    // リスト 0 (Sex): Male / Female の決定領域 + Next。
    // Back は存在しないため登録されない。タイトル行には無い。
    let zones: Vec<[f32; 4]> = presenter.click_zones().iter().map(|z| z.rect).collect();
    assert_eq!(zones.len(), 3, "項目 2 + Next 1: {zones:?}");
    assert!(zone_center(&presenter, ChargenClickAction::Activate(0)).is_some());
    assert!(zone_center(&presenter, ChargenClickAction::Activate(1)).is_some());
    assert!(zone_center(&presenter, ChargenClickAction::Next).is_some());
    assert!(zone_center(&presenter, ChargenClickAction::Back).is_none());
    // 項目領域は描画タイルの矩形と一致する。
    let roots: Vec<usize> = presenter.item_instances().to_vec();
    for (i, root) in roots.iter().skip(1).enumerate() {
        let b = presenter.tile_box_at(*root, W, H).expect("item box").rect;
        let z = zones[i];
        assert_eq!(z, b, "項目 {i} のクリック矩形が描画矩形と一致: {z:?} vs {b:?}");
    }
    // Next 領域はボタンのタイル矩形と一致する。
    let nb = presenter
        .tile_box("RSM_next_button", W, H)
        .expect("next button box")
        .rect;
    let nz = zones[2];
    assert_eq!(nz, nb, "Next のクリック矩形がボタン矩形と一致: {nz:?} vs {nb:?}");
}

#[test]
fn racesex_click_only_full_traversal() {
    let Some(mut vfs) = load_vfs() else { return };
    let Some(ctx) = load_ctx() else { return };
    let (mut menu, mut vm) = begin_menu(&ctx);
    let mut presenter = RaceSexPresenter::new();

    // リスト 0: Female をクリックで選ぶ → Next で Race へ。
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(1));
    assert!(menu.racesex.is_female, "クリックで女性が選ばれる");
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Next);
    assert_eq!(menu.racesex.active_list, list::RACE);

    // Race: 項目 1 (Hispanic) をクリック → Next で Face へ。
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(1));
    assert_eq!(menu.racesex.race_index, 1, "クリックで種族が選ばれる");
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Next);
    assert_eq!(menu.racesex.active_list, list::FACE);

    // Face: Customize リンク (項目 1) → Tone リンク (項目 1)。
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(1));
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(1));
    assert_eq!(menu.racesex.active_list, list::TONE);
    // Tone: スライダー右半分クリックで値が増える。
    assert!(render(&mut presenter, &menu, &mut vfs));
    let before = menu.racesex.delta_tone[29];
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Adjust(0, 1));
    assert_ne!(menu.racesex.delta_tone[29], before, "スライダーのクリック調整が効く");
    // Back で Customize へ戻る。
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Back);
    assert_eq!(menu.racesex.active_list, list::CUSTOMIZE);

    // Back → Face → Next → Hair → Hair Style リンク。
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Back);
    assert_eq!(menu.racesex.active_list, list::FACE);
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Next);
    assert_eq!(menu.racesex.active_list, list::HAIR);
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(0));
    assert_eq!(menu.racesex.active_list, list::HAIR_STYLE);
    // 髪型の項目 1 をクリックで選ぶ → Back → Hair。
    assert!(render(&mut presenter, &menu, &mut vfs));
    let hair1 = menu.racesex.hair_style_choices()[1].form_id;
    // 表示帯はフォーカスへ追随する。性別・種族の切替で髪が
    // 再検証され (項目 8 の是正)、現在の髪の行へフォーカスが
    // ある状態では項目 1 が帯の外にあるため、実操作のキー
    // 移動に相当するフォーカス移動をしてから描き直す。
    menu.racesex.focus =
        fo3_engine::chargen_menu::race_sex_state::RsmFocus::Item(1);
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Activate(1));
    assert_eq!(menu.racesex.hair, Some(hair1), "クリックで髪型が選ばれる");
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Back);
    assert_eq!(menu.racesex.active_list, list::HAIR);

    // Hair の Next = 確定 (女性のため顔の髪リンクは無い)。
    assert!(render(&mut presenter, &menu, &mut vfs));
    click(&presenter, &mut menu, &mut vm, ChargenClickAction::Next);
    assert_eq!(menu.mode, ChargenMode::None, "クリックだけで確定まで完走する");
    assert!(vm.player_is_female);
    assert!(vm.player_face.is_some(), "確定で容姿が VM へ反映される");
}
