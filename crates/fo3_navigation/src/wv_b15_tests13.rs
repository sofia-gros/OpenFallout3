use crate::wv_b15_m13::*;

#[test]
fn compare_entries() {
    let e = |kind, order| OrderEntry { kind, order };
    let idx = &|_: &OrderEntry| 0;
    let mut ev = vec![];
    assert_eq!(entry_compare(&e(0x40, 0), &e(0x40, 0), idx, false, &mut ev), 0);
    assert_eq!(entry_compare(&e(0x40, 0), &e(0x10, 0), idx, false, &mut ev), -1);
    assert_eq!(entry_compare(&e(0x30, 0), &e(0x10, 0), idx, false, &mut ev), 1);
    assert_eq!(entry_compare(&e(0x30, 0), &e(0x30, 0), idx, false, &mut ev), 0);
    assert_eq!(entry_compare(&e(0x10, 5), &e(0x20, 0), idx, false, &mut ev), 1);
    assert_eq!(entry_compare(&e(0x10, 5), &e(0x11, 2), idx, false, &mut ev), 3);
    assert_eq!(entry_compare(&e(0x11, 0), &e(0x30, 0), idx, false, &mut ev), -1);
    assert_eq!(entry_compare(&e(0x20, 0), &e(0x10, 0), idx, false, &mut ev), -1);
    assert_eq!(entry_compare(&e(0x20, 0), &e(0x40, 0), idx, false, &mut ev), 1);
    // within 0x20: second index - first index
    let mut ev = vec![];
    let r = entry_compare(&e(0x20, 0), &e(0x21, 0), &|en| en.order, true, &mut ev);
    assert_eq!(r, 0);
    let first = OrderEntry { kind: 0x20, order: 3 };
    let second = OrderEntry { kind: 0x20, order: 10 };
    let mut ev = vec![];
    let r = entry_compare(&first, &second, &|en| en.order, true, &mut ev);
    assert_eq!(r, 7);
    assert_eq!(ev, vec!["context_acquire", "context_release"]);
    // no context -> 0
    let mut ev = vec![];
    assert_eq!(entry_compare(&first, &second, &|en| en.order, false, &mut ev), 0);
    // unknown kinds -> 0
    let mut ev = vec![];
    assert_eq!(entry_compare(&e(0x50, 0), &e(0x10, 0), idx, false, &mut ev), 0);
    assert_eq!(entry_compare(&e(0x10, 0), &e(0x50, 0), idx, false, &mut ev), 0);
}

#[test]
fn avoid() {
    // no nodes: center stays at origin, radius 0
    let (center, radius) = avoid_center(&[], [0.0; 3], [0.0; 3]);
    assert_eq!(center, [0.0; 3]);
    assert_eq!(radius, 0.0);
    // one sphere node
    let node = AvoidNode { point: [2.0, 0.0, 0.0], point2: [0.0; 3], radius: 3.0, cost: 2.0, kind: 0 };
    let (center, radius) = avoid_center(&[node], [9.0; 3], [0.0; 3]);
    assert_eq!(center, [2.0, 0.0, 0.0]);
    assert_eq!(radius, 3.0);
    // cylinder: query beyond the end -> point2
    let node = AvoidNode { point: [0.0, 0.0, 0.0], point2: [1.0, 0.0, 0.0], radius: 1.0, cost: 1.0, kind: 1 };
    let (center, _) = avoid_center(&[node], [5.0, 0.0, 0.0], [0.0; 3]);
    assert_eq!(center, [1.0, 0.0, 0.0]);
    // cylinder: query before start -> point
    let (center, _) = avoid_center(&[node], [-5.0, 0.0, 0.0], [0.0; 3]);
    assert_eq!(center, [0.0, 0.0, 0.0]);
    // cylinder: interior projection: segment (0,0,0)-(2,0,0), query (1, 5, 0): dot = 2, len 2
    // unit (1,0,0) * 2 / 2 = (1,0,0)
    let node = AvoidNode { point: [0.0, 0.0, 0.0], point2: [2.0, 0.0, 0.0], radius: 1.0, cost: 1.0, kind: 1 };
    let (center, _) = avoid_center(&[node], [1.0, 5.0, 0.0], [0.0; 3]);
    assert!((center[0] - 1.0).abs() < 1e-6);
}

fn real_cas(slot: &mut Option<usize>, new: Option<usize>, expected: Option<usize>) -> Option<usize> {
    let previous = *slot;
    if previous == expected {
        *slot = new;
    }
    previous
}

#[test]
fn dequeue_cases() {
    // empty queue: head node with no next
    let mut q = DequeueState {
        nodes: vec![DequeueNode { next: None, data: 0 }],
        head: Some(0),
        tail: Some(0),
        threshold: 2,
        retired: vec![],
        retired_head: None,
    };
    let (mut h0, mut h1) = (None, None);
    let mut ev = vec![];
    assert_eq!(dequeue(&mut q, &mut h0, &mut h1, &real_cas, &mut ev), None);
    assert_eq!(h0, None);

    // one item
    let mut q = DequeueState {
        nodes: vec![
            DequeueNode { next: Some(1), data: 0 },
            DequeueNode { next: None, data: 42 },
        ],
        head: Some(0),
        tail: Some(0),
        threshold: 2,
        retired: vec![],
        retired_head: None,
    };
    let (mut h0, mut h1) = (None, None);
    let mut ev = vec![];
    assert_eq!(dequeue(&mut q, &mut h0, &mut h1, &real_cas, &mut ev), Some(42));
    assert_eq!(q.head, Some(1));
    assert_eq!(q.nodes[1].data, 0);
    assert_eq!(q.retired, vec![0]);
    assert_eq!(ev, vec!["on_dequeue"]);

    // lagging tail: head == tail with a next -> help swing, then dequeue
    let mut q = DequeueState {
        nodes: vec![
            DequeueNode { next: Some(1), data: 0 },
            DequeueNode { next: None, data: 7 },
        ],
        head: Some(0),
        tail: Some(0),
        threshold: 1,
        retired: vec![],
        retired_head: None,
    };
    let (mut h0, mut h1) = (None, None);
    let mut ev = vec![];
    assert_eq!(dequeue(&mut q, &mut h0, &mut h1, &real_cas, &mut ev), Some(7));
    assert_eq!(ev, vec!["on_dequeue", "prune_retired"]);
}

#[test]
fn tracker() {
    // model at origin * ~7 = 0; entry far away, old -> process
    let entry = TrackEntry { model_position: [0.0; 3], position: [10.0, 0.0, 0.0], updated_at: 0 };
    let links = vec![(Some(entry), true), (None, false)];
    let mut counts = vec![0];
    let mut ev = vec![];
    scan_tracker(&links, 0.5, 1000, &mut counts, &|_| 0, &mut ev);
    // delay = 500; now-updated = 1000 >= 500; dist2 = 100 > 25 -> process; lease destroys at 0
    assert_eq!(ev, vec![("retain", 0), ("process", 0), ("destroy", 0)]);
    // fresh entry: no process
    let entry = TrackEntry { model_position: [0.0; 3], position: [10.0, 0.0, 0.0], updated_at: 900 };
    let links = vec![(Some(entry), true), (None, false)];
    let mut counts = vec![2];
    let mut ev = vec![];
    scan_tracker(&links, 0.5, 1000, &mut counts, &|_| 0, &mut ev);
    assert_eq!(ev, vec![("retain", 0)]);
    // close entry: no process
    let entry = TrackEntry { model_position: [1.0, 0.0, 0.0], position: [7.1, 0.0, 0.0], updated_at: 0 };
    let links = vec![(Some(entry), false)];
    let mut counts = vec![2];
    let mut ev = vec![];
    scan_tracker(&links, 0.5, 1000, &mut counts, &|_| 0, &mut ev);
    assert_eq!(ev, vec![("retain", 0)]);
}

#[test]
fn transfer() {
    let mut ev = vec![];
    assert!(!transfer_target(None, Some(2), true, &[], 0, 9, &|_| None, &mut ev));
    assert!(!transfer_target(Some(1), None, true, &[], 0, 9, &|_| None, &mut ev));
    // flag clear and no zero field -> false
    let mut ev = vec![];
    assert!(!transfer_target(Some(1), Some(2), false, &[1, 2], 55, 9, &|_| None, &mut ev));
    assert!(ev.is_empty());
    // flag clear with zero field; group present
    let mut ev = vec![];
    assert!(transfer_target(Some(1), Some(2), false, &[1, 0], 55, 9, &|_| Some(3), &mut ev));
    assert_eq!(
        ev,
        vec![
            ("get_list", 0),
            ("list_add", 2),
            ("get_list", 0),
            ("list_add", 1),
            ("set_a", 1),
            ("set_b", 1),
            ("set_a_saved", 2),
            ("set_b_node", 2),
            ("notify", 9),
        ]
    );
    // flag set skips the scan; no group
    let mut ev = vec![];
    assert!(transfer_target(Some(1), Some(2), true, &[], 55, 9, &|_| None, &mut ev));
    assert_eq!(ev.len(), 5);
}
