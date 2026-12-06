use crate::sel_a::*;
use crate::sel_b::*;

fn item(field_3c: i32, cell: i32) -> Item { Item { field_3c, cell_value: cell, ..Default::default() } }

#[test] fn cell_fallback_refresh() {
    let inp = item(7, 42);
    let p = Process { mode: 2, item: None, item_value: 0 };
    let mut calls = 0;
    let r = select_cell(Some(&p), Some(&inp), &mut |_| calls += 1);
    assert_eq!(r, 42); assert_eq!(calls, 1);
}
#[test] fn cell_mode1_and_link() {
    let p = Process { mode: 1, item: Some(item(0, 9)), item_value: 0 };
    let mut n = |_: &Item| {};
    assert_eq!(select_cell(Some(&p), None, &mut n), 9);
    let mut inp = item(0, 5);
    inp.link = Some(Link { owner_is_self: true, target: None });
    let p45 = Process { mode: 4, item: None, item_value: 0 };
    assert_eq!(select_cell(Some(&p45), Some(&inp), &mut n), 5);
    inp.link = Some(Link { owner_is_self: true, target: Some(Box::new(item(0, 77))) });
    assert_eq!(select_cell(Some(&p45), Some(&inp), &mut n), 77);
}
#[test] fn value_fallback_no_refresh_when_nonzero() {
    let mut inp = item(33, 0); inp.first_value = 33;
    let mut calls = 0;
    assert_eq!(select_value(None, Some(&inp), &mut |_| calls += 1), 33);
    assert_eq!(calls, 0);
    let p = Process { mode: 0, item: Some(item(64, 0)), item_value: 0 };
    let mut n = |_: &Item| {};
    assert_eq!(select_value(Some(&p), None, &mut n), 64);
}
#[test] fn position_grid_and_ref_priority() {
    let sel = LocationSel { mode: 1, cell: Some(CellInfo { reference: None, flags: 0, grid_x: 2, grid_y: 3 }), item: None };
    assert_eq!(select_position(Some(&sel), None), Point { x: 8192.0, y: 12288.0, z: 0.0 });
    let sel2 = LocationSel { mode: 1, cell: Some(CellInfo { reference: Some(Point{x:1.0,y:2.0,z:3.0}), flags: 0, grid_x: 2, grid_y: 3 }), item: None };
    assert_eq!(select_position(Some(&sel2), None), Point { x: 1.0, y: 2.0, z: 3.0 });
    let sel3 = LocationSel { mode: 1, cell: Some(CellInfo { reference: None, flags: 1, grid_x: 2, grid_y: 3 }), item: None };
    assert_eq!(select_position(Some(&sel3), None), Point::default());
}
#[test] fn position_mode45_package_mismatch() {
    let sel = LocationSel { mode: 4, cell: None, item: None };
    let obj = ObjView { linked: None, center: Point::default(), default_position: Point{x:9.0,y:9.0,z:9.0},
        position: Point{x:1.0,y:1.0,z:1.0}, process_package_is_self: false, process_target: Some(Point{x:5.0,y:5.0,z:5.0}) };
    assert_eq!(select_position(Some(&sel), Some(&obj)), Point::default());
    let obj2 = ObjView { process_package_is_self: true, ..obj };
    assert_eq!(select_position(Some(&sel), Some(&obj2)), Point{x:5.0,y:5.0,z:5.0});
}
#[test] fn hour_cases() {
    assert!(test_hour(22, 4, 1.0));
    assert!(test_hour(22, 4, 23.0));
    assert!(!test_hour(10, 2, 12.0));
    assert!(test_hour(10, 2, 10.0));
    assert!(!test_hour(10, 2, 9.0));
}
fn near_pkg() -> NearPkg { NearPkg { loc_type: Some(0), loc_check: None, loc_radius: 0, target: None, package_type: 0, setting_radius: 300 } }
#[test] fn near_basic_gates() {
    let actor = RefView { world: 1, ..Default::default() };
    let obj = RefView { world: 1, near_result: true, ..Default::default() };
    assert!(!package_near(&near_pkg(), None, &actor, false, -1.0, false));
    let mut p = near_pkg(); p.loc_type = None;
    assert!(package_near(&p, Some(&obj), &actor, false, -1.0, false));
    let obj2 = RefView { world: 2, near_result: true, ..Default::default() };
    assert!(!package_near(&near_pkg(), Some(&obj2), &actor, false, -1.0, false));
    assert!(package_near(&near_pkg(), Some(&obj), &actor, false, -1.0, false));
}
#[test] fn near_actor_state9_radius() {
    let actor = RefView { world: 1, ..Default::default() };
    let mut target = RefView { kind: RefKind::Actor, state: 9, ..Default::default() };
    target.special_base = false;
    let obj = RefView { world: 1, near_result: true, ..Default::default() };
    let mut p = near_pkg(); p.target = Some(target);
    assert!(package_near(&p, Some(&obj), &actor, false, -1.0, false));
}
#[test] fn pick_empty_and_match() {
    let cal = CalSeams { day: 5, month: 3, hour: 12.0, overlap_day_of: false };
    let mut ev = Vec::new();
    assert_eq!(pick_package(&[], true, Some(11), &cal, 99, false, &mut ev), Some(11));
    let pack = PackView { id: 7, valid_for_actor: true, flag_a: false, flag_b: false, in_extra_list: false,
        schedule: Some(Schedule { start_month: -1, start_month_int: 0, start_date: 0, start_day_of_week: -1, start_time: -1, duration: 0 }),
        conditions_ok: true, pack_type: 0, procedure_type: 0 };
    let mut ev2 = Vec::new();
    assert_eq!(pick_package(&[pack], true, Some(11), &cal, 99, false, &mut ev2), Some(7));
    assert!(ev2.iter().any(|e| e == "extra-remove:11"));
    assert!(ev2.iter().any(|e| e == "extra-add:7"));
}
