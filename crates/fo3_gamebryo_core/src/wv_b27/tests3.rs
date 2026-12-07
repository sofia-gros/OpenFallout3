use crate::wv_b27::m2::StrArray;
use crate::wv_b27::m3::*;

#[test]
fn array_build() {
    let mut ev = vec![];
    let out = int_array_build(5, 2, 99, &[10, 11, 12, 13], &mut ev);
    assert_eq!(out, vec![99, 10, 11, 0, 0]);
    let mut ev = vec![];
    assert!(int_array_build(0, 2, 99, &[], &mut ev).is_empty());
}

#[test]
fn destructors() {
    let mut ev = vec![];
    deleting_destructor(1, &mut ev);
    assert_eq!(ev, vec!["free_owned", "free_self"]);
    let mut ev = vec![];
    deleting_destructor(0, &mut ev);
    assert_eq!(ev, vec!["free_owned"]);
    let mut ev = vec![];
    state_teardown(&mut ev);
    assert_eq!(ev, vec!["reset_table", "free_memory", "base_teardown"]);
}

#[test]
fn appends_b() {
    let mut array = StrArray { size: 0, max_size: 0, grow_by: 2, values: vec![] };
    let mut ev = vec![];
    append_viewer_b(&mut array, &|| 5, &mut ev);
    assert_eq!(ev, vec!["base_reset", "grow", "insert"]);
    let mut ev = vec![];
    append_viewer_c(&mut array, &|| 6, &mut ev);
    assert_eq!(array.values, vec![5, 6]);
}

#[test]
fn sampler() {
    let mut pos = [9.0; 3];
    let mut dir = [0.0, 0.0, 2.0];
    emitter_sample(true, &|| Some((2, vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], Some(vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]]))), 3.0, &|n| n, 1, 2.0, &mut pos, &mut dir);
    // index = (2 * 0.5) = 1
    assert_eq!(pos, [0.0, 3.0, 0.0]);
    assert_eq!(dir, [0.0, 0.0, 2.0]);
    // no object -> zero position
    let mut pos = [9.0; 3];
    let mut dir = [1.0, 0.0, 0.0];
    emitter_sample(false, &|| panic!("geo"), 1.0, &|n| n, 0, 1.0, &mut pos, &mut dir);
    assert_eq!(pos, [0.0; 3]);
}

#[test]
fn forward_and_arrow() {
    let mut ev = vec![];
    assert!(!compare_forward(&|| false, &mut ev));
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert!(compare_forward(&|| true, &mut ev));
    let mut ev = vec![];
    let (verts, colors, flags) = arrow_build([4.0, 0.0, 0.0], None, [1.0, 0.0, 0.0, 1.0], &|_| [0.0, 1.0, 0.0], &mut ev);
    // q = 4 < 8 -> n scaled to (8,0,0); side = perp * (8 * 0.15) = (0, 1.2, 0)
    assert_eq!(verts[1], [8.0, 0.0, 0.0]);
    assert_eq!(verts[2], [6.0, 1.2, 0.0]);
    assert_eq!(verts[4], [6.0, -1.2, 0.0]);
    assert_eq!(colors[0], Some([1.0, 0.0, 0.0, 1.0]));
    assert_eq!(colors[5], None);
    assert_eq!(flags, [Some(1), Some(0), Some(1), Some(1), Some(0), None]);
}
