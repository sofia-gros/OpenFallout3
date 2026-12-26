//! `npc_attack` の単体テスト (親モジュールから分割)。

use super::*;
use fo3_combat::{av, CombatSettings};
use fo3_esm::records::equipment::{WeapCrdt, WeapDnam};
use fo3_esm::records::fact::FactionRelation;
use fo3_esm::records::npc::{InventoryItem, NpcFaction};
use fo3_esm::records::{
    CreatureAiData, FactionRecord, NpcRecord, ProjectileData, ProjectileRecord, WeapRecord,
};
use fo3_esm::ObjectBounds;

use crate::interact::InteractableKind;

const NPC_ID: FormId = FormId(0x0001_0001);
const NPC_REF: u32 = 0x0001_1001;
const GUN_ID: FormId = FormId(0x0001_0002);
const PROJ_ID: FormId = FormId(0x0001_0005);
const ENEMY_FACTION: FormId = FormId(0x0001_0010);
const PLAYER_FACTION: FormId = FormId(0x0001_0011);

/// 基礎ダメージ 10 の銃 (DNAM 種別 3、発射体つき)。
fn gun_record() -> WeapRecord {
    WeapRecord {
        form_id: GUN_ID,
        flags: 0,
        editor_id: Some("TestGun".to_string()),
        full_name: None,
        model: None,
        icon: None,
        mini_icon: None,
        script_id: None,
        pickup_sound: None,
        drop_sound: None,
        ammo_id: None,
        weapon_type: 3,
        speed: 1.0,
        reach: 0.0,
        weap_flags: 0,
        value: 0,
        health: 100,
        weight: 1.0,
        damage: 10,
        clip_size: 0,
        dnam: Some(WeapDnam {
            animation_type: 3,
            projectile: PROJ_ID,
            ..Default::default()
        }),
        crdt: None::<WeapCrdt>,
        sound_level: None,
        projectile_override: None,
        attack_sound_3d: None,
        attack_sound_2d: None,
        attack_sound_dist: None,
        attack_fail_sound: None,
        reload_sound: None,
        equip_sound: None,
        unequip_sound: None,
        unknown_subrecords: Vec::new(),
    }
}

/// 射程 1000 の発射体レコード。
fn projectile_record() -> ProjectileRecord {
    ProjectileRecord {
        form_id: PROJ_ID,
        edid: "TestProjectile".to_string(),
        name: String::new(),
        bounds: ObjectBounds::default(),
        model: String::new(),
        muzzle_flash_model: String::new(),
        texture_data: Vec::new(),
        model_texture_data: Vec::new(),
        data: Some(ProjectileData {
            flags: 0,
            projectile_type: 1,
            gravity: 0.0,
            speed: 0.0,
            range: 1000.0,
            light: FormId(0),
            muzzle_flash_light: FormId(0),
            tracer_chance: 0.0,
            explosion_proximity: 0.0,
            explosion_timer: 0.0,
            explosion: FormId(0),
            sound: FormId(0),
            tail_slots: [0; 6],
        }),
        sound_level: 0,
        destructible: None,
    }
}

fn faction(form_id: FormId, edid: &str, relations: Vec<FactionRelation>) -> FactionRecord {
    FactionRecord {
        form_id,
        edid: edid.to_string(),
        full_name: None,
        flags: 0,
        flags_short_form: false,
        relations,
        ranks: Vec::new(),
        crime_gold_multiplier: None,
    }
}

/// 敵対ファクション所属・攻撃性つき・所持品つきの NPC。
fn npc(aggression: u8, items: Vec<InventoryItem>) -> NpcRecord {
    NpcRecord {
        form_id: NPC_ID,
        edid: "TestNpc".to_string(),
        full_name: None,
        bounds: None,
        is_female: false,
        base_data: None,
        race: FormId(0x19),
        class: None,
        stats: None,
        skill_values: None,
        ai_data: Some(CreatureAiData {
            aggression,
            confidence: 2,
            energy_level: 50,
            responsibility: 50,
            mood: 0,
            unused: [0; 3],
            flags: 0,
            train_skill: 0,
            train_level: 0,
            assistance: 0,
            aggro_radius_behaviour: 0,
            aggro_radius: 0,
        }),
        factions: vec![NpcFaction {
            faction: ENEMY_FACTION,
            rank: 0,
            tail: [0; 3],
        }],
        default_armor: None,
        default_outfit: None,
        hair: None,
        hair_length: None,
        hair_color: None,
        eyes: None,
        head_parts: Vec::new(),
        model: None,
        model_texture_data: Vec::new(),
        death_item: None,
        template: None,
        combat_style: None,
        ownership: None,
        spells: Vec::new(),
        eamt: None,
        nam4: None,
        nam5: None,
        nam6: None,
        nam7: None,
        inventory: items,
        facegen_geometry_symmetric: None,
        facegen_geometry_asymmetric: None,
        facegen_texture_symmetric: None,
        ai_packages: Vec::new(),
        script: None,
        voice_type: None,
    }
}

/// 敵対ファクション (→PlayerFaction が Enemy) と銃・発射体を
/// 登録したマスター。NPC は呼び出し側で差し替える。
fn master_with(npc_rec: NpcRecord) -> EsmMasterContext {
    let mut master = EsmMasterContext::new();
    master.faction_map.insert(
        ENEMY_FACTION,
        faction(
            ENEMY_FACTION,
            "TestEnemyFaction",
            vec![FactionRelation {
                target: PLAYER_FACTION,
                modifier: -100,
                flags: REACTION_ENEMY,
            }],
        ),
    );
    master
        .faction_map
        .insert(PLAYER_FACTION, faction(PLAYER_FACTION, "PlayerFaction", Vec::new()));
    master.weapon_map.insert(GUN_ID, gun_record());
    master.projectile_map.insert(PROJ_ID, projectile_record());
    master.npc_map.insert(NPC_ID, npc_rec);
    master
}

fn player_obj(pos: Vec3) -> InteractableObject {
    InteractableObject {
        cell_id: None,
        form_id: PLAYER_REF_ID,
        base_id: PLAYER_REF_ID,
        edid: "Player".to_string(),
        name: "プレイヤー".to_string(),
        position: pos,
        height: 140.0,
        radius: 40.0,
        kind: InteractableKind::Actor {
            form_id: PLAYER_REF_ID,
            base_form_id: PLAYER_REF_ID,
            is_dead: false,
        },
    }
}

fn player_avs(health: f64) -> HashMap<u16, f64> {
    HashMap::from([
        (av::HEALTH as u16, health),
        (av::DAMAGE_RESISTANCE as u16, 0.0),
    ])
}

fn make_resolver() -> CombatResolver {
    CombatResolver::with_settings(CombatSettings::with_static_defaults())
}

#[test]
fn hostility_needs_enemy_reaction_and_aggression() {
    // 敵対反応 + 攻撃性 1 → 敵対。
    let master = master_with(npc(1, Vec::new()));
    assert!(is_hostile_to_player(&master, NPC_ID));
    // 攻撃性 0 (Unaggressive) は敵対ファクションでも攻撃しない。
    let master = master_with(npc(0, Vec::new()));
    assert!(!is_hostile_to_player(&master, NPC_ID));
    // ファクションを持たない NPC は敵対にならない。
    let mut bare = npc(2, Vec::new());
    bare.factions = Vec::new();
    let master = master_with(bare);
    assert!(!is_hostile_to_player(&master, NPC_ID));
    // PlayerFaction が引けなければ敵対判定は成立しない。
    let mut master = master_with(npc(1, Vec::new()));
    master.faction_map.remove(&PLAYER_FACTION);
    assert!(!is_hostile_to_player(&master, NPC_ID));
}

#[test]
fn npc_shot_hits_player_and_health_accumulates() {
    let master = master_with(npc(
        1,
        vec![InventoryItem { item: GUN_ID, count: 1 }],
    ));
    let mut resolver = make_resolver();
    let player = player_obj(Vec3::new(0.0, 60.0, 0.0));
    let avs = player_avs(100.0);
    let no_wall = |_: Vec3, _: Vec3, _: f32| None;

    let first = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player,
        &no_wall,
        Some(&avs),
    );
    let damage1 = match first {
        NpcAttackOutcome::Hit {
            resolution,
            player_dead,
            ..
        } => {
            assert!(!player_dead);
            resolution.damage
        }
        other => panic!("expected Hit, got {other:?}"),
    };
    // 攻撃者 AV は空 (stats 無し) のためスキル 0:
    // 紙面 = 10 * fDamageSkillBase 0.2 = 2.0、DR 0 でそのまま。
    assert!((damage1 - 2.0).abs() < 1e-4, "damage={damage1}");

    // 2 発目は解決器の蓄積体力から引かれる (subject 再構築でも継続)。
    let second = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player,
        &no_wall,
        Some(&avs),
    );
    assert!(matches!(second, NpcAttackOutcome::Hit { .. }));
    let state = resolver.actor_state_mut(PLAYER_REF_ID);
    assert_eq!(state.health, Some(100.0 - damage1 * 2.0));
}

#[test]
fn npc_shot_gates_blocked_range_and_armament() {
    let gun = vec![InventoryItem { item: GUN_ID, count: 1 }];
    let no_wall = |_: Vec3, _: Vec3, _: f32| None;

    // 非敵対 (攻撃性 0) は発火しない。
    let master = master_with(npc(0, gun.clone()));
    let mut resolver = make_resolver();
    let out = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player_obj(Vec3::new(0.0, 60.0, 0.0)),
        &no_wall,
        Some(&player_avs(100.0)),
    );
    assert!(matches!(out, NpcAttackOutcome::NotHostile));

    // 敵対でも武器が無ければ撃てない。
    let master = master_with(npc(1, Vec::new()));
    let mut resolver = make_resolver();
    let out = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player_obj(Vec3::new(0.0, 60.0, 0.0)),
        &no_wall,
        Some(&player_avs(100.0)),
    );
    assert!(matches!(out, NpcAttackOutcome::NoGun));

    // 射程 (1000) の外は届かない。
    let master = master_with(npc(1, gun.clone()));
    let mut resolver = make_resolver();
    let out = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player_obj(Vec3::new(0.0, 2000.0, 0.0)),
        &no_wall,
        Some(&player_avs(100.0)),
    );
    assert!(matches!(out, NpcAttackOutcome::OutOfRange));

    // 手前に遮蔽があれば命中しない。
    let master = master_with(npc(1, gun));
    let mut resolver = make_resolver();
    let wall = |_: Vec3, _: Vec3, _: f32| Some(10.0);
    let out = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player_obj(Vec3::new(0.0, 60.0, 0.0)),
        &wall,
        Some(&player_avs(100.0)),
    );
    assert!(matches!(out, NpcAttackOutcome::Blocked { .. }));
}

#[test]
fn lethal_npc_shot_marks_player_dead() {
    let master = master_with(npc(
        1,
        vec![InventoryItem { item: GUN_ID, count: 1 }],
    ));
    let mut resolver = make_resolver();
    let no_wall = |_: Vec3, _: Vec3, _: f32| None;
    let out = resolver.npc_attack_player(
        &master,
        NPC_REF,
        NPC_ID,
        Vec3::ZERO,
        &player_obj(Vec3::new(0.0, 60.0, 0.0)),
        &no_wall,
        Some(&player_avs(1.0)),
    );
    match out {
        NpcAttackOutcome::Hit { player_dead, .. } => assert!(player_dead),
        other => panic!("expected Hit, got {other:?}"),
    }
}
