use fo3_gamebryo_core::reatk_b1_e0000d::m04::*;

#[test]
fn e94e0_forwards_to_present_items() {
    let mut log = Vec::new();
    forward_pair(true, false, 77, &mut log);
    assert_eq!(log, vec!["item_call:77:0"]);
    let mut log2 = Vec::new();
    forward_pair(true, true, 5, &mut log2);
    assert_eq!(log2, vec!["item_call:5:0", "item_call:5:0"]);
}

#[test]
fn e9750_detach_reattach_order() {
    let mut s = CopyRefState {
        extras: [true, false, true, false, false, false, false, true],
        unk3c: 9,
        result_id: 42,
        flagged_present: true,
        flagged_pred: true,
    };
    let mut log = Vec::new();
    let r = copy_ref_with_extras(&mut s, &mut log);
    assert_eq!(r, 42);
    assert_eq!(log, vec![
        "detach:0", "detach:2", "detach:7", "v228:0",
        "attach:0", "attach:2", "attach:7", "v228:9",
        "result_v1cc:0:1", "clear400", "helper_call", "result_v0c8:1",
    ]);
}

#[test]
fn e9750_no_flagged() {
    let mut s = CopyRefState { result_id: 1, ..Default::default() };
    let mut log = Vec::new();
    copy_ref_with_extras(&mut s, &mut log);
    assert_eq!(log, vec!["v228:0", "v228:0", "result_v1cc:0:1", "clear400"]);
}

fn seq_mgr() -> SeqState {
    SeqState {
        version: 0x14,
        global_time: 50.0,
        num_seq_raw: 1,
        entries: vec![SeqEntry { group_index: 0, name: "walk".into() }],
        manager: Some(SeqMgr { sequences: vec![Seq { name: "walk".into(), state: 0, offset: 2.0 }] }),
        node_present: true,
        node_pred: false,
        ..Default::default()
    }
}

#[test]
fn ea1a0_activates_and_marks_loaded() {
    let mut s = seq_mgr();
    let mut log = Vec::new();
    load_sequences(&mut s, -1.0, &mut log);
    // time replaced by global 50.0; num=1; manager active set
    assert!(log.contains(&"mgr_active:true".to_string()));
    assert!(log.contains(&"activate:walk".to_string()));
    assert!(log.contains(&"seq_time:walk:50".to_string()));
    assert!(log.contains(&"node_update_full:50".to_string()));
}

#[test]
fn ea1a0_num_over_65000_reset() {
    let mut s = seq_mgr();
    s.num_seq_raw = 65001;
    let mut log = Vec::new();
    load_sequences(&mut s, 1.0, &mut log);
    assert!(!log.iter().any(|x| x.starts_with("activate")));
}

#[test]
fn ea1a0_not_found_skips() {
    let mut s = seq_mgr();
    s.entries = vec![SeqEntry { group_index: 0, name: "run".into() }];
    let mut log = Vec::new();
    load_sequences(&mut s, 1.0, &mut log);
    assert!(log.contains(&"skip_seq".to_string()));
    assert!(!log.contains(&"node_update_full:1".to_string()));
}

#[test]
fn ea1a0_group_name_version_window() {
    let mut s = seq_mgr();
    s.version = 0x16;
    s.group_names = vec!["idle".into()];
    s.entries = vec![SeqEntry { group_index: 0, name: String::new() }];
    s.manager = Some(SeqMgr { sequences: vec![Seq { name: "idle".into(), state: 1, offset: 0.0 }] });
    let mut log = Vec::new();
    load_sequences(&mut s, 3.0, &mut log);
    assert!(log.contains(&"seq_time:idle:3".to_string()));
    // state != 0 -> no activate
    assert!(!log.contains(&"activate:idle".to_string()));
}

#[test]
fn ea1a0_node_stepping() {
    let mut s = seq_mgr();
    s.node_pred = true;
    s.manager = Some(SeqMgr { sequences: vec![Seq { name: "walk".into(), state: 1, offset: 10.0 }] });
    s.entries = vec![SeqEntry { group_index: 0, name: "walk".into() }];
    let mut log = Vec::new();
    load_sequences(&mut s, 10.0, &mut log);
    // total=20, start=10-20=-10 -> 0; step = 20/20 = 1.0; t=0..9
    let ups: Vec<&String> = log.iter().filter(|x| x.starts_with("node_update:")).collect();
    assert_eq!(ups.len(), 10);
}
