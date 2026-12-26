//! # S-MF-1 実データテスト: プレイヤーの装備/使用
//!
//! 実 Fallout3.esm の出荷アイテム (BB ガン・警棒・Vault 101
//! セキュリティアーマー・スティムパック) を実 GameState へ通し、
//! Pip-Boy/ホットキーの共通入口 `GameState::activate_inventory_item`
//! が装備状態・DR・効果・消費を実データどおりに駆動することを固定する。
//!
//! アイテムは EDID で引く (FormID の直書きはしない)。期待値も
//! レコード自身から導出する (DR は DNAM、回復量は ALCH の効果列)。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_engine::item_use::ItemActivation;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn find_esm_path() -> Option<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let p = std::path::PathBuf::from(dir).join("Fallout3.esm");
        if p.exists() {
            return Some(p);
        }
    }
    [
        r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm",
        ESM_PATH,
    ]
    .iter()
    .map(std::path::PathBuf::from)
    .find(|p| p.exists())
}

const PLAYER: FormId = FormId(0x14);
const AV_ENDURANCE: u16 = 7;
const AV_HEALTH: u16 = 16;
const AV_DAMAGE_RESISTANCE: u16 = 18;
const AV_MEDICINE: u16 = 37;

/// 実 ESM のマスター文脈で GameState を構築する
/// (cg02_stage100_test と同じ形)。
fn build_game() -> Option<GameState> {
    let path = find_esm_path()?;
    let mut reader = EsmReader::open(&path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &fo3_engine::types::GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: String::new(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    })
}

/// EDID から武器 FormID を引く。
fn weapon_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .weapon_map
        .iter()
        .find(|(_, w)| w.editor_id.as_deref() == Some(edid))
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("WEAP {edid} が実 ESM に無い"))
}

/// EDID から防具 FormID を引く。
fn armor_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .armor_map
        .iter()
        .find(|(_, a)| a.edid == edid)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("ARMO {edid} が実 ESM に無い"))
}

/// EDID から ALCH FormID を引く。
fn alch_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .alch_map
        .iter()
        .find(|(_, a)| a.editor_id.as_deref() == Some(edid))
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("ALCH {edid} が実 ESM に無い"))
}

/// プレイヤーの AV を読む。
fn player_av(game: &GameState, av: u16) -> Option<f64> {
    game.vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&av))
        .copied()
}

/// プレイヤーの AV を書く。
fn set_player_av(game: &mut GameState, av: u16, value: f64) {
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(av, value);
}

#[test]
fn equip_shipped_bb_gun_and_baton() {
    let Some(mut game) = build_game() else {
        return;
    };
    let bb_gun = weapon_by_edid(&game, "WeapBBGun");
    let baton = weapon_by_edid(&game, "WeapPoliceBaton");
    game.inventory.add_item(bb_gun, 1, "BB Gun");
    game.inventory.add_item(baton, 1, "Police Baton");

    // BB ガンを装備: 状態・攻撃解決・モデルの 3 点が実データで立つ。
    let result = game.activate_inventory_item(bb_gun);
    assert_eq!(result, ItemActivation::WeaponEquipped);
    assert_eq!(game.combat.equipped_player_weapon(), Some(bb_gun));
    let attack = game
        .combat
        .player_weapon_attack(&game.inventory, &game.master_context)
        .expect("装備した BB ガンは攻撃解決できる");
    let expected_damage = game.master_context.weapon_map[&bb_gun].damage as f32;
    assert_eq!(attack.base_damage, expected_damage);
    let model = game
        .combat
        .player_equipment()
        .equipped_weapon_model(&game.master_context)
        .expect("BB ガンのモデルが model_map 規則で解決できる");
    assert_eq!(
        model,
        game.master_context.model_map[&bb_gun].model,
        "NPC ローダーと同じ model_map エントリを返す"
    );

    // 警棒へ切り替えると装備武器が差し替わる。
    let result = game.activate_inventory_item(baton);
    assert_eq!(result, ItemActivation::WeaponEquipped);
    assert_eq!(game.combat.equipped_player_weapon(), Some(baton));

    // 再アクティベートで外れる (素手)。
    let result = game.activate_inventory_item(baton);
    assert_eq!(result, ItemActivation::WeaponUnequipped);
    assert_eq!(game.combat.equipped_player_weapon(), None);

    // 所持していない武器は装備できない。
    let result = game.activate_inventory_item(FormId(0x00FF_FFFF));
    assert_eq!(result, ItemActivation::NotOwned);
}

#[test]
fn equip_security_armor_drives_damage_resistance() {
    let Some(mut game) = build_game() else {
        return;
    };
    let security = armor_by_edid(&game, "ArmorVault101Security");
    let combat_armor = armor_by_edid(&game, "ArmorCombat");
    let expected_dr = |game: &GameState, id: FormId| {
        fo3_engine::combat::armor_data::armor_rating(&game.master_context.armor_map[&id])
    };
    game.inventory.add_item(security, 1, "Vault 101 Security Armor");
    game.inventory.add_item(combat_armor, 1, "Combat Armor");

    // 実測: セキュリティアーマーの DNAM は 1200 → DR 12。
    assert_eq!(expected_dr(&game, security), 12.0);
    let result = game.activate_inventory_item(security);
    assert!(matches!(result, ItemActivation::ArmorEquipped { .. }));
    assert_eq!(
        player_av(&game, AV_DAMAGE_RESISTANCE),
        Some(12.0),
        "装備した防具の DR が DamageResistance AV へ届く"
    );

    // 同じ胴体スロットのコンバットアーマーを着ると競合で外れ、
    // DR は新しい合計 (32) へ寄る。
    let result = game.activate_inventory_item(combat_armor);
    match result {
        ItemActivation::ArmorEquipped { displaced } => {
            assert_eq!(displaced, vec![security], "胴体スロット競合で前着が外れる");
        }
        other => panic!("ArmorEquipped を期待したが {:?}", other),
    }
    assert_eq!(player_av(&game, AV_DAMAGE_RESISTANCE), Some(32.0));
    assert!(!game.combat.equipped_player_armor().contains(&security));
    assert!(game.combat.equipped_player_armor().contains(&combat_armor));

    // 外すと DR は 0 へ戻る。
    let result = game.activate_inventory_item(combat_armor);
    assert_eq!(result, ItemActivation::ArmorUnequipped);
    assert_eq!(player_av(&game, AV_DAMAGE_RESISTANCE), Some(0.0));
}

#[test]
fn use_stimpak_heals_and_consumes() {
    let Some(mut game) = build_game() else {
        return;
    };
    let stimpak = alch_by_edid(&game, "Stimpak");
    game.inventory.add_item(stimpak, 2, "Stimpak");

    // 耐久 5 → 最大体力 200 (chargen と同じ供給式)。体力 150 の
    // 傷ついた状態と、Medicine 10 (CG02 時点の低スキル) を置く。
    set_player_av(&mut game, AV_ENDURANCE, 5.0);
    set_player_av(&mut game, AV_HEALTH, 150.0);
    set_player_av(&mut game, AV_MEDICINE, 10.0);

    // レコード側の体力効果量 (CTDA で出し分ける 2 件のどちらか)。
    let magnitudes: Vec<i32> = game.master_context.alch_map[&stimpak]
        .effects
        .iter()
        .filter(|e| e.actor_value == AV_HEALTH as i32)
        .map(|e| e.magnitude)
        .collect();
    assert!(
        magnitudes.len() >= 2,
        "スティムパックは Medicine 条件で出し分ける体力効果を複数持つ: {:?}",
        magnitudes
    );

    let result = game.activate_inventory_item(stimpak);
    let outcome = match result {
        ItemActivation::IngestibleUsed { outcome } => outcome,
        other => panic!("IngestibleUsed を期待したが {:?}", other),
    };
    assert_eq!(outcome.applied.unresolved, 0, "全効果が MGEF へ解決できる");
    assert!(outcome.addiction.is_none(), "スティムパックに中毒は無い");

    // 1 個消費され、体力がレコードの効果量のどちらかだけ増える
    // (上限 200 で頭打ちしない範囲)。
    assert_eq!(game.inventory.get_count(stimpak), 1);
    let healed = player_av(&game, AV_HEALTH).expect("体力がストアに書かれる");
    let delta = healed - 150.0;
    assert!(
        magnitudes.iter().any(|m| (*m as f64 - delta).abs() < 1e-6),
        "回復量 {} はレコードの効果量 {:?} のいずれかと一致する",
        delta,
        magnitudes
    );
}

#[test]
fn hotkey_activates_assigned_item() {
    let Some(mut game) = build_game() else {
        return;
    };
    let baton = weapon_by_edid(&game, "WeapPoliceBaton");
    game.inventory.add_item(baton, 1, "Police Baton");

    // 未割り当てキーは何もしない。
    assert!(game.activate_hotkey(0).is_none());

    // Pip-Boy の数字キー割り当てと同じ入口で割り当て、ゲーム中の
    // 数字キー経路 (activate_hotkey) で装備できる。
    game.combat
        .player_equipment_mut()
        .assign_hotkey(0, Some(baton));
    let result = game.activate_hotkey(0).expect("割り当て済みキーは作用する");
    assert_eq!(result, ItemActivation::WeaponEquipped);
    assert_eq!(game.combat.equipped_player_weapon(), Some(baton));
}
