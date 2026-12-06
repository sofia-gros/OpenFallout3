use crate::wv_b15_m32::*;

#[test]
fn scene_dispatch() {
    let mut entries = vec![
        DispatchEntry { kind: 0x10, flag: 9, inner_value: 1 },
        DispatchEntry { kind: 0x21, flag: 9, inner_value: 2 },
        DispatchEntry { kind: 0x40, flag: 9, inner_value: 3 },
        DispatchEntry { kind: 0x30, flag: 9, inner_value: 4 },
        DispatchEntry { kind: 0x77, flag: 9, inner_value: 5 },
    ];
    let mut ev = vec![];
    scene_update_dispatch(false, Some(1), &mut entries, 1, 2, &|_| true, &|_| false, &|v| v == 3, &|_| true, &mut ev);
    assert_eq!(entries[0].flag, 0);
    assert_eq!(entries[1].flag, 1);
    assert_eq!(entries[2].flag, 0);
    assert_eq!(entries[3].flag, 0);
    assert_eq!(entries[4].flag, 9); // unknown kind untouched
    assert_eq!(ev.iter().filter(|e| **e == "set_elem48").count(), 1);
    assert_eq!(ev.iter().filter(|e| **e == "set_elem38").count(), 2);
    // world flag set -> no owner -> all flags 1
    let mut ev = vec![];
    scene_update_dispatch(true, Some(1), &mut entries, 0, 0, &|_| panic!("a"), &|_| panic!("b"), &|_| panic!("c"), &|_| panic!("d"), &mut ev);
    assert!(entries.iter().all(|e| e.flag == 1));
}

#[test]
fn spans() {
    // nodes 0..=4, new at 1,2,4; infos split between 1 and 2
    let flags = [false, true, true, false, true];
    let mut ev = vec![];
    let spans = build_spans(0, 4, &flags, &|n| Some(n as u64), &|a, b| a == 1 && b == 2, &mut ev).unwrap();
    assert_eq!(
        spans,
        vec![
            Span { start: 0, end: 0, is_new: false },
            Span { start: 1, end: 2, is_new: true },
            Span { start: 3, end: 3, is_new: false },
            Span { start: 4, end: 4, is_new: true },
        ]
    );
    // split inside a run when infos differ and unlinked
    let flags = [true, true, true];
    let mut ev = vec![];
    let spans = build_spans(0, 2, &flags, &|n| Some(if n < 2 { 10 } else { 20 }), &|_, _| false, &mut ev).unwrap();
    assert_eq!(
        spans,
        vec![
            Span { start: 0, end: 1, is_new: true },
            Span { start: 2, end: 2, is_new: true },
        ]
    );
    // missing info fails
    let mut ev = vec![];
    assert_eq!(build_spans(0, 1, &[true, true], &|_| None, &|_, _| false, &mut ev), None);
    // no new nodes at all
    let mut ev = vec![];
    let spans = build_spans(2, 3, &[false, false], &|_| panic!("info"), &|_, _| false, &mut ev).unwrap();
    assert_eq!(spans, vec![Span { start: 2, end: 3, is_new: false }]);
}

#[test]
fn boundary() {
    let mut tris = vec![
        TriState { flags: 0x100, adjacent: [1, 0xffff, 2] },
        TriState { flags: 0b010, adjacent: [0, 3, 0xffff] },
        TriState { flags: 0, adjacent: [0, 0xffff, 0xffff] },
        TriState { flags: 0, adjacent: [0xffff; 3] },
    ];
    let mut bounds = vec![];
    collect_boundary_triangles(&mut tris, &[0], &mut bounds);
    // tri0 flag 0x100 cleared; edges: e0 -> tri1 (not overlapped/collected) collected; e1 invalid; e2 -> tri2 collected
    assert_eq!(tris[0].flags, 0);
    assert_eq!(bounds.len(), 2);
    assert_eq!(bounds[0].triangle, 1);
    assert_eq!(bounds[0].edge, [false, true, false]);
    assert_eq!(bounds[0].next, [0, 3, 0xffff]);
    assert_eq!(bounds[1].triangle, 2);
    assert_eq!(tris[1].flags & 0x100, 0x100);
    assert_eq!(tris[2].flags & 0x100, 0x100);
    // edge flag bit set on source skips: tri1 has bit1 set; overlapping [1] clears its 0x100 but keeps bits
    let mut bounds2 = vec![];
    collect_boundary_triangles(&mut tris, &[1], &mut bounds2);
    // tri1 edges: e0 -> tri0: tri0 not overlapped now, not in bounds2 -> collected
    assert!(bounds2.iter().any(|b| b.triangle == 0));
}
