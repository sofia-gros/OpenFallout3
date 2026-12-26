//! `equipment` の単体テスト (equipment.rs から分割)。

    use super::*;
    use fo3_combat::{av, ActorValues, AvSet, CombatSettings};
    use fo3_esm::records::equipment::{AmmoRecord, WeapDnam};
    use fo3_esm::records::npc::InventoryItem;
    use fo3_esm::records::NpcRecord;
    use fo3_script::conditions::ConditionSubject;

    use crate::combat::CombatResolver;

    const GUN_ID: FormId = FormId(0x0001_0002);
    const AMMO_ID: FormId = FormId(0x0001_0003);
    const MISC_ID: FormId = FormId(0x0001_0004);
    const NPC_ID: FormId = FormId(0x0001_0001);

    /// 基礎ダメージ指定の銃器レコード (DNAM 種別 3 = 片手銃)。
    fn gun_record(damage: u16) -> WeapRecord {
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
            damage,
            clip_size: 0,
            dnam: Some(WeapDnam {
                animation_type: 3,
                ..Default::default()
            }),
            crdt: None,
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

    /// 弾薬レコード (DATA の Speed のみ意味を持つ)。
    fn ammo_record(speed: f32) -> AmmoRecord {
        AmmoRecord {
            form_id: AMMO_ID,
            flags: 0,
            editor_id: Some("TestAmmo".to_string()),
            full_name: None,
            short_name: None,
            model: None,
            icon: None,
            speed,
            ammo_flags: 0,
            value: 0,
            weight: 0.0,
            damage: 0,
            data_tail_byte: 0,
            unknown_subrecords: Vec::new(),
        }
    }

    /// 銃 (基礎 10) を登録したマスター。
    fn master_with_gun() -> EsmMasterContext {
        let mut master = EsmMasterContext::new();
        master.weapon_map.insert(GUN_ID, gun_record(10));
        master
    }

    /// 銃を 1 つ所持したインベントリ。
    fn inventory_with_gun() -> PlayerInventory {
        let mut inv = PlayerInventory::new();
        inv.add_item(GUN_ID, 1, "テスト銃");
        inv
    }

    #[test]
    fn equip_requires_ownership_and_weapon_record() {
        let master = master_with_gun();
        let mut inv = inventory_with_gun();
        inv.add_item(MISC_ID, 3, "雑貨");
        let mut equipment = PlayerEquipment::new();

        // 所持していない武器は装備できない。
        assert!(!equipment.equip_weapon(&inv, &master, FormId(0x9999)));
        // 所持していても武器レコードでないものは装備できない。
        assert!(!equipment.equip_weapon(&inv, &master, MISC_ID));
        assert_eq!(equipment.equipped_weapon(), None);
        // 所持 + 武器レコードなら装備できる。
        assert!(equipment.equip_weapon(&inv, &master, GUN_ID));
        assert_eq!(equipment.equipped_weapon(), Some(GUN_ID));
    }

    #[test]
    fn equipped_weapon_resolves_and_lost_item_falls_back_to_unarmed() {
        let master = master_with_gun();
        let mut inv = inventory_with_gun();
        let mut equipment = PlayerEquipment::new();
        assert!(equipment.weapon_attack(&inv, &master).is_none());

        assert!(equipment.equip_weapon(&inv, &master, GUN_ID));
        let attack = equipment
            .weapon_attack(&inv, &master)
            .expect("equipped gun must resolve");
        assert_eq!(attack.base_damage, 10.0);
        assert_eq!(attack.skill_av, av::SKILL_SMALL_GUNS);

        // 装備品を手放すと解決は None (素手) に戻る。
        inv.remove_item(GUN_ID, 1);
        assert!(equipment.weapon_attack(&inv, &master).is_none());

        // 明示的に外しても None。
        let inv = inventory_with_gun();
        assert!(equipment.equip_weapon(&inv, &master, GUN_ID));
        equipment.unequip_weapon();
        assert!(equipment.weapon_attack(&inv, &master).is_none());
    }

    #[test]
    fn ammo_record_flows_into_skill_derivation() {
        // 弾薬 Speed 10.0 はエネルギー系判定になり、支配スキルが
        // Energy Weapons へ変わる (derive_skill_av の代用表)。
        let mut master = master_with_gun();
        master.ammo_map.insert(AMMO_ID, ammo_record(10.0));
        master
            .weapon_map
            .get_mut(&GUN_ID)
            .expect("gun")
            .ammo_id = Some(AMMO_ID);
        let attack = weapon_attack_by_id(&master, GUN_ID).expect("gun resolves");
        assert!(attack.has_ammo);
        assert_eq!(attack.skill_av, av::SKILL_ENERGY_WEAPONS);
    }

    /// 所持品を持つ NPC レコード (actor_state のテストと同じ形)。
    fn npc_with_items(items: Vec<InventoryItem>) -> NpcRecord {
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
            ai_data: None,
            factions: Vec::new(),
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

    #[test]
    fn npc_weapon_resolves_first_weapon_in_inventory() {
        let mut master = master_with_gun();
        master.npc_map.insert(
            NPC_ID,
            npc_with_items(vec![
                InventoryItem {
                    item: MISC_ID,
                    count: 2,
                },
                InventoryItem {
                    item: GUN_ID,
                    count: 1,
                },
            ]),
        );
        let attack = npc_weapon_attack(&master, NPC_ID).expect("npc gun resolves");
        assert_eq!(attack.base_damage, 10.0);

        // 武器を持たない NPC と、存在しないベースは None。
        master.npc_map.insert(NPC_ID, npc_with_items(Vec::new()));
        assert!(npc_weapon_attack(&master, NPC_ID).is_none());
        assert!(npc_weapon_attack(&master, FormId(0x7777)).is_none());
    }

    #[test]
    fn equipped_gun_hit_reduces_health_through_resolver() {
        // attack.rs の実行経路と同じ組み立て: 装備 → 解決入力 →
        // attack_actor。静的デフォルトでは基礎 10・スキル 50 で
        // 紙面 11.0 (combat.rs の銃器テストと同じ計算)。
        let master = master_with_gun();
        let inv = inventory_with_gun();
        let mut resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        assert!(resolver.equip_player_weapon(&inv, &master, GUN_ID));
        let weapon = resolver
            .player_weapon_attack(&inv, &master)
            .expect("equipped gun resolves");

        let attacker = AvSet::new()
            .set(av::SKILL_SMALL_GUNS, 50.0)
            .set(av::CRIT_CHANCE, 0.0);
        let mut target = ConditionSubject::default();
        target.base_actor_values.insert(av::HEALTH, 100.0);
        target.actor_values.insert(av::HEALTH, 100.0);
        target.health_percentage = 1.0;
        let res = resolver.attack_actor(
            0xEEEE,
            Some(&attacker),
            Some(&weapon),
            &mut target,
            false,
            None,
        );
        assert!((res.damage - 11.0).abs() < 1e-4, "damage={}", res.damage);
        assert_eq!(target.actor_values[&av::HEALTH], 89.0);
    }
