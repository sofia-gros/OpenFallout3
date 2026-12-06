use crate::reatk_b1_5a0000a::mod_a_005bb300::*;
use crate::reatk_b1_5a0000a::mod_a_005bd410::*;
use crate::reatk_b1_5a0000a::mod_a_005baff0::*;

#[test]
fn bb300_enable_sets_flag() {
    let mut ev = Vec::new();
    let (ok, info) = set_neighbor_enabled(
        |_| Some(Some(NeighborInfo { flags: 0, mesh_present: true, mesh_is_set: false })),
        7, true, &mut ev,
    );
    assert!(ok);
    assert_eq!(info.unwrap().flags, 0x10);
    assert_eq!(ev, vec!["set_flag:true".to_string()]);
}

#[test]
fn bb300_disable_clears_and_refreshes() {
    let mut ev = Vec::new();
    let (ok, info) = set_neighbor_enabled(
        |_| Some(Some(NeighborInfo { flags: 0x10, mesh_present: true, mesh_is_set: true })),
        7, false, &mut ev,
    );
    assert!(ok);
    assert_eq!(info.unwrap().flags, 0);
    assert_eq!(ev, vec!["set_flag:false".to_string(), "refresh".to_string()]);
}

#[test]
fn bb300_lookup_fail() {
    let mut ev = Vec::new();
    let (ok, _) = set_neighbor_enabled(|_| None, 7, true, &mut ev);
    assert!(!ok);
}

#[test]
fn bd410_center_match() {
    let tris = [0u16];
    let r = find_nearest_open_edge(
        Point3 { x: 0.0, y: 0.0, z: 100.0 }, 0.0, false, &tris,
        |_, _| (Point3 { x: 2.0, y: 4.0, z: 100.0 }, Point3 { x: 4.0, y: 4.0, z: 100.0 }),
    );
    assert_eq!(r, Some((0, 0)));
}

#[test]
fn bd410_edge_set_skipped() {
    let tris = [0b111u16];
    let r = find_nearest_open_edge(
        Point3 { x: 0.0, y: 0.0, z: 100.0 }, 10.0, false, &tris,
        |_, _| (Point3 { x: 0.0, y: 0.0, z: 100.0 }, Point3 { x: 0.0, y: 0.0, z: 100.0 }),
    );
    assert_eq!(r, None);
}

#[test]
fn baff0_cases() {
    let mk = |a: u32| NavAction { descriptor_matches: true, action: a, triangle_index: 3 };
    assert_eq!(dispatch_nav_action(Some(&mk(6)), 0, 0, |_| true, |_, _, _| 9), 0);
    assert_eq!(dispatch_nav_action(Some(&mk(6)), 1, 0, |_| true, |_, _, _| 9), 1);
    assert_eq!(dispatch_nav_action(Some(&mk(8)), 1, 0, |_| true, |_, _, _| 9), 0);
    assert_eq!(dispatch_nav_action(Some(&mk(9)), 1, 0, |_| false, |_, _, _| 9), 0);
    assert_eq!(dispatch_nav_action(Some(&mk(2)), 1, 5, |_| true, |_, e, _| e), 1);
    assert_eq!(dispatch_nav_action(Some(&mk(2)), 0, 5, |_| true, |_, _, _| 9), 0);
    assert_eq!(dispatch_nav_action(None, 1, 0, |_| true, |_, _, _| 9), 0);
}
