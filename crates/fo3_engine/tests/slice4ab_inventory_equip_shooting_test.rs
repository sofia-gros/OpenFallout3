//! # スライス 4A/4B 実データ回帰テスト
//!
//! 実 `Fallout3.esm` を用いて以下を一括検証する:
//! - VM (`vm.add_item` / `vm.equip_item` / `vm.remove_item` / `vm.clear_inventory`) と
//!   エンジン (`game.inventory` / `combat.player_equipment` / DR / `GetEquipped` / `GetItemCount`)
//!   の双方向 SSOT 同期。
//! - Pip-Boy `activate_inventory_item` の武器・防具着脱および消耗品消費の VM 逆同期。
//! - `IsWeaponOut` (`vm.world_state.player_weapon_out`) と右クリック構え可否の追従。
//! - `Posture { iron_sights: true }` での拡散縮小。
//! - 全 `EWeaponType` (`0..=13`) の `AnimClass::from_anim_type` 解決。
//! - V.A.T.S. の弾切れ予約拒否。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use fo3_combat::Posture;
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::item_use::ItemActivation;
use fo3_engine::player_attack::clips::AnimClass;
use fo3_engine::vats::VatsState;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

const PLAYER: FormId = FormId(0x0000_0014);
const AV_DAMAGE_RESISTANCE: u16 = 18;
const AV_SMALL_GUNS: u16 = 41;

fn find_esm_path() -> Option<PathBuf> {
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
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
}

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
        Vec3::new(0.0, 0.0, 64.0),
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

fn weapon_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .weapon_map
        .iter()
        .find(|(_, w)| w.editor_id.as_deref() == Some(edid))
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("WEAP {edid} not found"))
}

fn armor_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .armor_map
        .iter()
        .find(|(_, a)| a.edid == edid)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("ARMO {edid} not found"))
}

fn alch_by_edid(game: &GameState, edid: &str) -> FormId {
    game.master_context
        .alch_map
        .iter()
        .find(|(_, a)| a.editor_id.as_deref() == Some(edid))
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("ALCH {edid} not found"))
}

#[test]
fn slice4a_script_and_engine_inventory_equipment_bidirectional_sync() {
    let Some(mut game) = build_game() else {
        eprintln!("Fallout3.esm not found, skipping");
        return;
    };
    let bb_gun = weapon_by_edid(&game, "WeapBBGun");
    let bb_ammo = game
        .master_context
        .weapon_map
        .get(&bb_gun)
        .and_then(|w| w.ammo_id)
        .expect("bb gun ammo");
    let pistol = weapon_by_edid(&game, "Weap10mmPistol");
    let armor = armor_by_edid(&game, "ArmorVault101Security");
    let expected_dr = fo3_engine::combat::armor_data::armor_rating(
        game.master_context.armor_map.get(&armor).unwrap(),
    );
    let stimpak = alch_by_edid(&game, "Stimpak");

    // 1. スクリプト側 (SCDA 相当) で付与・装備 -> sync でエンジン側へ反映。
    game.vm.add_item(bb_gun, 1);
    game.vm.add_item(bb_ammo, 25);
    game.vm.add_item(pistol, 1);
    game.vm.add_item(armor, 1);
    game.vm.add_item(stimpak, 3);
    game.vm.equip_item(PLAYER, bb_gun);
    game.vm.equip_item(PLAYER, armor);
    game.sync_player_inventory_and_equipment_from_vm();

    assert_eq!(game.inventory.get_count(bb_gun), 1);
    assert_eq!(game.inventory.get_count(bb_ammo), 25);
    assert_eq!(game.inventory.get_count(armor), 1);
    assert_eq!(game.inventory.get_count(stimpak), 3);
    assert_eq!(game.combat.equipped_player_weapon(), Some(bb_gun));
    assert!(game.combat.equipped_player_armor().contains(&armor));
    assert!(game.vm.is_equipped(PLAYER, bb_gun));
    assert!(game.vm.is_equipped(PLAYER, armor));
    let dr = game
        .vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&AV_DAMAGE_RESISTANCE))
        .copied()
        .unwrap_or(0.0);
    assert!((dr as f32 - expected_dr).abs() < 0.01, "DR={dr} expected={expected_dr}");

    // 2. Pip-Boy 側で武器切替・防具解除・消耗品使用 -> VM 側へ逆同期。
    assert_eq!(game.activate_inventory_item(pistol), ItemActivation::WeaponEquipped);
    assert_eq!(game.combat.equipped_player_weapon(), Some(pistol));
    assert!(game.vm.is_equipped(PLAYER, pistol));
    assert!(!game.vm.is_equipped(PLAYER, bb_gun));

    assert_eq!(game.activate_inventory_item(armor), ItemActivation::ArmorUnequipped);
    assert!(!game.vm.is_equipped(PLAYER, armor));
    let dr_after = game
        .vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&AV_DAMAGE_RESISTANCE))
        .copied()
        .unwrap_or(0.0);
    assert!(dr_after.abs() < 0.01, "unequip DR={dr_after}");

    assert!(matches!(
        game.activate_inventory_item(stimpak),
        ItemActivation::IngestibleUsed { .. }
    ));
    assert_eq!(game.inventory.get_count(stimpak), 2);
    assert_eq!(game.vm.get_item_count(stimpak), 2);

    // 3. RemoveAllItems 相当 -> 両ストア空 & 装備解除。
    game.vm.clear_inventory();
    game.sync_player_inventory_and_equipment_from_vm();
    assert!(game.inventory.is_empty());
    assert!(game.combat.equipped_player_weapon().is_none());
    assert!(!game.vm.is_equipped(PLAYER, pistol));
}

#[test]
fn slice4b_weapon_classes_iron_sights_and_vats_empty_ammo_guard() {
    let Some(mut game) = build_game() else {
        eprintln!("Fallout3.esm not found, skipping");
        return;
    };

    // 全 EWeaponType (0..=13) が解決できること。
    for t in 0..=13u32 {
        assert!(
            AnimClass::from_anim_type(t).is_some(),
            "EWeaponType {t} must map to AnimClass"
        );
    }
    assert!(AnimClass::from_anim_type(3).unwrap().is_gun());
    assert!(AnimClass::from_anim_type(6).unwrap().is_gun());
    assert!(AnimClass::from_anim_type(9).unwrap().is_gun());
    assert!(!AnimClass::from_anim_type(10).unwrap().is_gun());
    assert!(!AnimClass::from_anim_type(11).unwrap().is_gun());

    // 右クリック構えズームは銃器抜刀中のみ有効。
    game.player.attack.drawn = false;
    game.player.attack.can_iron_sights = true;
    game.player.player_camera.update_aim(false, 0.2);
    assert!(!game.player.player_camera.is_aiming);

    // Iron Sights 姿勢は腰撃ちより拡散が小さいこと。
    let rifle = weapon_by_edid(&game, "WeapBBGun");
    let attack = fo3_engine::combat::equipment::weapon_attack_by_id(&game.master_context, rifle)
        .expect("bb attack");
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_SMALL_GUNS, 50.0);
    let vm_av = fo3_engine::combat::VmActorValues(
        game.vm.actor_values_by_index.get(&PLAYER).unwrap(),
    );
    let hip = game.combat.spread_deg(
        &attack,
        &vm_av,
        &Posture {
            iron_sights: false,
            ..Default::default()
        },
    );
    let ads = game.combat.spread_deg(
        &attack,
        &vm_av,
        &Posture {
            iron_sights: true,
            ..Default::default()
        },
    );
    assert!(ads < hip, "ADS spread ({ads}) must be smaller than hip ({hip})");

    // V.A.T.S.: 弾数 0 の銃器は予約不可、1 発所持なら 1 件のみ予約可。
    let bb_ammo = game
        .master_context
        .weapon_map
        .get(&rifle)
        .and_then(|w| w.ammo_id)
        .expect("bb ammo");
    game.add_player_item(rifle, 1);
    assert!(game
        .combat
        .equip_player_weapon(&game.inventory, &game.master_context, rifle));
    let pav = game.vm.actor_values_by_index.entry(PLAYER).or_default();
    pav.insert(fo3_combat::av::AGILITY as u16, 6.0);
    pav.insert(fo3_combat::av::ACTION_POINTS as u16, 80.0);
    let roach_base = game
        .master_context
        .creature_map
        .values()
        .find(|c| c.edid == "CG02Radroach")
        .map(|c| c.form_id)
        .expect("CG02Radroach");
    game.interactables.push(InteractableObject {
        cell_id: None,
        form_id: 0x0005_442F,
        base_id: roach_base.0,
        edid: "CG02Radroach".into(),
        name: "Radroach".into(),
        position: Vec3::new(150.0, 0.0, 0.0),
        height: 40.0,
        radius: 35.0,
        kind: InteractableKind::Actor {
            form_id: 0x0005_442F,
            base_form_id: roach_base.0,
            is_dead: false,
        },
    });
    let mut vats = VatsState::new();
    assert!(game.vats_enter(&mut vats));
    assert!(!game.vats_queue_current(&mut vats), "ammo=0 must reject V.A.T.S. queue");

    game.add_player_item(bb_ammo, 1);
    assert!(game.vats_queue_current(&mut vats), "ammo=1 must allow 1st queue");
    assert!(!game.vats_queue_current(&mut vats), "ammo=1 must reject 2nd queue");
}
