use crate::vv101_a0000::m8::*;

fn base_filter() -> FilterSeams {
    FilterSeams {
        has_owner: true,
        has_cell: true,
        cell_interior: false,
        owner_factor: 250.0,
        has_identity_filter: false,
        identity_matches: true,
        threshold: 10.0,
        reference: 100.0,
        height: 200.0,
        mode: 0,
        slope_hit: false,
        slope: 0.0,
        slope_max: 1.0,
        slope_min: -1.0,
        density: 2.0,
    }
}

#[test]
fn t_region_filter() {
    let mut log = vec![];
    assert_eq!(region_filter_weight(&base_filter(), false, &mut log), 2.5);
    let mut s = base_filter();
    s.has_owner = false;
    assert_eq!(region_filter_weight(&s, false, &mut log), 0.0);
    let mut s = base_filter();
    s.cell_interior = true;
    assert_eq!(region_filter_weight(&s, false, &mut log), 0.0);
    let mut s = base_filter();
    s.height = 105.0; // mode 0: h < r + t -> reject
    assert_eq!(region_filter_weight(&s, false, &mut log), 0.0);
    let mut s = base_filter();
    s.mode = 9;
    assert_eq!(region_filter_weight(&s, false, &mut log), 0.0);
    let mut s = base_filter();
    assert_eq!(region_filter_weight(&s, true, &mut log), 5.0); // density applied
    let mut s = base_filter();
    s.slope_hit = true;
    s.slope = 5.0;
    assert_eq!(region_filter_weight(&s, false, &mut log), 0.0);
}

#[test]
fn t_fade_envelope() {
    let seam_max = |end: f32, arg2: f32| end.max(arg2);
    // ramp-up
    assert_eq!(fade_envelope(0.0, 1.0, 0.5, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_max), 5.0);
    // hold
    assert_eq!(fade_envelope(0.0, 1.0, 2.5, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_max), 10.0);
    // ramp-down: arg2 = 0 - |10-3| * (1/1) = -7; seam max(3, -7) = 3.
    // (The old constant-seam form returned the seam value itself and
    // would fail this.)
    assert_eq!(fade_envelope(0.0, 1.0, 3.5, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_max), 3.0);
    // ramp-down: the seam receives arg2 computed in canon order.
    let seam_arg2 = |_end: f32, arg2: f32| arg2;
    assert_eq!(fade_envelope(0.0, 1.0, 3.5, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_arg2), -7.0);
    assert_eq!(fade_envelope(20.0, 1.0, 3.5, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_arg2), 13.0);
    // end
    assert_eq!(fade_envelope(0.0, 1.0, 9.0, false, 2.0, 1.0, 1.0, 10.0, 3.0, 0.0, &seam_max), 3.0);
    // looping decay: rate = |10-3|/1 = 7; 5 - 0.5*1*7 = 1.5
    assert_eq!(fade_envelope(5.0, 1.0, 5.0, true, 2.0, 1.0, 1.0, 10.0, 3.0, 0.5, &seam_max), 1.5);
    // looping decay clamps at 0
    assert_eq!(fade_envelope(1.0, 1.0, 5.0, true, 2.0, 1.0, 1.0, 10.0, 3.0, 1.0, &seam_max), 0.0);
}

#[test]
fn t_detector() {
    let mut s = DetectorSeams {
        has_actor: false,
        field08: false,
        field08_bit0_clear: false,
        flag: false,
        is_player: false,
        actor_sub_present: false,
        actor_sub_a: false,
        actor_sub_b: false,
        field04_present: false,
        field04_a: false,
        field04_b: false,
        global_check: false,
        actor_is_actor: false,
        actor_ready_query: false,
        player_ready: false,
        field08_unk00: 0,
        field04_flags: 0,
    };
    assert!(!detector_test(&s));
    s.has_actor = true;
    s.flag = true;
    assert!(detector_test(&s)); // first branch
    s.field08 = true;
    s.field08_bit0_clear = false;
    s.is_player = false;
    assert!(!detector_test(&s)); // falls through, nothing else set
    s.global_check = true;
    assert!(detector_test(&s));
}

#[test]
fn t_door_access() {
    let mut needs = true;
    let mut log = vec![];
    let s = DoorAccessSeams { has_actor_data: false, direct: false, locked: false, has_key: false, has_inventory: false, key_found: false, teleport_check: 0, global_key_found: false };
    assert!(!door_access(&s, &mut needs, &mut log));
    assert!(!needs);
    let s = DoorAccessSeams { has_actor_data: true, direct: true, locked: false, has_key: false, has_inventory: false, key_found: false, teleport_check: 0, global_key_found: false };
    assert!(door_access(&s, &mut needs, &mut log));
    // locked, own key found
    let s = DoorAccessSeams { has_actor_data: true, direct: false, locked: true, has_key: true, has_inventory: true, key_found: true, teleport_check: 0, global_key_found: false };
    assert!(door_access(&s, &mut needs, &mut log));
    assert!(!needs);
    // locked, only global key -> needs_key set
    let s = DoorAccessSeams { has_actor_data: true, direct: false, locked: true, has_key: false, has_inventory: true, key_found: false, teleport_check: 1, global_key_found: true };
    assert!(door_access(&s, &mut needs, &mut log));
    assert!(needs);
    // teleport_check == 5 blocks the global fallback
    let s = DoorAccessSeams { has_actor_data: true, direct: false, locked: true, has_key: false, has_inventory: true, key_found: false, teleport_check: 5, global_key_found: true };
    assert!(!door_access(&s, &mut needs, &mut log));
    // not locked, not direct -> can unlock
    let s = DoorAccessSeams { has_actor_data: true, direct: false, locked: false, has_key: false, has_inventory: false, key_found: false, teleport_check: 0, global_key_found: false };
    assert!(door_access(&s, &mut needs, &mut log));
}

#[test]
fn t_copy_terminal() {
    let mut log = vec![];
    copy_terminal(None, &mut log);
    assert!(log.is_empty());
    copy_terminal(Some((123, 0xdead, vec![7, 8])), &mut log);
    assert_eq!(log[0], "set_password(123)");
    assert_eq!(log[2], "call_004a9b30");
    // iterator advance precedes each copy creation
    let adv = log.iter().position(|l| l == "iter_advance(7)").unwrap();
    let alloc = log.iter().position(|l| l == "alloc_menu_item").unwrap();
    assert!(adv < alloc);
    assert_eq!(log.last().unwrap(), "call_004b3960(src)");
}

#[test]
fn t_construct_teleport() {
    let mut log = vec![];
    let out = construct_teleport(55, Some(66), None, [1, 2, 3], &mut log);
    assert_eq!(out.source_cell, 55);
    assert_eq!(out.dest_cell, 66);
    assert_eq!(out.teleport, None);
    assert_eq!(out.key_form, 1);
    let out = construct_teleport(55, None, Some([9, 8, 7]), [0, 0, 0], &mut log);
    assert_eq!(out.dest_cell, 0);
    assert_eq!(out.teleport, Some([9, 8, 7]));
}

#[test]
fn t_terminal_differs() {
    assert!(terminal_differs(None));
    assert!(!terminal_differs(Some((false, false, vec![[false; 7]], false))));
    assert!(terminal_differs(Some((true, false, vec![], false))));
    assert!(terminal_differs(Some((false, true, vec![], false))));
    assert!(terminal_differs(Some((false, false, vec![[false, false, false, false, true, false, false]], false))));
    assert!(terminal_differs(Some((false, false, vec![], true))));
}

#[test]
fn t_save_point_list() {
    let mut log = vec![];
    let out = save_point_list(9, &[1, 2], false, false, &mut log);
    assert!(out.is_empty());
    assert_eq!(log, ["save_tag(0x494c5052,9)"]);
    let mut log = vec![];
    let out = save_point_list(9, &[1, 2], true, false, &mut log);
    assert_eq!(out, [1, 2]);
    assert!(log.contains(&"save_tag_data(0x444c5052,buffer,4)".to_string()));
}

#[test]
fn t_load_region_points() {
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut out = vec![];
    let mut log = vec![];
    assert!(!load_region_points(true, 0x444c5052, 12, &[], false, &mut bounds, &mut out, &mut log));
    assert!(log.contains(&"warn_bad_point_data(filename)".to_string()));
    let pts = [[1.0f32, 5.0], [3.0, 2.0]];
    assert!(load_region_points(true, 0x444c5052, 16, &pts, false, &mut bounds, &mut out, &mut log));
    assert_eq!(out, pts.to_vec());
    assert_eq!(bounds, [1.0, 2.0, 3.0, 5.0]);
    assert!(!load_region_points(true, 0x11111111, 16, &pts, false, &mut bounds, &mut out, &mut log));
}

#[test]
fn t_region_contains() {
    let leaf = |c: bool| RegionNode { contains_target: c, children: vec![], land_cast: None };
    let root = RegionNode { contains_target: false, children: vec![leaf(false), leaf(true)], land_cast: None };
    assert!(!region_contains(&root, false, true, false));
    assert!(region_contains(&root, true, false, false) == false); // no recurse/landOnly: children not walked
    assert!(region_contains(&root, true, true, false));
    let root2 = RegionNode { contains_target: true, children: vec![], land_cast: None };
    assert!(region_contains(&root2, true, false, false));
}

#[test]
fn t_destroy_debris_list() {
    let mut nodes: Vec<Option<(u32, u32)>> = vec![Some((1, 2)), Some((3, 4))];
    let mut log = vec![];
    destroy_debris_list(&mut nodes, &mut log);
    assert_eq!(nodes, vec![None]);
    assert!(log.contains(&"heap_free(text1)".to_string()));
    assert!(log.contains(&"heap_free(text3)".to_string()));
}

#[test]
fn t_scatter_debris() {
    let mut log = vec![];
    scatter_debris(false, &[Some((7, 50, false))], 10, 1.0, &[[1.0, 0.0, 0.0]], &mut log);
    assert!(log.is_empty());
    // chance 50 of total 10 -> 5 spawns
    let dirs = [[1.0f32, 0.0, 0.0]; 5];
    scatter_debris(true, &[Some((7, 50, false))], 10, 2.0, &dirs, &mut log);
    assert_eq!(log.iter().filter(|l| l.starts_with("spawn(")).count(), 5);
    // chance 0 -> at least 1 while under total
    let mut log = vec![];
    scatter_debris(true, &[Some((7, 0, true))], 10, 1.0, &[[0.0, 1.0, 0.0]], &mut log);
    assert_eq!(log.iter().filter(|l| l.starts_with("create_object(")).count(), 1);
}

#[test]
fn t_saves_m8() {
    let mut ptrs = [1, 2, 3, 4];
    let mut log = vec![];
    save_record_a5040(true, &mut ptrs, [10, 20, 30, 40], Some(9), &mut log);
    assert_eq!(ptrs, [1, 2, 3, 4]); // restored
    assert_eq!(log.iter().filter(|l| *l == "data_swap").count(), 2);
    let mut link = 5u32;
    let mut log = vec![];
    assert!(save_record_ac3a0(false, ["", "x.nif", ""], &mut link, 77, true, &mut log));
    assert_eq!(link, 5);
    assert_eq!(log.iter().filter(|l| l.starts_with("texture_save")).count(), 1);
    let mut log = vec![];
    forward_parent_updates(3, 0, false, 1, 2, 9, &mut log);
    assert_eq!(log, ["register(parent,1,2,9,1,0,0)"]);
    let mut log = vec![];
    forward_parent_updates(0, 4, true, 1, 2, 9, &mut log);
    assert_eq!(log, ["register(text50,1,2,3,1,0,0)", "holder_notify(1,2)"]);
    let mut data = (0u32, 0u32);
    let mut log = vec![];
    save_record_b0730(false, &mut data, 6, Some(8), &mut log);
    assert_eq!(data.0, 0xffff_ffff);
    assert_eq!(data.1 & 0x20, 0);
    let mut data = (1u32, 2u32);
    let mut log = vec![];
    save_record_b0730(false, &mut data, 6, None, &mut log);
    assert!(log.contains(&"sub5c_save(0x4e4f4349)".to_string()));
    let mut value14 = -5i32;
    let mut log = vec![];
    let buf = save_record_ba720(false, &[-1, 3, 0, 7], &mut value14, &mut log);
    assert_eq!(buf, [0, 3, 0, 7]);
    assert_eq!(value14, 0x80);
}
