use fo3_gamebryo_core::reatk_b1_e0000c::m03::*;

// 0x004e79b0
#[test]
fn e79b0_check_combinations() {
    let f = CheckForm { vf_f8: true, extra_check: true, sub_check: false };
    assert!(combined_check(Some(&f)));
    let f2 = CheckForm { vf_f8: true, extra_check: false, sub_check: true };
    assert!(combined_check(Some(&f2)));
    let f3 = CheckForm { vf_f8: false, extra_check: true, sub_check: true };
    assert!(!combined_check(Some(&f3)));
    assert!(!combined_check(None));
}

// 0x004eed40
fn obj(rtti_a: bool, b: bool, c: bool, sib: bool) -> ObjInfo {
    ObjInfo { rtti_has_a: rtti_a, check_b: b, check_c: c, sibling: sib, transformed: None }
}

#[test]
fn eed40_rtti_a_applies_a() {
    let n = TreeNode { chain_obj: Some(obj(true, false, false, true)), kids: vec![] };
    let mut log = Vec::new();
    apply_to_tree(&n, &mut log);
    assert_eq!(log, vec!["vb8:0:1", "build_mat", "apply_a:orig"]);
}

#[test]
fn eed40_b_applies_b_and_c_transforms() {
    let n = TreeNode { chain_obj: Some(obj(false, true, false, true)), kids: vec![] };
    let mut log = Vec::new();
    apply_to_tree(&n, &mut log);
    assert_eq!(log, vec!["vb8:0:1", "build_mat", "apply_b:orig"]);
    let mut o = obj(false, false, true, false);
    o.transformed = Some(Box::new(TransformedObj { check_a: false, check_b: true, sibling: true }));
    let n2 = TreeNode { chain_obj: Some(o), kids: vec![] };
    let mut log2 = Vec::new();
    apply_to_tree(&n2, &mut log2);
    assert_eq!(log2, vec!["vb8:0:1", "build_mat", "apply_b:trans"]);
}

#[test]
fn eed40_recurses_kids_in_order() {
    let leaf = TreeNode { chain_obj: None, kids: vec![] };
    let n = TreeNode { chain_obj: None, kids: vec![leaf.clone(), leaf] };
    let mut log = Vec::new();
    apply_to_tree(&n, &mut log);
    assert_eq!(log, vec!["vb8:0:1", "build_mat", "vb8:0:1", "build_mat", "vb8:0:1", "build_mat"]);
}

#[test]
fn eed40_no_sibling_no_apply() {
    let n = TreeNode { chain_obj: Some(obj(true, false, false, false)), kids: vec![] };
    let mut log = Vec::new();
    apply_to_tree(&n, &mut log);
    assert_eq!(log, vec!["vb8:0:1", "build_mat"]);
}

// 0x004f3a60
#[test]
fn f3a60_type8_flag() {
    let f = LookupForm { type_id: 8, flag1: true, av_value: 0.0 };
    assert!(form_flag(Some(&f), None, None, &|_| 2));
    let f2 = LookupForm { flag1: false, ..f };
    assert!(!form_flag(Some(&f2), None, None, &|_| 2));
}

#[test]
fn f3a60_type2a_lookup_ranges() {
    let f = LookupForm { type_id: 0x2a, flag1: false, av_value: 10.0 };
    // no lookup result -> true
    assert!(form_flag(Some(&f), None, None, &|_| 0));
    // range 2 or 4 -> true; other -> false
    assert!(form_flag(Some(&f), None, Some(10.0), &|_| 4));
    assert!(!form_flag(Some(&f), None, Some(10.0), &|_| 3));
}

#[test]
fn f3a60_fallback_form() {
    let f = LookupForm { type_id: 8, flag1: true, av_value: 0.0 };
    assert!(form_flag(None, Some(&f), None, &|_| 0));
    assert!(!form_flag(None, None, None, &|_| 0));
}

// 0x004ef030
#[test]
fn ef030_counts_caps_for_container() {
    let mut log = Vec::new();
    let c = count_caps(Some(0x1b), true, Some(12), false, &mut log);
    assert_eq!(c, 12);
    assert!(log.is_empty());
    let mut log2 = Vec::new();
    let c2 = count_caps(Some(0x2b), true, None, true, &mut log2);
    assert_eq!(c2, 0);
    assert_eq!(log2, vec!["extra_reset"]);
    let mut log3 = Vec::new();
    assert_eq!(count_caps(Some(0x10), true, Some(5), true, &mut log3), 0);
    assert!(log3.is_empty());
    assert_eq!(count_caps(None, true, Some(5), true, &mut log3), 0);
}

// 0x004e0700
fn cell_input() -> SaveInput {
    SaveInput {
        deleted: false, flag2: false, form_id: 0x1234, header_type: 0x12345678,
        nodes: vec![], self_file0: None,
    }
}

#[test]
fn e0700_deleted_returns_false() {
    let mut inp = cell_input();
    inp.deleted = true;
    let mut log = Vec::new();
    assert!(!save_cell(&mut inp, 7, &mut || false, &mut log));
    assert!(log.is_empty());
}

#[test]
fn e0700_file_check_saves() {
    let mut inp = cell_input();
    let mut log = Vec::new();
    assert!(save_cell(&mut inp, 7, &mut || true, &mut log));
    assert_eq!(log, vec!["lock", "leave", "vslot", "write_form", "header:305419896:4660:6:0:0"]);
    // second file check returns true, and self file differs, so no children save
}

#[test]
fn e0700_ref_scan_and_children() {
    let mut inp = cell_input();
    inp.nodes = vec![
        RefListNode { empty: false, item: Some(ListedRef { file: Some(9), flag2: false }) },
        RefListNode { empty: false, item: Some(ListedRef { file: None, flag2: false }) },
    ];
    let mut calls = 0;
    let mut log = Vec::new();
    let ok = save_cell(&mut inp, 7, &mut || { calls += 1; false }, &mut log);
    assert!(ok);
    // children saved because file check false on second call
    assert_eq!(log.last().unwrap(), "save_children");
    assert_eq!(calls, 2);
}

#[test]
fn e0700_no_save_when_no_match() {
    let mut inp = cell_input();
    inp.nodes = vec![
        RefListNode { empty: false, item: Some(ListedRef { file: Some(9), flag2: false }) },
        RefListNode { empty: true, item: None },
    ];
    let mut log = Vec::new();
    assert!(!save_cell(&mut inp, 7, &mut || false, &mut log));
    assert_eq!(log, vec!["lock", "leave"]);
}

// 0x004e76e0
#[test]
fn e76e0_npc_slot_result() {
    let mut log = Vec::new();
    let r = npc_slot_value(Some(0x25), true, &mut |flag| if flag { 42 } else { -1 }, &mut log);
    assert_eq!(r, 42);
    let r2 = npc_slot_value(Some(0x10), true, &mut |_| 42, &mut log);
    assert_eq!(r2, 0);
    let r3 = npc_slot_value(None, true, &mut |_| 42, &mut log);
    assert_eq!(r3, 0);
}

// 0x004ef270
#[test]
fn ef270_kind_with_form_updates() {
    let n = KindNode {
        is_kind: true,
        form: Some(FormInfo { text: None, len38: 3 }),
        count_a8: 1,
        children: vec![],
    };
    let mut log = Vec::new();
    assert!(update_tree(&n, &mut log));
    assert_eq!(log, vec!["detach", "form_clear", "update"]);
}

#[test]
fn ef270_strlen_form_and_recursion() {
    let child = KindNode { is_kind: false, form: None, count_a8: 0, children: vec![] };
    let n = KindNode {
        is_kind: true,
        form: Some(FormInfo { text: Some("abcd".to_string()), len38: 0xffff }),
        count_a8: 0, // count 0: no update, but children still walked
        children: vec![Some(Box::new(ChildNode { as_node: Some(child) })), None],
    };
    let mut log = Vec::new();
    assert!(!update_tree(&n, &mut log));
    assert_eq!(log, vec!["detach"]);
}

// 0x004e4e60
fn e4_input() -> SeqInput {
    SeqInput {
        m24: 0,
        from_ref: None,
        global_obj: Some(Obj2State { m1d: false }),
        cafd_zero: true,
        byte_2bdc: 7,
        glob210: true,
        shader_check: 0,
        shader_m4c: 55,
        holder: Some(DataTokens { m0: 1, m4: 2, m8: 3, mc: 4, m10: 5, m14: 6, m18: 7 }),
        g6: G6Tokens { ma6: 9, m14: 66 },
        x_token: 99,
    }
}

#[test]
fn e4e60_global_obj_full_sequence() {
    let mut st = SeqState::default();
    let mut inp = e4_input();
    let mut log = Vec::new();
    run_sequence(&mut st, &mut inp, &mut log);
    assert_eq!(log, vec![
        "ctx:26", "arg_set:99:1", "reset", "obj_call:7", "seq:1", "seq:1", "seq:1",
        "glob_call:1", "seq8410", "seq8520", "mgr_call", "g6_call",
        "set46:5", "set46:1", "set46:66", "target_set:7:55:1",
        "set43:4", "set43:1", "set43:3", "set43:2", "ctx_restore",
    ]);
    assert_eq!(st.m26, 5);
    assert_eq!(st.md1, 0);
    assert!(inp.global_obj.unwrap().m1d);
}

#[test]
fn e4e60_ref_obj_no_reset_and_shader_check_skips() {
    let mut st = SeqState::default();
    let mut inp = e4_input();
    inp.m24 = 1;
    inp.from_ref = Some(Obj2State { m1d: false });
    inp.shader_check = 1;
    inp.holder = None;
    inp.g6.ma6 = 3;
    let mut log = Vec::new();
    run_sequence(&mut st, &mut inp, &mut log);
    assert!(!log.iter().any(|e| e == "reset"));
    assert!(!log.iter().any(|e| e.starts_with("set46")));
    assert!(log.iter().any(|e| e == "target_set:0:55:1"));
    assert_eq!(log.iter().filter(|e| e.starts_with("set43:0")).count(), 4);
}
