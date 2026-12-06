use crate::wv_b15_m1::TokenLists;
use crate::wv_b15_m9::*;

#[test]
fn drain() {
    let mut nodes = vec![(10u64, 2u32), (11, 0), (12, 1)];
    let mut ev = vec![];
    drain_owner(&mut nodes, &|c| *c -= 1, 7, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("deallocate_node", 10),
            ("deallocate_node", 11),
            ("deallocate_node", 12),
            ("deallocate_array", 0),
            ("tls_free", 7),
        ]
    );
    assert!(nodes.iter().all(|n| n.1 == 0));
}

#[test]
fn collect() {
    let mut out = CollectArray::default();
    let mut ev = vec![];
    // no world
    assert!(!collect_cells(None, 0.0, 0.0, [0.0; 3], [0.0; 3], &|_, _| None, &mut out, false, &mut ev));
    // world flagged: added whole
    let mut out = CollectArray::default();
    let mut ev = vec![];
    assert!(collect_cells(Some((9, 1)), 0.0, 0.0, [0.0; 3], [0.0; 3], &|_, _| None, &mut out, false, &mut ev));
    assert_eq!(out.items, vec![9]);
    // scan: ref at origin cell (0,0); cell (0,0) kind 6 overlapping -> added; kind 5 skipped; far cell box not overlapping
    let mut out = CollectArray::default();
    let mut ev = vec![];
    let ok = collect_cells(
        Some((9, 0)),
        100.0,
        100.0,
        [0.0, 0.0, 0.0],
        [100.0, 100.0, 10.0],
        &|x, y| {
            if (x, y) == (0, 0) {
                Some((50, 6))
            } else if (x, y) == (1, 0) {
                Some((51, 5))
            } else {
                None
            }
        },
        &mut out,
        false,
        &mut ev,
    );
    assert!(ok);
    assert_eq!(out.items, vec![50]);
}

#[test]
fn entries_and_dispatch() {
    let mut ev = vec![];
    let (data, size, last) = clear_entries(true, 2, true, &mut ev);
    assert_eq!((data, size, last), (false, 0, 0));
    assert_eq!(ev, vec!["reset_entry", "reset_entry", "release_data"]);
    let mut ev = vec![];
    let (data, size, last) = clear_entries(true, 2, false, &mut ev);
    assert_eq!((data, size, last), (true, 0, 2));
    let mut ev = vec![];
    assert!(!dispatch_request(3, &|| None, &|_| 0, &|_| true, &mut ev));
    assert!(ev.is_empty());
    let mut ev = vec![];
    assert!(dispatch_request(3, &|| Some(1), &|_| 2, &|i| i == 2, &mut ev));
    assert_eq!(ev, vec!["release_finder"]);
    let mut ev = vec![];
    assert!(!dispatch_request(3, &|| Some(1), &|_| 5, &|_| true, &mut ev));
    assert_eq!(ev, vec!["release_finder"]);
}

fn real_cas(slot: &mut Option<usize>, new: Option<usize>, expected: Option<usize>) -> Option<usize> {
    let previous = *slot;
    if previous == expected {
        *slot = new;
    }
    previous
}

#[test]
fn enqueue_simple() {
    // queue with a dummy head node 0 as tail
    let mut queue = QueueState { nodes: vec![QueueNode { next: None, data: 0 }], tail: Some(0) };
    let mut hazard = None;
    let mut ev = vec![];
    enqueue(&mut queue, &mut hazard, 42, &real_cas, &mut ev);
    assert_eq!(queue.tail, Some(1));
    assert_eq!(queue.nodes[0].next, Some(1));
    assert_eq!(queue.nodes[1].data, 42);
    assert_eq!(hazard, None);
    assert_eq!(ev, vec!["tag_enter", "on_enqueue", "tag_exit"]);
    // second enqueue
    let mut ev = vec![];
    enqueue(&mut queue, &mut hazard, 43, &real_cas, &mut ev);
    assert_eq!(queue.nodes[1].next, Some(2));
    assert_eq!(queue.tail, Some(2));
}

#[test]
fn enqueue_lagging_tail() {
    // tail points at node 0 but node 0 already has a next (lagging tail):
    // the loop first helps swing the tail, then links.
    let mut queue = QueueState {
        nodes: vec![
            QueueNode { next: Some(1), data: 0 },
            QueueNode { next: None, data: 1 },
        ],
        tail: Some(0),
    };
    let mut hazard = None;
    let mut ev = vec![];
    enqueue(&mut queue, &mut hazard, 42, &real_cas, &mut ev);
    assert_eq!(queue.nodes[1].next, Some(2));
    assert_eq!(queue.tail, Some(2));
    assert_eq!(ev, vec!["tag_enter", "on_enqueue", "tag_exit"]);
}

#[test]
fn dual_clear() {
    let mut first = ObjectArray { data: vec![Some(1)], capacity: 1 };
    let mut second = ObjectArray { data: vec![Some(7), None, Some(8)], capacity: 3 };
    let mut ev = vec![];
    assert!(clear_owner_arrays(&mut first, &mut second, &mut ev));
    assert_eq!(
        ev,
        vec![
            ("destroy_object", 7),
            ("destroy_object", 8),
            ("release_array", 0),
            ("release_array", 0),
        ]
    );
    assert!(first.data.is_empty() && second.data.is_empty());
}

#[test]
fn probes_variant() {
    let mut lists = TokenLists { list_a: vec![], list_b: vec![10], list_c: vec![] };
    let mut ev = vec![];
    process_input_probes(0x1c, &|| false, 10, 77, &|_| false, &|_| false, &mut lists, &mut ev);
    assert_eq!(ev, vec!["process_form", "remove_from_b", "add_to_c"]);
    assert!(lists.list_b.is_empty());
    assert_eq!(lists.list_c, vec![77]);
    // hits: release only
    let mut ev = vec![];
    process_input_probes(0x10, &|| true, 10, 77, &|_| true, &|_| true, &mut lists, &mut ev);
    assert_eq!(ev, vec!["release_result"]);
}
