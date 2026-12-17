//! RaceSexMenu 完全状態モデルの実データ検証。
//!
//! 実マスター (Fallout3.esm + DLC) からカタログを構築し、
//! 原典のリスト構築・スライダー書き戻し・プリセット適用・
//! 髪色プリセットの意味論が実データで成立することを固定する。
//! 実データが無い環境では graceful skip する。

use std::path::Path;

use fo3_engine::chargen_menu::race_sex::{list, HAIR_COLOR_PRESETS};
use fo3_engine::chargen_menu::race_sex_state::{RaceSexState, RsmFocus};
use fo3_engine::chargen_menu::{ChargenMenu, ChargenMode};
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_script::ScriptVm;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CAUCASIAN: FormId = FormId(0x00000019);

fn load_ctx() -> Option<EsmMasterContext> {
    if !Path::new(ESM_DIR).exists() {
        eprintln!("skip: esm dir not present");
        return None;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    Some(EsmMasterContext::load_from_load_order(&order).expect("load master"))
}

fn begin(ctx: &EsmMasterContext) -> RaceSexState {
    let mut st = RaceSexState::default();
    st.begin_session(ctx, false, CAUCASIAN);
    st
}

#[test]
fn racesex_catalog_from_real_masters() {
    let Some(ctx) = load_ctx() else { return };
    let st = begin(&ctx);
    let cat = &st.catalog;
    let edids: Vec<&str> = cat.races.iter().map(|r| r.edid.as_str()).collect();
    assert_eq!(
        edids,
        ["Caucasian", "Hispanic", "Asian", "AfricanAmerican"],
        "プレイ可能種族 (DATA bit0、FormID 順)"
    );
    assert_eq!(cat.presets.len(), 80, "CGPreset NPC は 80 件");
    assert_eq!(cat.presets_for(CAUCASIAN, false).len(), 10, "Caucasian 男性のプリセット");
    assert_eq!(cat.presets_for(CAUCASIAN, true).len(), 10, "Caucasian 女性のプリセット");
    assert_eq!(cat.hair_color_names[0], "Bleached");
    assert_eq!(cat.hair_color_names[12], "Black");
    assert_eq!(cat.hair_color_names[15], "Champagne");
    // 目の候補: 種族リスト (ENAM 4 件) ∩ プレイ可能 ∩ 性別
    // 適性 = 4 件 (ESM 生データ実測)。
    assert_eq!(st.eye_choices().len(), 4);
    // 髪型候補: 種族リスト ∩ プレイ可能 ∩ 男性適性。
    let hairs = st.hair_style_choices();
    assert!(hairs.len() >= 15, "髪型候補 {} 件", hairs.len());
    assert!(
        hairs.iter().all(|h| h.flags & 1 != 0 && h.flags & 2 == 0),
        "候補は全てプレイ可能かつ男性適性"
    );
    // 顔の髪候補: 大域のプレイ可能 HAIR (種族フィルタなし)。
    assert!(st.facial_hair_choices().len() > hairs.len());
}

#[test]
fn racesex_session_initial_values() {
    let Some(ctx) = load_ctx() else { return };
    let st = begin(&ctx);
    // プレイヤーベース NPC の実測 (ESM 生データ): HNAM =
    // 0x00014B90、ENAM = 0x00004253、HCLR = [57, 54, 51]、
    // FaceGen 差分は全て 0。
    assert_eq!(st.hair, Some(FormId(0x00014B90)), "プレイヤー NPC の HNAM");
    assert_eq!(st.eyes, Some(FormId(0x00004253)), "プレイヤー NPC の ENAM");
    assert_eq!(st.hair_color, [57, 54, 51], "プレイヤー NPC の HCLR");
    // FaceGen 差分はプレイヤー NPC の格納値そのまま (実測:
    // FGGS は 50 件全て非ゼロの authored 値)。
    let npc = ctx.npc_map.get(&FormId(0x00000007)).expect("player npc");
    let stored = npc.facegen_geometry_symmetric.as_ref().expect("stored FGGS");
    assert_eq!(&st.delta_shape[..], &stored[..], "差分 = NPC 格納値");
    // 作業値は種族基礎 + 差分 (FUN_0058e230 の合成)。
    let race = st.current_race().expect("race");
    let base = race.facegen_male.geometry_symmetric.as_ref().expect("base");
    for i in [0usize, 21, 41, 49] {
        assert_eq!(st.shape_work(i), base[i] + stored[i], "作業値 = 基礎 + 差分 (#{i})");
    }
    // 全リストの項目が構築できる (到達可能性の前提)。
    let mut st = st;
    for l in 0..20 {
        st.active_list = l;
        let items = st.items();
        match l {
            list::SEX => assert_eq!(items.len(), 2),
            list::RACE => assert_eq!(items.len(), 4),
            list::FACE => assert_eq!(items.len(), 3),
            list::HAIR => assert_eq!(items.len(), 3, "男性は顔の髪リンク付き"),
            list::TONE => assert_eq!(items.len(), 12),
            list::NOSE => assert_eq!(items.len(), 6),
            list::EYE_COLOR => assert_eq!(items.len(), 4),
            _ => assert!(!items.is_empty(), "リスト {l} に項目がある"),
        }
    }
}

#[test]
fn racesex_slider_writeback_and_presets() {
    let Some(ctx) = load_ctx() else { return };
    let mut st = begin(&ctx);
    // 形状スライダー (リスト 14 = Nose): 飽和していない
    // スライダーを 1 件選び、整数グリッドで +0.1 され、
    // 差分 = 絶対値 − 種族基礎 を確認する。
    st.active_list = list::NOSE;
    let items = st.items();
    let (pos, idx) = items
        .iter()
        .enumerate()
        .find_map(|(p, it)| match it.kind {
            fo3_engine::chargen_menu::race_sex_state::RsmItemKind::ShapeSlider(i)
                if st.shape_work(i).abs() < 2.0 =>
            {
                Some((p, i))
            }
            _ => None,
        })
        .expect("飽和していない形状スライダーがある");
    st.focus = RsmFocus::Item(pos);
    let work0 = st.shape_work(idx);
    let grid0 = (work0 * 10.0).round() as i32;
    st.adjust(1);
    let expected = (grid0 + 1) as f32 / 10.0;
    assert!((st.shape_work(idx) - expected).abs() < 1e-6, "作業値が 0.1 進む");
    let base = st
        .current_race()
        .and_then(|r| r.facegen_male.geometry_symmetric.as_ref().map(|v| v[idx]))
        .unwrap_or(0.0);
    assert!(
        (st.delta_shape[idx] - (expected - base)).abs() < 1e-6,
        "差分 = 絶対値 − 種族基礎 (FUN_0066d560)"
    );

    // 髪色プリセット: 値 1 = Brown の RGB が入り、RGB を触ると
    // Custom 表示へ戻る (FUN_0066e610)。
    st.active_list = list::HAIR_COLOR;
    st.focus = RsmFocus::Item(0);
    st.adjust(1);
    assert_eq!(st.hair_preset_slider, 1);
    assert_eq!(st.hair_color, HAIR_COLOR_PRESETS[1]);
    assert!(st.hair_preset_named);
    st.focus = RsmFocus::Item(1);
    st.adjust(-1);
    assert_eq!(st.hair_color[0], HAIR_COLOR_PRESETS[1][0] - 1);
    assert!(!st.hair_preset_named, "RGB 調整で Custom へ");

    // 顔プリセット: スライダーを 2 へ進めると CGPreset の
    // 2 件目が複写される (FUN_005579a0)。
    let presets = st.catalog.presets_for(CAUCASIAN, false);
    let second = presets[1].clone();
    st.active_list = list::FACE;
    st.focus = RsmFocus::Item(0);
    st.adjust(1);
    assert_eq!(st.face_preset_slider, 2);
    assert_eq!(st.hair, second.hair, "プリセットの髪が複写される");
    assert_eq!(st.eyes, second.eyes, "プリセットの目が複写される");
    if let (Some(want), true) = (
        second.fg_geometry_symmetric.as_ref(),
        second.hair_color.is_some(),
    ) {
        assert_eq!(st.hair_color, second.hair_color.unwrap());
        assert_eq!(&st.delta_shape[..want.len()], &want[..], "FGGS 差分が複写される");
    }
    assert!(!st.hair_preset_named, "プリセット適用後は Custom 表示");
    assert_eq!(st.hair_preset_slider, 0, "髪色プリセットは下限へ戻る");
}

#[test]
fn racesex_commit_writes_player_face() {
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
    menu.racesex.begin_session(&ctx, false, vm.player_race);
    // リスト 3 (Hair) の Next = 確定。
    menu.racesex.active_list = list::HAIR;
    menu.racesex.focus = RsmFocus::Next;
    menu.activate(&mut vm);
    assert_eq!(menu.mode, ChargenMode::None, "確定で閉じる");
    let face = vm.player_face.expect("player_face が書かれる");
    assert_eq!(face.hair_color, [57, 54, 51]);
    assert_eq!(face.fg_geometry_symmetric.len(), 50);
    assert_eq!(face.fg_geometry_asymmetric.len(), 30);
    assert_eq!(face.fg_texture_symmetric.len(), 50);
}
