use fo3_gamebryo_core::reatk_b1_e0000d::m06::*;

fn light(has_data: bool) -> LightEntry {
    LightEntry {
        scale: 2.0,
        geom_ratio: 0.5,
        light: LightInfo {
            has_data,
            radius_min: 1.0, radius_max: 1.0, fade_min: 2.0, fade_max: 2.0,
            color: 0x00010203, v10: 4.0, v14: 5.0,
            flag4: true, flag2: false, flag1: true, v18: 6.0, v1c: true,
            rand_radius: 1.0, rand_fade: 2.0,
        },
        ..Default::default()
    }
}

#[test]
fn f2a30_with_data() {
    let mut s = LightsState { global_const: 100.0, global_f40: 8.0, cell_id: 77, entries: vec![light(true)] };
    let mut log = Vec::new();
    rebuild_lights(&mut s, &mut log);
    assert_eq!(log[0], "pre_call");
    // m38=rand_radius=1, m3c=2, m40=v10=4, alpha 255, m58=90, m48 defaults to cell 77
    assert!(log.contains(&"submit:1:2:4:255:90:77".to_string()));
    // color components in canon argument order (low, mid, high bytes): 3, 2, 1
    assert!(log.contains(&"color:3:2:1".to_string()));
}

#[test]
fn f2a30_without_data_uses_ratio() {
    let mut s = LightsState { global_const: 100.0, global_f40: 8.0, cell_id: 1, entries: vec![light(false)] };
    let mut log = Vec::new();
    rebuild_lights(&mut s, &mut log);
    // m38 = 0.5 * 100 * 2 = 100 ; m40 = global 8
    assert!(log.contains(&"submit:100:100:8:255:90:1".to_string()));
}

#[test]
fn f3b80_type27() {
    let mut s = PredState { base_type: 0x27, add40_result: true, pred_26c0: true, pred_3990: false, ..Default::default() };
    assert!(check_ref_pred(&mut s));
    let mut s2 = PredState { base_type: 0x27, add40_result: true, pred_26c0: true, pred_3990: true, ..Default::default() };
    assert!(!check_ref_pred(&mut s2));
}

#[test]
fn f3b80_type2b_blocked() {
    let mut s = PredState { base_type: 0x2b, pred_26c0: true, pred_3990: false, ..Default::default() };
    assert!(!check_ref_pred(&mut s));
}

#[test]
fn f3b80_type1c_extra_flag() {
    let mut s = PredState {
        base_type: 0x1c,
        base_present: true,
        pred_3990: false,
        pred_26c0: true,
        pred_b7ce0: false,
        extra_present: true,
        extra_flags: 1,
        ..Default::default()
    };
    assert!(check_ref_pred(&mut s));
}

#[test]
fn f3b80_type1c_b7ce0_returns_false() {
    let mut s = PredState { base_type: 0x1c, base_present: true, pred_26c0: true, pred_b7ce0: true, ..Default::default() };
    assert!(!check_ref_pred(&mut s));
}

#[test]
fn f3b80_type2a_player() {
    let mut s = PredState { base_type: 0x2a, player_check2a: true, vf22c: false, ..Default::default() };
    assert!(check_ref_pred(&mut s));
}

#[test]
fn f4af0_base_only() {
    let mut s = SizeState { base_size: 10, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(save_size(&mut s, 0, &mut log), 10);
}

#[test]
fn f4af0_all_branches() {
    let mut s = SizeState {
        base_size: 10,
        stream_flag: true,
        inv_size: 20,
        actor_size: 30,
        size_1dc0: 40,
        size_1e90: 50,
        version: 0x43,
        is_actor: false,
        ..Default::default()
    };
    let mut log = Vec::new();
    // 10 +4+2 +20 (0x20) +0 (not actor, flags&0==0) +2+40 (0x10000000, !actor) +2+50 (4) +4 (0x10, ver>=0x43)
    let flags = 0x20 | 0x10000000 | 4 | 0x10;
    assert_eq!(save_size(&mut s, flags, &mut log), 10 + 6 + 20 + 42 + 52 + 4);
}

#[test]
fn f4af0_actor_branch() {
    let mut s = SizeState { base_size: 1, actor_size: 7, is_actor: true, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(save_size(&mut s, 0, &mut log), 8);
}

#[test]
fn f5a00_full_release() {
    let mut s = SceneState {
        object_present: true,
        holder: Some(HolderState { node_present: true, node_refs_after: 0, flags: 3 }),
        thing_type: 0xe,
        entry_present: true,
        entry_flags: 0,
        ..Default::default()
    };
    let mut log = Vec::new();
    assert!(release_scene_client(&mut s, &mut log));
    assert_eq!(log, vec!["mgr_cf0:1", "client_call", "global_call", "delete_node", "stage_target:global", "holder_flags_clear", "mgr_cf0:0"]);
    assert_eq!(s.holder.unwrap().flags, 2);
}

#[test]
fn f5a00_no_object() {
    let mut s = SceneState::default();
    let mut log = Vec::new();
    assert!(!release_scene_client(&mut s, &mut log));
    assert_eq!(log, vec!["mgr_cf0:1", "mgr_cf0:0"]);
}
