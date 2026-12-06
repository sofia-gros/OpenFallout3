use crate::wv_b15_m31::*;

#[test]
fn waypoint() {
    let mut ev = vec![];
    assert!(!waypoint_step_search(3, 1.0, &|| false, &|_, _| panic!("step"), &|_| panic!("build"), &mut ev));
    assert_eq!(ev, vec![("guard_set", 0x2d), ("guard_restore", 0)]);
    // success at i=2
    let mut ev = vec![];
    let ok = waypoint_step_search(4, 2.5, &|| true, &|i, f| {
        assert_eq!(f, 2.5);
        i >= 1
    }, &|i| i == 2, &mut ev);
    assert!(ok);
    assert!(ev.contains(&("apply_sub", 2)));
    assert!(!ev.iter().any(|e| e.0 == "delete_first"));
    // exhaustion: only first allocation deleted
    let mut ev = vec![];
    let ok = waypoint_step_search(3, 1.0, &|| true, &|_, _| false, &|_| panic!("build"), &mut ev);
    assert!(ok);
    assert!(ev.contains(&("delete_first", 0)));
    assert!(ev.contains(&("assign_saved", 2)));
}

#[test]
fn manager() {
    let mut ev = vec![];
    let state = construct_obstacle_manager(&mut ev);
    assert_eq!(state.interval, 0.5);
    assert!(!state.paused && !state.modifier_active);
    assert_eq!(state.task_count, 0);
    assert_eq!(ev.iter().filter(|e| e.0 == "construct_map").count(), 5);
    assert_eq!(ev.iter().filter(|e| e.0 == "construct_queue").count(), 2);
}

#[test]
fn closest_goal() {
    let mut ev = vec![];
    let out = find_closest_goal([0.0; 3], 5.0, false, 2, &|_| true, &|i| {
        if i == 0 { Some((1, 0)) } else { Some((2, 0)) }
    }, &|_, _, _| ([0.0; 3], [1.0, 0.0, 0.0]), &|i, _| {
        if i == 0 { [10.0, 0.0, 0.0] } else { [2.0, 0.0, 0.0] }
    }, &|_, _, _, _| None, &mut ev);
    // no intersect hit: intersection = centre; distances 100 vs 4 -> mesh 1
    assert_eq!(out, Some(([2.0, 0.0, 0.0], 1, 2)));
    // intersect hit pulls: hit (0,0,0), centre (10,0,0) -> 0 + 10*0.1 = 1
    let mut ev = vec![];
    let out = find_closest_goal([0.0; 3], 5.0, false, 1, &|_| true, &|_| Some((1, 0)), &|_, _, _| ([0.0; 3], [1.0, 0.0, 0.0]), &|_, _| [10.0, 0.0, 0.0], &|_, _, _, _| Some([0.0; 3]), &mut ev);
    assert_eq!(out.unwrap().0, [1.0, 0.0, 0.0]);
    // no query hits -> None
    let mut ev = vec![];
    assert_eq!(find_closest_goal([0.0; 3], 5.0, false, 1, &|_| true, &|_| None, &|_, _, _| ([0.0; 3], [0.0; 3]), &|_, _| [0.0; 3], &|_, _, _, _| None, &mut ev), None);
}

#[test]
fn close_build() {
    // prepare fails -> avoid
    let mut ev = vec![];
    let r = close_point_build(10.0, &|| false, &|| None, &|| true, &|| true, &|| None, &|| true, &|| None, &|| None, &|| panic!("smooth"), &|| false, &|| 0, &|| [0.0; 3], &mut ev);
    assert!(r);
    // full path: flee gives end (3,0,0); pair second (1,0,0): j=(2,0,0) len 2 < 10 -> end = (1,0,0)+(20,0,0) = (21,0,0)
    let mut ev = vec![];
    let r = close_point_build(10.0, &|| true, &|| Some((1, 2)), &|| true, &|| true, &|| None, &|| panic!("avoid"), &|| Some((9, 3, [3.0, 0.0, 0.0])), &|| Some(([0.0; 3], [1.0, 0.0, 0.0])), &|| true, &|| true, &|| 3, &|| [7.0; 3], &mut ev);
    assert!(r);
    assert!(ev.contains(&"set_tangent"));
    // flee fails -> false
    let mut ev = vec![];
    let r = close_point_build(10.0, &|| true, &|| Some((1, 2)), &|| true, &|| true, &|| None, &|| panic!("avoid"), &|| None, &|| None, &|| panic!("smooth"), &|| false, &|| 0, &|| [0.0; 3], &mut ev);
    assert!(!r);
    // smooth fails -> flag event
    let mut ev = vec![];
    let r = close_point_build(10.0, &|| true, &|| Some((1, 2)), &|| false, &|| true, &|| Some((3, 4)), &|| panic!("avoid"), &|| Some((9, 3, [3.0, 0.0, 0.0])), &|| None, &|| false, &|| false, &|| 0, &|| [0.0; 3], &mut ev);
    assert!(!r);
    assert!(ev.contains(&"set_solution_flag"));
}
