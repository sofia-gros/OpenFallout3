use crate::wv_b15_m38::*;
use std::cell::Cell;

#[test]
fn tick() {
    // no global
    let mut s = TickState { state: 0, time: 1.0, rebuild: false, pending: 0 };
    let mut ev = vec![];
    state_machine_tick(&mut s, false, 0.1, &|| (0, 0), &|| false, &|| false, false, &mut ev);
    assert_eq!(ev, vec!["context_set", "context_restore"]);
    // state 0: pending 0, background == completed, time expired -> advance
    let mut s = TickState { state: 0, time: 0.05, rebuild: true, pending: 0 };
    let mut ev = vec![];
    state_machine_tick(&mut s, true, 0.1, &|| (3, 3), &|| false, &|| false, false, &mut ev);
    assert_eq!(s.state, 1);
    assert!(!s.rebuild);
    assert!(ev.contains(&"group_iterate"));
    // state 0: pending > 0, background 0, time not expired -> no advance
    let mut s = TickState { state: 0, time: 1.0, rebuild: false, pending: 2 };
    let mut ev = vec![];
    state_machine_tick(&mut s, true, 0.1, &|| (0, 0), &|| false, &|| false, false, &mut ev);
    assert_eq!(s.state, 0);
    assert!(ev.contains(&"worker_process"));
    // state 1: done, background > 0, changed + listener -> notify
    let mut s = TickState { state: 1, time: 0.0, rebuild: false, pending: 0 };
    let mut ev = vec![];
    state_machine_tick(&mut s, true, 0.1, &|| (0, 2), &|| true, &|| true, true, &mut ev);
    assert_eq!(s.state, 0);
    assert_eq!(s.time, 0.5);
    assert!(ev.contains(&"notify_listener"));
}

#[test]
fn refresh() {
    let calls = Cell::new(0);
    let mut ev = vec![];
    let (time, state) = forced_refresh(2.5, &|| {
        let n = calls.get();
        calls.set(n + 1);
        n >= 2
    }, &|| true, false, &mut ev);
    assert_eq!((time, state), (2.5, 0));
    assert_eq!(ev.iter().filter(|e| **e == "sleep").count(), 2);
    assert_eq!(ev.iter().filter(|e| **e == "match_portals").count(), 3);
}

#[test]
fn route() {
    let mut ev = vec![];
    assert!(!route_build(&|| None, &|| panic!("goal"), &|| panic!("search"), &mut ev));
    let mut ev = vec![];
    assert!(route_build(&|| Some((1, 2)), &|| Some((3, 4)), &|| true, &mut ev));
    assert_eq!(ev, vec!["set_edges", "destroy_search", "release_goal", "release_start"]);
}

#[test]
fn interpolate() {
    // flag path: blend (0+10)*0.45 + 20*0.1 = 6.5 per axis x; ground raise
    let mut ev = vec![];
    let out = interpolate_location(true, true, 30.0, 0.0, &|r| {
        assert_eq!(r, 60.0);
        Some((7, 1))
    }, &|_, _| ([0.0; 3], [10.0, 0.0, 0.0]), &|_| [20.0, 0.0, 100.0], &|_| 50.0, &|| panic!("candidates"), &|_| panic!("flag4"), &|_| panic!("centre"), [0.0; 3], &mut ev);
    // point = ((0+10)*0.45 + 20*0.1, 0, (0+0)*0.45 + 100*0.1) = (6.5, 0, 10); ground 50 + 25 > 10 -> z = 50
    assert_eq!(out, Some([6.5, 0.0, 50.0]));
    // candidate path: canon bug -> last candidate wins
    let mut ev = vec![];
    let out = interpolate_location(true, false, 0.0, 0.0, &|_| panic!("query"), &|_, _| panic!("endpoints"), &|_| panic!("centre"), &|_| -1000.0, &|| vec![3, 4], &|_| false, &|t| [t as f32, 0.0, 0.0], [0.0; 3], &mut ev);
    assert_eq!(out, Some([4.0, 0.0, 0.0]));
    // radius > 150 skips flag-4 triangles
    let mut ev = vec![];
    let out = interpolate_location(true, false, 0.0, 200.0, &|_| panic!("query"), &|_, _| panic!("endpoints"), &|_| panic!("centre"), &|_| -1000.0, &|| vec![3, 4], &|t| t == 3, &|t| [t as f32, 0.0, 0.0], [0.0; 3], &mut ev);
    assert_eq!(out, Some([4.0, 0.0, 0.0]));
    // no mesh
    let mut ev = vec![];
    assert_eq!(interpolate_location(false, true, 0.0, 0.0, &|_| panic!("query"), &|_, _| panic!("e"), &|_| panic!("c"), &|_| 0.0, &|| vec![], &|_| false, &|_| [0.0; 3], [0.0; 3], &mut ev), None);
}

#[test]
fn p2p() {
    // validate fails on second
    let mut ev = vec![];
    assert!(!point_to_point(0, &|first| first, &|| panic!("search"), &|| panic!("byte"), &mut ev));
    // failed search, empty route -> false
    let mut ev = vec![];
    assert!(!point_to_point(0, &|_| true, &|| (false, 0, true), &|| panic!("byte"), &mut ev));
    // failed search with byte -> flag set, route head added
    let mut ev = vec![];
    assert!(!point_to_point(0, &|_| true, &|| (false, 3, false), &|| true, &mut ev));
    assert!(ev.contains(&"set_solution_flag"));
    assert!(ev.contains(&"add_route_head"));
    assert_eq!(ev.iter().filter(|e| **e == "add_plain").count(), 1);
    // success with flag
    let mut ev = vec![];
    assert!(point_to_point(2, &|_| true, &|| (true, 2, false), &|| panic!("byte"), &mut ev));
    assert!(ev.contains(&"add_goal_flagged"));
}
