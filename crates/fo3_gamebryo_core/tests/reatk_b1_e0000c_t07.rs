use fo3_gamebryo_core::reatk_b1_e0000c::m07::*;

// 0x004e2fc0 destructor
#[test]
fn e2fc0_full_teardown() {
    let mut st = TeardownState { flag14: false, has_48: true, has_60: true, item: true,
        gs_byte: false, flags24: 0, has_c0: true, is_g1: true, is_g2: false };
    let mut log = Vec::new();
    teardown(&mut st, &mut log);
    assert_eq!(log, vec!["d51c0", "deac0", "destroy48", "call60", "free60", "item_call",
        "item_destroy", "c0_call", "e0b30", "g1_clear", "list_clear", "free44"]);
    assert!(!st.has_48 && !st.has_60);
}

#[test]
fn e2fc0_flag14_skips_block() {
    let mut st = TeardownState { flag14: true, has_48: true, has_60: true, item: true,
        gs_byte: false, flags24: 1, has_c0: true, is_g1: false, is_g2: true };
    let mut log = Vec::new();
    teardown(&mut st, &mut log);
    assert_eq!(log, vec!["d51c0", "e0b30", "g2_clear", "list_clear", "free44"]); // flags24 bit0 set: c0 gate closed
    assert!(st.has_48);
}

// 0x004f0890 remap copy
fn remap_input() -> RemapInput {
    RemapInput {
        map_present: true,
        copy: Some(100),
        parent_src: Some(1), flag510: true,
        link_src: Some(2), target_src: Some(3),
        pair_old: [Some(4), None],
        quad_src: [Some(5), None, Some(6), None],
        weighted: vec![(7, 0.5)],
        cb10: true,
        linked: vec![(8, (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))],
        last_src: Some(9),
        teleport: None,
    }
}

fn mapper(t: i32) -> Option<i32> { Some(t + 1000) }

#[test]
fn f0890_full_remap() {
    let inp = remap_input();
    let mut log = Vec::new();
    remap_copy(&inp, &mapper, &|t| RawMap::Cast(t + 1000), &mapper, &mut log);
    assert_eq!(log, vec![
        "set_parent:1001", "copy_flag:1", "parent_notify",
        "set_link:1002",
        "set_target:1003", "target_notify",
        "set_pair:0:1004",
        "set_quad:1005:0", "set_quad:1006:2",
        "w_add:1007", "w_weight:1007:0.5", "w_notify:1007", "set_cb30:true",
        "l_add:1008",
        "set_last:1009",
    ]);
}

#[test]
fn f0890_no_map_or_copy() {
    let mut inp = remap_input();
    inp.map_present = false;
    let mut log = Vec::new();
    remap_copy(&inp, &mapper, &|_| RawMap::NotFound, &mapper, &mut log);
    assert!(log.is_empty());
    let mut inp2 = remap_input();
    inp2.copy = None;
    let mut log2 = Vec::new();
    remap_copy(&inp2, &mapper, &|_| RawMap::NotFound, &mapper, &mut log2);
    assert!(log2.is_empty());
}

#[test]
fn f0890_pair_fallback_to_old() {
    let mut inp = remap_input();
    inp.parent_src = None; inp.link_src = None; inp.target_src = None;
    inp.quad_src = [None; 4]; inp.weighted = vec![]; inp.linked = vec![]; inp.last_src = None;
    let mut log = Vec::new();
    remap_copy(&inp, &mapper, &|_| RawMap::NotFound, &mapper, &mut log);
    assert_eq!(log, vec!["set_pair:0:4"]);
}

#[test]
fn f0890_teleport_remap() {
    let mut inp = remap_input();
    inp.parent_src = None; inp.link_src = None; inp.target_src = None;
    inp.pair_old = [None; 2]; inp.quad_src = [None; 4];
    inp.weighted = vec![]; inp.linked = vec![]; inp.last_src = None;
    inp.teleport = Some(TeleportIn { dest_form: Some(20), rotation: (0.0, 0.0, 1.0),
        offset_pos: (10.0, 0.0, 0.0), src_pos: (1.0, 0.0, 0.0), dest_pos: (0.0, 5.0, 0.0) });
    let mut log = Vec::new();
    remap_copy(&inp, &mapper, &|t| RawMap::Cast(t + 1000), &mapper, &mut log);
    // position = (offset - src) + dest = (9,0,0)+(0,5,0) = (9,5,0)
    assert_eq!(log, vec!["tele_dest:1020", "tele_pos:9:5:0", "tele_rot:0:0:1"]);
}

// 0x004ed7a0
#[test]
fn ed7a0_reset_node() {
    let mut log = Vec::new();
    reset_node(Some(NodeInfo { child: true, handle: 77 }), &mut log);
    assert_eq!(log, vec!["set_flags:1:0", "set_param:20:0", "child_set:0", "release:77", "refresh"]);
    let mut log2 = Vec::new();
    reset_node(None, &mut log2);
    assert!(log2.is_empty());
}

// 0x004e1bc0
#[test]
fn e1bc0_collect_in_radius() {
    let refs = vec![
        Some(CellRef { flags: 0, base_type: 0x1c, base_is_global: false, check: true, pos: (1.0, 0.0, 0.0), token: 11 }),
        Some(CellRef { flags: 0x800, base_type: 0x1c, base_is_global: false, check: true, pos: (0.0, 0.0, 0.0), token: 12 }),
        Some(CellRef { flags: 0, base_type: 0x1c, base_is_global: false, check: true, pos: (10.0, 0.0, 0.0), token: 13 }),
        None,
        Some(CellRef { flags: 0, base_type: 0x10, base_is_global: false, check: true, pos: (0.0, 0.0, 0.0), token: 14 }),
    ];
    let mut out: Vec<i32> = Vec::new();
    let mut log = Vec::new();
    let n = collect_doors(&refs, (0.0, 0.0, 0.0), 2.0, Some(&mut out), &mut log);
    assert_eq!(n, 1);
    assert_eq!(out, vec![11]);
    assert_eq!(log, vec!["lock", "unlock"]);
    let mut log2 = Vec::new();
    assert_eq!(collect_doors(&refs, (0.0, 0.0, 0.0), 2.0, None, &mut log2), 0);
    assert!(log2.is_empty());
}
