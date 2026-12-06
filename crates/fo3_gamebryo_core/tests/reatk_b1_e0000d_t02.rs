use fo3_gamebryo_core::reatk_b1_e0000d::m02::*;

#[test]
fn e31d0_existing_root_no_build() {
    let mut s = RootState { cell_root: Some(55), portal_present: true, ..Default::default() };
    let mut log = Vec::new();
    let r = build_cell_root(&mut s, &mut log);
    assert_eq!(r, 55);
    assert!(!log.iter().any(|x| x.starts_with("attach")));
}

#[test]
fn e31d0_build_sequence() {
    let mut s = RootState { cell_root: None, new_root_id: 100, portal_present: false, settings_flag2: false, settings_flag10: true, ..Default::default() };
    let mut log = Vec::new();
    let r = build_cell_root(&mut s, &mut log);
    assert_eq!(r, 100);
    assert_eq!(s.state, 3);
    assert_eq!(s.cell_root, Some(100));
    assert!(log.contains(&"root_flags:10240".to_string())); // 0x2800
    // groupB4 is shift-9 child, groupB8 shift-10 child of the 0x200000 parent
    assert!(log.contains(&"attach_parent:512".to_string()));
    assert!(log.contains(&"attach_parent:1024".to_string()));
    assert_eq!(s.group_b4, 512);
    assert_eq!(s.group_b8, 1024);
    // 4 multibound leaves
    assert_eq!(log.iter().filter(|x| *x == "leaf").count(), 4);
    // shift-7 and shift-8 children each attached twice (canon trace)
    assert_eq!(log.iter().filter(|x| *x == "attach_root:128").count(), 2);
    assert_eq!(log.iter().filter(|x| *x == "attach_root:256").count(), 2);
    // settings block: flag2 false -> set(false) returns old (IsSet: flags&1==0 -> true when bit clear)
    assert!(log.contains(&"settings_apply".to_string()));
    assert!(log.contains(&"settings_set:true".to_string()));
    // portal created
    assert!(log.contains(&"portal_create".to_string()));
    assert_eq!(log.first().map(|x| x.as_str()), Some("tls:26"));
    assert_eq!(log.last().map(|x| x.as_str()), Some("tls_restore"));
}

#[test]
fn e31d0_flag2_skips_settings() {
    let mut s = RootState { new_root_id: 1, portal_present: true, settings_flag2: true, ..Default::default() };
    let mut log = Vec::new();
    build_cell_root(&mut s, &mut log);
    assert!(!log.contains(&"settings_apply".to_string()));
}

fn cell(flags24: u8, refs: Vec<TraceEnt>) -> TraceCell {
    TraceCell { flags24, refs }
}
fn ent(id: i32) -> TraceEnt {
    TraceEnt { id, present: true, ..Default::default() }
}

#[test]
fn e48e0_no_cell_returns_true() {
    let mut ctx = TraceCtx::default();
    let cells: Vec<TraceCell> = vec![];
    let mut log = Vec::new();
    let mut cb = |_: i32| false;
    let r = trace_portals(&mut ctx, &cells, None, [0.0; 3], f32::MAX, [0.0; 3], f32::MAX, true, &mut cb, &mut log);
    assert!(r);
}

#[test]
fn e48e0_callback_stop_returns_false() {
    let mut ctx = TraceCtx::default();
    let cells = vec![cell(0, vec![ent(1)])];
    let mut log = Vec::new();
    let mut cb = |_: i32| true;
    let r = trace_portals(&mut ctx, &cells, Some(0), [0.0; 3], f32::MAX, [0.0; 3], f32::MAX, true, &mut cb, &mut log);
    assert!(!r);
}

#[test]
fn e48e0_destination_selected_followed() {
    let mut ctx = TraceCtx::default();
    let mut e = ent(1);
    e.base_type = 0x1c;
    e.dist_first = 10.0;
    e.link = Some(Link { dest: Some(1), src: None, point: [7.0, 8.0, 9.0] });
    let cells = vec![cell(0, vec![e]), cell(0, vec![])];
    let mut log = Vec::new();
    let mut cb = |_: i32| false;
    let r = trace_portals(&mut ctx, &cells, Some(0), [0.0; 3], 100.0, [0.0; 3], f32::MAX, true, &mut cb, &mut log);
    // selected destination followed at depth 0 -> stopped=true -> returns false
    assert!(!r);
    assert!(log.contains(&"follow:1:90".to_string())); // margin = 100-10 = 90
}

#[test]
fn e48e0_distance_gate_skips() {
    let mut ctx = TraceCtx::default();
    let mut e = ent(1);
    e.ge_first = true;
    let cells = vec![cell(0, vec![e])];
    let mut log = Vec::new();
    let mut called = Vec::new();
    let mut cb = |id: i32| { called.push(id); false };
    let r = trace_portals(&mut ctx, &cells, Some(0), [0.0; 3], 5.0, [0.0; 3], f32::MAX, true, &mut cb, &mut log);
    assert!(r);
    assert!(called.is_empty());
}
