use crate::wv_b15_m16::*;
use std::cell::Cell;

#[test]
fn flush() {
    let mut ev = vec![];
    assert!(!flush_groups(&[1], true, &|_| None, &|e| e, &mut ev));
    assert!(ev.is_empty());
    let mut ev = vec![];
    let ok = flush_groups(
        &[10, 20],
        false,
        &|k| if k == 10 { Some(vec![vec![1, 2], vec![3]]) } else { None },
        &|e| e + 100,
        &mut ev,
    );
    assert!(ok);
    assert_eq!(
        ev,
        vec![
            ("process_entry", 101),
            ("process_entry", 102),
            ("process_entry", 103),
            ("erase_key", 10),
            ("store_group", 10),
            ("release_group", 10),
            ("clear_list", 0),
        ]
    );
}

#[test]
fn values() {
    let mut ev = vec![];
    assert!(!build_values(false, 0, None, 0.0, 1.0, &|| vec![], &mut ev));
    let mut ev = vec![];
    let ok = build_values(true, 2, None, 0.25, 1.0, &|| vec![1, -2, 0x7f, 0], &mut ev);
    assert!(ok);
    assert_eq!(
        ev,
        vec![
            ("create_holder", 0),
            ("init_holder", 0),
            ("apply_entry", 0),
            ("apply_entry", 1),
            ("set_positive", 1),
            ("set_negative", 2),
            ("finish_holder", 0),
            ("release_holder", 0),
        ]
    );
}

#[test]
fn random_pt() {
    // no nav: two draws
    let draws = Cell::new(0);
    let mut ev = vec![];
    let out = random_point(
        [10.0, 20.0, 30.0],
        4.0,
        &|_| false,
        &|| None,
        &|_, _, _| panic!("no project"),
        &|_, _| panic!("no adjust"),
        &|_, _| panic!("no locate"),
        &|_, _| panic!("no centroid"),
        &|| {
            draws.set(draws.get() + 1);
            0
        },
        &mut ev,
    );
    // fx = -4 + 8*0 = -4; half = sqrt(16-16) = 0; fy = 0
    assert_eq!(out, Some([6.0, 20.0, 30.0]));
    assert_eq!(draws.get(), 2);
    assert_eq!(ev, vec!["locator_create", "locator_destroy"]);

    // nav path: project + adjust succeed
    let mut ev = vec![];
    let out = random_point(
        [0.0; 3],
        4.0,
        &|_| true,
        &|| Some(7),
        &|_, _, _| Some([1.0, 2.0, 3.0]),
        &|_, _| Some([4.0, 5.0, 6.0]),
        &|_, _| panic!("no locate"),
        &|_, _| panic!("no centroid"),
        &|| panic!("no rng"),
        &mut ev,
    );
    assert_eq!(out, Some([4.0, 5.0, 6.0]));
    assert_eq!(ev, vec!["locator_create", "release_nav", "locator_destroy"]);

    // nav path: project fails, locate yields a triangle
    let mut ev = vec![];
    let out = random_point(
        [0.0; 3],
        4.0,
        &|_| true,
        &|| Some(7),
        &|_, _, _| None,
        &|_, _| panic!("no adjust"),
        &|_, _| Some(12),
        &|_, t| [t as f32; 3],
        &|| panic!("no rng"),
        &mut ev,
    );
    assert_eq!(out, Some([12.0, 12.0, 12.0]));

    // nav path: locate fails -> None
    let mut ev = vec![];
    let out = random_point(
        [0.0; 3],
        4.0,
        &|_| true,
        &|| Some(7),
        &|_, _, _| None,
        &|_, _| None,
        &|_, _| None,
        &|_, _| [0.0; 3],
        &|| panic!("no rng"),
        &mut ev,
    );
    assert_eq!(out, None);

    // nav acquired but check fails -> random path, nav still released
    let mut ev = vec![];
    let out = random_point(
        [0.0; 3],
        0.0,
        &|_| false,
        &|| Some(7),
        &|_, _, _| panic!("no project"),
        &|_, _| panic!("no adjust"),
        &|_, _| panic!("no locate"),
        &|_, _| panic!("no centroid"),
        &|| 0,
        &mut ev,
    );
    assert_eq!(out, Some([0.0; 3]));
    assert_eq!(ev, vec!["locator_create", "release_nav", "locator_destroy"]);
}

#[test]
fn workers() {
    let mut ev = vec![];
    process_workers(
        2,
        &|i| i as u64,
        &|w| (w + 100, [10.0, 0.0, 0.0]),
        &|item| if item == 100 { Some((500, [0.0; 3])) } else { None },
        &mut ev,
    );
    // bound center x = 10 * 6.999 = 69.99 -> squared >> 25 -> process
    assert_eq!(
        ev,
        vec![("process_target", 500), ("list_add", 500), ("release_target", 500)]
    );
    // close target: no process, still listed
    let mut ev = vec![];
    process_workers(1, &|_| 0, &|_| (1, [0.0; 3]), &|_| Some((9, [1.0, 0.0, 0.0])), &mut ev);
    assert_eq!(ev, vec![("list_add", 9), ("release_target", 9)]);
}
