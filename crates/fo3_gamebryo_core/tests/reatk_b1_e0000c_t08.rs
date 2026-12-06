use fo3_gamebryo_core::reatk_b1_e0000c::m08::*;

// 0x004ff5a0 save form
#[test]
fn ff5a0_save_sequence_no_swap() {
    let mut pairs = vec![(0x11223344, 0x55667788)];
    let mut log = Vec::new();
    save_form(2, false, &mut pairs, &mut log);
    assert_eq!(log, vec![
        "init", "comp",
        "entry:4d414e44", "entry:4d414e43",
        "model:4c444f4d:54444f4d", "write_int:4d414e4c:2",
        "write:4d414e4f:4", "write:4d414e50:16", "write:304d414e:40",
        "write:4d414e46:6", "write:4d414e49:304", "write:41544144:15",
        "write_pair:4d414e53:8", "finish",
    ]);
    assert_eq!(pairs, vec![(0x11223344, 0x55667788)]);
}

#[test]
fn ff5a0_save_sequence_with_swap() {
    let mut pairs = vec![(0x11223344, 0x55667788)];
    let mut log = Vec::new();
    save_form(0, true, &mut pairs, &mut log);
    // stage swaps run twice around the stage write; pair swapped twice (restored)
    assert_eq!(log.iter().filter(|e| e.starts_with("stage_swap")).count(), 4);
    assert_eq!(pairs, vec![(0x11223344, 0x55667788)]);
    let idx = log.iter().position(|e| e == "write:4d414e49:304").unwrap();
    assert_eq!(log[idx - 2], "stage_swap:0");
    assert_eq!(log[idx - 1], "stage_swap:1");
    assert_eq!(log[idx + 1], "stage_swap:0");
}

// 0x004f26c0
fn f26_input() -> ResolveInput {
    ResolveInput { inner: 0, is_player: false, node: None, base_type: None,
        target: None, action: None }
}

#[test]
fn f26c0_early_exits() {
    let mut inp = f26_input();
    inp.inner = 5;
    assert_eq!(resolve_value(&inp, 999), 5);
    let mut inp2 = f26_input();
    inp2.is_player = true;
    assert_eq!(resolve_value(&inp2, 999), 0);
}

#[test]
fn f26c0_node_chain() {
    let mut inp = f26_input();
    inp.node = Some(NodeChain { next_inner: 7 });
    assert_eq!(resolve_value(&inp, 999), 7);
}

#[test]
fn f26c0_base_type_gates() {
    let mut inp = f26_input();
    inp.base_type = Some(0x27);
    inp.action = Some(9);
    assert_eq!(resolve_value(&inp, 999), 0);
    inp.base_type = Some(0x15);
    assert_eq!(resolve_value(&inp, 999), 0);
    inp.base_type = Some(0x10);
    assert_eq!(resolve_value(&inp, 999), 9);
}

#[test]
fn f26c0_target_field() {
    let mut inp = f26_input();
    inp.base_type = Some(0x10);
    inp.target = Some(TargetField { token: 5, field18: 3 });
    assert_eq!(resolve_value(&inp, 999), 3);
    inp.target = Some(TargetField { token: 999, field18: 3 }); // global target: skipped
    inp.action = Some(4);
    assert_eq!(resolve_value(&inp, 999), 4);
}

// 0x004fac30
fn fac_input() -> FacInput {
    FacInput { vf15c: false, target_kind: TargetKind::Other, target_type: 0, check: false }
}

#[test]
fn fac30_argument_paths() {
    let mut inp = fac_input();
    let mut log = Vec::new();
    set_active(&inp, 1, &mut log);
    assert_eq!(log, vec!["vf1c0", "call_f8e00:1"]);
    let mut inp2 = fac_input();
    inp2.vf15c = true;
    inp2.target_type = 0x1c;
    inp2.check = true;
    let mut log2 = Vec::new();
    set_active(&inp2, 0, &mut log2);
    assert_eq!(log2, vec!["call6430", "call6780", "g_call", "call_f8e00:0"]);
    let mut log3 = Vec::new();
    set_active(&inp2, 1, &mut log3);
    assert_eq!(log3, vec!["call54d0", "g_call", "call_f8e00:1"]);
}

#[test]
fn fac30_target_kind_calls() {
    let mut inp = fac_input();
    inp.target_kind = TargetKind::K1654;
    let mut log = Vec::new();
    set_active(&inp, 0, &mut log);
    assert_eq!(log, vec!["sub21110:0", "vf1c0", "call_f8e00:0"]);
    inp.target_kind = TargetKind::K1658;
    let mut log2 = Vec::new();
    set_active(&inp, 0, &mut log2);
    assert_eq!(log2, vec!["sub2020:0", "vf1c0", "call_f8e00:0"]);
}

// 0x004f01b0 multibound fixup
fn av_node(kind: bool) -> AvNode {
    AvNode { is_kind: kind, angle: 0.0, shape: ShapeKind::None, single_child_center: None,
        translate: (1.0, 2.0, 3.0), scale: 2.0, extents: (1.0, 1.0, 1.0), is_node: false, children: vec![] }
}

#[test]
fn f01b0_not_rotated_aabb() {
    let mut n = av_node(true);
    n.shape = ShapeKind::Aabb;
    let mut log = Vec::new();
    let found = fix_bounds(&mut n, &mut log);
    assert!(found);
    assert_eq!(log, vec!["set_center:1:2:3", "aabb_extents:2:2:2", "update_bound"]);
}

#[test]
fn f01b0_quarter_turn_swaps_extents() {
    let mut n = av_node(true);
    n.shape = ShapeKind::Aabb;
    n.angle = std::f32::consts::FRAC_PI_2;
    n.extents = (1.0, 3.0, 5.0);
    let mut log = Vec::new();
    assert!(fix_bounds(&mut n, &mut log));
    // swapped x/y, scaled by 2: (6,2,10); no OBB created
    assert_eq!(log, vec!["set_center:1:2:3", "aabb_extents:6:2:10", "update_bound"]);
}

#[test]
fn f01b0_rotated_creates_obb() {
    let mut n = av_node(true);
    n.shape = ShapeKind::Aabb;
    n.angle = 0.5;
    n.extents = (1.0, 1.0, 1.0);
    let mut log = Vec::new();
    assert!(fix_bounds(&mut n, &mut log));
    assert_eq!(log, vec!["create_obb", "set_center:1:2:3", "obb_extents:2:2:2", "update_bound"]);
}

#[test]
fn f01b0_child_recursion_early_true() {
    let mut child = av_node(true);
    child.shape = ShapeKind::Obb;
    let mut n = av_node(false);
    n.is_node = true;
    n.children = vec![Some(child), Some(av_node(true))];
    let mut log = Vec::new();
    assert!(fix_bounds(&mut n, &mut log));
    // first child already returns true: second child never processed
    assert_eq!(log.iter().filter(|e| *e == "update_bound").count(), 1);
}
