use crate::wv_b15_m36::*;

fn se(kind: i32, start: u64, end: u64) -> SplitEdge {
    SplitEdge { kind, start, end, flags: 0, start_flag: false, end_flag: false, split: false, has_ref: false, tag: 0, data: 0 }
}

#[test]
fn split_edges() {
    // edge 1: type1 from (0,0) to (10,0); edge 2: type3 from (5,-5) to (5,5): crossing at (5,0), new vertex
    let mut edges = vec![se(1, 1, 2), se(3, 3, 4)];
    let pos = &|v: u64| match v {
        1 => [0.0, 0.0, 0.0],
        2 => [10.0, 0.0, 0.0],
        3 => [5.0, -5.0, 0.0],
        4 => [5.0, 5.0, 0.0],
        _ => [5.0, 0.0, 0.0],
    };
    let mut ev = vec![];
    split_crossing_edges(&mut edges, pos, &|_, _, _, _| Some([5.0, 0.0, 0.0]), &|_| 9, &|_| 99, &mut ev);
    // both originals removed, 4 halves appended
    assert_eq!(edges.len(), 4);
    assert!(edges.iter().all(|e| e.split));
    assert!(ev.contains(&("insert_vertex", 99)));
    // halves: first pair (1->99, 99->2), second pair (3->99, 99->4)
    assert_eq!((edges[0].start, edges[0].end), (1, 99));
    assert_eq!((edges[1].start, edges[1].end), (99, 2));
    assert_eq!((edges[2].start, edges[2].end), (3, 99));
    assert_eq!((edges[3].start, edges[3].end), (99, 4));

    // crossing at endpoint C: only the first edge splits
    let mut edges = vec![se(1, 1, 2), se(3, 3, 4)];
    let mut ev = vec![];
    split_crossing_edges(&mut edges, pos, &|_, _, _, _| Some([5.0, -5.0, 0.0]), &|_| panic!("no new vertex"), &|_| panic!("no create"), &mut ev);
    assert_eq!(edges.len(), 3);
    assert_eq!(edges[0].kind, 3); // original second edge remains first
    assert_eq!((edges[1].start, edges[1].end), (1, 3));
    assert_eq!((edges[2].start, edges[2].end), (3, 2));

    // shared endpoint -> skipped
    let mut edges = vec![se(1, 1, 2), se(3, 2, 4)];
    let mut ev = vec![];
    split_crossing_edges(&mut edges, pos, &|_, _, _, _| panic!("no intersect"), &|_| 9, &|_| 99, &mut ev);
    assert_eq!(edges.len(), 2);
}

fn portal(tri: u16, info: u64) -> PortalRec {
    PortalRec { tri, edge: 0, info }
}

fn obstacle(info: u64, portals: Vec<PortalRec>) -> ObstaclePortals {
    ObstaclePortals { has_mesh: true, tri_count: 10, portals, open: vec![], dirty: false, info }
}

#[test]
fn portals() {
    // direct reversed match between obstacles 0 and 1
    let mut obs = vec![obstacle(100, vec![portal(1, 100)]), obstacle(200, vec![portal(2, 200)])];
    let mut ev = vec![];
    let ok = match_portals(&mut obs, &|i, _| {
        if i == 0 { ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]) } else { ([10.0, 0.0, 0.0], [0.0, 0.0, 0.0]) }
    }, &|_, _| None, &|_, _| None, &|_| None, &|_, _| ([0.0; 3], [0.0; 3]), &|_| 0, &|_, _| false, &|_, _, _| 0, &mut ev);
    assert!(ok);
    assert!(obs[0].portals.is_empty() && obs[1].portals.is_empty());
    assert!(obs[0].dirty && obs[1].dirty);
    // too far apart -> no match
    let mut obs = vec![obstacle(100, vec![portal(1, 100)]), obstacle(200, vec![portal(2, 200)])];
    let mut ev = vec![];
    match_portals(&mut obs, &|i, _| {
        if i == 0 { ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]) } else { ([1000.0, 0.0, 0.0], [0.0, 0.0, 0.0]) }
    }, &|_, _| None, &|_, _| None, &|_| None, &|_, _| ([0.0; 3], [0.0; 3]), &|_| 0, &|_, _| false, &|_, _, _| 0, &mut ev);
    assert_eq!(obs[0].portals.len(), 1);
    // open list: link to obstacle 1 by info, distances match
    let mut obs = vec![obstacle(100, vec![portal(1, 100)]), obstacle(200, vec![])];
    obs[0].open = vec![portal(3, 100)];
    let mut ev = vec![];
    match_portals(&mut obs, &|i, _| {
        if i == 0 { ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]) } else { ([10.0, 0.0, 0.0], [0.0, 0.0, 0.0]) }
    }, &|_, _| Some(PortalRec { tri: 5, edge: 0, info: 200 }), &|_, _| None, &|_| None, &|_, _| ([0.0; 3], [0.0; 3]), &|_| 0, &|_, _| false, &|_, _, _| 0, &mut ev);
    assert!(obs[0].portals.is_empty());
    assert!(obs[1].dirty);
}
