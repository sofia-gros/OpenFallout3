use crate::wv_b15_m32::TriState;
use crate::wv_b15_m34::*;

#[test]
fn grow_c() {
    let mut a = GrowArrayC { data: vec![], size: 0, capacity: 0 };
    let mut ev = vec![];
    assert_eq!(grow_slot_c(&mut a, &mut ev), 0);
    assert_eq!(a.capacity, 4);
    assert_eq!(ev, vec!["allocate"]);
    a.size = 4;
    let mut ev = vec![];
    assert_eq!(grow_slot_c(&mut a, &mut ev), 4);
    assert_eq!(a.capacity, 8);
    assert_eq!(ev, vec!["resize"]);
}

#[test]
fn obstacle_geometry() {
    let mut ev = vec![];
    let (verts, edges) = build_obstacle_geometry(
        [0.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        (0.0, 5.0),
        [100.0, 0.0, 0.0],
        &|h, a, b| {
            assert_eq!(h, 5.0);
            assert!(a && !b);
            0x1234
        },
        &|p| p,
        &|_, _, _| None,
        &|p| (p[0] as u32) + (p[1] as u32),
        &|idx| [idx as f32, 0.0, 0.0],
        &|_| true,
        &mut ev,
    );
    assert_eq!(verts.len(), 4);
    assert!(verts.iter().all(|v| v.on_obstacle && v.in_overlapped));
    // corner 1 = (min.x, max.y, min.z) = (0,10,0), translated to (100,10,0) -> index 110
    assert_eq!(verts[1].index, 110);
    // mesh vertices are (index, 0, 0): edges between consecutive indices have XY length 0 or 10
    // edge 0: verts 0 (idx 0) -> 1 (idx 10): length 10 -> squared 100 > 64 -> flagged
    assert!(edges[0].has_obstacle);
    assert_eq!(edges[0].flags, 0x1234);
}

#[test]
fn undo() {
    let mut portal = PortalSwap { removed: vec![50], added: vec![] };
    let mut tris = vec![
        TriState { flags: 0x20 | 0x100 | (2 << 13), adjacent: [0; 3] },
        TriState { flags: 0, adjacent: [0; 3] },
        TriState { flags: 0, adjacent: [0; 3] },
    ];
    let bounds = vec![UndoBounds { triangle: 0, edge: [true, false, true], link: [7, 8, 9] }];
    let mut ev = vec![];
    let ok = apply_undo(
        &[(50, 60)],
        &mut portal,
        &mut tris,
        &[0],
        &bounds,
        (1, 2),
        &[(2, 900)],
        &mut ev,
    );
    assert!(ok);
    // swap (50,60): reverse old = 60 not in removed [50] -> added; reverse new = 50 -> already in removed (unique, no dup)
    assert_eq!(portal.added, vec![60]);
    assert_eq!(portal.removed, vec![50]);
    // tri0: 0x20 cleared then bounds restore: 0x100 cleared, edges set bits 0 and 2, links set
    assert_eq!(tris[0].adjacent, [7, 8, 9]);
    assert_eq!(tris[0].flags & 0b101, 0b101);
    assert_eq!(tris[0].flags & 0x100, 0);
    // count field: was 2 -> decremented to 1
    assert_eq!((tris[0].flags >> 13) & 7, 1);
    // added range sets 0x20 on tris 1,2
    assert_eq!(tris[1].flags & 0x20, 0x20);
    assert_eq!(tris[2].flags & 0x20, 0x20);
    assert!(ev.contains(&("map_restore", 902)));
    assert!(ev.contains(&("set_state", 3)));
}
