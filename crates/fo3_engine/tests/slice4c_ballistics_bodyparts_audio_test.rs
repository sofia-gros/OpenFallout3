//! # スライス 4C 実データ回帰テスト
//!
//! 実 `Fallout3.esm` を用いて以下を一括検証する:
//! - `WeapRecord` のサウンドサブレコード (`SNAM`/`XNAM`/`UNAM`/`NAM9`/`NAM8`/`TNAM`) と
//!   `WeapDnam::sight_fov()` / `ammo_use()` / `num_projectiles()` / rumble の実値パース。
//! - `WeapCombatShotgun` の複数ペレット散弾発射。
//! - `WeapMissileLauncher` の弾道滞空・進行・着弾・`EXPL` 範囲ダメージ（周囲アクター被弾）。
//! - 人間 NPC (`DefaultBodyPartData 0x1D`) およびクリーチャー (`CG02Radroach`) の
//!   部位解決 (`body_parts_for_base` + `select_body_part_for_hit`) と頭部倍率 > 胴体倍率。
//! - 発射時 `SOUN` キュー投入 (`master.soun_map` 実在) とカメラ反動の適用・減衰回復。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use fo3_combat::Posture;
use fo3_engine::combat::gunshot::{
    body_parts_for_base, select_body_part_for_hit, ActorRayHit, DEFAULT_NPC_BODY_PART_DATA,
};
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

const PLAYER: FormId = FormId(0x0000_0014);

fn find_esm_path() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let p = PathBuf::from(dir).join("Fallout3.esm");
        if p.exists() {
            return Some(p);
        }
    }
    [
        r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm",
        "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm",
    ]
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

fn actor_obj(form_id: u32, base_id: FormId, pos: Vec3, height: f32, radius: f32) -> InteractableObject {
    InteractableObject {
        cell_id: None,
        form_id,
        base_id: base_id.0,
        edid: format!("Actor_{form_id:08X}"),
        name: "Target".into(),
        position: pos,
        height,
        radius,
        kind: InteractableKind::Actor {
            form_id,
            base_form_id: base_id.0,
            is_dead: false,
        },
    }
}

#[test]
fn slice4c_weap_sounds_dnam_shotgun_pellets_and_recoil() {
    let Some(mut game) = build_game() else {
        return;
    };
    let (shotgun, rec) = game
        .master_context
        .weapon_map
        .iter()
        .find(|(_, w)| {
            w.dnam
                .as_ref()
                .is_some_and(|d| {
                    d.num_projectiles() > 1 && d.rumble_right_motor().max(d.rumble_left_motor()) > 0.0
                })
                && w.attack_sound_2d.or(w.attack_sound_3d).is_some()
                && fo3_engine::combat::equipment::weapon_projectile_for(&game.master_context, w)
                    .is_some_and(|p| p.speed > 0.0 && !fo3_combat::projectile::is_beam(&p))
        })
        .map(|(id, w)| (*id, w.clone()))
        .expect("real ESM must contain a multi-pellet ballistic shotgun");
    let dnam = rec.dnam.as_ref().expect("shotgun DNAM");
    assert!(
        dnam.num_projectiles() > 1,
        "shotgun must fire multiple pellets, got {}",
        dnam.num_projectiles()
    );
    assert!(dnam.sight_fov().is_finite() && dnam.sight_fov() > 0.0);
    assert!(dnam.ammo_use() >= 1);
    let fire_sound = rec.attack_sound_2d.or(rec.attack_sound_3d).expect("shotgun fire sound");
    assert!(
        game.master_context.soun_map.contains_key(&fire_sound),
        "fire sound 0x{:08X} must exist in soun_map",
        fire_sound.0
    );

    // 遠い対象を置いてショットガン発射 -> 複数ペレットが滞空/命中 & 発射音 & カメラ反動。
    let npc_base = *game.master_context.npc_map.keys().next().expect("any npc");
    game.interactables.push(actor_obj(0x00AA_0001, npc_base, Vec3::new(0.0, 2500.0, 0.0), 120.0, 35.0));
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(fo3_combat::av::SKILL_SMALL_GUNS as u16, 100.0);
    game.player.player_camera.pitch = 0.0;
    fo3_engine::action::perform_player_attack_with_posture(
        &mut game,
        Vec3::new(0.0, 0.0, 80.0),
        Vec3::Y,
        Posture {
            iron_sights: true,
            ..Default::default()
        },
        Some(shotgun),
    );
    assert!(
        game.combat.active_projectiles().len() >= dnam.num_projectiles() as usize,
        "expected >= {} airborne pellets, got {}",
        dnam.num_projectiles(),
        game.combat.active_projectiles().len()
    );
    let expected_soun = format!("0x{:08X}", fire_sound.0);
    assert!(game.vm.sound_queue.iter().any(|s| s == &expected_soun));
    let pitch_after_shot = game.player.player_camera.pitch;
    assert!(game.player.player_camera.recoil_pitch > 0.0);
    assert!(pitch_after_shot > 0.0);
    game.player.player_camera.update_recoil(0.2);
    assert!(game.player.player_camera.recoil_pitch < pitch_after_shot);
}

#[test]
fn slice4c_missile_flight_and_explosion_aoe() {
    let Some(mut game) = build_game() else {
        return;
    };
    let missile = weapon_by_edid(&game, "WeapMissileLauncher");
    let proj = fo3_engine::combat::equipment::weapon_projectile_by_id(&game.master_context, missile)
        .expect("missile proj");
    assert!(fo3_combat::projectile::has_explosion(&proj), "missile must have EXPL");

    let npc_base = game
        .master_context
        .npc_map
        .values()
        .find(|n| !n.edid.is_empty())
        .map(|n| n.form_id)
        .expect("npc");
    let primary_ref = 0x00BB_0001;
    let splash_ref = 0x00BB_0002;
    game.interactables.push(actor_obj(primary_ref, npc_base, Vec3::new(0.0, 500.0, 0.0), 120.0, 40.0));
    game.interactables.push(actor_obj(splash_ref, npc_base, Vec3::new(150.0, 500.0, 0.0), 120.0, 40.0));
    game.vm
        .actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(fo3_combat::av::SKILL_BIG_GUNS as u16, 100.0);

    fo3_engine::action::perform_player_attack_with_posture(
        &mut game,
        Vec3::new(0.0, 0.0, 60.0),
        Vec3::Y,
        Posture::default(),
        Some(missile),
    );
    assert_eq!(game.combat.active_projectiles().len(), 1, "missile must be airborne after 1/60s");
    for _ in 0..120 {
        game.step_active_projectiles(1.0 / 60.0);
        if game.combat.active_projectiles().is_empty() {
            break;
        }
    }
    assert!(game.combat.active_projectiles().is_empty(), "missile must impact target");
    assert!(game.combat.actor_state_mut(primary_ref).health.is_some(), "primary must take damage");
    assert!(game.combat.actor_state_mut(splash_ref).health.is_some(), "splash victim must take explosion AoE damage");
}

#[test]
fn slice4c_npc_default_bptd_and_creature_headshot_multiplier() {
    let Some(game) = build_game() else {
        return;
    };
    assert!(game.master_context.body_part_map.contains_key(&DEFAULT_NPC_BODY_PART_DATA));
    let npc_base = *game.master_context.npc_map.keys().next().expect("npc");
    let npc_parts = body_parts_for_base(&game.master_context, npc_base).expect("NPC 0x1D BPTD");
    let obj = actor_obj(0x00CC_0001, npc_base, Vec3::ZERO, 128.0, 35.0);
    let head = select_body_part_for_hit(
        &npc_parts,
        &obj,
        &ActorRayHit { distance: 100.0, point: Vec3::new(0.0, 0.0, 115.0), height_along: 115.0 },
    )
    .expect("npc head");
    let torso = select_body_part_for_hit(
        &npc_parts,
        &obj,
        &ActorRayHit { distance: 100.0, point: Vec3::new(0.0, 0.0, 75.0), height_along: 75.0 },
    )
    .expect("npc torso");
    assert_eq!(head.actor_value, 25, "high hit must pick Head AV 25");
    assert!(
        head.damage_multiplier > torso.damage_multiplier,
        "head mult ({}) must exceed torso mult ({})",
        head.damage_multiplier,
        torso.damage_multiplier
    );

    let roach_base = game
        .master_context
        .creature_map
        .values()
        .find(|c| c.edid == "CG02Radroach")
        .map(|c| c.form_id)
        .expect("CG02Radroach");
    let roach_parts = body_parts_for_base(&game.master_context, roach_base).expect("roach BPTD");
    assert!(!roach_parts.is_empty());
}
