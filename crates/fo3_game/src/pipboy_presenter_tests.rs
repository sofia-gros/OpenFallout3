//! Pip-Boy タイル提示の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) から 3 メニュー XML を読み、本番の
//! 提示器 (`PipBoyPresenter::render`) へ供給値を流し、次を固定する:
//! - 枠の矩形が出荷 XML の式どおり (IM_MainRect / MM_MainRect は
//!   (50, 50, 855, 650)、Stats 見出しカードは x = 270/380/545/690)
//! - Stats: 部位メーターへ割合が届き、Skills / SPECIAL / Perks /
//!   General の行 (名前と数値) が実体へ供給される
//! - Items: 行の表示名 (個数つき書式)、装備マーカー、見出し
//!   カードの _Value、タブラインの幾何 (幅の閉じ方)
//! - Data: クエスト行と objective 面、ノート本文、ラジオの
//!   選局マーカー
//!
//! 実 GameState からの E2E は pipboy_presenter_e2e_tests が担う。
//! 実データが無い環境では graceful skip する。

use fo3_esm::FormId;
use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pipboy::{
    DataTab, ItemCategory, ObjectiveState, PipBoyState, PipItemRow, PipPage, PipQuestRow,
    PipRadioStation, StatsTab,
};
use crate::pipboy_presenter::{
    PipBoyFeed, PipBoyPresenter, SelectedAvFeed, SelectedItemFeed, SelectedNoteFeed,
};

const W: f32 = 1024.0;
const H: f32 = 768.0;

fn load_vfs() -> Option<VfsManager> {
    let data_dir = crate::test_data_paths::data_dir();
    let misc = format!("{data_dir}/Fallout - Misc.bsa");
    let textures = format!("{data_dir}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

const WEAPON_ID: FormId = FormId(0x0001_0001);

fn sample_state() -> PipBoyState {
    let mut s = PipBoyState::new();
    s.open = true;
    s.stats.level = 3;
    s.stats.hp_current = 80.0;
    s.stats.hp_max = 100.0;
    s.stats.ap_current = 40.0;
    s.stats.ap_max = 85.0;
    s.stats.caps = 25;
    s.stats.carry_current = 8.0;
    s.stats.carry_max = 250.0;
    s.stats.special = [5.0, 6.0, 7.0, 4.0, 8.0, 6.0, 5.0];
    s.stats.special_names = [
        "Strength".into(),
        "Perception".into(),
        "Endurance".into(),
        "Charisma".into(),
        "Intelligence".into(),
        "Agility".into(),
        "Luck".into(),
    ];
    s.stats.skills = [15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 10.0];
    s.stats.skill_names = [
        "Barter".into(),
        "Big Guns".into(),
        "Energy Weapons".into(),
        "Explosives".into(),
        "Lockpick".into(),
        "Medicine".into(),
        "Melee Weapons".into(),
        "Repair".into(),
        "Science".into(),
        "Small Guns".into(),
        "Sneak".into(),
        "Speech".into(),
        "Unarmed".into(),
        "Throwing".into(),
    ];
    s.stats.perks = vec!["Toughness".into()];
    s.stats.derived_rows = vec![("Damage Resistance".into(), 12.0)];
    s.stats.limb_condition = [100.0, 50.0, 100.0, 100.0, 25.0, 100.0, 100.0];
    s.item_rows = vec![
        PipItemRow {
            form_id: WEAPON_ID,
            name: "10mm Pistol".into(),
            count: 1,
            weight_each: 3.0,
            value_each: 50,
            category: ItemCategory::Weapons,
        },
        PipItemRow {
            form_id: FormId(0x2),
            name: "Stimpak".into(),
            count: 5,
            weight_each: 0.0,
            value_each: 25,
            category: ItemCategory::Aid,
        },
    ];
    s.quest_rows = vec![PipQuestRow {
        form_id: FormId(0x10),
        name: "Quest One".into(),
        completed: false,
        objectives: vec![
            (10, "Do the thing".into(), ObjectiveState::Displayed),
            (20, "Did the thing".into(), ObjectiveState::Completed),
        ],
    }];
    s.radio_stations = vec![
        PipRadioStation {
            name: "Galaxy News Radio".into(),
            in_range: true,
        },
        PipRadioStation {
            name: "Enclave Radio".into(),
            in_range: true,
        },
    ];
    s.radio_active = Some(0);
    s.notes = vec![FormId(0x20)];
    s
}

fn sample_feed() -> PipBoyFeed {
    PipBoyFeed {
        player_name: "Tester".into(),
        dr: 12.0,
        equipped: vec![WEAPON_ID],
        selected_item: SelectedItemFeed {
            damage: Some(9),
            ..Default::default()
        },
        selected_note: Some(SelectedNoteFeed::Text("Hello note.".into())),
        note_names: vec!["Note One".into()],
        selected_av: Some(SelectedAvFeed {
            description: "Governs combat skills.".into(),
            icon: None,
        }),
        location_name: "Vault 101".into(),
        time_text: "DAY 1  08:30".into(),
    }
}

fn render(
    p: &mut PipBoyPresenter,
    s: &PipBoyState,
    f: &PipBoyFeed,
    vfs: &mut VfsManager,
) -> bool {
    let mut batch = TextBatch::default();
    p.render(s, f, &mut batch, vfs, W, H)
}

#[test]
fn stats_pages_geometry_and_rows() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut p = PipBoyPresenter::new();
    let mut s = sample_state();
    let f = sample_feed();

    // Status 面: 見出しカードの位置と部位メーターの割合。
    s.stats_tab = StatsTab::Status;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let lvl = p.tile_box(PipPage::Stats, "stats_lvl_info", W, H).expect("lvl card");
    assert_eq!(lvl.rect, [270.0, 50.0, 100.0, lvl.rect[3]]);
    let torso = p
        .tile_trait_num(PipPage::Stats, "stats_player_torso_pct_meter", "_Value", W, H)
        .expect("torso meter");
    assert_eq!(torso, 0.5);
    let leftleg = p
        .tile_trait_num(PipPage::Stats, "stats_player_leftleg_pct_meter", "_Value", W, H)
        .expect("leftleg meter");
    assert_eq!(leftleg, 0.25);
    // io() の HP テキストがカードの _Value へ届く。
    let hp = p
        .tile_trait_string(PipPage::Stats, "stats_hp_info", "_Value", W, H)
        .expect("hp card value");
    assert_eq!(hp, "80/100");

    // Skills 面: 行の名前と数値、14 行全て。
    s.stats_tab = StatsTab::Skills;
    s.selection = 0;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let r0 = p
        .instance_root(PipPage::Stats, "stats_skills_container", 0)
        .expect("skill row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Stats, r0, "string", W, H).as_deref(),
        Some("Barter")
    );
    assert_eq!(
        p.tile_trait_num_at(PipPage::Stats, r0, "user1", W, H),
        Some(15.0)
    );
    let r13 = p
        .instance_root(PipPage::Stats, "stats_skills_container", 13)
        .expect("skill row 13");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Stats, r13, "string", W, H).as_deref(),
        Some("Throwing")
    );
    // スクロール: 14 行 > 表示 9 行で、末尾選択時はスクロールする。
    s.selection = 13;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let b13 = p.tile_box_at(PipPage::Stats, r13, W, H).expect("row13 box");
    let cont = p
        .tile_box(PipPage::Stats, "stats_skills_container", W, H)
        .expect("skills container");
    assert!(
        b13.rect[1] >= cont.rect[1] && b13.rect[1] < cont.rect[1] + cont.rect[3],
        "末尾行がコンテナ内に見える: row y={} cont {:?}",
        b13.rect[1],
        cont.rect
    );

    // SPECIAL 面: 7 行目が Luck で数値 5。
    s.stats_tab = StatsTab::Special;
    s.selection = 6;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let r6 = p
        .instance_root(PipPage::Stats, "stats_special_container", 6)
        .expect("special row 6");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Stats, r6, "string", W, H).as_deref(),
        Some("Luck")
    );
    assert_eq!(p.tile_trait_num_at(PipPage::Stats, r6, "user1", W, H), Some(5.0));

    // Perks 面: 数値は供給せず user1 は既定 −1 (非表示)。
    s.stats_tab = StatsTab::Perks;
    s.selection = 0;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let rp = p
        .instance_root(PipPage::Stats, "stats_perks_container", 0)
        .expect("perk row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Stats, rp, "string", W, H).as_deref(),
        Some("Toughness")
    );
    assert_eq!(p.tile_trait_num_at(PipPage::Stats, rp, "user1", W, H), Some(-1.0));

    // General 面: 派生行。
    s.stats_tab = StatsTab::General;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let rg = p
        .instance_root(PipPage::Stats, "stats_general_container", 0)
        .expect("general row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Stats, rg, "string", W, H).as_deref(),
        Some("Damage Resistance")
    );
    assert_eq!(p.tile_trait_num_at(PipPage::Stats, rg, "user1", W, H), Some(12.0));
}

#[test]
fn items_page_geometry_rows_and_tabs() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut p = PipBoyPresenter::new();
    let mut s = sample_state();
    let f = sample_feed();
    s.page = PipPage::Items;
    s.items_tab = ItemCategory::Weapons;
    s.selection = 0;
    assert!(render(&mut p, &s, &f, &mut vfs));

    let main = p.tile_box(PipPage::Items, "IM_MainRect", W, H).expect("mainrect");
    assert_eq!(main.rect, [50.0, 50.0, 855.0, 650.0]);
    let r0 = p
        .instance_root(PipPage::Items, "IM_InventoryList", 0)
        .expect("item row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Items, r0, "string", W, H).as_deref(),
        Some("10mm Pistol")
    );
    // 装備中マーカーの画像が描画リストに出る。
    assert!(
        p.draw_items().iter().any(|it| matches!(
            it,
            DrawItem::Image { tile, .. } if tile == "IM_Template_ItemMarker"
        )),
        "装備マーカーが描かれること"
    );
    // 見出しカードの _Value (WG は現在/最大、DR は feed の合計)。
    let wg = p
        .tile_trait_string(PipPage::Items, "IM_Headline_PlayerWGInfo", "_Value", W, H)
        .expect("wg value");
    assert_eq!(wg, "8/250");

    // タブライン: 5 ボタンがタブライン幅 (50..905) の中に閉じる。
    let t0 = p.tab_root(PipPage::Items, 0).expect("tab 0");
    let t4 = p.tab_root(PipPage::Items, 4).expect("tab 4");
    let b0 = p.tile_box_at(PipPage::Items, t0, W, H).expect("tab0 box");
    let b4 = p.tile_box_at(PipPage::Items, t4, W, H).expect("tab4 box");
    let gap = p
        .tile_trait_num(PipPage::Items, "IM_Tabline", "_LeftLineLength", W, H)
        .expect("gap");
    assert!(b0.rect[0] > 50.0, "先頭タブは左線の内側: {}", b0.rect[0]);
    assert!(
        b4.rect[0] + b4.rect[2] < 905.0,
        "末尾タブの右端は 905 の内側: {}",
        b4.rect[0] + b4.rect[2]
    );
    assert!(
        (b4.rect[0] + b4.rect[2] + gap - 905.0).abs() < 1.0,
        "末尾タブの右端 + 線長で 905 に閉じる: {}",
        b4.rect[0] + b4.rect[2] + gap
    );

    // Aid 面: 個数つき表示名。
    s.items_tab = ItemCategory::Aid;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let ra = p
        .instance_root(PipPage::Items, "IM_InventoryList", 0)
        .expect("aid row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Items, ra, "string", W, H).as_deref(),
        Some("Stimpak (5)")
    );
}

#[test]
fn map_page_lists_and_data_rect() {
    let Some(mut vfs) = load_vfs() else { return };
    let mut p = PipBoyPresenter::new();
    let mut s = sample_state();
    let f = sample_feed();
    s.page = PipPage::Data;

    s.data_tab = DataTab::WorldMap;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let main = p.tile_box(PipPage::Data, "MM_MainRect", W, H).expect("mainrect");
    assert_eq!(main.rect, [50.0, 50.0, 855.0, 650.0]);

    // Quests 面: 一覧の幾何と objective 面。
    s.data_tab = DataTab::Quests;
    s.selection = 0;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let list = p.tile_box(PipPage::Data, "MM_QuestsList", W, H).expect("quest list");
    assert_eq!(list.rect, [35.0, 125.0, 400.0, 468.0]);
    let q0 = p
        .instance_root(PipPage::Data, "MM_QuestsList", 0)
        .expect("quest row 0");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Data, q0, "string", W, H).as_deref(),
        Some("Quest One")
    );
    assert_eq!(
        p.tile_trait_num(PipPage::Data, "MM_DataRect", "_ItemType", W, H),
        Some(4.0)
    );
    let o1 = p
        .instance_root(PipPage::Data, "MM_QuestObjectivesList", 1)
        .expect("objective row 1");
    assert_eq!(
        p.tile_trait_string_at(PipPage::Data, o1, "string", W, H).as_deref(),
        Some("Did the thing")
    );

    // Notes 面: 本文が MM_DataText へ届く。
    s.data_tab = DataTab::Notes;
    assert!(render(&mut p, &s, &f, &mut vfs));
    assert_eq!(
        p.tile_trait_num(PipPage::Data, "MM_DataRect", "_ItemType", W, H),
        Some(1.0)
    );
    let note_text = p
        .tile_trait_string(PipPage::Data, "MM_DataText", "string", W, H)
        .expect("note text");
    assert_eq!(note_text, "Hello note.");

    // Radio 面: 選局行の _selected が立つ。
    s.data_tab = DataTab::Radio;
    assert!(render(&mut p, &s, &f, &mut vfs));
    let gnr = p
        .instance_root(PipPage::Data, "MM_RadioStationList", 0)
        .expect("radio row 0");
    let enc = p
        .instance_root(PipPage::Data, "MM_RadioStationList", 1)
        .expect("radio row 1");
    assert_eq!(p.tile_trait_num_at(PipPage::Data, gnr, "_selected", W, H), Some(1.0));
    assert_eq!(p.tile_trait_num_at(PipPage::Data, enc, "_selected", W, H), Some(0.0));
}
