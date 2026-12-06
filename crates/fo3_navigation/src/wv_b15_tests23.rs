use crate::wv_b15_m23::*;
use std::cell::Cell;

#[test]
fn gather() {
    let keys = [10, 20, 30];
    let idx = Cell::new(0usize);
    let mut head = None;
    let mut ev = vec![];
    gather_worker_results(
        3,
        &|| {
            let k = keys[idx.get()];
            idx.set(idx.get() + 1);
            k
        },
        &|k| match k {
            10 => Some(100),
            20 => Some(100),
            _ => None,
        },
        &|_| false,
        &mut head,
        &mut ev,
    );
    // first stores the head; second finds the head occupied -> no store
    assert_eq!(head, Some(100));
    assert_eq!(ev, vec![("store_head", 100), ("release_ref", 100), ("release_ref", 100)]);
    // already in list -> no store
    let mut head2 = None;
    let mut ev = vec![];
    gather_worker_results(1, &|| 10, &|_| Some(100), &|v| v == 100, &mut head2, &mut ev);
    assert_eq!(head2, None);
    assert_eq!(ev, vec![("release_ref", 100)]);
}

fn node(token: u64, first: &[u64], second: &[u64]) -> GraphNode {
    GraphNode { token, first: first.to_vec(), second: second.to_vec() }
}

#[test]
fn reach() {
    assert!(graph_reachable(true, &[]));
    assert!(!graph_reachable(false, &[]));
    // all neighbours of node 0 cover the graph
    let nodes = vec![node(1, &[2], &[3]), node(2, &[], &[]), node(3, &[], &[])];
    assert!(graph_reachable(false, &nodes));
    // expansion needed: 1 -> 2 -> 3
    let nodes = vec![node(1, &[2], &[]), node(2, &[3], &[]), node(3, &[], &[])];
    assert!(graph_reachable(false, &nodes));
    // disconnected node 3
    let nodes = vec![node(1, &[2], &[]), node(2, &[], &[]), node(3, &[], &[])];
    assert!(!graph_reachable(false, &nodes));
    // neighbour not a graph node is skipped
    let nodes = vec![node(1, &[9, 2], &[]), node(2, &[], &[])];
    assert!(graph_reachable(false, &nodes));
    // duplicate neighbour adds inflate the found size past the node count
    let nodes = vec![node(1, &[2, 2], &[]), node(2, &[], &[])];
    assert!(!graph_reachable(false, &nodes));
}
