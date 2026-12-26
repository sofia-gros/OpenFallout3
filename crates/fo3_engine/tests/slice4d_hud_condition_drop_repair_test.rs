//! Slice 4D 実データ回帰テスト: 個体耐久度・正典武器摩耗・防具 DR スケーリング・
//! HUD 武器/残弾/CND スナップショット・正典修理 (`FUN_00584860`)・ドロップ (`FUN_006542a0`)。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use fo3_engine::anim::AnimState;
use fo3_engine::combat::armor_data::{armor_rating, armor_rating_at_condition};
use fo3_engine::combat::CombatResolver;
use fo3_engine::hud_state::hud_weapon_status;
use fo3_engine::interact::InteractableKind;
use fo3_engine::inventory::PlayerInventory;
use fo3_engine::item_ops::{weapon_wear_hp, ItemDropOutcome, ItemRepairOutcome};
use fo3_engine::item_use::ItemActivation;
use fo3_engine::player::PlayerController;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);
const AV_REPAIR: u16 = 39;

fn resolve_esm_path() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let p = PathBuf::from(dir).join("Fallout3.esm");
        if p.exists() {
            return Some(p);
        }
    }
    let candidates = [
        r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm",
        "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm",
    ];
    candidates.iter().map(PathBuf::from).find(|p| p.exists())
}

fn build_game() -> Option<GameState> {
    let esm_path = resolve_esm_path()?;
    let data_dir = esm_path.parent()?.to_string_lossy().to_string();
    let mut reader = EsmReader::open(&esm_path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
    let player = PlayerController::new(
        1.0,
        Vec3::new(0.0, 0.0, 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir,
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: PlayerInventory::new(),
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

fn find_standard_gun(master: &EsmMasterContext) -> (FormId, FormId, u32, u16) {
    let mut cands: Vec<_> = master
        .weapon_map
        .iter()
        .filter(|(_, w)| {
            let flags2 = w.dnam.as_ref().map(|d| d.weapon_flags2()).unwrap_or(0);
            (3..=9).contains(&w.weapon_type)
                && w.health >= 20
                && w.damage > 0
                && w.clip_size > 0
                && w.ammo_id.is_some_and(|a| master.ammo_map.contains_key(&a))
                && (flags2 & 0xA0) == 0
        })
        .collect();
    cands.sort_by_key(|(id, _)| id.0);
    let (id, w) = cands.into_iter().next().expect("standard gun in Fallout3.esm");
    (*id, w.ammo_id.unwrap(), w.health, w.damage)
}

fn find_rated_armor(master: &EsmMasterContext) -> (FormId, f32) {
    let mut cands: Vec<_> = master
        .armor_map
        .iter()
        .map(|(id, a)| (*id, armor_rating(a)))
        .filter(|(_, dr)| *dr >= 10.0)
        .collect();
    cands.sort_by_key(|(id, _)| id.0);
    cands.into_iter().next().expect("rated armor in Fallout3.esm")
}

#[test]
fn condition_wear_broken_equip_block_and_armor_dr_scaling() {
    let Some(mut game) = build_game() else { return };
    let (gun_id, _ammo_id, health, _damage) = find_standard_gun(&game.master_context);
    let gun_rec = game.master_context.weapon_map[&gun_id].clone();
    let (armor_id, base_dr) = find_rated_armor(&game.master_context);

    // AddItemHealthPercent 経由のコンディション伝播 (50%)
    game.vm.add_item_with_health(gun_id, 1, 50.0);
    game.sync_player_inventory_and_equipment_from_vm();
    assert!((game.inventory.get_condition(gun_id) - 0.5).abs() < 1e-5);
    assert_eq!(game.activate_inventory_item(gun_id), ItemActivation::WeaponEquipped);

    let atk = game
        .combat
        .player_weapon_attack(&game.inventory, &game.master_context)
        .expect("equipped attack");
    assert!((atk.condition - 0.5).abs() < 1e-5);

    // 通常摩耗と V.A.T.S. 摩耗 (実 ESM の fVATSDamageToWeaponMult = 5.0)
    let normal_delta = weapon_wear_hp(&gun_rec, game.combat.settings(), false) / health as f32;
    let vats_delta = weapon_wear_hp(&gun_rec, game.combat.settings(), true) / health as f32;
    let vats_mult = game.combat.settings().get("fVATSDamageToWeaponMult");
    assert!((vats_delta - normal_delta * vats_mult).abs() < 1e-6);

    let c1 = game.degrade_equipped_weapon(false).expect("wear normal");
    assert!((c1 - (0.5 - normal_delta).clamp(0.0, 1.0)).abs() < 1e-5);
    let c2 = game.degrade_equipped_weapon(true).expect("wear vats");
    assert!((c2 - (c1 - vats_delta).clamp(0.0, 1.0)).abs() < 1e-5);
    let vm_perc = game.vm.world_state.weapon_health_perc[&PLAYER_FORM_ID];
    assert!((vm_perc - c2 * 100.0).abs() < 1e-3);

    // 破損 (0.0) 時は自動解除され、再装備不可
    game.vm.world_state.pending_player_inventory_ops.push(
        fo3_script::PlayerInventoryOp::SetEquippedWeaponCondition { condition: 0.0 },
    );
    game.sync_player_inventory_and_equipment_from_vm();
    assert_eq!(game.inventory.get_condition(gun_id), 0.0);
    assert_eq!(game.degrade_equipped_weapon(false), Some(0.0));
    assert_eq!(game.combat.equipped_player_weapon(), None);
    assert_eq!(game.activate_inventory_item(gun_id), ItemActivation::NotUsable);

    // 防具 DR の耐久度スケーリング (FUN_00582720)
    game.vm.add_item_with_health(armor_id, 1, 0.5);
    game.sync_player_inventory_and_equipment_from_vm();
    let rec = &game.master_context.armor_map[&armor_id];
    let lo = game.combat.settings().get("fArmorRatingBase");
    let hi = game.combat.settings().get("fArmorRatingMax");
    let expected_dr = base_dr * (lo + (hi - lo) * 0.5);
    assert!((armor_rating_at_condition(rec, 0.5, game.combat.settings()) - expected_dr).abs() < 1e-4);
    assert!(matches!(
        game.activate_inventory_item(armor_id),
        ItemActivation::ArmorEquipped { .. }
    ));
    let actual_dr = game
        .combat
        .player_armor_rating(&game.inventory, &game.master_context);
    assert!((actual_dr - expected_dr).abs() < 1e-4);
}

#[test]
fn hud_weapon_status_tracks_draw_ammo_and_condition() {
    let Some(mut game) = build_game() else { return };
    let (gun_id, ammo_id, _, _) = find_standard_gun(&game.master_context);
    let clip = game.master_context.weapon_map[&gun_id].clip_size as u32;

    assert!(hud_weapon_status(&game).is_none());
    game.add_player_item(gun_id, 1);
    game.inventory.set_condition(gun_id, 0.72);
    game.add_player_item(ammo_id, clip + 25);
    assert_eq!(game.activate_inventory_item(gun_id), ItemActivation::WeaponEquipped);
    game.player.attack.loaded_ammo = clip;

    let holstered = hud_weapon_status(&game).expect("status while equipped");
    assert!(!holstered.weapon_drawn);
    assert!((holstered.condition - 0.72).abs() < 1e-5);
    assert_eq!(holstered.ammo, Some((clip, 25)));

    game.player.attack.drawn = true;
    let drawn = hud_weapon_status(&game).expect("status while drawn");
    assert!(drawn.weapon_drawn);
    assert_eq!(drawn.ammo.map(|(l, r)| l + r), Some(clip + 25));
}

#[test]
fn canonical_repair_and_drop_roundtrip() {
    let Some(mut game) = build_game() else { return };
    let (gun_id, _, _, _) = find_standard_gun(&game.master_context);
    let drop_sound = game.master_context.weapon_map[&gun_id].drop_sound;

    game.add_player_item(gun_id, 2);
    game.inventory.set_condition(gun_id, 0.35);
    game.vm
        .actor_values_by_index
        .entry(PLAYER_FORM_ID)
        .or_default()
        .insert(AV_REPAIR, 50.0);

    // Repair=50, Fallout3.esm: fRepairMin=0.5, fRepairMax=2.0, fRepairScavengeMult=0.05,
    // fRepairSkillBase=4.0, fRepairSkillMax=10.0 -> 0.35 + 0.05 + 0.075 + 0.0175 = 0.4925
    assert!(game.can_repair_item(gun_id));
    match game.repair_inventory_item(gun_id) {
        ItemRepairOutcome::Repaired {
            donor,
            old_condition,
            new_condition,
        } => {
            assert_eq!(donor, gun_id);
            assert!((old_condition - 0.35).abs() < 1e-5);
            assert!((new_condition - 0.4925).abs() < 1e-4, "got {new_condition}");
        }
        other => panic!("unexpected repair outcome: {other:?}"),
    }
    assert_eq!(game.inventory.get_count(gun_id), 1);
    assert_eq!(game.vm.get_item_count(gun_id), 1);

    // 上限 (Repair=50 -> 0.70) では SkillCapOrFull
    game.add_player_item(gun_id, 1);
    game.inventory.set_condition(gun_id, 0.70);
    assert!(!game.can_repair_item(gun_id));
    assert_eq!(
        game.repair_inventory_item(gun_id),
        ItemRepairOutcome::SkillCapOrFull
    );

    // クエストアイテムはドロップ不可
    game.vm.world_state.quest_objects.insert(gun_id);
    assert_eq!(
        game.drop_inventory_item(gun_id, 1),
        ItemDropOutcome::QuestItemBlocked
    );
    game.vm.world_state.quest_objects.remove(&gun_id);

    // 通常ドロップ -> 装備解除・両ストア減算・ワールド生成・ZNAM 音投入
    assert_eq!(game.activate_inventory_item(gun_id), ItemActivation::WeaponEquipped);
    game.vm.sound_queue.clear();
    let dropped_ref = match game.drop_inventory_item(gun_id, 2) {
        ItemDropOutcome::Dropped {
            dropped_count,
            spawned_ref_id,
        } => {
            assert_eq!(dropped_count, 2);
            spawned_ref_id
        }
        other => panic!("unexpected drop outcome: {other:?}"),
    };
    assert_eq!(game.inventory.get_count(gun_id), 0);
    assert_eq!(game.vm.get_item_count(gun_id), 0);
    assert_eq!(game.combat.equipped_player_weapon(), None);
    let spawned = game
        .interactables
        .iter()
        .find(|o| o.form_id == dropped_ref)
        .expect("dropped interactable spawned");
    assert_eq!(spawned.kind, InteractableKind::Item { form_id: gun_id.0 });
    if let Some(soun) = drop_sound.filter(|s| s.0 != 0) {
        assert!(game.vm.sound_queue.contains(&format!("0x{:08X}", soun.0)));
    }
}
