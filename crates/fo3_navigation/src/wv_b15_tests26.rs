use crate::wv_b15_m26::*;

#[test]
fn snap() {
    let mut ev = vec![];
    assert!(!snap_to_edge(false, &|| panic!("no endpoints"), [0.0; 3], 10.0, &|_, _, _| [0.0; 3], &|| [0.0; 3], &mut ev));
    assert!(ev.is_empty());
    // in range: closest (3,4,10), centre (13,4,10) -> moved to (4,4,10)
    let mut ev = vec![];
    let ok = snap_to_edge(true, &|| ([0.0; 3], [10.0, 0.0, 0.0]), [0.0; 3], 10.0, &|_, _, _| [3.0, 4.0, 10.0], &|| [13.0, 4.0, 10.0], &mut ev);
    assert!(ok);
    assert_eq!(ev, vec!["set_output_mode", "construct_location", "store_output", "release_mesh"]);
    // xy too far: 25 + 16 = 41... radius 6 -> 36 < 41 fails
    let mut ev = vec![];
    assert!(!snap_to_edge(true, &|| ([0.0; 3], [10.0, 0.0, 0.0]), [0.0; 3], 6.0, &|_, _, _| [5.0, 4.0, 0.0], &|| [0.0; 3], &mut ev));
    assert_eq!(ev, vec!["release_mesh"]);
    // z out of range
    let mut ev = vec![];
    assert!(!snap_to_edge(true, &|| ([0.0; 3], [10.0, 0.0, 0.0]), [0.0; 3], 10.0, &|_, _, _| [1.0, 0.0, -64.0], &|| [0.0; 3], &mut ev));
}
