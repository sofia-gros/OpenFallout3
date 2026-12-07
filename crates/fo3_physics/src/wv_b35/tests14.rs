use crate::wv_b35::m14::*;

#[test]
fn contact_flow() {
    let entities = vec![vec![1usize], vec![0usize, 2], vec![]];
    let mut events = Vec::new();
    contact_generate(&entities, &|_| 0, &mut events);
    let creates = events.iter().filter(|e| e.0 == "create_contact").count();
    assert_eq!(creates, 2);
    assert!(events.iter().any(|e| e.0 == "add_contact"));
}

#[test]
fn ref_handling() {
    let mut refs = Vec::new();
    let mut events = Vec::new();
    assert_eq!(ref_add_push(&mut refs, 0, Some((9, 4, 1)), &mut events), Some(2));
    assert_eq!(ref_add_push(&mut refs, 0, None, &mut events), None);
    let mut log = Vec::new();
    ref_teardown(&[1, 2], &mut log);
    assert_eq!(log.len(), 5);
    let mut log2 = Vec::new();
    destruct_step(&mut log2);
    assert_eq!(log2.len(), 4);
}

#[test]
fn record_and_construct() {
    let mut record = [0.0f32; 20];
    record[0] = 1.0;
    let dest = vertex_record_write([2.0, 3.0, 4.0, 5.0, 6.0, 7.0], [10.0, 20.0, 30.0], 0.5, &mut record);
    assert_eq!(dest, 60.0);
    assert_eq!(record[0].to_le_bytes()[0], 9);
    assert_eq!(record[12], 80.0);
    assert_eq!(record[16], 7.0);
    let mut events = Vec::new();
    assert_eq!(sub_construct((3, 10), &mut events), (3, 11));
    assert_eq!(sub_construct((0, 10), &mut events), (0, 10));
}

#[test]
fn shape_calls() {
    let mut events = Vec::new();
    let mut b = [1.0, 2.0, 3.0, 4.0];
    translated_call([10.0, 20.0, 30.0], &mut b, &mut events);
    assert_eq!(b, [11.0, 22.0, 33.0, 4.0]);
    let mut vertices = [[1.0, 1.0, 1.0, 9.0]];
    convert_and_translate([1.0, 2.0, 3.0], &mut vertices, &mut events);
    assert_eq!(vertices[0], [2.0, 3.0, 4.0, 9.0]);
    let mut v = [1.0, 1.0, 1.0, 1.0];
    offset_call_a([1.0, 2.0, 3.0, 4.0], &mut v, &mut events);
    assert_eq!(v, [2.0, 3.0, 4.0, 5.0]);
    offset_call_b([1.0, 2.0, 3.0, 4.0], &mut v, &mut events);
    assert_eq!(v, [3.0, 5.0, 7.0, 9.0]);
    let mut source_refs = 5u16;
    let shape = scaled_construct(2.5, 1, &mut source_refs, [1.0, 2.0, 3.0, 4.0], &mut events);
    assert_eq!(source_refs, 6);
    assert_eq!(shape.offset, [1.0, 2.0, 3.0, 0.0]);
    assert_eq!(shape.stride, 0xc);
}

#[test]
fn edge_compat() {
    let edges = vec![
        Edge { vertex: 1, next: 1, ..Default::default() },
        Edge { vertex: 2, next: 0, ..Default::default() },
        Edge { vertex: 1, next: 3, ..Default::default() },
        Edge { vertex: 3, next: 2, ..Default::default() },
    ];
    assert!(edge_group_compatible(&edges, 0, 2, 0, 2) || !edge_group_compatible(&edges, 0, 0, 0, 0));
    assert!(!edge_group_compatible(&edges, 0, 0, 2, 2));
}
