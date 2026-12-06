use crate::wv_b15_m19::*;

#[test]
fn names() {
    let mut ev = vec![];
    process_names(&[10, 20], &|k| if k == 10 { Some(vec![1, 2]) } else { None }, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("list_add", 1),
            ("list_add", 2),
            ("release_group", 10),
            ("process_name", 10),
            ("process_name", 20),
            ("clear_names", 0),
        ]
    );
}

fn edge(first: u16, second: u16, kind: i32) -> CloseEdge {
    CloseEdge {
        first,
        second,
        tri0: 0xffff,
        tri1: 0xffff,
        edge0: 0,
        edge1: 0,
        kind,
        property: 0,
        flag0: 0,
        flag1: 0,
        metadata: 0,
    }
}

#[test]
fn closure() {
    // triangle 1-2, 1-3, 2-3 with positions forming a CCW normal (+z)
    let mut edges = vec![edge(1, 2, 0), edge(1, 3, 0), edge(2, 3, 0)];
    let pos = &|v: u16| match v {
        1 => [0.0, 0.0, 0.0],
        2 => [1.0, 0.0, 0.0],
        _ => [0.0, 1.0, 0.0],
    };
    let changed = close_triangles(&mut edges, pos, &|_, _, _| true, &|_, _, _| true, &|_| 42);
    assert!(changed);
    // a=(1,2): common=1,left=2,right=3; normal = (1,0,0)x(0,1,0) = (0,0,1) >= 0
    assert_eq!(edges[0].tri0, 42);
    assert_eq!(edges[0].edge0, 0);
    assert_eq!(edges[1].tri0, 42);
    assert_eq!(edges[1].edge0, 2);
    assert_eq!(edges[2].tri0, 42);
    assert_eq!(edges[2].edge0, 1);

    // reversed winding -> -z: slots a=2, b=0, c=1
    let mut edges = vec![edge(1, 2, 0), edge(1, 3, 0), edge(2, 3, 0)];
    let pos = &|v: u16| match v {
        1 => [0.0, 0.0, 0.0],
        2 => [0.0, 1.0, 0.0],
        _ => [1.0, 0.0, 0.0],
    };
    assert!(close_triangles(&mut edges, pos, &|_, _, _| true, &|_, _, _| true, &|_| 7));
    assert_eq!(edges[0].edge0, 2);
    assert_eq!(edges[1].edge0, 0);
    assert_eq!(edges[2].edge0, 1);

    // degenerate (collinear) -> no closure
    let mut edges = vec![edge(1, 2, 0), edge(1, 3, 0), edge(2, 3, 0)];
    let pos = &|v: u16| [v as f32, 0.0, 0.0];
    assert!(!close_triangles(&mut edges, pos, &|_, _, _| true, &|_, _, _| true, &|_| 7));

    // closed edge (tri0 and tri1 set with kind 1) is skipped
    let mut e = edge(1, 2, 1);
    e.tri0 = 5;
    let mut edges = vec![e, edge(1, 3, 0), edge(2, 3, 0)];
    let pos = &|v: u16| match v {
        1 => [0.0, 0.0, 0.0],
        2 => [1.0, 0.0, 0.0],
        _ => [0.0, 1.0, 0.0],
    };
    assert!(!close_triangles(&mut edges, pos, &|_, _, _| true, &|_, _, _| true, &|_| 7));

    // check seam rejects -> no closure
    let mut edges = vec![edge(1, 2, 0), edge(1, 3, 0), edge(2, 3, 0)];
    assert!(!close_triangles(&mut edges, pos, &|_, _, _| false, &|_, _, _| true, &|_| 7));
}

#[test]
fn one_name() {
    let mut ev = vec![];
    process_one_name(10, false, &|_| None, &|e| e, &mut ev);
    assert!(ev.is_empty());
    let mut ev = vec![];
    process_one_name(10, true, &|_| {
        Some(vec![
            NameItem { token: 1, key: 100, elements: vec![5, 6] },
            NameItem { token: 2, key: 101, elements: vec![] },
        ])
    }, &|e| e + 1000, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("erase_name", 10),
            ("erase_key", 100),
            ("list_add", 1),
            ("process_item", 1),
            ("process_entry", 1005),
            ("process_entry", 1006),
            ("clear_elements", 1),
            ("release_item", 1),
            ("erase_key", 101),
            ("list_add", 2),
            ("process_item", 2),
            ("release_item", 2),
            ("release_group", 10),
        ]
    );
}
