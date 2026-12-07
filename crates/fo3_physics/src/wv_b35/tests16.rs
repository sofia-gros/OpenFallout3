use crate::wv_b35::m16::*;

#[test]
fn samples_window() {
    let mut samples = vec![
        Sample { index: 1, param: 0.0 },
        Sample { index: 2, param: 0.5 },
        Sample { index: 3, param: 5.0 },
    ];
    let mut events = Vec::new();
    collect_samples(1.0, &mut samples, 16, &|collected, log| {
        assert_eq!(collected.len(), 2);
        log.push("processed");
    }, &mut events);
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0].param, 0.0);
    let mut single = vec![Sample { index: 1, param: 0.0 }];
    let mut events2 = Vec::new();
    collect_samples(1.0, &mut single, 16, &|_, _| {}, &mut events2);
    assert!(events2.is_empty());
}

#[test]
fn flood_and_validate() {
    let mut nodes = vec![
        GraphNode { ref_link: 1, next_link: 1, tag: 0 },
        GraphNode { ref_link: 0, next_link: 0, tag: 0 },
    ];
    assert!(flood_tag(&mut nodes, 0, 1));
    assert_eq!(nodes[0].tag, 1);
    let mut nodes2 = vec![
        GraphNode { ref_link: 1, next_link: 1, tag: 0 },
        GraphNode { ref_link: 0, next_link: 0, tag: 0 },
    ];
    let pairs = vec![(0usize, 0usize), (1, 1)];
    let valid = validate_pairs(&mut nodes2, &pairs, true, &flood_tag);
    assert!(valid);
}

#[test]
fn edge_ring() {
    let edges = vec![(10u16, 1u16, 0u16), (11, 2, 1), (12, 0, 2)];
    let mut out = Vec::new();
    let mut events = Vec::new();
    collect_edge_distances(false, &edges, 0, 11, &|_| 2.0, 99.0, &mut out, &mut events);
    assert_eq!(out.len(), 3);
    assert_eq!(out[1].1, 99.0);
    assert_eq!(events.len(), 2);
}

#[test]
fn pair_search_and_hull() {
    let chains = vec![
        vec![((1, 2), 5), ((3, 4), 6)],
        vec![((7, 8), 1), ((7, 8), 1)],
    ];
    let mut sizes = Vec::new();
    vertex_pair_search(&chains, &|_| true, &mut sizes);
    assert_eq!(sizes, vec![2, 1]);
    let live = vec![true, true, false, true, false];
    let mut calls = 0;
    let mut process = |_: &str| {
        calls += 1;
        calls > 1
    };
    let mut events = Vec::new();
    let out = hull_build(&live, 0, 3, &mut process, &mut events);
    assert_eq!(out, vec![0, 1, 3]);
}
