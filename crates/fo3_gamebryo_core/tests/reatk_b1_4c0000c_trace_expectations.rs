// Trace expectations written from the canon bodies BEFORE the
// implementation: every expected value below is derived by hand from
// the decompiled computation trace, not from the draft code.
use fo3_gamebryo_core::reatk_b1_4c0000c::c01::*;
use fo3_gamebryo_core::reatk_b1_4c0000c::c03::*;
use fo3_gamebryo_core::reatk_b1_4c0000c::c04::*;
use fo3_gamebryo_core::reatk_b1_4c0000c::c05::*;
use fo3_gamebryo_core::reatk_b1_4c0000c::c07::*;
use fo3_gamebryo_core::reatk_b1_4c0000c::c08::*;

#[test]
fn categorize_ref_traces() {
    // 0x004c0260: type 0x28 passes the gate -> all + weapons-insert;
    // type 0x1b -> containers only; 0x2a -> actors; special form token
    // -> special; 0x51 with extra -> special-insert; 0x1c with flag ->
    // doors-insert. Gate failure skips only the first block.
    let mut col = RefCollection::default();
    categorize_ref(&mut col, 0x28, true, false, false, false);
    assert_eq!(col.events, vec!["memctx:44", "all", "insert:weapons"]);
    col.events.clear();
    categorize_ref(&mut col, 0x1b, false, false, false, false);
    assert_eq!(col.events, vec!["memctx:44", "containers"]);
    col.events.clear();
    categorize_ref(&mut col, 0x51, false, false, true, false);
    assert_eq!(col.events, vec!["memctx:44", "insert:special"]);
    col.events.clear();
    categorize_ref(&mut col, 0x1c, false, false, false, true);
    assert_eq!(col.events, vec!["memctx:44", "insert:doors"]);
}

#[test]
fn prune_list_traces() {
    // 0x004c16f0: entries = first n=count*3 node ids; nodes not in the
    // entry set are released (v24 + delete) in list order; kept nodes
    // are prepended, so the kept order reverses.
    let (head, count, ev) = prune_list(vec![10, 20, 30, 40], 1, &[20, 40, 99]);
    assert_eq!(head, vec![40, 20]);
    assert_eq!(count, 2);
    assert_eq!(ev, vec!["guard:6", "release:10", "delete:10", "release:30", "delete:30"]);
}

#[test]
fn describe_name_traces() {
    // 0x004c1dc0: second present -> two-name format; else flag picks
    // the second string token and the float is passed.
    let (f, a, v) = describe_name(Some("A"), Some("B"), false, 1.5, &["n1", "flagged", "plain", "two", "one"]);
    assert_eq!((f.as_str(), a, v), ("two", vec!["A".to_string(), "B".to_string()], None));
    let (f, a, v) = describe_name(None, None, true, 2.5, &["n1", "flagged", "plain", "two", "one"]);
    assert_eq!((f.as_str(), a, v), ("one", vec!["flagged".to_string(), "n1".to_string()], Some(2.5)));
}

#[test]
fn find_or_create_modifier_traces() {
    // 0x004c27e0: null modifier -> None and no scan; existing previous
    // match -> None; no match -> create with the global strength
    // constant seam and append.
    let items = vec![None, Some(7), Some(9)];
    let mut ev0 = Vec::new();
    assert_eq!(find_or_create_modifier_logged(None, &items, 3.0, 1.25, &mut ev0), None);
    assert_eq!(find_or_create_modifier_logged(Some(7), &items, 3.0, 1.25, &mut ev0), None);
    let mut ev = Vec::new();
    let r = find_or_create_modifier_logged(Some(5), &items, 3.0, 1.25, &mut ev);
    assert_eq!(r, Some(5));
    assert_eq!(ev, vec!["create:5:1.25:3", "append"]);
}

#[test]
fn climate_init_traces() {
    // 0x004c3240: fixed order of assignments, time bytes
    // [36,42,108,114,0,255], chance 100, lookup id 0x15e; a null cast
    // result deletes the entry and logs instead of inserting.
    let (ev, chance) = climate_init(true);
    assert_eq!(chance, Some(100));
    assert_eq!(ev[6], "insert");
    let (ev2, chance2) = climate_init(false);
    assert_eq!(chance2, None);
    assert_eq!(ev2[6], "delete");
    assert_eq!(ev2[7], "log");
}

#[test]
fn sky_snapshot_traces() {
    // 0x004c3920: 21x2 grid copied in i,j order, then the 13 named
    // pairs in body order.
    let grid = [[(1, 2); 2]; 21];
    let singles = [(3, 4); 13];
    let (g, s, ev) = sky_snapshot(&grid, &singles);
    assert_eq!(g[20][1], (1, 2));
    assert_eq!(s[12], (3, 4));
    assert_eq!(ev.len(), 42 + 26);
    assert_eq!(ev[0], "a:0:0");
    assert_eq!(ev[42], "a:0");
}

#[test]
fn cell_point_in_bounds_traces() {
    // 0x004ca090: no bounds -> true; point = pos + (cx<<12 + seam,
    // seam + (cy<<12)); strict comparisons on all four sides.
    let b = Bounds { right: 5000.0, top: 5000.0, left: 0.0, bottom: 0.0 };
    assert!(cell_point_in_bounds(None, 1, 1, 100.0, (10.0, 10.0)));
    assert!(cell_point_in_bounds(Some(&b), 1, 1, 100.0, (10.0, 10.0)));
    assert!(!cell_point_in_bounds(Some(&b), 1, 1, 100.0, (1000.0, 10.0)));
}

#[test]
fn vertex_color_traces() {
    // 0x004cb000: no data/points -> default; direct colours win;
    // child shape colours next; fill seam last; else default.
    let d = ColorData { has_points: true, colors: vec![Some(vec![[9.0, 0.0, 0.0, 1.0]])], nodes: vec![None] };
    assert_eq!(vertex_color(None, 0, 0, [1.0, 1.0, 1.0, 1.0], |_| None), [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(vertex_color(Some(&d), 0, 0, [1.0, 1.0, 1.0, 1.0], |_| None), [9.0, 0.0, 0.0, 1.0]);
}

#[test]
fn quad_locate_traces() {
    // 0x004cb4f0: outside the cell or no meshes -> false. Centred
    // position: grid (0,0), cell index 0, even quad sum -> no flip,
    // verts [1]=qy*17+qx, [2]=(qy+1)*17+qx+1; fQuadX>fQuadY picks
    // aiVerts[0]=qy*17+qx+1, upper=false. Exact vertex position takes
    // the integer shortcut.
    let mut d = QuadData::default();
    assert!(!quad_locate(&mut d, [100.0, 100.0, 0.0], false, false, true, (0, 0), (0.0, 0.0), |_, _| [0.0; 3]));
    let mut d2 = QuadData::default();
    assert!(quad_locate(&mut d2, [100.0, 50.0, 0.0], false, true, true, (0, 0), (0.0, 0.0), |_, v| [v as f32, 0.0, 0.0]));
    assert!(!d2.flip);
    assert_eq!(d2.verts, [1, 0, 18]);
    assert!(!d2.upper);
}

#[test]
fn select_form_traces() {
    // 0x004d5710: slot wins; else parent when state bit0 clear; else
    // the global default token; alternate swaps only when the flag
    // bit3 is set and an alternate exists.
    assert_eq!(select_form(Some(5), 0, false, Some(6), 9, None), 5);
    assert_eq!(select_form(None, 0, false, Some(6), 9, None), 6);
    assert_eq!(select_form(None, 1, false, Some(6), 9, None), 9);
    assert_eq!(select_form(Some(5), 0, true, None, 9, Some(7)), 7);
}

#[test]
fn count_type_refs_traces() {
    // 0x004d6190: lock, count only type 0x1e non-null items, unlock.
    let (n, ev) = count_type_refs(&[Some(0x1e), None, Some(0x20), Some(0x1e)]);
    assert_eq!(n, 2);
    assert_eq!(ev, vec!["lock", "unlock"]);
}

#[test]
fn neighbours_traces() {
    // 0x004d1770: offsets in body order; a data-bearing cell is taken
    // directly; an empty cell is initialised only when both flags
    // allow; otherwise the slot is None.
    let cells: [Option<Neighbour>; 8] = std::array::from_fn(|i| Some(Neighbour { has_data: i % 2 == 0, id: i as i32 }));
    let (out, init) = collect_neighbours(&cells, true);
    assert_eq!(out[0], Some(0));
    assert_eq!(out[1], Some(1));
    assert!(init[1]);
    assert_eq!(out[2], Some(2));
    let (out2, _) = collect_neighbours(&cells, false);
    assert_eq!(out2[1], None);
    assert_eq!(neighbour_offsets(), [(-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)]);
}

#[test]
fn is_contained_traces() {
    // 0x004d9fe0: child-cell kinds recurse; worldspace kind 0x41 uses
    // the interior flag first; cell kind 0x39 compares interior, then
    // persistent, then the two sort keys, then the id field; other
    // kinds defer to the base seam.
    let a = CellCmp { interior: false, persistent: false, key_a: 1, key_b: 2, id: 3 };
    let b = CellCmp { interior: false, persistent: false, key_a: 1, key_b: 2, id: 4 };
    assert!(cell_contains(0x39, &a, Some(&b), false, false, false, false, |_| false));
    assert!(!cell_contains(0x39, &b, Some(&a), false, false, false, false, |_| false));
    assert!(cell_contains(0x41, &CellCmp { interior: true, ..a }, None, false, false, false, false, |_| false));
}

#[test]
fn group_header_traces() {
    // 0x004da3c0: null out -> nothing; exterior parent type 0 with
    // the world flag token -> group 1 with the world id; type 1
    // matching + non-persistent -> group 4; type 4 -> group 5.
    let mut out = GroupHeader::default();
    write_group_header(&mut out, false, Some(&ParentInfo { kind: 0, flags: 77 }), &CellInfo { world_id: 77, persistent: false, key_a: 5, key_b: 6 }, 999, 77);
    assert_eq!((out.written, out.group_type, out.flags), (true, 1, 77));
    let mut out2 = GroupHeader::default();
    write_group_header(&mut out2, false, Some(&ParentInfo { kind: 1, flags: 77 }), &CellInfo { world_id: 77, persistent: false, key_a: 5, key_b: 6 }, 999, 77);
    assert_eq!((out2.group_type, out2.flags), (4, 5));
    // Interior branch: parent type 2 with flags == key_a -> group 3.
    let mut out3 = GroupHeader::default();
    write_group_header(&mut out3, true, Some(&ParentInfo { kind: 2, flags: 5 }), &CellInfo { world_id: 77, persistent: false, key_a: 5, key_b: 6 }, 999, 77);
    assert_eq!((out3.group_type, out3.flags), (3, 6));
}

#[test]
fn pick_door_ref_traces() {
    // 0x004dade0: guards first; candidates need base type 0x1c, clear
    // flag bits 5/11/23, both base predicates and a clear door flag;
    // the pick index comes from the random seam over the count.
    let items = vec![
        DoorCand { base_type: 0x1c, flags: 0, ok_a: true, ok_b: true, is_door: false },
        DoorCand { base_type: 0x1c, flags: 1 << 5, ok_a: true, ok_b: true, is_door: false },
        DoorCand { base_type: 0x1c, flags: 0, ok_a: true, ok_b: true, is_door: false },
    ];
    assert_eq!(pick_door_ref(true, true, &items, |_, n| n - 1), Some(2));
    assert_eq!(pick_door_ref(false, true, &items, |_, _| 0), None);
}

#[test]
fn save_cell_changes_traces() {
    // 0x004dcf50: the 0x40000000 block runs before the base seam call;
    // the chunk header is written only when the stream seam allows;
    // flag 2 writes the merged byte; flag 4 writes length then bytes.
    let mut s = SaveStream { chunk_allowed: true, ..Default::default() };
    save_cell_changes(&mut s, 0x40000000 | 2 | 4, 0x60, 0x05, Some("AB"), 7);
    assert_eq!(s.events[0], "write-id:7");
    assert_eq!(s.events[1], "base");
    assert_eq!(s.events[2], "chunk-header");
    assert!(s.events.contains(&"write-byte:101".to_string()));
    assert!(s.events.contains(&"write-len:2".to_string()));
}

#[test]
fn load_cell_changes_traces() {
    // 0x004dd5f0: base load first; bit1 merges 0x60 bits from the new
    // byte and takes 0x9f into the second byte; the 0x80000000 block
    // creates the sink only when missing; bit3 sets flag 8 after the
    // id registration.
    let mut st = ChangeState { flag_byte: 0xff, second_byte: 0, has_sink: true, sink_created: false };
    let mut ev = Vec::new();
    load_cell_changes(&mut st, &mut ev, true, false, false, false, 0x00, None, None);
    assert_eq!(st.flag_byte, 0x9f);
    assert_eq!(st.second_byte, 0x00);
    let mut st2 = ChangeState { flag_byte: 0, second_byte: 0, has_sink: false, sink_created: false };
    let mut ev2 = Vec::new();
    load_cell_changes(&mut st2, &mut ev2, false, true, false, true, 0, Some(42), None);
    assert!(st2.sink_created);
    assert_eq!(ev2.last().map(|s| s.as_str()), Some("set-flag:8"));
}
