use crate::wv_b15_m35::*;

#[test]
fn transform_setup() {
    let mut ev = vec![];
    assert!(setup_obstacle_transform(false, None, ([0.0; 3], [1.0; 3]), [0.0, 0.0, 1.0], &|| 0, &mut ev).is_none());
    let identity: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut ev = vec![];
    let out = setup_obstacle_transform(true, Some((identity, [100.0, 200.0, 0.0])), ([-1.0, -2.0, -3.0], [1.0, 2.0, 3.0]), [0.0, 0.0, 1.0], &|| 77, &mut ev).unwrap();
    assert_eq!(out.position, [100.0, 200.0, 0.0]);
    // identity rotation: cols z = (0,0,1): col2 wins ties -> up = col2, forward = col0, right = col1 initially,
    // then up replaced by (0,0,1); right = up x forward = (0,0,1)x(1,0,0) = (0,1,0);
    // orientation col0 = -(right x up) = -((0,1,0)x(0,0,1)) = -(1,0,0)... cross((0,1,0),(0,0,1)) = (1,0,0), negated (-1,0,0)
    assert_eq!(out.orientation[0], [-1.0, 0.0, 0.0]);
    assert_eq!(out.orientation[1], [0.0, 1.0, 0.0]);
    assert_eq!(out.orientation[2], [0.0, 0.0, 1.0]);
    assert!(ev.contains(&"store_time"));
    // world x near a 4096 boundary gets nudged: position x = 4090 -> corners at 4089..4091 within 15 of 4096? |4089 % 4096| = 4089 not < 15; use position 5: world x in 4..6, |x % 4096| < 15 -> +30
    let mut ev = vec![];
    let out = setup_obstacle_transform(true, Some((identity, [5.0, 5000.0, 0.0])), ([-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]), [0.0, 0.0, 1.0], &|| 0, &mut ev).unwrap();
    assert!(out.world_min[0] >= 30.0);
}

#[test]
fn cut() {
    let mut ev = vec![];
    assert!(!cut_obstacle(&[9], vec![], 10, 20, &[], &|| panic!("closure"), &|_| None, &mut ev));
    assert!(ev.contains(&("delete_undo", 0)));
    let mut ev = vec![];
    let ok = cut_obstacle(&[], vec![3, 4], 10, 20, &[true, false], &|| true, &|t| if t == 3 { Some(50) } else { None }, &mut ev);
    assert!(ok);
    assert!(ev.contains(&("save_old_obstacle", 53)));
    assert!(ev.contains(&("mark_in_area", 0)));
    assert!(!ev.contains(&("mark_in_area", 1)));
    // closure fails -> truncate + delete + false
    let mut ev = vec![];
    assert!(!cut_obstacle(&[], vec![3], 10, 20, &[], &|| false, &|_| None, &mut ev));
    assert!(ev.contains(&("truncate_vertices", 10)));
}

#[test]
fn parameter() {
    let mut ev = vec![];
    process_parameter(true, &[1, 2], true, Some(vec![7]), &mut ev);
    assert_eq!(
        ev,
        vec![
            ("get_or_create", 1),
            ("typed_add_21", 1),
            ("get_or_create", 2),
            ("typed_add_21", 2),
            ("clear_array", 0),
            ("register", 0),
            ("bounds_flag", 0),
            ("attach", 0),
            ("get_or_create", 7),
            ("typed_add_11", 7),
            ("array_add", 7),
        ]
    );
    let mut ev = vec![];
    process_parameter(false, &[1], false, None, &mut ev);
    assert_eq!(ev, vec![("register", 0), ("bounds_flag", 0)]);
}
