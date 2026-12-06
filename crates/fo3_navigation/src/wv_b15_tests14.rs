use crate::wv_b15_m14::*;

#[test]
fn handler() {
    let mut ev = vec![];
    assert!(handler_query(true, &[], 0, &|| panic!("no load"), &|_| vec![], &mut ev));
    let mut ev = vec![];
    assert!(!handler_query(false, &[1], 5, &|| None, &|_| vec![], &mut ev));
    assert!(ev.is_empty());
    // count mismatch
    let mut ev = vec![];
    assert!(!handler_query(false, &[1, 2], 5, &|| Some(1), &|_| vec![5], &mut ev));
    assert_eq!(ev, vec!["release_resource"]);
    // match: value positive?
    let mut ev = vec![];
    assert!(handler_query(false, &[0, 3], 5, &|| Some(1), &|_| vec![4, 5], &mut ev));
    let mut ev = vec![];
    assert!(!handler_query(false, &[0, -1], 5, &|| Some(1), &|_| vec![4, 5], &mut ev));
    // no match
    let mut ev = vec![];
    assert!(!handler_query(false, &[0, 3], 5, &|| Some(1), &|_| vec![4, 6], &mut ev));
}

#[test]
fn gather() {
    let mut sink = vec![];
    let ok = gather_items(
        &[10, 20],
        true,
        &|g| if g == 10 { Some(2) } else { None },
        &|_, j| {
            if j == 0 {
                Some(([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]))
            } else {
                None
            }
        },
        0.5,
        [0.0, 0.0, 0.0],
        [2.0, 2.0, 2.0],
        &mut sink,
    );
    assert!(ok);
    assert_eq!(sink, vec![(10, 0)]);
    // collect failed -> nothing, still true
    let mut sink = vec![];
    assert!(gather_items(&[10], false, &|_| Some(1), &|_, _| Some(([0.0; 3], [1.0; 3])), 0.0, [0.0; 3], [1.0; 3], &mut sink));
    assert!(sink.is_empty());
}

#[test]
fn build_out() {
    let base = BuildInputs { navmesh_ok: true, flag2: true, distance: 3.0, owner_float: 0.0, owner_point: [0.0; 3] };
    let mut ev = vec![];
    let out = build_out_location(
        &base,
        &|d| {
            assert_eq!(d, 6.0);
            Some((7, 1))
        },
        &|_, _| ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        &|_| [0.0, 0.0, 10.0],
        &[],
        &|_| false,
        &|_, _| 0.0,
        &mut ev,
    );
    // (a+b)*0.45 + c*0.1 = (1,1,0)*0.45 + (0,0,1) = (0.45, 0.45, 1.0)
    assert_eq!(out, Some([0.45, 0.45, 1.0]));
    assert_eq!(ev, vec![("prepare", 0), ("acquire_navmesh", 0), ("set_out", 7)]);
    // no navmesh
    let mut ev = vec![];
    let inputs = BuildInputs { navmesh_ok: false, ..base };
    assert_eq!(build_out_location(&inputs, &|_| None, &|_, _| ([0.0; 3], [0.0; 3]), &|_| [0.0; 3], &[], &|_| false, &|_, _| 0.0, &mut ev), None);
    assert_eq!(ev, vec![("prepare", 0)]);
    // scan branch: canon best never tightens -> LAST qualifying candidate wins
    let inputs = BuildInputs { navmesh_ok: true, flag2: false, distance: 0.0, owner_float: 0.0, owner_point: [0.0; 3] };
    let mut ev = vec![];
    let out = build_out_location(
        &inputs,
        &|_| None,
        &|_, _| ([0.0; 3], [0.0; 3]),
        &|id| [id as f32, 0.0, 0.0],
        &[5, 9],
        &|_| false,
        &|p, _| p[0], // lengths 5 and 9: 9 > 5 but still < FLT_MAX -> wins under the canon trace
        &mut ev,
    );
    assert_eq!(out, Some([9.0, 0.0, 0.0]));
    // flag4 skip with owner float > 150
    let inputs = BuildInputs { navmesh_ok: true, flag2: false, distance: 0.0, owner_float: 200.0, owner_point: [0.0; 3] };
    let mut ev = vec![];
    let out = build_out_location(
        &inputs,
        &|_| None,
        &|_, _| ([0.0; 3], [0.0; 3]),
        &|id| [id as f32, 0.0, 0.0],
        &[5, 9],
        &|id| id == 9,
        &|p, _| p[0],
        &mut ev,
    );
    assert_eq!(out, Some([5.0, 0.0, 0.0]));
}

#[test]
fn spawn_avoid() {
    let mut ev = vec![];
    let (result, f18, f1c) = avoid_spawn(
        [10.0, 0.0, 0.0],
        2.0,
        1,
        &|_| [4.0, 0.0, 0.0],
        &|v| {
            let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            [v[0] / len, v[1] / len, v[2] / len]
        },
        &|| panic!("no rng"),
        [0.0; 3],
        [0.0; 3],
        None,
        &|_, _| None,
        &mut ev,
    );
    // direction (6,0,0) normalized (1,0,0) * 2 + start = (12,0,0)
    assert_eq!(result, [12.0, 0.0, 0.0]);
    assert_eq!((f18, f1c), (0, 1));
    assert_eq!(ev, vec!["tag_enter", "record_start", "record_result", "tag_exit"]);

    // random branch with zero draw: angle = -pi; sin ~ 0, cos = -1
    let mut ev = vec![];
    let (result, _, _) = avoid_spawn(
        [0.0, 0.0, 0.0],
        3.0,
        0,
        &|_| panic!("no centroid"),
        &|_| panic!("no normalize"),
        &|| 0,
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        Some(1),
        &|_, _| Some(8.0),
        &mut ev,
    );
    assert!((result[0] + 3.0).abs() < 1e-4);
    assert!(result[1].abs() < 1e-4);
    assert_eq!(result[2], 8.0);
}
