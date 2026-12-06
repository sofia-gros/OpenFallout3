use fo3_gamebryo_core::reatk_b1_e0000c::m01::*;

// 0x004f3e40 trace expectations
#[test]
fn f3e40_no_flag_walks_map_then_releases() {
    let mut s = StageState::default();
    s.extra_present = true;
    s.map = Some(vec![
        KeyEntry { owners: vec![Some(7), Some(1)], key10: 3, val18: 2.5 },
        KeyEntry { owners: vec![Some(9)], key10: 4, val18: 1.0 },
    ]);
    s.entry = Some(EntryState { flags: 2, from_source: None, global_stage: None });
    s.data = Some(DataState { f00: 5, f04: 6, value08: 3.0 });
    s.mgr_final_present = true;
    let mut log = Vec::new();
    apply_stage_effects(&mut s, false, 1, &mut log);
    assert_eq!(log, vec![
        "get_extra:126", "get_map", "next", "apply_item:1", "mgr_set:3:2.5",
        "next", "apply_item:-1", "mgr_set:4:1", "release_extra:true",
        "mgr_set:0:3", "mgr_notify", "data:6:5",
    ]);
    // data fields zeroed in order f04 then f00; final stored state both 0
    assert_eq!(s.data.unwrap().f00, 0);
    assert_eq!(s.data.unwrap().f04, 0);
}

#[test]
fn f3e40_flag_uses_global_stage_when_bit0_clear() {
    let mut s = StageState::default();
    s.entry = Some(EntryState { flags: 0, from_source: None,
        global_stage: Some(StageState2 { holder: true }) });
    s.mgr_final_present = true;
    let mut log = Vec::new();
    apply_stage_effects(&mut s, true, 1, &mut log);
    assert_eq!(log, vec!["get_extra:126", "sub_call", "holder_call:0:1", "mgr_notify"]);
}

#[test]
fn f3e40_actor_scales_proc_field() {
    let mut s = StageState::default();
    s.is_actor = true;
    s.proc_present = true;
    s.factor = 2.0;
    s.data = Some(DataState { f00: 0, f04: 0, value08: 1.5 });
    let mut log = Vec::new();
    apply_stage_effects(&mut s, true, 1, &mut log);
    assert_eq!(s.proc_field, 3.0f32);
}

// 0x004e7b90
#[test]
fn e7b90_returns_player_at_stop_node() {
    let nodes = vec![
        WalkNode { parent: Some(1), owner_ref: None },
        WalkNode { parent: None, owner_ref: None },
    ];
    let refs = vec![RefForm { base_type: None }];
    let r = walk_to_owner(&nodes, &refs, Some(0), Some(0), None, |_| Some(1));
    assert_eq!(r, Some(0));
}

#[test]
fn e7b90_type29_recurses_to_parent() {
    let nodes = vec![
        WalkNode { parent: Some(1), owner_ref: Some(0) },
        WalkNode { parent: None, owner_ref: Some(1) },
    ];
    let refs = vec![
        RefForm { base_type: Some(0x29) },
        RefForm { base_type: Some(0x10) },
    ];
    let r = walk_to_owner(&nodes, &refs, Some(0), None, None, |_| None);
    assert_eq!(r, Some(1));
}

#[test]
fn e7b90_plain_ref_returned_directly() {
    let nodes = vec![WalkNode { parent: None, owner_ref: Some(0) }];
    let refs = vec![RefForm { base_type: Some(0x10) }];
    let r = walk_to_owner(&nodes, &refs, Some(0), None, None, |_| None);
    assert_eq!(r, Some(0));
}

// 0x004fe380
#[test]
fn fe380_creates_water_with_flag_sequence() {
    let mut w = WaterState::default();
    let mut log = Vec::new();
    assert!(ensure_water(&mut w, &mut log));
    assert_eq!(log, vec![
        "create", "init",
        "set:134217728:true", "set:1:true", "set:512:false", "set:2:false",
        "set:4:false", "set:8:true", "set:16:true", "set:32:false",
        "set:64:true", "set:128:false", "set:256:false",
        "name:PlaceableLODWater", "set_owner",
    ]);
    let mut log2 = Vec::new();
    assert!(ensure_water(&mut w, &mut log2));
    assert!(log2.is_empty());
}

// 0x004ebfc0
#[test]
fn ebfc0_sub_result_short_circuits() {
    assert_eq!(chain_value(7, None, None), 7);
}

#[test]
fn ebfc0_member_a_value_returned() {
    let t = ChainTarget { a_value: 42, next: None };
    assert_eq!(chain_value(0, Some(&t), None), 42);
}

#[test]
fn ebfc0_follows_chain_to_d0() {
    let inner = ChainTarget2 { d0: 99 };
    let t = ChainTarget { a_value: 0, next: Some(&inner) };
    assert_eq!(chain_value(0, Some(&t), None), 99);
    let e = ChainTarget { a_value: 0, next: Some(&inner) };
    assert_eq!(chain_value(0, None, Some(&e)), 99);
}

#[test]
fn ebfc0_no_chain_returns_zero() {
    let t = ChainTarget { a_value: 0, next: None };
    assert_eq!(chain_value(0, Some(&t), None), 0);
}

// 0x004fec70
#[test]
fn fec70_assign_refcounts() {
    let mut cur: Option<usize> = None;
    let mut counts = vec![0i32, 0];
    let mut log = Vec::new();
    assign_ref(&mut cur, &mut counts, Some(0), &mut log);
    assert_eq!(counts, vec![1, 0]);
    assign_ref(&mut cur, &mut counts, Some(0), &mut log); // same: no-op
    assert_eq!(counts, vec![1, 0]);
    assign_ref(&mut cur, &mut counts, Some(1), &mut log);
    assert_eq!(counts, vec![0, 1]);
    assert_eq!(log, vec!["delete:0"]);
    assign_ref(&mut cur, &mut counts, None, &mut log);
    assert_eq!(counts, vec![0, 0]);
    assert_eq!(log, vec!["delete:0", "delete:1"]);
}

// 0x004e8db0
#[test]
fn e8db0_forwards_slot_item_and_mode() {
    assert_eq!(forward_mode(11, 3, |item, mode| item * 10 + mode), 113);
}

// 0x004f4f40
#[test]
fn f4f40_nonplayer_all_branches() {
    let mut st = ChangeState { flags: 0x200000 | 0x10 | 0xa4021c40 | 0x8000020 | 0x10000000 | 0x400000,
        scale_from_changes: 2.0, ..Default::default() };
    st.extra_bit8 = true;
    st.flag24 = true;
    st.owner_present = true;
    st.owner_field14 = 1;
    st.extra_value = 0.5;
    st.base_check = true;
    let mut log = Vec::new();
    apply_changes(&mut st, &mut | | false, &mut log);
    assert_eq!(log, vec![
        "base_apply", "set_flag:1", "read_scale", "apply_scale:2", "extra_apply",
        "extra_reset", "inv_apply", "mgr_call:0:0", "extra_clear:8", "refresh:0",
    ]);
    assert_eq!(st.scale, 2.0);
}

#[test]
fn f4f40_player_uses_player_mask_and_skips() {
    let mut st = ChangeState { flags: 0xa4021c40, ..Default::default() };
    let mut log = Vec::new();
    apply_changes(&mut st, &mut | | true, &mut log);
    // player mask is 0xa4061840: changes flags share no bit with it via 0xa4021c40? bits:
    // 0xa4021c40 & 0xa4061840 = 0xa4021840 != 0 so extra_apply fires
    assert_eq!(log, vec!["base_apply", "extra_apply"]);
}

#[test]
fn f4f40_bit8_clear_uses_set_method() {
    let mut st = ChangeState { flags: 0x400000, ..Default::default() };
    let mut log = Vec::new();
    apply_changes(&mut st, &mut | | false, &mut log);
    assert_eq!(log, vec!["base_apply", "extra_set:8"]);
}
