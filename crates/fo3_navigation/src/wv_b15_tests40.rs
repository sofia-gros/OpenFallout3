use crate::wv_b15_m40::*;
use std::cell::Cell;

#[test]
fn visibility() {
    let mut map = ScoreMap { scores: vec![], best: 0, worst: 0 };
    let mut ev = vec![];
    // no meshes
    assert!(!visibility_scoring(0, &|| panic!("f"), &|| None, false, [0.0; 3], [0.0; 3], 0.0, 0.0, -1.0, &|_| (0.0, 1.0), &|_| 0, &|_| None, &|_| 0, &|_, _| false, &|_, _| [0.0; 3], &|_, _| 0, &|_, _| 0, &|_, _, _, _, _| (-1, [0.0; 2]), &|_, _, _| None, &|_| 0, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &mut map, &mut ev));
    // single mesh, the start triangle itself -> visible, score = edge count
    let mut map = ScoreMap { scores: vec![], best: 0, worst: 0 };
    let mut ev = vec![];
    assert!(visibility_scoring(1, &|| true, &|| Some((7, 0)), false, [0.0; 3], [0.0; 3], 0.0, 0.0, -1.0, &|_| (0.0, 1.0), &|_| 7, &|_| Some(0), &|_| 1, &|_, _| false, &|_, _| [0.0; 3], &|_, _| 2, &|_, _| 0, &|_, _, _, _, _| panic!("exit"), &|_, _, _| None, &|_| 0, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &mut map, &mut ev));
    assert_eq!(map.scores[0], 2);
    assert_eq!(map.best, 2);
    // distant triangle rejected by max distance -> negative blocking score
    let mut map = ScoreMap { scores: vec![], best: 0, worst: 0 };
    let mut ev = vec![];
    assert!(visibility_scoring(1, &|| true, &|| Some((7, 0)), false, [0.0; 3], [0.0; 3], 0.0, 10.0, -1.0, &|_| (0.0, 1.0), &|_| 7, &|_| Some(0), &|_| 2, &|_, _| false, &|_, t| if t == 0 { [0.0; 3] } else { [100.0, 0.0, 0.0] }, &|_, _| 1, &|_, _| 3, &|_, _, _, _, _| (-1, [0.0; 2]), &|_, _, _| None, &|_| 0, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &mut map, &mut ev));
    assert_eq!(map.scores[0], 1);
    assert_eq!(map.scores[1], -3);
}

#[test]
fn solver() {
    let req = SolverRequest { start: [0.0; 3], end: [10.0, 0.0, 0.0], radius_a: 1.0, radius_b: 1.0, max_distance: 100.0, min_distance: 0.0, source_token: 1, source_info: 2 };
    let mut ev = vec![];
    assert!(!preferred_solver(&req, 0.5, &|| false, &|| panic!("a"), &|_, _, _| None, &|| true, &|_, _, _, _| (false, vec![]), &|_, _, _, _| panic!("b"), &|_| panic!("fb"), &mut ev));
    // projected too far from adjusted (adjusted = end - dir*1 = (9,0,0); width = |1-10| = 9)
    let mut ev = vec![];
    assert!(!preferred_solver(&req, 0.5, &|| true, &|| Some((5, 6)), &|_, _, _| Some([100.0, 0.0, 0.0]), &|| true, &|_, _, _, _| (false, vec![]), &|_, _, _, _| panic!("b"), &|_| panic!("fb"), &mut ev));
    // found, source valid -> result position is the projection; the
    // direction is unnormalized, so adjusted = end - dir * 1 = origin and
    // width = |1 - 10| = 9; projected (5,0,0) is inside both checks.
    let mut ev = vec![];
    assert!(preferred_solver(&req, 0.5, &|| true, &|| Some((5, 6)), &|_, _, _| Some([5.0, 0.0, 0.0]), &|| true, &|_, _, _, _| (true, vec![[8.0, 0.0, 0.0]]), &|_, _, _, rp| rp == [5.0, 0.0, 0.0], &|_| panic!("fb"), &mut ev));
    // not found, no records, max distance below travel distance -> fallback
    let req2 = SolverRequest { max_distance: 5.0, ..SolverRequest { start: [0.0; 3], end: [10.0, 0.0, 0.0], radius_a: 1.0, radius_b: 1.0, max_distance: 0.0, min_distance: 0.0, source_token: 1, source_info: 2 } };
    let mut ev = vec![];
    assert!(preferred_solver(&req2, 0.5, &|| true, &|| Some((5, 6)), &|_, _, _| Some([5.0, 0.0, 0.0]), &|| true, &|_, _, _, _| (false, vec![]), &|_, _, _, _| panic!("b"), &|_| true, &mut ev));
}

#[test]
fn dispatch() {
    let mut ev = vec![];
    assert!(request_dispatch(&|| true, &|| Some((1, 0)), &|| true, &|| Some((2, 0)), &|_, _| true, &|| panic!("build"), &|_| panic!("ex"), &|| 0, 0.0, &|| panic!("spawn"), &mut ev));
    let mut ev = vec![];
    // search fails, extract fails, spawn succeeds
    assert!(request_dispatch(&|| true, &|| Some((1, 0)), &|| true, &|| Some((2, 0)), &|_, _| false, &|| true, &|_| false, &|| 3, 0.0, &|| true, &mut ev));
    let mut ev = vec![];
    assert!(!request_dispatch(&|| true, &|| Some((1, 0)), &|| true, &|| Some((2, 0)), &|_, _| false, &|| false, &|_| panic!("ex"), &|| 0, 0.0, &|| panic!("spawn"), &mut ev));
}

#[test]
fn cover() {
    let mut out = vec![];
    let code = cover_collect(10.0, 5, &|| {}, &|| false, [0.0; 3], &|_| vec![1], &|_| 1, &|_, _, e| if e == 0 { 0xffff } else { 3 }, &|_, _, v| [v as f32, 0.0, 0.0], &|_, _| [0.0; 3], &|p, _, _| p, &mut out);
    assert_eq!(code, 2);
    assert_eq!(out.len(), 1);
    let mut out = vec![];
    assert_eq!(cover_collect(10.0, 5, &|| {}, &|| true, [0.0; 3], &|_| panic!("g"), &|_| 0, &|_, _, _| 0, &|_, _, _| [0.0; 3], &|_, _| [0.0; 3], &|p, _, _| p, &mut out), 1);
}

#[test]
fn edge_find() {
    // fallback path
    let item = CoverItem { mesh: 9, triangle: 1, edge: 0, point: [0.0; 3], height: 0.0, dist_sq: 0.0 };
    assert_eq!(closest_edge(5.0, &|| {}, &|| false, &|| vec![item], &|| panic!("a"), [0.0; 3], &|_, _, _| ([0.0; 3], [0.0; 3]), &|_, _, _| 0.0, &|_, _, _| 0, &|_, _, _| None, &|p, _, _| p), Some(item));
    // boundary in the start triangle
    let got = closest_edge(5.0, &|| {}, &|| true, &|| panic!("fb"), &|| Some((1, 0)), [0.0; 3], &|_, _, _| ([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]), &|_, _, _| 1.0, &|_, _, _| 0xffff, &|_, _, _| None, &|_, a, _| a);
    assert_eq!(got.map(|c| (c.mesh, c.triangle, c.edge)), Some((1, 0, 0)));
}

#[test]
fn portals() {
    let p = PortalParams { dir: [10.0, 0.0, 0.0], start: [0.0; 3], v: [0.0; 3], n: [0.0; 3], radius: 100.0, max_count: 4, c0: 0.0, c6c: 0.0, c4: 1000.0, scale: 1.0, bcc: false, bd0: false, bd1: false, bcd: true, bce: false, bcf: false };
    let mut ev = vec![];
    // flags: bits at shift 16: type 2 -> passes when bd1 false
    let n = cover_portals(&p, &|_| 10, &|| vec![1], &|_| 1, &|_, _| 0, &|_, _| 2 << 16 | 0xfbe0000, &|_, _| [5.0, 0.0, 0.0], &|_, _| [0.0, 0.0, 1.0], &|_, _, _| ([0.0; 3], [0.0, 10.0, 0.0]), &|_, _, _, _| true, &mut ev);
    assert_eq!(n, 2);
    // type 0 entries are skipped (mask bit set outside the type fields)
    let mut ev = vec![];
    let n = cover_portals(&p, &|_| 10, &|| vec![1], &|_| 1, &|_, _| 0, &|_, _| 1 << 27, &|_, _| [5.0, 0.0, 0.0], &|_, _| [0.0, 0.0, 1.0], &|_, _, _| ([0.0; 3], [0.0, 10.0, 0.0]), &|_, _, _, _| true, &mut ev);
    assert_eq!(n, 0);
}

#[test]
fn registry_and_bench_and_teleport() {
    let mut present = vec![1];
    let mut ev = vec![];
    assert!(registry_update(&[1, 2], &mut present, &mut ev));
    assert_eq!(present, vec![1, 2]);
    assert_eq!(ev, vec!["lock_acquire", "entry_update", "entry_create", "entry_insert", "lock_release"]);
    // benchmark: invalid -> 0
    let mut ev = vec![];
    assert_eq!(sample_benchmark(false, (0, 0), [0.0; 3], 1, 2, &|| false, &|_| None, &|a, _| a, &mut ev), 0.0);
    let mut ev = vec![];
    assert_eq!(sample_benchmark(true, (0, 0), [0.0; 3], 1, 2, &|| true, &|_| None, &|a, _| a, &mut ev), 0.0);
    assert_eq!(ev.iter().filter(|e| **e == "bench_cover_query").count(), 2);
    // teleport: info search path with one door
    let mut ev = vec![];
    assert!(teleport_path(&|| true, &|| true, &|| Some((vec![10, 11], vec![Some(7)])), &|_| (1, 2, true), &|_| [0.0; 3], &|| false, &mut ev));
    assert_eq!(ev, vec!["add_space", "add_door", "add_space", "set_start_end"]);
    let mut ev = vec![];
    assert!(!teleport_path(&|| false, &|| true, &|| panic!("s"), &|_| (0, 0, false), &|_| [0.0; 3], &|| false, &mut ev));
}

#[test]
fn solver_extract_arg() {
    // solver_extract receives count - 1 as a float
    let seen = Cell::new(0.0f32);
    let mut ev = vec![];
    assert!(request_dispatch(&|| true, &|| Some((1, 0)), &|| true, &|| Some((2, 0)), &|_, _| false, &|| true, &|f| { seen.set(f); true }, &|| 5, 0.0, &|| panic!("spawn"), &mut ev));
    assert_eq!(seen.get(), 4.0);
}
