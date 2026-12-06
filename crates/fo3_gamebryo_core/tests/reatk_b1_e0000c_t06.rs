use fo3_gamebryo_core::reatk_b1_e0000c::m06::*;

// 0x004e7230
#[test]
fn e7230_health_paths() {
    let mut inp = HealthInput { is_actor: true, life_state: 6, av_value: 42, is_health_form: false, extra_health: None, form_health: 0 };
    assert_eq!(health_value(&inp), 100.0);
    inp.life_state = 1;
    assert_eq!(health_value(&inp), 42.0);
    let mut inp2 = HealthInput { is_actor: false, life_state: 0, av_value: 0, is_health_form: true, extra_health: Some(7.5), form_health: 9 };
    assert_eq!(health_value(&inp2), 7.5);
    inp2.extra_health = None;
    assert_eq!(health_value(&inp2), 9.0);
    inp2.is_health_form = false;
    assert_eq!(health_value(&inp2), -1.0);
}

// 0x004efb30
fn prim() -> PrimInfo {
    PrimInfo { position: (1.0, 2.0, 3.0), origin: (4.0, 5.0, 6.0), rotation: [0.0; 9] }
}

#[test]
fn efb30_no_primitive_no_update() {
    let mut inp = LinkedInput { primitive: None, kind: BaseKind2::Other, bounds_present: false,
        portal: None, target: None, self_position: (0.0, 0.0, 0.0), offset_eq: false };
    let mut log = Vec::new();
    update_linked(&mut inp, &mut log);
    assert!(log.is_empty());
}

#[test]
fn efb30_bounds_branch() {
    let mut inp = LinkedInput { primitive: Some(prim()), kind: BaseKind2::BoundsA, bounds_present: true,
        portal: None, target: None, self_position: (0.0, 0.0, 0.0), offset_eq: false };
    let mut log = Vec::new();
    update_linked(&mut inp, &mut log);
    assert_eq!(log, vec!["set_extents:1:3", "set_origin:4:5:6", "set_rotation", "scene_update"]);
}

#[test]
fn efb30_portal_missing_returns_before_update() {
    let mut inp = LinkedInput { primitive: Some(prim()), kind: BaseKind2::LinkPortal, bounds_present: false,
        portal: None, target: None, self_position: (7.0, 8.0, 9.0), offset_eq: true };
    let mut log = Vec::new();
    update_linked(&mut inp, &mut log);
    assert!(log.is_empty());
}

#[test]
fn efb30_link_type1_eq() {
    let mut inp = LinkedInput { primitive: Some(prim()), kind: BaseKind2::LinkDirect, bounds_present: false,
        portal: None, target: Some(TargetState { position: (0.0, 0.0, 0.0), origin: (0.0, 0.0, 0.0), rotation: [1.0; 9], type_: 1 }),
        self_position: (7.0, 8.0, 9.0), offset_eq: true };
    let mut log = Vec::new();
    update_linked(&mut inp, &mut log);
    assert_eq!(log, vec!["target_pos:1:2:3", "target_origin:4:5:6", "scene_update"]);
    assert_eq!(inp.target.unwrap().position, (1.0, 2.0, 3.0));
}

#[test]
fn efb30_link_create_and_full_set() {
    let mut inp = LinkedInput { primitive: Some(prim()), kind: BaseKind2::LinkDirect, bounds_present: false,
        portal: None, target: Some(TargetState { position: (0.0, 0.0, 0.0), origin: (0.0, 0.0, 0.0), rotation: [1.0; 9], type_: 1 }),
        self_position: (7.0, 8.0, 9.0), offset_eq: false };
    let mut log = Vec::new();
    update_linked(&mut inp, &mut log);
    assert_eq!(log, vec!["create_at:7:8:9", "scene_update"]);
    inp.target.as_mut().unwrap().type_ = 2;
    inp.offset_eq = false;
    let mut log2 = Vec::new();
    update_linked(&mut inp, &mut log2);
    assert_eq!(log2, vec!["target_pos:1:2:3", "target_origin:4:5:6", "target_rotation", "scene_update"]);
}

// 0x004e0e30
fn room_input() -> RoomInput {
    RoomInput {
        loc: None,
        room: Some(RoomInfo { is_scene: true, test_point: true, test_bound: false, count: 0, planes: vec![] }),
        force: false, graph_flag: false, is_actor: false, node_has_parent: false,
        check: false, node_parent: 1, room_token: 2, special_token: 3, ref3d_parent: 4,
        attached_in: false,
    }
}

#[test]
fn e0e30_attach_to_room() {
    let inp = room_input();
    let mut log = Vec::new();
    let (ok, attached) = room_attach(&inp, &mut log);
    assert!(ok);
    assert!(attached);
    assert_eq!(log, vec!["ref_attach_key", "graph_set2", "attach_room"]);
}

#[test]
fn e0e30_not_inside() {
    let mut inp = room_input();
    inp.room.as_mut().unwrap().test_point = false;
    let mut log = Vec::new();
    let (ok, _) = room_attach(&inp, &mut log);
    assert!(!ok);
    assert!(log.is_empty());
}

#[test]
fn e0e30_force_graph_relocates() {
    let mut inp = room_input();
    inp.force = true;
    inp.graph_flag = true;
    inp.is_actor = true;
    let mut log = Vec::new();
    let (ok, attached) = room_attach(&inp, &mut log);
    assert!(ok && attached);
    assert_eq!(log, vec!["attach_special"]);
}

#[test]
fn e0e30_loc_returns_early() {
    let mut inp = room_input();
    inp.loc = Some((1.0, 1.0, 1.0));
    let mut log = Vec::new();
    let (ok, attached) = room_attach(&inp, &mut log);
    assert!(ok);
    assert!(!attached);
    assert_eq!(log, vec!["ref_attach_key", "room_add"]);
}

#[test]
fn e0e30_plane_best_attach() {
    let mut inp = room_input();
    inp.room = Some(RoomInfo { is_scene: true, test_point: true, test_bound: false, count: 1,
        planes: vec![PlaneInfo { matches: true, parent_token: 9 }] });
    let mut log = Vec::new();
    let (ok, attached) = room_attach(&inp, &mut log);
    assert!(ok && attached);
    assert_eq!(log, vec!["ref_attach_key", "graph_set2", "attach_best"]);
}

// 0x004e8b90
#[test]
fn e8b90_target_or_zero() {
    assert_eq!(slot_value(Some(33)), 33);
    assert_eq!(slot_value(None), 0);
}

// 0x004e68e0
#[test]
fn e68e0_gated_global_call() {
    let inp = GateInput { ui_flag: false, ui_lookup: 1, flag14: false, global_flag1: false };
    let mut log = Vec::new();
    gated_set(&inp, 5, &mut log);
    assert_eq!(log, vec!["g_call", "set_value:5"]);
    let mut log2 = Vec::new();
    gated_set(&inp, 0, &mut log2);
    assert_eq!(log2, vec!["set_value:0"]);
    let inp2 = GateInput { global_flag1: true, ..inp };
    let mut log3 = Vec::new();
    gated_set(&inp2, 5, &mut log3);
    assert_eq!(log3, vec!["set_value:5"]);
}

// 0x004e7790
#[test]
fn e7790_copy_vec_to_arg() {
    let mut log = Vec::new();
    let v = forward_vec((1.0, 2.0, 3.0), &mut log);
    assert_eq!(v, (1.0, 2.0, 3.0));
    assert_eq!(log, vec!["arg_set:1:2:3"]);
}

// 0x004ec7c0
#[test]
fn ec7c0_data_gate() {
    assert!(!data_check(None, 2));
    assert!(!data_check(Some(0.0), 2));
    assert!(data_check(Some(1.5), 2));
    assert!(!data_check(Some(1.5), 1));
}

// 0x004e5780
#[test]
fn e5780_spawn_positions() {
    let inp = SpawnInput { ref_parent: Some(1), ref_pos: (1.0, 1.0, 1.0), player_parent: 2,
        player_pos: (2.0, 2.0, 2.0), self_token: 1, computed_pos: (3.0, 3.0, 3.0),
        global_token: 8, player_object: 9 };
    let mut log = Vec::new();
    let pos = spawn_at(&inp, &mut log);
    assert_eq!(pos, (1.0, 1.0, 1.0));
    assert_eq!(log, vec!["create", "set_pos:1:1:1", "set_field:8", "set_object:9", "add", "register:false"]);
    let inp2 = SpawnInput { ref_parent: None, ..inp };
    let mut log2 = Vec::new();
    assert_eq!(spawn_at(&inp2, &mut log2), (3.0, 3.0, 3.0));
    let inp3 = SpawnInput { ref_parent: Some(9), player_parent: 1, ..inp };
    let mut log3 = Vec::new();
    assert_eq!(spawn_at(&inp3, &mut log3), (2.0, 2.0, 2.0));
}
