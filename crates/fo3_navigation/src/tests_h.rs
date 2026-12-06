use crate::band_b::HermitePoint;
use crate::band_h::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}
fn pt(x: f32, y: f32, z: f32) -> HermitePoint {
    HermitePoint { x, y, z }
}


#[test]
fn height_interp_cases() {
    // Entries word at index*4+3: bit 9 set -> flag 1.
    let mut nodes = vec![
        HeightNode {
            pos: pt(0.0, 0.0, 0.0),
            parent: 1,
            index: 0,
            mark: 9,
        },
        HeightNode {
            pos: pt(5.0, 0.0, 50.0),
            parent: 1,
            index: 0,
            mark: 9,
        },
        HeightNode {
            pos: pt(5.0, 0.0, 10.0),
            parent: 1,
            index: 0,
            mark: 9,
        },
        HeightNode {
            pos: pt(7.0, 0.0, 0.0),
            parent: 1,
            index: 0,
            mark: 9,
        },
        HeightNode {
            pos: pt(10.0, 0.0, 20.0),
            parent: 1,
            index: 0,
            mark: 9,
        },
    ];
    // Flags come from per-node load results keyed by node order in this seam:
    // node0 flag1, node1 flag0, node2 flag0, node3 flag1, node4 flag0.
    let flags_by_call = [true, false, false, true, false];
    let mut call = 0usize;
    let mut load = move |_: u32| {
        let f = flags_by_call[call];
        call += 1;
        let mut entries = vec![0u32; 4];
        entries[3] = if f { 1 << 9 } else { 0 };
        Some(entries)
    };
    height_interpolate(&mut nodes, pt(0.0, 0.0, 0.0), pt(10.0, 0.0, 100.0), &mut load);
    assert_eq!(nodes[0].pos.z, 0.0);
    assert_eq!(nodes[3].pos.z, 14.0);
    let marks: Vec<i32> = nodes.iter().map(|n| n.mark).collect();
    assert_eq!(marks, vec![0, 2, 1, 0, 2]);
}

#[test]
fn quad_node_cases() {
    let lg = log();
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let l = lg.clone();
    let mut factory = move |x: u16, y: u16, half: u32, p: bool| {
        l.borrow_mut().push(format!("child{x}:{y}:{half}:{p}"));
        QuadNode::default()
    };
    let node = quad_node_new(
        2,
        1,
        1,
        true,
        None,
        4,
        1,
        2.0,
        3.0,
        4.0,
        false,
        &mut scope_enter,
        &mut scope_exit,
        &mut factory,
    );
    assert!(node.initialized);
    assert!(node.within_max);
    assert_eq!(node.center, pt(8192.0, 8192.0, 0.0));
    assert!((node.radius - 5792.618).abs() < 0.01);
    assert!((node.split_distance - node.radius * 2.0).abs() < 1e-3);
    assert_eq!(node.morph_start, 1.17549435e-38f32);
    assert_eq!(node.morph_end, 3.402823466e+38f32);
    assert_eq!(node.parent_position, 0);
    let positions: Vec<i32> = node
        .children
        .iter()
        .map(|c| c.as_ref().unwrap().parent_position)
        .collect();
    assert_eq!(positions, vec![1, 3, 2, 4]);
    assert_eq!(
        *lg.borrow(),
        vec![
            "enter34",
            "child1:1:1:false",
            "child1:2:1:false",
            "child2:1:1:false",
            "child2:2:1:false",
            "exit"
        ]
    );

    // Leaf size (not > min) -> no children, split 0; parent morph factors.
    let mut factory2 = |_: u16, _: u16, _: u32, _: bool| -> QuadNode { panic!("no children") };
    let leaf = quad_node_new(
        1,
        0,
        0,
        false,
        Some(100.0),
        4,
        1,
        2.0,
        3.0,
        4.0,
        false,
        &mut |_| {},
        &mut || {},
        &mut factory2,
    );
    assert!(leaf.children.iter().all(|c| c.is_none()));
    assert_eq!(leaf.split_distance, 0.0);
    assert_eq!(leaf.morph_start, 300.0);
    assert_eq!(leaf.morph_end, 400.0);
}
