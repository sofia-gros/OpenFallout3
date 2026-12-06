use crate::wv_b15_m20::*;

#[test]
fn range_apply() {
    let entries = vec![
        RangeEntry { flags: 0, point: 10, door_ref: None },
        RangeEntry { flags: 2, point: 11, door_ref: None },
        RangeEntry { flags: 4, point: 12, door_ref: Some(77) },
    ];
    let mut nodes = vec![RangeNode { flags: 0, point: [0.0; 3], door_ref: None }];
    let mut ev = vec![];
    let ok = apply_entry_range(&entries, &mut nodes, 0, 2, &|_| [1.0, 2.0, 3.0], &|_| [9.0, 8.0, 7.0], &mut ev);
    assert!(ok);
    assert_eq!(
        ev,
        vec![
            ("copy_point", 10),
            ("set_from_source", 10),
            ("apply", 10),
            ("copy_point", 11),
            ("apply", 11),
            ("copy_point", 12),
            ("set_from_source", 12),
            ("apply", 12),
            ("attach_door", 77),
        ]
    );
    assert_eq!(nodes[0].flags, 3);
    assert_eq!(nodes[0].point, [9.0, 8.0, 7.0]);
    assert_eq!(nodes[0].door_ref, Some(77));
}

#[test]
fn solve() {
    let req = SolveRequest { has_third_block: false, smooth_flag: 1 };
    // short route
    let mut ev = vec![];
    let ok = solve_path(&req, &|third, smooth| {
        assert!(third && smooth);
        (true, vec![5], vec![])
    }, &mut ev);
    assert!(ok);
    assert_eq!(ev[2..], [("add_start", 0), ("add_goal", 0)]);
    // long route
    let mut ev = vec![];
    let ok = solve_path(&req, &|_, _| {
        (
            false,
            vec![10, 11, 12, 13],
            vec![
                Some((100, [0.0; 3], [0.0; 3])),
                None,
                Some((101, [0.0; 3], [0.0; 3])),
            ],
        )
    }, &mut ev);
    assert!(!ok);
    assert_eq!(
        ev[2..],
        [
            ("add_start", 0),
            ("add_node_point", 100),
            ("add_node_dest", 11),
            ("add_plain", 11),
            ("add_node_point", 101),
            ("add_node_dest", 13),
            ("add_goal", 0),
        ]
    );
}

#[test]
fn build() {
    let pair = BuildPair { key_a: Some(1), first_source: true, second_source: true, same_a: true, same_b: false };
    let mut ev = vec![];
    // identical args
    assert!(build_path(Some(5), Some(5), &pair, &|_, _| panic!("no solve"), &|| panic!("no rebuild"), &mut ev));
    assert_eq!(ev, vec!["add_first", "add_second"]);
    // solve fails and pair matches -> false
    let mut ev = vec![];
    assert!(!build_path(Some(5), Some(6), &pair, &|_, _| false, &|| panic!("no rebuild"), &mut ev));
    // solve fails, pair differs -> clear + rebuild
    let pair2 = BuildPair { key_a: Some(1), first_source: true, second_source: true, same_a: false, same_b: false };
    let mut ev = vec![];
    assert!(build_path(Some(5), Some(6), &pair2, &|_, _| false, &|| true, &mut ev));
    assert_eq!(ev, vec!["clear_list"]);
    // solve ok -> true, no events
    let mut ev = vec![];
    assert!(build_path(Some(5), Some(6), &pair, &|_, _| true, &|| panic!("no rebuild"), &mut ev));
    assert!(ev.is_empty());
    // no key_a: same_b decides
    let pair3 = BuildPair { key_a: None, first_source: true, second_source: true, same_a: false, same_b: true };
    let mut ev = vec![];
    assert!(!build_path(None, Some(6), &pair3, &|_, _| panic!("no solve"), &|| panic!("no rebuild"), &mut ev));
}
