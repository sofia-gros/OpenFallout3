use fo3_gamebryo_core::reatk_b1_e0000c::m09::*;

// 0x004f50a0
#[test]
fn f50a0_load_apply_sequence() {
    let mut inp = LoadInput {
        buf: BufFlags { flags28: 0, flags2c: (1 << 21) | (1 << 28) | (1 << 22) | (1 << 26) | 0x8000020 },
        flags08: 1 << 24, state: Some(StateInfo { u14: 1 }), state_const: 0.25,
        is_actor: false, extra_value: 0.0, checker: true,
        process: Some(true), owner: true, extra_bit8: true,
    };
    let mut log = Vec::new();
    load_apply(&mut inp, &mut log);
    assert_eq!(log, vec![
        "apply_buf", "state_f0c:0.25", "set54050:0", "extra_apply", "call3de0:0",
        "call_eaeb0", "extra_e170", "call2ef0:0", "extra_clear:8", "call_dc70:true:1",
        "call_eef20:0", "owner_call",
    ]);
    // actor variant: mask changes and most branches skip
    inp.is_actor = true;
    inp.buf.flags2c = 0xa4061840;
    let mut log2 = Vec::new();
    load_apply(&mut inp, &mut log2);
    assert_eq!(log2, vec!["apply_buf", "state_f0c:0.25", "extra_apply", "call3de0:0", "extra_e170", "owner_call"]);
}

// 0x004fe690
#[test]
fn fe690_resolve_all() {
    let mut st = ResolveState2 {
        flag3: false, sound_id: 0x11, spell_id: 0x22,
        spell_items: vec![
            EffectItemInfo { flag2: true, av: 0x36, flag4: true, magnitude: 30 },
            EffectItemInfo { flag2: true, av: 0x10, flag4: false, magnitude: 40 },
        ],
        slots: [0x33, 0, 0x44], unk188: 0, unk18c: 0,
        resolved_sound: 0, resolved_spell: 0, resolved_slots: [0; 3],
    };
    let mut log = Vec::new();
    resolve_refs(&mut st, &|id| id + 1, &|id| (id * 10) as i32, &mut log);
    assert_eq!(st.resolved_sound, 180);
    assert_eq!(st.resolved_spell, 350);
    assert_eq!(st.unk188, 30);
    assert_eq!(st.unk18c, 40);
    assert_eq!(st.resolved_slots, [520, 0, 690]);
    assert_eq!(log, vec!["set54240:1"]);
}

#[test]
fn fe690_missing_reports_errors() {
    let mut st = ResolveState2 {
        flag3: false, sound_id: 0x11, spell_id: 0, spell_items: vec![],
        slots: [0; 3], unk188: 0, unk18c: 0,
        resolved_sound: 0, resolved_spell: 0, resolved_slots: [0; 3],
    };
    let mut log = Vec::new();
    resolve_refs(&mut st, &|id| id, &|_| 0, &mut log);
    assert_eq!(log, vec!["err:sound:17", "set54240:1"]);
    st.flag3 = true;
    let mut log2 = Vec::new();
    resolve_refs(&mut st, &|id| id, &|_| 0, &mut log2);
    assert!(log2.is_empty());
}

// 0x004ec800
#[test]
fn ec800_geometry_containment() {
    let mut obj = BoundObj { exact_skip: false, geometry: Some(GeomInfo {
        lock_ok: true, contains: vec![true, true] }), children: None };
    let mut found = false;
    let mut log = Vec::new();
    assert!(check_bounds(&mut obj, &mut found, true, &mut log));
    assert!(found);
    assert_eq!(log, vec!["lock", "unlock"]);
    // requireAll=false: geometry path returns false after unlock
    let mut found2 = false;
    let mut log2 = Vec::new();
    assert!(!check_bounds(&mut obj, &mut found2, false, &mut log2));
    assert!(found2);
    // failing point with requireAll
    obj.geometry = Some(GeomInfo { lock_ok: true, contains: vec![true, false] });
    let mut found3 = false;
    let mut log3 = Vec::new();
    assert!(!check_bounds(&mut obj, &mut found3, true, &mut log3));
    assert_eq!(log3, vec!["lock", "unlock"]);
    // lock failure: no unlock
    obj.geometry = Some(GeomInfo { lock_ok: false, contains: vec![] });
    let mut found4 = false;
    let mut log4 = Vec::new();
    assert!(!check_bounds(&mut obj, &mut found4, true, &mut log4));
    assert_eq!(log4, vec!["lock"]);
}

#[test]
fn ec800_skip_and_children() {
    let mut obj = BoundObj { exact_skip: true, geometry: None, children: None };
    let mut found = false;
    let mut log = Vec::new();
    assert!(!check_bounds(&mut obj, &mut found, true, &mut log));
    let child = BoundObj { exact_skip: false, geometry: Some(GeomInfo { lock_ok: true, contains: vec![true] }), children: None };
    let mut parent = BoundObj { exact_skip: false, geometry: None, children: Some(vec![child]) };
    let mut found2 = false;
    let mut log2 = Vec::new();
    assert!(check_bounds(&mut parent, &mut found2, true, &mut log2));
}

// 0x004f5430
#[test]
fn f5430_deleted_or_disabled() {
    let mut inp = AnimInput { deleted: true, disabled: false, base_type: 0x2a,
        node3d: None, anim: None, global_mode: 0, is_global_ref: false, vats_scale: 1.0, delta: 0.5 };
    let mut log = Vec::new();
    update_animation(&inp, &mut log);
    assert!(log.is_empty());
}

#[test]
fn f5430_sequence_processing() {
    let mgr = ManagerInfo { active: true, sequences: vec![
        Some(SeqInfo { state: 1, name: "a".into(), check: true }),
        Some(SeqInfo { state: 1, name: "b".into(), check: false }),
        None,
        Some(SeqInfo { state: 0, name: "c".into(), check: true }),
    ]};
    let mut inp = AnimInput { deleted: false, disabled: false, base_type: 0x10,
        node3d: Some(Node3dInfo { manager: Some(mgr) }), anim: None,
        global_mode: 0, is_global_ref: false, vats_scale: 1.0, delta: 0.5 };
    let mut log = Vec::new();
    update_animation(&inp, &mut log);
    assert_eq!(log, vec!["refresh:a", "blend:a:0", "name_call:a", "call4e430:a"]);
    // one sequence stayed active (b): manager not deactivated
    inp.node3d.as_mut().unwrap().manager.as_mut().unwrap().sequences[1].as_mut().unwrap().check = true;
    let mut log2 = Vec::new();
    update_animation(&inp, &mut log2);
    assert_eq!(log2.last().unwrap(), "set_active:false");
}

#[test]
fn f5430_actor_animation() {
    let mut inp = AnimInput { deleted: false, disabled: false, base_type: 0x2a,
        node3d: None, anim: Some(AnimNodeInfo { has_parent: true }),
        global_mode: 4, is_global_ref: true, vats_scale: 2.0, delta: 0.5 };
    let mut log = Vec::new();
    update_animation(&inp, &mut log);
    assert_eq!(log, vec!["anim_call:1:-1"]);
    inp.global_mode = 0;
    let mut log2 = Vec::new();
    update_animation(&inp, &mut log2);
    assert_eq!(log2, vec!["anim_call:0.5:-1"]);
}

// 0x004e0160 render test
#[test]
fn e0160_not_loaded() {
    let inp = RenderInput { loaded: false, all: false, meshes: None, refs: vec![],
        player_pos: (0.0, 0.0, 0.0), options_a: None };
    let mut log = Vec::new();
    assert!(render_test(&inp, &|_, _| true, &mut log));
    assert!(log.is_empty());
}

#[test]
fn e0160_navmesh_triangles() {
    let inp = RenderInput { loaded: true, all: true,
        meshes: Some(vec![MeshInfo { centers: vec![(0.0, 0.0, 0.0), (0.0, 0.0, 200.0)] }]),
        refs: vec![], player_pos: (0.0, 0.0, 0.0), options_a: None };
    let mut log = Vec::new();
    // test seam: z (after +118) must exceed a=0x4b0=1200 -> both fail
    let ok = render_test(&inp, &|p, a| p.2 > a as f32, &mut log);
    assert!(!ok);
    assert_eq!(log, vec!["Testing 2 NavMesh triangles.", "restore_transform", "root_update:0",
        "!!!RenderTestCell failed!!! (see file in RTF folder for more info)"]);
}

#[test]
fn e0160_ref_positions() {
    let inp = RenderInput { loaded: true, all: true, meshes: None,
        refs: vec![Some(RenderRef { pos: (0.0, 0.0, 2000.0), bound_center: None })],
        player_pos: (0.0, 0.0, 0.0), options_a: Some(10) };
    let mut log = Vec::new();
    let ok = render_test(&inp, &|p, a| p.2 > a as f32, &mut log);
    assert!(ok);
    assert_eq!(log[0], "Testing 1 reference positions.");
}

#[test]
fn e0160_single_position() {
    let inp = RenderInput { loaded: true, all: false, meshes: None, refs: vec![],
        player_pos: (0.0, 0.0, 5.0), options_a: Some(10) };
    let mut log = Vec::new();
    assert!(!render_test(&inp, &|p, a| p.2 > a as f32, &mut log));
}

// 0x004f2ef0
#[test]
fn f2ef0_flag_true_path() {
    let mut inp = InvInput { global_bit1: false, has_comp: true, inv_check: true,
        is100: true, pair: (false, false), items: vec![ItemState { is160: false, token: 1 }] };
    let mut log = Vec::new();
    refresh_inventory(&inp, false, &mut log);
    assert_eq!(log, vec!["inv85660", "call6f7c30", "inv7f350", "inv85790", "extra_reset",
        "item_c5f0:1", "item_setc4:1", "item_setc8:1", "item_1cc:1"]);
}

#[test]
fn f2ef0_flag_false_path() {
    let mut inp = InvInput { global_bit1: true, has_comp: true, inv_check: true,
        is100: false, pair: (true, false), items: vec![] };
    let mut log = Vec::new();
    refresh_inventory(&inp, false, &mut log);
    assert_eq!(log, vec!["extra_reset", "inv7f350", "inv854d0", "inv85790"]);
    // arg used when gate fails; here global_bit1 true -> flag = arg = true
    let mut log2 = Vec::new();
    refresh_inventory(&inp, true, &mut log2);
    assert_eq!(log2, vec!["inv85660", "inv7f350", "inv85790"]);
    inp.has_comp = false;
    let mut log3 = Vec::new();
    refresh_inventory(&inp, true, &mut log3);
    assert!(log3.is_empty());
}

// 0x004eef20
#[test]
fn eef20_target_paths() {
    let mut inp = TargetInput { tls_owner: false, tls_target: false, inner_target: true, list_item: Some(5) };
    let mut log = Vec::new();
    dispatch_item(&inp, None, &mut log);
    assert_eq!(log, vec!["item_call:5"]);
    let mut inp2 = TargetInput { tls_owner: false, tls_target: false, inner_target: false, list_item: None };
    let mut log2 = Vec::new();
    dispatch_item(&inp2, Some(7), &mut log2);
    assert_eq!(log2, vec!["list_add:7"]);
    let mut inp3 = TargetInput { tls_owner: true, tls_target: false, inner_target: false, list_item: None };
    // tls target present overrides inner
    inp3.tls_target = true;
    let mut log3 = Vec::new();
    dispatch_item(&inp3, Some(7), &mut log3);
    assert_eq!(log3, vec!["item_call:7"]);
}

// 0x004e7810
#[test]
fn e7810_link_line() {
    let mut log = Vec::new();
    attach_link_line(Some(Some(Some(3))), &mut log);
    assert_eq!(log, vec!["find:LinkLine", "attach:3"]);
    let mut log2 = Vec::new();
    attach_link_line(Some(Some(None)), &mut log2);
    assert!(log2.is_empty());
    let mut log3 = Vec::new();
    attach_link_line(None, &mut log3);
    assert!(log3.is_empty());
}

// 0x004e0d10
#[test]
fn e0d10_flag400_path() {
    let mut inp = AttachCellInput { cell_flag400: true, global_byte: false,
        old_cell: false, list_has_item: false, ref_bit14: false, ref_check: false };
    let mut st = AttachState { parent_set: false };
    let mut log = Vec::new();
    attach_to_cell(&inp, &mut st, true, &mut log);
    assert_eq!(log, vec!["lock", "list_insert", "unlock", "extra_call", "call0c8:1"]);
}

#[test]
fn e0d10_move_path() {
    let mut inp = AttachCellInput { cell_flag400: false, global_byte: true,
        old_cell: true, list_has_item: true, ref_bit14: false, ref_check: false };
    let mut st = AttachState { parent_set: false };
    let mut log = Vec::new();
    attach_to_cell(&inp, &mut st, true, &mut log);
    assert_eq!(log, vec!["old_detach", "lock", "list_insert", "set_parent", "unlock", "call_edd10:0"]);
    assert!(st.parent_set);
    let mut log2 = Vec::new();
    attach_to_cell(&inp, &mut st, false, &mut log2);
    assert!(log2.is_empty());
}

// 0x004f37d0
#[test]
fn f37d0_tree_update() {
    let mut n = Node37 {
        is_kind: true,
        children: vec![Some(Child37 { name: "LinkFoo".into(), name_is_global_empty: false,
            node: Node37 { is_kind: false, children: vec![], form: None, field30: 0 } })],
        form: Some(Form37 { length: 3, flags5a: 0, extra: Some(Extra37 { has_x: true }) }),
        field30: 0x10,
    };
    let mut log = Vec::new();
    let r = update_sound_tree(&mut n, "Link", 250, &mut log);
    assert!(r);
    assert_eq!(log, vec!["child_call:0", "x_clear", "apply_extra:2.5", "attach_extra"]);
    assert_eq!(n.field30, 2);
}

#[test]
fn f37d0_no_kind_still_recurses() {
    let mut n = Node37 { is_kind: false, children: vec![], form: None, field30: 0x10 };
    let mut log = Vec::new();
    assert!(!update_sound_tree(&mut n, "Link", 0, &mut log));
    assert_eq!(n.field30, 0x10);
}
