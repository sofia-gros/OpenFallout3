use crate::wv_b35::m4::*;

#[test]
fn constructs() {
    let mut events = Vec::new();
    world_construct(&mut events);
    assert_eq!(events.len(), 5);
    let mut base = Vec::new();
    let state = action_construct(2.5, 0x77, &mut base);
    assert_eq!(base, vec![0x16]);
    assert_eq!(state.scale, [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(state.kind, 6);
}

#[test]
fn pair_array_loop() {
    let mut items = vec![
        PairItem { key: 5, klass: 100 },
        PairItem { key: 0, klass: 200 },
        PairItem { key: 7, klass: 300 },
    ];
    let mut events = Vec::new();
    let result = pair_array_process(
        &mut items,
        (11, 22, 33),
        &|klass| klass == 300,
        &|key| (key * 1000) as usize,
        &mut events,
    );
    assert_eq!(result, 0);
    assert_eq!(items.len(), 2);
    assert_eq!(items[1].klass, 7000);
}

#[test]
fn fixup_append_chain() {
    let mut sections = vec![(0, 40, 0), (0, 90, 0)];
    section_fixup(&mut sections);
    assert_eq!(sections, vec![(40, 40, 40), (90, 90, 90)]);
    let mut items = Vec::new();
    target_append(&mut items, 3);
    assert_eq!(items, vec![3]);
    let mut nodes = vec![
        ChainNode { value: 0, next: 1 },
        ChainNode { value: 0, next: -1 },
    ];
    let mut events = Vec::new();
    chain_update(&mut nodes, 0, Some(55), &mut events);
    assert_eq!(nodes[0].value, 55);
    assert_eq!(nodes[1].value, 55);
    assert_eq!(events.len(), 1);
}

#[test]
fn contact_pair_paths() {
    let mut first = vec![Contact { key: 1, distance: 10.0 }];
    let mut second = vec![Contact { key: 2, distance: 10.5 }];
    let mut processed = Vec::new();
    contact_pair(&mut first, &mut second, 1.0, false, 100, 200, 0.5, &mut processed);
    assert_eq!(processed.len(), 1);
    assert_eq!(first[0].distance, 5.0);
    let mut two = vec![Contact::default(), Contact::default()];
    let mut processed2 = Vec::new();
    contact_pair(&mut two, &mut second, 1.0, false, 100, 200, 0.5, &mut processed2);
    assert!(processed2.is_empty());
}

#[test]
fn writer_result_inverted() {
    let mut events = Vec::new();
    let extras = vec![10usize, 20, 0, 99];
    assert_eq!(object_write(Some(&extras), Some(7), 42, true, &mut events), 0);
    assert_eq!(object_write(None, None, 42, false, &mut events), 1);
}

#[test]
fn offset_cross_bounds() {
    let mut out = Vec::new();
    offset_copy(&[[1.0, 2.0, 3.0, 4.0]], &mut out, [10.0, 20.0, 30.0, 40.0]);
    assert_eq!(out, vec![[11.0, 22.0, 33.0, 44.0]]);
    let rows = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0, 0.0],
    ];
    let crossed = row_cross(&rows, 0, 1, 3, 8.0);
    assert_eq!(crossed[3], 0.0);
    let bounds = compute_bounds(&[[1.0, 5.0, 2.0, 9.0], [3.0, 1.0, 4.0, 8.0]]).unwrap();
    assert_eq!(bounds.0, [1.0, 1.0, 2.0, 9.0]);
    assert_eq!(bounds.1, [3.0, 5.0, 4.0, 9.0]);
    assert!(compute_bounds(&[]).is_none());
}
