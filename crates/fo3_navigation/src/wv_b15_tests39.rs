use crate::wv_b15_m39::*;

#[test]
fn walk() {
    // invalid start, no desired mesh -> true
    let mut ev = vec![];
    assert!(mesh_walk(false, &|| false, &|| panic!("acq"), None, [0.0; 3], [9.0; 3], &|_, _, _, _, _| panic!("exit"), &|_, _, _| None, None, &|_, _, _| None, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &|_, _| [0.0; 3], &mut ev));
    // invalid start, desired mesh -> false
    let mut ev = vec![];
    assert!(!mesh_walk(false, &|| false, &|| panic!("acq"), Some((1, 2)), [0.0; 3], [9.0; 3], &|_, _, _, _, _| panic!("exit"), &|_, _, _| None, None, &|_, _, _| None, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &|_, _| [0.0; 3], &mut ev));
    // immediate exit -1, no desired -> true with end-position events
    let mut ev = vec![];
    assert!(mesh_walk(true, &|| true, &|| Some((1, 0)), None, [0.0; 3], [9.0, 9.0, 9.0], &|_, _, _, _, _| (-1, [0.0; 2]), &|_, _, _| None, None, &|_, _, _| None, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &|_, _| [0.0; 3], &mut ev));
    assert!(ev.contains(&"output_set_position_end"));
    // blocked crossing -> false
    let mut ev = vec![];
    assert!(!mesh_walk(true, &|| true, &|| Some((1, 0)), None, [0.0; 3], [9.0, 9.0, 9.0], &|_, _, _, _, _| (0, [1.0, 1.0]), &|_, _, _| None, None, &|_, _, _| None, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &|_, _| [0.0, 0.0, 7.0], &mut ev));
    // one crossing into the desired triangle -> true
    let mut ev = vec![];
    let calls = std::cell::Cell::new(0);
    assert!(mesh_walk(true, &|| true, &|| Some((1, 0)), Some((1, 5)), [0.0; 3], [9.0, 9.0, 9.0], &|_, tri, _, _, _| {
        calls.set(calls.get() + 1);
        if tri == 0 { (0, [1.0, 1.0]) } else { (-1, [2.0, 2.0]) }
    }, &|_, _, _| Some((1, 5, 0)), None, &|_, _, _| None, &|_, _, _| ([0.0; 2], [0.0; 2]), &|a, _, _, _| a, &|_, _| [0.0; 3], &mut ev));
    assert_eq!(calls.get(), 2);
}

#[test]
fn closest() {
    let mut ev = vec![];
    assert_eq!(closest_point_between(false, &|| panic!("a"), false, &|| None, [1.0, 2.0, 3.0], [4.0; 3], 1.0, &|_, _, _, _, _| panic!("s"), &mut ev), [1.0, 2.0, 3.0]);
    let mut ev = vec![];
    // end acquire fails -> default target (0, 0xffff)
    let out = closest_point_between(true, &|| Some((7, 8)), true, &|| None, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], 3.0, &|sp, from, ep, to, cost| {
        assert_eq!(from, (7, 8));
        assert_eq!(to, (0, 0xffff));
        assert_eq!(cost, 3.0);
        [sp[0] + ep[0], 0.0, 0.0]
    }, &mut ev);
    assert_eq!(out, [3.0, 0.0, 0.0]);
}

#[test]
fn builders() {
    let mut ev = vec![];
    assert!(!route_build_start_only(&|| false, &|| panic!("a"), &|_| None, &|| 0, &mut ev));
    let mut ev = vec![];
    assert!(route_build_start_only(&|| true, &|| Some((1, 2)), &|_| Some((1, 9)), &|| 4, &mut ev));
    let mut ev = vec![];
    assert!(!route_build_start_goal(&|| true, &|| Some((1, 2)), &|| false, &|| panic!("g"), &|_, _| None, &|| 0, &mut ev));
    let mut ev = vec![];
    assert!(route_build_start_goal(&|| true, &|| Some((1, 2)), &|| true, &|| Some((3, 4)), &|_, _| Some((3, 8)), &|| 2, &mut ev));
}

#[test]
fn clearance() {
    assert!(clearance_check([0.0; 3], 10.0, &|| vec![1], &|_, _, _| vec![0], &|k| Some(k), &|_, _, _| true, &|_, _, _| ([0.0; 3], [0.0; 3]), &|_, _, _, _| false));
    assert!(!clearance_check([0.0; 3], 10.0, &|| vec![1], &|_, _, _| vec![0], &|k| Some(k), &|_, _, _| false, &|_, _, _| ([0.0; 3], [0.0; 3]), &|_, _, _, _| true));
    // unresolved references are skipped
    assert!(clearance_check([0.0; 3], 10.0, &|| vec![1], &|_, _, _| vec![0], &|_| None, &|_, _, _| panic!("edge"), &|_, _, _| panic!("v"), &|_, _, _, _| panic!("c")));
}

#[test]
fn gather() {
    let cell = GatherCell { id: 1, interior: false, grid_x: 0, grid_y: 0, world: 5 };
    let mut sink = vec![];
    assert!(gather_meshes([0.0; 3], 100.0, false, Some(cell), &|_, _| Some(GatherCell { id: 2, interior: false, grid_x: 0, grid_y: 0, world: 5 }), &|_| vec![10], &|| panic!("flag"), &|_| panic!("add"), &|_| vec![], &|_| None, &|_| None, &|_| None, &mut sink));
    assert_eq!(sink.len(), 4);
    // no cell -> false
    let mut sink = vec![];
    assert!(!gather_meshes([0.0; 3], 1.0, false, None, &|_, _| None, &|_| vec![], &|| true, &|_| true, &|_| vec![], &|_| None, &|_| None, &|_| None, &mut sink));
    // use_location path: flag false -> false
    let mut sink = vec![];
    assert!(!gather_meshes([0.0; 3], 1.0, true, Some(cell), &|_, _| None, &|_| vec![], &|| false, &|_| panic!("add"), &|_| vec![], &|_| None, &|_| None, &|_| None, &mut sink));
    // expansion adds an in-bounds neighbour once
    let mut sink = vec![10];
    assert!(gather_meshes([0.0; 3], 100.0, true, Some(cell), &|_, _| None, &|_| vec![], &|| true, &|_| true, &|m| if m == 10 { vec![Some(20)] } else { vec![] }, &|_| Some(11), &|_| Some(GatherCell { id: 3, interior: false, grid_x: 0, grid_y: 0, world: 5 }), &|_| Some(([0.0; 3], [10.0; 3])), &mut sink));
    assert_eq!(sink, vec![10, 11]);
}
