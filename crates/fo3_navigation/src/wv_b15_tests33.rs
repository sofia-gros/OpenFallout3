use crate::wv_b15_m33::*;

#[test]
fn collect() {
    let values = vec![
        CollectValue { mesh: Some(1), items: vec![10, 11] },
        CollectValue { mesh: None, items: vec![12] },
        CollectValue { mesh: Some(2), items: vec![] },
    ];
    let mut ev = vec![];
    assert!(collection_pass(&values, &mut ev));
    assert_eq!(
        ev,
        vec![
            ("lock", 0),
            ("add_mesh", 1),
            ("release_mesh", 1),
            ("add_mesh", 2),
            ("release_mesh", 2),
            ("apply_context", 0),
            ("store_item", 10),
            ("store_item", 11),
            ("release_mesh", 1),
            ("release_mesh", 2),
            ("destroy_meshes", 0),
            ("unlock", 0),
        ]
    );
}

#[test]
fn release_mgr() {
    let mut slot = Some(7);
    let mut ev = vec![];
    let out = release_to_manager(true, &mut slot, &|_| {}, &|_| true, &mut ev);
    assert_eq!(out, None);
    assert_eq!(ev, vec![("submit", 7), ("release_ref", 7), ("delete_ref", 7)]);
    let mut slot = Some(7);
    let mut ev = vec![];
    release_to_manager(false, &mut slot, &|_| panic!("submit"), &|_| panic!("release"), &mut ev);
    assert_eq!(slot, Some(7));
    let mut slot = None;
    let mut ev = vec![];
    release_to_manager(true, &mut slot, &|_| panic!("submit"), &|_| panic!("release"), &mut ev);
    assert!(ev.is_empty());
}

#[test]
fn attach() {
    let mut ev = vec![];
    apply_attachment(true, &|| 42, &mut ev);
    assert_eq!(ev, vec![("set_property", 0), ("attach", 42), ("update_node", 0), ("update_node_typed", 0)]);
    let mut ev = vec![];
    apply_attachment(false, &|| 42, &mut ev);
    assert_eq!(ev.len(), 3);
}

#[test]
fn follow() {
    let mut ev = vec![];
    let ok = build_follow_request(([0.0; 3], [10.0, 40.0, 0.0]), 1.0, ([0.0; 3], [4.0, 4.0, 0.0]), 1.0, 100.0, &|req| {
        assert_eq!(req.goal_radius, 20.0); // max(10, 40) = 40 -> *0.5
        assert_eq!(req.target_radius, 16.0); // max(4,4)=4 -> floored 32 -> 16
        assert!((req.min_distance - 110.0).abs() < 0.01); // 0.9*100 + 20
        assert_eq!(req.max_distance, 120.0);
        true
    }, &mut ev);
    assert!(ok);
    assert_eq!(ev, vec!["copy_start", "copy_dest"]);
}

#[test]
fn los() {
    // prepare fails
    let mut sol = (0i64, 0usize);
    let mut ev = vec![];
    assert!(!los_path_build(&|| false, &|| None, &|| panic!("search"), &|_| panic!("partial"), &|_, _| [0.0; 3], &|| panic!("build"), &|| None, &mut sol, &mut ev));
    // main search found, build ok
    let mut sol = (0i64, 1usize);
    let mut ev = vec![];
    let r = los_path_build(&|| true, &|| Some((1, 2)), &|| LosSearch { main_found: true, field_a: 0, field_b: 0, field_c: 0, last_node: Some((9, 3)) }, &|_| panic!("partial"), &|_, _| [0.0; 3], &|| true, &|| panic!("holder"), &mut sol, &mut ev);
    assert!(r);
    // partial via field_b sets partial2; build fails -> holder scan appends
    let mut sol = (-1i64, 0usize);
    let mut ev = vec![];
    let r = los_path_build(&|| true, &|| Some((1, 2)), &|| LosSearch { main_found: false, field_a: 0, field_b: 55, field_c: 0, last_node: Some((9, 3)) }, &|f| f == 55, &|_, _| [0.0; 3], &|| false, &|| Some((7, 1)), &mut sol, &mut ev);
    assert!(!r);
    assert!(ev.contains(&"append_start"));
    assert!(ev.contains(&"set_entry"));
    assert_eq!(sol.0, 0);
    // nothing found and no partials -> holder scan still runs (because !found)
    let mut sol = (3i64, 2usize);
    let mut ev = vec![];
    let r = los_path_build(&|| true, &|| Some((1, 2)), &|| LosSearch { main_found: false, field_a: 0, field_b: 0, field_c: 0, last_node: None }, &|_| panic!("partial"), &|_, _| [0.0; 3], &|| panic!("build"), &|| Some((7, 1)), &mut sol, &mut ev);
    assert!(!r);
    assert!(ev.contains(&"set_entry"));
    assert!(!ev.contains(&"append_start"));
}
