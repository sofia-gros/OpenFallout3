// Trace-derived expectations (part B), written from the canon traces before implementation.
use fo3_gamebryo_core::reatk_b1_aa0000d::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000d::Pt;

#[test]
fn bound_geometry_lines() {
    let center = Pt::new(1.0, 2.0, 3.0);
    let axes = [Pt::new(1.0, 0.0, 0.0), Pt::new(0.0, 1.0, 0.0), Pt::new(0.0, 0.0, 1.0)];
    let mut lines = GeomArrays::new(24, 24, 24);
    let mut tris = GeomArrays::new(36, 36, 36);
    fill_bound_geometry(center, (2.0, 3.0, 4.0), axes, [0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], &mut lines, &mut tris);
    assert_eq!(lines.position, center);
    assert_eq!(tris.position, center);
    // corner0 = center+(2,3,4)=(3,5,7); corner1 = center+(2,3,-4)=(3,5,-1)
    // edge0 = (0,1): v0 = corner0-center = (2,3,4); v1 = corner1-center = (2,3,-4)
    assert_eq!(lines.vertices[0], Pt::new(2.0, 3.0, 4.0));
    assert_eq!(lines.vertices[1], Pt::new(2.0, 3.0, -4.0));
    assert_eq!(lines.flags[0], true);
    assert_eq!(lines.flags[1], false);
    // face0 = (2,3,1): indices are identity 0,1,2
    assert_eq!(tris.indices[0..3], [0, 1, 2]);
    // tri vertex0 = corner2-center; corner2 = center+(2,-3,4) -> (2,-3,4)
    assert_eq!(tris.vertices[0], Pt::new(2.0, -3.0, 4.0));
}

#[test]
fn cylinder_counts_and_first_points() {
    let mut made: Option<CylinderData> = None;
    let result = make_cylinder(1.0, 1.0, 2.0, 2, 1, Some([1.0, 0.0, 0.0, 1.0]), |d| {
        made = Some(d);
        55
    }, |_id, _name| {}, |_id| {});
    assert_eq!(result, 55);
    let d = made.unwrap();
    // strip = 2*2+2 = 6; rows=1 -> 6 vertices; lengths=[6]
    assert_eq!(d.lengths, vec![6]);
    assert_eq!(d.points.len(), 6);
    // col0: sine=0, cosine=1 -> point (0, 1, 0); second point (0,1,2)
    assert_eq!(d.points[0], Pt::new(0.0, 1.0, 0.0));
    assert_eq!(d.points[1], Pt::new(0.0, 1.0, 2.0));
    // uv first (0,1), second (0, 0) since vStep=1
    assert_eq!(d.uvs[0], (0.0, 1.0));
    assert_eq!(d.uvs[1], (0.0, 0.0));
    assert_eq!(d.indices, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(d.create_triples, (4, 1));
}

#[test]
fn polygon_square_triangulation() {
    // convex square (0,0),(1,0),(1,1),(0,1) in trace point type (x,y)
    let mut w = PolygonWork {
        points: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        concave: None,
        triangles: None,
        triangle_count: 0,
        cleared: false,
    };
    let mut shapes = 0;
    w.triangulate(
        | | { shapes += 1; 10 },
        |_g| 20,
        |_root, _shape| {},
        |_found| {},
    );
    assert_eq!(shapes, 1);
    assert_eq!(w.triangle_count, 2);
    assert_eq!(w.triangles.as_ref().unwrap().len(), 6);
    assert!(w.cleared);
}

#[test]
fn state_register_callback() {
    let mut got: Option<(i32, i32)> = None;
    let s = StateValue::new(99, |code, id| got = Some((code, id)));
    assert_eq!(s.value, 0);
    assert_eq!(got, Some((9, 99)));
    assert_eq!(s.id, 99);
}

#[test]
fn arrow_short_no_shaft() {
    // start=(0,0,0) end=(1,0,0): length 1; tip=width*6=6 -> length stays 0, tip=1; no shaft
    let mut attached: Vec<i32> = Vec::new();
    let root = make_arrow(
        Pt::new(0.0, 0.0, 0.0), Pt::new(1.0, 0.0, 0.0), 1.0, 2.0,
        None, None, 0.001,
        |_z| 100,
        |_s, _e, _w, _h| -1,
        |_n, _v, _c, _t, _i| 200,
        |_id| {},
        |_root, child| attached.push(*child),
        || vec![0u16; 24],
    );
    assert_eq!(root, 100);
    assert_eq!(attached, vec![200]);
}

#[test]
fn arrow_long_has_shaft() {
    let mut attached: Vec<i32> = Vec::new();
    let root = make_arrow(
        Pt::new(0.0, 0.0, 0.0), Pt::new(10.0, 0.0, 0.0), 1.0, 2.0,
        Some([1.0, 0.0, 0.0, 1.0]), None, 0.001,
        |_z| 100,
        |_s, _e, _w, _h| 150,
        |_n, _v, _c, _t, _i| 200,
        |_id| {},
        |_root, child| attached.push(*child),
        || vec![0u16; 24],
    );
    assert_eq!(root, 100);
    assert_eq!(attached, vec![150, 200]);
}

#[test]
fn scissor_cases() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c) = (log.clone(), log.clone(), log.clone());
    apply_scissor(ScissorRect { left: 0, top: 0, right: 0, bottom: 0 },
        move |s, v| a.borrow_mut().push(format!("rs{}:{}", s, v)),
        move |_r| b.borrow_mut().push("rect".into()),
        move || c.borrow_mut().push("base".into()));
    assert_eq!(*log.borrow(), vec!["base"]);
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c) = (log.clone(), log.clone(), log.clone());
    apply_scissor(ScissorRect { left: 2, top: 0, right: 3, bottom: 0 },
        move |s, v| a.borrow_mut().push(format!("rs{}:{}", s, v)),
        move |_r| b.borrow_mut().push("rect".into()),
        move || c.borrow_mut().push("base".into()));
    assert_eq!(*log.borrow(), vec!["rs174:1", "rect", "base", "rs174:0"]);
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let (a, b, c) = (log.clone(), log.clone(), log.clone());
    apply_scissor(ScissorRect { left: 0, top: 0, right: 0, bottom: 5 },
        move |s, v| a.borrow_mut().push(format!("rs{}:{}", s, v)),
        move |_r| b.borrow_mut().push("rect".into()),
        move || c.borrow_mut().push("base".into()));
    assert_eq!(*log.borrow(), vec!["base"]);
}

#[test]
fn link_load_found_and_missing() {
    let mut registered: Vec<i32> = Vec::new();
    load_link(7, true, |id| if id == 7 { Some(42) } else { None }, |o| registered.push(o), || {}, || 7);
    assert_eq!(registered, vec![42]);
    let mut registered: Vec<i32> = Vec::new();
    load_link(0, true, |_id| Some(42), |o| registered.push(o), || {}, || 0);
    assert!(registered.is_empty());
    load_link(7, false, |_id| Some(42), |o| registered.push(o), || {}, || 7);
    assert!(registered.is_empty());
}

#[test]
fn forward_type_gate() {
    // chain contains target id 5
    let obj = ForwardObject { chain: vec![1, 5, 9], payload_key: Some(3) };
    let mut sent: Vec<i32> = Vec::new();
    let ok = try_forward(Some(&obj), 5, true, |key| if key == 3 { Some(8) } else { None }, |_o| sent.push(1));
    assert!(ok);
    assert_eq!(sent, vec![1]);
    // chain without target
    let obj2 = ForwardObject { chain: vec![1, 2], payload_key: Some(3) };
    assert!(!try_forward(Some(&obj2), 5, true, |_key| Some(8), |_o| {}));
    // no object
    assert!(!try_forward(None, 5, true, |_key| Some(8), |_o| {}));
    // lookup misses
    let obj3 = ForwardObject { chain: vec![5], payload_key: Some(3) };
    assert!(!try_forward(Some(&obj3), 5, true, |_key| None, |_o| {}));
}

#[test]
fn sphere_structure() {
    let mut caps: Vec<(u16, u16)> = Vec::new();
    let mut sides: Vec<(u16, u16, u16)> = Vec::new();
    let root = make_sphere(2.0, 4, 3, None, 6.283185307179586,
        |_z| 1, |_id, _n| {},
        |vc, tri, _v, _n2, _c, _u, _i| { caps.push((vc, tri)); 2 },
        |vc, tris, bands, _v, _n2, _c, _u, _s, _i| { sides.push((vc, tris, bands)); 3 },
        |_id| {}, |_r, _c| {});
    assert_eq!(root, 1);
    // cap vertices: 2 poles + 4 + 4 = 10; cap triangles: index count = (3*(4-1)+3)*2 = 24 -> /3 = 8
    assert_eq!(caps, vec![(10, 8)]);
    // bands = 3-2 = 1; side vertices = 1 * (2*(4+1)) = 10; tris param = 1*(4*2)=8; bands=1
    assert_eq!(sides, vec![(10, 8, 1)]);
}

#[test]
fn register_key_paths() {
    let mut arr = PtrArrayState { base: Vec::new(), max: 0, size: 0, esize: 0, grow_by: 1 };
    let mut inserts: Vec<(i32, u32)> = Vec::new();
    // map present, reader does not contain, handle found and map finds -> wrapped object stored
    let ok = register_key(7, Some(1), &mut arr,
        |_k| false,
        |_k| Some((11, 21)),
        |_m, _k| true,
        |v| v + 1000,
        |_o, _k| {},
        |k, idx| inserts.push((k, idx)),
        |_k| false);
    assert!(ok);
    assert_eq!(arr.base, vec![Some(1021)]);
    assert_eq!(inserts, vec![(7, 0)]);
    // already contained -> false, no insert
    let ok2 = register_key(7, Some(1), &mut arr,
        |_k| true, |_k| None, |_m, _k| false, |v| v, |_o, _k| {}, |_k, _i| {}, |_k| false);
    assert!(!ok2);
    assert_eq!(arr.size, 1);
    // no map -> base fallback result
    let ok3 = register_key(7, None, &mut arr,
        |_k| false, |_k| None, |_m, _k| false, |v| v, |_o, _k| {}, |_k, _i| {}, |_k| true);
    assert!(ok3);
}

#[test]
fn geometry_command_single() {
    // neighbor type 2 (!=1) -> single emission: commands [8, 0], one record filled
    let polys = vec![
        PolyInfo { kind: 0, neighbors: [Some(1), None, None, None] },
        PolyInfo { kind: 2, neighbors: [None, None, None, None] },
    ];
    let mut st = GeomCommandState { records: Vec::new(), record_capacity: 4, commands: Vec::new(), command_capacity: 4, record_count: 0, command_count: 0 };
    emit_geometry_commands(&mut st, &polys, 0, Pt::new(0.0, 0.0, 0.0),
        |_p, _o| [Pt::new(0.0, 0.0, 0.0), Pt::new(1.0, 0.0, 0.0), Pt::new(0.0, 1.0, 0.0), Pt::new(0.0, 0.0, 1.0)],
        |_a, _b, _c| (Pt::new(0.0, 0.0, 1.0), 0.0));
    assert_eq!(st.commands, vec![8, 0]);
    assert_eq!(st.record_count, 1);
    assert_eq!(st.command_count, 2);
}

#[test]
fn geometry_command_quad() {
    // type 1, neighbor at side index 1 also type 1, same classification -> quad path
    let polys = vec![
        PolyInfo { kind: 1, neighbors: [None, Some(1), None, None] },
        PolyInfo { kind: 1, neighbors: [None, None, None, None] },
    ];
    let mut st = GeomCommandState { records: Vec::new(), record_capacity: 8, commands: Vec::new(), command_capacity: 16, record_count: 0, command_count: 0 };
    emit_geometry_commands(&mut st, &polys, 0, Pt::new(0.0, 0.0, 0.0),
        |_p, _o| [Pt::new(0.0, 0.0, 0.0), Pt::new(1.0, 0.0, 0.0), Pt::new(0.0, 1.0, 0.0), Pt::new(0.0, 0.0, 1.0)],
        |_a, _b, _c| (Pt::new(0.0, 0.0, 1.0), 0.0));
    assert_eq!(st.commands, vec![4, 8, 0, 8, 1, 5, 8, 2, 8, 3, 6, 6]);
    assert_eq!(st.record_count, 4);
    // record2 clear bit: side=1, index1=1 -> bit 2 cleared from 0x3f -> 0x3b
    assert_eq!(st.records[2].mask, 0x3b);
    // record3: bit flips 2->3 -> 0x37
    assert_eq!(st.records[3].mask, 0x37);
}
