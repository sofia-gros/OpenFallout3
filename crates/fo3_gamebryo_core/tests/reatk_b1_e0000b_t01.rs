//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m01::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn e0830_order_and_pay() {
    let mut log = Log::new();
    let (ok, pay) = submit_ref(77, 0x1234, &mut log);
    assert!(ok);
    assert_eq!(log, ["vf02c", "register", "submit", "follow"]);
    assert_eq!((pay.unk00, pay.ref_id, pay.unk0c, pay.unk04, pay.unk10), (77, 0x1234, 6, 0, 0));
}

#[test]
fn e1b30_filters() {
    let mk = |f800, f20, t, excl, ok| RefInfo { present: true, flag800: f800, flag20: f20, base_type: Some(t), base_excluded: excl, check_ok: ok };
    let refs = vec![
        mk(false, false, 0x1c, false, true),  // pass
        mk(true, false, 0x1c, false, true),   // flag800
        mk(false, true, 0x1c, false, true),   // flag20
        mk(false, false, 0x1d, false, true),  // type
        mk(false, false, 0x1c, true, true),   // excluded global
        mk(false, false, 0x1c, false, false), // check fails
        RefInfo { present: false, flag800: false, flag20: false, base_type: None, base_excluded: false, check_ok: true },
    ];
    let mut log = Log::new();
    let got = collect_cell_refs(&refs, &mut log);
    assert_eq!(got, [0usize]);
    assert_eq!(log.first().unwrap(), &"lock_enter");
    assert_eq!(log.last().unwrap(), &"unlock");
}

#[test]
fn e1ce0_drain_steps() {
    // step1: pending=0,node none -> break immediately
    let mut log = Log::new();
    let (n, c) = drain_steps(&[DrainStep { pending: 0, node: None }], &mut log);
    assert_eq!((n, c), (0, 0));
    // step1: node with slot ok + flag22 + form with target -> clear; step2: break
    let step = DrainStep { pending: 1, node: Some(DrainNode { slot_ok: true, flag22: true, form_target: Some(true) }) };
    let mut log = Log::new();
    let (n, c) = drain_steps(&[step, DrainStep { pending: 0, node: None }], &mut log);
    assert_eq!((n, c), (1, 1));
    assert_eq!(log, ["advance", "process", "notify_form", "clear_flag22", "unlock"]);
}

#[test]
fn e23c0_attach_paths() {
    // no ref -> nothing
    let mut log = Log::new();
    attach_or_detach(false, None, None, &mut log);
    assert!(log.is_empty());
    // model present, not current, not shared -> attach + notify + release
    let mut log = Log::new();
    attach_or_detach(true, Some(NodeInfo { has_parent: true }), Some(ModelInfo { is_current: false, is_shared: false }), &mut log);
    assert_eq!(log, ["lock_enter", "attach", "notify", "release_slot0", "unlock"]);
    // no model -> detach via parent + notify
    let mut log = Log::new();
    attach_or_detach(true, Some(NodeInfo { has_parent: true }), None, &mut log);
    assert_eq!(log, ["lock_enter", "detach", "notify", "release_slot0", "unlock"]);
    // model is current and shared -> no notify
    let mut log = Log::new();
    attach_or_detach(true, Some(NodeInfo { has_parent: false }), Some(ModelInfo { is_current: true, is_shared: true }), &mut log);
    assert_eq!(log, ["lock_enter", "attach", "release_slot0", "unlock"]);
}

#[test]
fn e24e0_sweep() {
    let entries = [
        SweepEntry { has_node: true, parent_is_model: false, ref_has_cell: true },
        SweepEntry { has_node: true, parent_is_model: true, ref_has_cell: true },
        SweepEntry { has_node: false, parent_is_model: false, ref_has_cell: true },
        SweepEntry { has_node: true, parent_is_model: false, ref_has_cell: false },
    ];
    let mut log = Log::new();
    assert_eq!(sweep_pending(&entries, &mut log), 1);
    assert_eq!(log, ["attach_via_cell", "clear_map"]);
}

#[test]
fn e50d0_transition() {
    // state not 5/6 -> nothing
    let mut log = Log::new();
    let st = cell_transition(4, 1, 1, true, &mut log);
    assert_eq!(st, 4);
    assert!(log.is_empty());
    // state 6, unk24&1, flag set
    let mut log = Log::new();
    let st = cell_transition(6, 1, 1, true, &mut log);
    assert_eq!(st, 3);
    assert_eq!(log[0], "state4");
    assert!(log.contains(&"world_alt570"));
    assert!(log.contains(&"flag_call"));
    assert_eq!(*log.last().unwrap(), "sink4");
    // state 5, unk24&1 == 0, flag clear, id check false
    let mut log = Log::new();
    cell_transition(5, 0, 0, false, &mut log);
    assert!(log.contains(&"world_alt790"));
    assert!(!log.contains(&"flag_call"));
    assert!(!log.contains(&"id_hit_call"));
}
