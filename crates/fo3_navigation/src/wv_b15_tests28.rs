use crate::wv_b15_m28::*;

fn state(location: [f32; 3], info: Option<usize>, array: bool) -> PrepareState {
    PrepareState { location, triangle: 0xffff, info_index: info, has_array: array }
}

#[test]
fn prepare() {
    // neither info nor array
    let mut s = state([0.0; 3], None, false);
    let mut ev = vec![];
    assert!(!prepare_location(&mut s, 0, 0.0, 0.0, &|_| false, &|_| None, &|_, _| [0.0; 3], &|_, _| None, &mut ev));
    assert_eq!(ev, vec!["set_location"]);
    // single info with known triangle
    let mut s = state([0.0; 3], Some(0), false);
    s.triangle = 12;
    let mut ev = vec![];
    assert!(prepare_location(&mut s, 1, 0.0, 0.0, &|_| panic!("no mesh"), &|_| None, &|_, _| [0.0; 3], &|_, _| None, &mut ev));
    // single info, non-exact find with hit: location pulled
    let mut s = state([0.0; 3], Some(0), false);
    let mut ev = vec![];
    let ok = prepare_location(&mut s, 1, 0.0, 0.0, &|_| true, &|_| Some((7, false)), &|_, _| [10.0, 0.0, 0.0], &|_, _| Some([20.0, 0.0, 0.0]), &mut ev);
    assert!(ok);
    assert_eq!(s.triangle, 7);
    assert_eq!(s.location, [19.0, 0.0, 0.0]); // 20*0.9 + 10*0.1
    // single info, find fails
    let mut s = state([0.0; 3], Some(0), false);
    let mut ev = vec![];
    assert!(!prepare_location(&mut s, 1, 0.0, 0.0, &|_| true, &|_| None, &|_, _| [0.0; 3], &|_, _| None, &mut ev));
    // array: exact find adopts immediately
    let mut s = state([0.0; 3], None, true);
    let mut ev = vec![];
    let ok = prepare_location(&mut s, 2, 0.0, 0.0, &|_| true, &|i| {
        if i == 1 { Some((9, true)) } else { Some((3, false)) }
    }, &|_, _| [100.0, 0.0, 0.0], &|_, _| None, &mut ev);
    assert!(ok);
    assert_eq!(s.info_index, Some(1));
    assert_eq!(s.triangle, 9);
    // array: closest in-range wins; first candidate out of range in z (dz = -100)
    let mut s = state([0.0; 3], None, true);
    let mut ev = vec![];
    let ok = prepare_location(&mut s, 2, -1000.0, 0.0, &|_| true, &|_| Some((5, false)), &|i, _| {
        if i == 0 { [1.0, 0.0, 100.0] } else { [3.0, 0.0, 0.0] }
    }, &|_, _| None, &mut ev);
    assert!(ok);
    assert_eq!(s.info_index, Some(1)); // candidate 0 out of range but tracked; candidate 1 in range and closer? dist 9 vs 1: candidate 0 dist 1 tracked first (not found), candidate 1 in range sets found with dist 9
    assert_eq!(s.triangle, 5);
    // array: no candidates -> false
    let mut s = state([0.0; 3], None, true);
    let mut ev = vec![];
    assert!(!prepare_location(&mut s, 2, 0.0, 0.0, &|_| false, &|_| None, &|_, _| [0.0; 3], &|_, _| None, &mut ev));
}
