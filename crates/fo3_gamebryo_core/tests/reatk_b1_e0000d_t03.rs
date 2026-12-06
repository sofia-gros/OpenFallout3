use fo3_gamebryo_core::reatk_b1_e0000d::m03::*;

fn base_ref() -> AddRef {
    AddRef { present: true, has_1c: true, ..Default::default() }
}

#[test]
fn e52d0_null_or_no_base_returns() {
    let mut s = AddRefState::default();
    let mut log = Vec::new();
    add_ref_to_cell(&mut s, &AddRef::default(), 0, &mut log);
    assert!(log.is_empty());
    let r = AddRef { present: true, has_1c: false, ..Default::default() };
    add_ref_to_cell(&mut s, &r, 0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn e52d0_flag400_fast_path() {
    let mut s = AddRefState { flags: 0x400, c0_present: true, global_5a6: false, ..Default::default() };
    let mut r = base_ref();
    r.pred_ad0 = true;
    let mut log = Vec::new();
    add_ref_to_cell(&mut s, &r, 3, &mut log);
    assert_eq!(s.unk_a8, 1);
    assert_eq!(log, vec!["lock", "list_add", "unlock", "extra_set_cell", "c0_call", "vfc8:true"]);
}

#[test]
fn e52d0_slow_path_full() {
    let mut s = AddRefState { flags: 0, unk26: 6, unk_c4: 1, global_5a6: false, cell_check: true, ..Default::default() };
    let mut r = base_ref();
    r.parent_present = true;
    r.pred_be0 = true;
    r.pred_78c0 = true;
    r.vf1d0 = true;
    r.is_actor = true;
    r.global_76c8e0 = true;
    let mut log = Vec::new();
    add_ref_to_cell(&mut s, &r, 5, &mut log);
    assert_eq!(log, vec![
        "parent_remove", "lock", "list_add", "ref_vf228", "unlock", "mgr_c0260",
        "da6c0", "ref_vf1c4", "e3dc0:5", "tbl_ec70", "ref_edd10:false",
    ]);
}

#[test]
fn e52d0_flag_lists_added_when_parent_not_flag1() {
    let mut s = AddRefState { global_5a6: true, ..Default::default() };
    let mut r = base_ref();
    r.flag28 = true;
    r.flag29 = true;
    r.list588_contains = false;
    r.list590_contains = true;
    let mut log = Vec::new();
    add_ref_to_cell(&mut s, &r, 0, &mut log);
    assert!(log.contains(&"list588_add".to_string()));
    assert!(!log.contains(&"list590_add".to_string()));
}

#[test]
fn e5650_requires_world_and_flag400() {
    let mut s = DistState::default();
    let mut log = Vec::new();
    distribute_refs(&mut s, &mut log);
    assert!(log.is_empty());
    let mut s2 = DistState { world_present: true, flags: 0x400, refs: vec![
        Some(DistRef { id: 1, cell_x: 3, cell_y: -2, found: true }),
        None,
        Some(DistRef { id: 2, cell_x: 0, cell_y: 0, found: false }),
    ]};
    distribute_refs(&mut s2, &mut log);
    assert_eq!(log, vec!["lock", "add_to_cell:1", "error_msg:0:0", "unlock"]);
}

#[test]
fn e5880_flag1_returns_none() {
    let mut s = CopyCellState { cell_flags: 1, ..Default::default() };
    let mut log = Vec::new();
    assert!(!copy_cell(&mut s, &mut log));
    assert!(log.is_empty());
}

#[test]
fn e5880_full_copy() {
    let mut s = CopyCellState {
        cell_flags: 0,
        flags: 0,
        land_present: true,
        new_land_present: true,
        nav_present: true,
        meshes: vec![
            MeshSrc { present: true, flag5: false, copy_present: true, id: 11 },
            MeshSrc { present: true, flag5: true, copy_present: true, id: 12 },
        ],
        refs: vec![
            CopyRef { id: 21, flag14: false, pred_b8f0: false },
            CopyRef { id: 22, flag14: true, pred_b8f0: false },
            CopyRef { id: 23, flag14: false, pred_b8f0: true },
        ],
        copies: vec![true, false],
        cell_flag10: true,
    };
    let mut log = Vec::new();
    assert!(copy_cell(&mut s, &mut log));
    assert!(log.contains(&"set_land".to_string()));
    assert!(log.contains(&"mesh_add:11".to_string()));
    assert!(!log.contains(&"mesh_add:12".to_string()));
    // list: ref23 excluded (pred true, no flags), ref22 flag14 excluded -> only ref21; copies[0]=true
    assert!(log.contains(&"ref_add:21".to_string()));
    assert!(!log.contains(&"ref_add:23".to_string()));
    assert_eq!(log.last().map(|x| x.as_str()), Some("clear_list"));
}
