use crate::vv101_a0000::m11::*;

#[test]
fn t_copy_light_fields() {
    let mut src = [0u32; 0x54];
    src[0x9c / 4] = 111;
    src[0xa8 / 4] = 222;
    src[0xd4 / 4] = 0x00ff8040;
    src[0xe0 / 4] = 0.5f32.to_bits();
    let mut dst = [0u32; 0x54];
    let mut dst_ref = 10u32;
    let mut counts = vec![];
    let mut colors = [[0.0f32; 4]; 3];
    let mut log = vec![];
    copy_light_fields(&mut dst, &src, &mut dst_ref, 20, &mut counts, &mut colors, &mut log);
    assert_eq!(dst_ref, 20);
    assert_eq!(counts, [(10, -1), (20, 1)]);
    assert_eq!(dst[0x7c / 4], 111);
    assert_eq!(dst[0x8c / 4], 222);
    assert!((colors[0][0] - 64.0 / 255.0).abs() < 1e-6);
    assert!((colors[0][1] - 128.0 / 255.0).abs() < 1e-6);
    assert!((colors[0][2] - 1.0).abs() < 1e-6);
    assert_eq!(colors[0][3], 0.5);
    // same ref: no refcount traffic
    let mut counts = vec![];
    let mut log = vec![];
    copy_light_fields(&mut dst, &src, &mut dst_ref, 20, &mut counts, &mut colors, &mut log);
    assert!(counts.is_empty());
}

#[test]
fn t_flora_activate() {
    let base = FloraSeams { item_present: true, actor_cast: true, item_empty: false, has_ingredient: true, chance: 50, roll: 10, has_script: false, is_player: true };
    let mut log = vec![];
    assert!(flora_activate(&FloraSeams { item_present: false, ..base }, &mut log));
    assert!(log.is_empty());
    // success, direct add, player notified
    let mut log = vec![];
    assert!(flora_activate(&base, &mut log));
    assert!(log.contains(&"actor_add(ingredient,0,1)".to_string()));
    assert!(log.contains(&"play_sound(0x120)".to_string()));
    assert_eq!(log.last().unwrap(), "item_mark(true)");
    // scripted success
    let mut log = vec![];
    flora_activate(&FloraSeams { has_script: true, ..base }, &mut log);
    assert!(log.contains(&"actor_add_scripted(ingredient,extra,1)".to_string()));
    // roll fails -> failure message for player
    let mut log = vec![];
    flora_activate(&FloraSeams { roll: 90, ..base }, &mut log);
    assert!(log.contains(&"show_message(fail_msg,2.0)".to_string()));
    assert!(log.contains(&"call_0061a730(0x1d)".to_string()));
    // chance 0 -> failure even with roll 0
    let mut log = vec![];
    flora_activate(&FloraSeams { chance: 0, roll: 0, ..base }, &mut log);
    assert!(log.contains(&"show_message(fail_msg,2.0)".to_string()));
}

fn combat_base() -> CombatSeams {
    CombatSeams {
        cast_ok: true,
        target_idle: true,
        entry_found: true,
        entry_index_e: 3,
        owner_present: false,
        blocked_by_target: false,
        target_is_player: false,
        player_busy_a: false,
        player_busy_b: false,
        global_busy_a: false,
        global_busy_b: false,
        player_busy_c: false,
    }
}

#[test]
fn t_combat_entry_check() {
    let mut log = vec![];
    assert!(!combat_entry_check(&CombatSeams { cast_ok: false, ..combat_base() }, &mut log));
    assert!(!combat_entry_check(&CombatSeams { entry_found: false, ..combat_base() }, &mut log));
    // owner present, not blocked, non-player target -> true
    assert!(combat_entry_check(&CombatSeams { owner_present: true, ..combat_base() }, &mut log));
    // player target with owner -> message + false
    let mut log = vec![];
    assert!(!combat_entry_check(&CombatSeams { owner_present: true, target_is_player: true, ..combat_base() }, &mut log));
    assert_eq!(log.last().unwrap(), "show_message(msg_a)");
    // falls through to the global engage
    let mut log = vec![];
    assert!(combat_entry_check(&combat_base(), &mut log));
    assert!(log.contains(&"global_engage".to_string()));
    // busy_b short-circuits with its message
    let mut log = vec![];
    assert!(combat_entry_check(&CombatSeams { player_busy_b: true, ..combat_base() }, &mut log));
    assert_eq!(log.last().unwrap(), "show_message(msg_c)");
    // index >= 10 branch
    let mut log = vec![];
    assert!(combat_entry_check(&CombatSeams { entry_index_e: 12, ..combat_base() }, &mut log));
    assert!(log.contains(&"target_engage(1)".to_string()));
    // non-idle target
    let mut log = vec![];
    assert!(combat_entry_check(&CombatSeams { target_idle: false, ..combat_base() }, &mut log));
    assert!(log.contains(&"target_v40c".to_string()));
}

#[test]
fn t_collect_leveled_spells() {
    let mut log = vec![];
    // non-leveled: direct pick
    let out = collect_leveled_spells(false, &[], Some(9), &mut log);
    assert_eq!(out, [9]);
    let out = collect_leveled_spells(false, &[], None, &mut log);
    assert!(out.is_empty());
    // leveled: a direct spell then a sub-list pick
    let items = [Some((Some(5), None)), Some((None, Some(7)))];
    let mut log = vec![];
    let out = collect_leveled_spells(true, &items, None, &mut log);
    assert_eq!(out, [7, 5]);
    // empty items are skipped
    let items = [None, Some((Some(3), None))];
    let out = collect_leveled_spells(true, &items, None, &mut log);
    assert_eq!(out, [3]);
}

#[test]
fn t_merge_spell_picks() {
    let mut log = vec![];
    let picks = vec![vec![1, 2], vec![2, 3], vec![]];
    let out = merge_spell_picks(&picks, &mut log);
    assert_eq!(out, [3, 2, 1]); // head-insertion order, deduplicated
    assert_eq!(log.iter().filter(|l| l.starts_with("list_clear")).count(), 2);
}

#[test]
fn t_select_candidate() {
    let val = |exclusive: bool, priority: u16, id: u32| Some(CandidateValue { disabled: false, exclusive, priority, id });
    let item = |value: Option<CandidateValue>| CandidateItem { disabled: false, owner: 0, value, filter_matches: vec![], in_candidates: false };
    let mut cache = CandidateCache { result: None, list: None };
    let mut log = vec![];
    // two combinable values: first cloned, second combined
    let items = vec![item(val(false, 0, 100)), item(val(false, 0, 200))];
    let r = select_candidate(&items, 0, false, 0, &mut cache, false, &mut log);
    assert_eq!(r, Some(100));
    assert!(log.contains(&"result_clone(100)".to_string()));
    assert!(log.contains(&"result_combine(200)".to_string()));
    assert_eq!(cache.result, Some(100));
    // cache hit: candidates equal -> cached result returned
    let mut log = vec![];
    let r = select_candidate(&items, 0, false, 0, &mut cache, true, &mut log);
    assert_eq!(r, Some(100));
    assert!(log.contains(&"candidates_clear".to_string()));
    // exclusive: highest priority wins
    let mut cache = CandidateCache { result: None, list: None };
    let mut log = vec![];
    let items = vec![item(val(true, 5, 100)), item(val(true, 9, 200)), item(val(false, 0, 300))];
    let r = select_candidate(&items, 0, false, 0, &mut cache, false, &mut log);
    assert_eq!(r, Some(200));
    // disabled / owner-mismatched items are skipped
    let mut cache = CandidateCache { result: None, list: None };
    let mut log = vec![];
    let mut it = item(val(false, 0, 100));
    it.disabled = true;
    let items = vec![it];
    let r = select_candidate(&items, 0, false, 0, &mut cache, false, &mut log);
    assert_eq!(r, None);
}
