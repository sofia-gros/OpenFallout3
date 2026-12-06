
    use super::*;

    fn rel_input() -> RelationInput {
        RelationInput {
            self_flag181: false,
            other_is_player: false,
            other_flag181: false,
            self_holds_other: false,
            other_holds_player: false,
            other_holds_self: false,
            self_relation: 0,
            other_relation: 0,
            faction_reaction: 0,
        }
    }

    #[test]
    fn relation_flag181_branches() {
        let mut i = rel_input();
        i.self_flag181 = true;
        i.other_is_player = true;
        i.self_holds_other = true;
        assert!(is_hostile_relation(&i, false, false, &mut |_| {}));
        i.self_holds_other = false;
        assert!(!is_hostile_relation(&i, false, false, &mut |_| {}));
        i.other_is_player = false;
        i.other_holds_self = true;
        assert!(is_hostile_relation(&i, false, false, &mut |_| {}));
    }

    #[test]
    fn relation_value3_and_b_path() {
        let mut i = rel_input();
        i.self_relation = 3;
        assert!(is_hostile_relation(&i, false, false, &mut |_| {}));
        let mut j = rel_input();
        j.other_relation = 3;
        assert!(is_hostile_relation(&j, true, false, &mut |_| {}));
        let mut k = rel_input();
        k.self_relation = 2;
        k.faction_reaction = 1;
        assert!(is_hostile_relation(&k, false, false, &mut |_| {}));
        k.faction_reaction = 2;
        assert!(!is_hostile_relation(&k, false, false, &mut |_| {}));
        let mut m = rel_input();
        m.self_relation = 1;
        m.faction_reaction = 1;
        assert!(is_hostile_relation(&m, false, false, &mut |_| {}));
    }

    #[test]
    fn disposition_clamps() {
        let mut i = DispositionInput {
            has_target: true, same_base: false, owner_path: false, race_reaction: 0,
            faction_reaction: 0, faction_flag: -1, combat_flag: 0, weapon_drawn: 0,
            disposition: 0, level: 0, target_av8: 0, value3: 0, target_av23: 0, is_creature: false,
        };
        assert_eq!(disposition_value(&i, &|_| 250, &mut |_| {}), 100);
        assert_eq!(disposition_value(&i, &|_| -5, &mut |_| {}), 0);
        i.same_base = true;
        assert_eq!(disposition_value(&i, &|_| 0, &mut |_| {}), 100);
        i.has_target = false;
        i.same_base = false;
        assert_eq!(disposition_value(&i, &|_| 50, &mut |_| {}), 0);
    }

    #[test]
    fn select_target_picks_max() {
        let cands = [10usize, 20, 30];
        let best = select_best_target(&cands, &|id| id as f32 / 10.0);
        assert_eq!(best, Some(30));
        assert_eq!(select_best_target(&[], &|_| 1.0), None);
        // 全て 0 以下なら何も選ばない (best は 0.0 初期値)。
        assert_eq!(select_best_target(&cands, &|_| 0.0), None);
    }

    #[test]
    fn ray_probe_fallback() {
        let r = ray_probe((0.0, 0.0, 0.0), (10.0, 0.0, 0.0), 5.0, 0.5, 1.0, 2.0, &|_, _| None, &|_, _| Some(7), &|h| h + 1);
        assert_eq!(r, 8);
        let r2 = ray_probe((0.0, 0.0, 0.0), (10.0, 0.0, 0.0), 5.0, 0.5, 1.0, 2.0, &|_, _| Some(3), &|_, _| None, &|h| h + 1);
        assert_eq!(r2, 4);
        let r3 = ray_probe((0.0, 0.0, 0.0), (10.0, 0.0, 0.0), 5.0, 0.5, 1.0, 2.0, &|_, _| None, &|_, _| None, &|h| h);
        assert_eq!(r3, 0);
    }

    #[test]
    fn ammo_consume_cases() {
        let mut st = AmmoConsume { remaining_ammo: 100, weapon_multiplier: Some(2), capacity: 30 };
        let mut ops = vec![];
        // requested=-1 → capacity 30、*2 = 60、残 40。
        let left = consume_ammo(&mut st, 0xffff_ffff, &mut ops);
        assert_eq!(left, 40);
        // 要求が残量を超えたら残量まで。
        let left2 = consume_ammo(&mut st, 100, &mut ops);
        assert_eq!(left2, 0);
        let mut st2 = AmmoConsume { remaining_ammo: 10, weapon_multiplier: None, capacity: 5 };
        assert_eq!(consume_ammo(&mut st2, 1, &mut ops), 0);
        assert_eq!(st2.remaining_ammo, 10);
    }

    #[test]
    fn trap_damage_cases() {
        let p = TrapParams {
            damage: 10.0, level: 2.0, level_weight: 3.0, push: 20.0, min_speed: 0.0,
            continuous: false, death_push: None, speed: 0.0, rel_speed: 5.0,
            resist_layer16: None, resist_default: 0.5, dt: 0.1,
        };
        let (d, push, death) = trap_damage(&p);
        assert_eq!(d, 8.0);
        assert_eq!(push, 20.0);
        assert_eq!(death, 2.0);
        // 速度不足でダメージ 0。
        let p2 = TrapParams {
            damage: 10.0, level: 0.0, level_weight: 0.0, push: 0.0, min_speed: 100.0,
            continuous: false, death_push: None, speed: 1.0, rel_speed: 0.0,
            resist_layer16: None, resist_default: 1.0, dt: 0.1,
        };
        assert_eq!(trap_damage(&p2).0, 0.0);
    }
