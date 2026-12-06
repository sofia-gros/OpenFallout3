use crate::wv_b15_m17::*;

#[test]
fn check_paths() {
    let mut ev = vec![];
    assert!(!path_check(1.0, 0.5, [0.0; 3], [1.0, 0.0, 0.0], &|_| 0, &|_, _| 0.0, &|_, _| [0.0; 3], &|_, _| 1, &mut ev));
    // first endpoint low -> sink
    let mut ev = vec![];
    assert!(path_check(1.0, 0.5, [0.0, 0.0, 10.0], [1.0, 0.0, 0.0], &|_| 1, &|_, _| 0.0, &|_, _| [0.0; 3], &|_, _| 1, &mut ev));
    assert_eq!(ev, vec!["sink_first"]);
    // second endpoint low -> sink (still first node)
    let mut ev = vec![];
    let heights = |p: [f32; 3], which: u8| if which == 0 { -100.0 } else { 0.0f32.max(p[2] - 30.0) };
    assert!(path_check(1.0, 0.5, [0.0, 0.0, 10.0], [1.0, 0.0, 10.0], &|_| 1, &heights, &|_, _| [0.0; 3], &|_, _| 1, &mut ev));
    // probes fail
    let mut ev = vec![];
    assert!(!path_check(1.0, 0.5, [0.0; 3], [1.0, 0.0, 0.0], &|_| 1, &|_, _| -100.0, &|_, _| [0.0, 1.0, 0.0], &|_, _| 0, &mut ev));
    // probes pass -> sink + true
    let mut ev = vec![];
    assert!(path_check(1.0, 0.5, [0.0; 3], [1.0, 0.0, 0.0], &|_| 1, &|_, _| -100.0, &|_, _| [0.0, 1.0, 0.0], &|_, _| 1, &mut ev));
    assert_eq!(ev, vec!["sink_first"]);
}

#[test]
fn table_load() {
    let table: &[i8] = &[5, 0, 3, 0x7f, 2];
    let mut ev = vec![];
    let (ok, data, valid) = load_value_table(Some(table), &|| Some(1), &|_| Some(vec![0, 2, 4]), &mut ev);
    assert!(ok);
    assert_eq!(valid, 1);
    assert!(data.is_empty()); // valid -> array cleared
    assert_eq!(ev, vec!["reset_array", "resize_array", "clear_array", "release_resource"]);
    // a zero byte invalidates; data retained
    let mut ev = vec![];
    let (ok, data, valid) = load_value_table(Some(table), &|| Some(1), &|_| Some(vec![0, 1]), &mut ev);
    assert!(ok);
    assert_eq!(valid, 0);
    assert_eq!(data, vec![5, 0]);
    // 0x7f invalidates too
    let mut ev = vec![];
    let (_, _, valid) = load_value_table(Some(table), &|| Some(1), &|_| Some(vec![3]), &mut ev);
    assert_eq!(valid, 0);
    // missing table / load / indices
    let mut ev = vec![];
    assert_eq!(load_value_table(None, &|| Some(1), &|_| Some(vec![]), &mut ev).0, false);
    let mut ev = vec![];
    assert_eq!(load_value_table(Some(table), &|| None, &|_| Some(vec![]), &mut ev).0, false);
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert_eq!(load_value_table(Some(table), &|| Some(1), &|_| None, &mut ev).0, false);
    assert_eq!(ev, vec!["release_resource"]);
}

#[test]
fn swept() {
    let sincos = &|_: f32| (0.0f32, 1.0f32);
    let cross = &|a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let mut ev = vec![];
    let out = swept_offset(
        0.0,
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0; 3],
        2.0,
        3.0,
        sincos,
        &|_, e| (true, e),
        cross,
        &|_, e| (1, e),
        &mut ev,
    );
    // direction = (1,0,0) * 2 = (2,0,0); endpoint = origin - dir = (-2,0,0); return origin - endpoint = (2,0,0)
    assert_eq!(out, [2.0, 0.0, 0.0]);
    assert_eq!(ev, vec!["construct_result", "construct_pair", "construct_pair"]);

    // trace fails -> endpoint becomes result position (5,0,0); displacement (5,0,0)
    // attempts succeed -> return origin - endpoint = (-5,0,0)
    let mut ev = vec![];
    let out = swept_offset(
        0.0,
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0; 3],
        2.0,
        3.0,
        sincos,
        &|_, _| (false, [5.0, 0.0, 0.0]),
        cross,
        &|_, e| (1, e),
        &mut ev,
    );
    assert_eq!(out, [-5.0, 0.0, 0.0]);

    // minus attempt fails with a closer hit: displacement is (5,0,0) (len 5);
    // offset = cross((5,0,0),(0,0,1)) * 3 = (0,-15,0)... hit measured from minus_start
    let mut ev = vec![];
    let out = swept_offset(
        0.0,
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0; 3],
        2.0,
        0.0, // radius 0 -> offset 0, minus_start = origin
        sincos,
        &|_, _| (false, [5.0, 0.0, 0.0]),
        cross,
        &|_, _| (0, [1.0, 0.0, 0.0]), // hit at (1,0,0): dist 1 < 5 -> endpoint = (1,0,0)
        &mut ev,
    );
    // plus attempt also fails with same hit (1,0,0): hit from plus_start (origin) dist 1 < 5 -> stays
    assert_eq!(out, [-1.0, 0.0, 0.0]);
}
