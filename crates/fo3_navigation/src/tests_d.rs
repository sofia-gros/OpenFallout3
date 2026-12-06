use crate::band_b::HermitePoint;
use crate::band_d::*;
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
fn fade_slot_paths() {
    let lg = log();
    let mut slot = FadeSlot {
        active: true,
        obj: None,
        obj_owner: 0,
        fade: 1.0,
        model: Some(5),
    };
    fade_slot_release(&mut slot, true, true, 0.25, &mut |_, _| panic!("no"), &mut |_, _| panic!("no"));
    assert_eq!(slot.fade, 1.0);

    let l = lg.clone();
    let mut notify = move |o: u32, obj: u32| l.borrow_mut().push(format!("ntf{o}:{obj}"));
    let l = lg.clone();
    let mut manager_call = move |a: i32, b: i32| l.borrow_mut().push(format!("mgr{a}:{b}"));
    slot.obj = Some(9);
    slot.obj_owner = 3;
    // Not forced, not busy: deactivate only.
    fade_slot_release(&mut slot, false, false, 0.25, &mut notify, &mut manager_call);
    assert!(!slot.active);
    assert_eq!(slot.fade, 0.25); // was 1.0 -> step value
    assert_eq!(slot.obj, Some(9));
    // Forced: full release.
    slot.fade = 0.5;
    fade_slot_release(&mut slot, true, false, 0.25, &mut notify, &mut manager_call);
    assert_eq!(slot.fade, 0.0);
    assert_eq!(slot.obj, None);
    assert_eq!(slot.model, None);
    assert_eq!(*lg.borrow(), vec!["ntf3:9", "mgr0:0"]);
}

#[test]
fn connection_build() {
    let lg = log();
    let mut adjacency = vec![0u16; 64];
    adjacency[1 * 8 + 2 + 3] = 7; // triangle 1, edge (1+1)%3=2 -> present
    let mut b = ConnectionBuilder {
        triangles: vec![TriangleRec {
            mesh: 10,
            triangle: 1,
            edge: 1,
        }],
        pair_triangles: vec![
            TriangleRec {
                mesh: 20,
                triangle: 0,
                edge: 0,
            },
            TriangleRec {
                mesh: 21,
                triangle: 0,
                edge: 0,
            },
        ],
        nodes: vec![NavNode::default()],
        node_connections: vec![NavNode::default()],
        contexts: vec![77],
        ..Default::default()
    };
    let mut make_node = || NavNode::default();
    let mut mesh_key = |m: u32| m + 1000;
    let l = lg.clone();
    let mut alloc = move |sz: u32, tag: u32| l.borrow_mut().push(format!("alloc{sz}:{tag}"));
    let mut normal_of = |mesh: u32, _: u16| {
        if mesh == 20 {
            pt(1.0, 0.0, 0.0)
        } else {
            pt(0.0, 1.0, 0.0)
        }
    };
    build_connection(
        &mut b,
        pt(1.0, 2.0, 3.0),
        0,
        &adjacency,
        9,
        &mut make_node,
        &mut mesh_key,
        &mut alloc,
        40,
        80,
        &mut normal_of,
    );
    assert_eq!(*lg.borrow(), vec!["alloc40:9", "alloc80:9"]);
    assert_eq!(b.nodes.len(), 2);
    assert_eq!(b.nodes[1].key, 1010);
    assert_eq!(b.nodes[1].triangle, 1);
    let link = &b.links[0];
    assert_eq!(link.previous, Some(0));
    assert_eq!(link.edge, 2);
    assert!(link.has_adjacency);
    assert_eq!(link.stack_depth, 0);
    let conn = &b.output[0];
    assert_eq!(conn.previous, Some(0));
    assert_eq!(conn.edge, 1);
    assert_eq!(conn.context, 77);
    // normal dot: n1=(1,0,0), n2=(0,1,0): 1*0 + 1*0 + 0*0 = 0
    assert_eq!(conn.normal_dot, 0.0);
    assert_eq!(b.nodes[1].connections, vec![0]);
    assert_eq!(b.node_connections[0].connections, vec![0]);
}

#[test]
fn copy_ctor_order() {
    let lg = log();
    let l = lg.clone();
    let mut base_copy = move || l.borrow_mut().push("base".into());
    let l = lg.clone();
    let mut copy_helper = move || l.borrow_mut().push("helper".into());
    covered_move_copy(&mut base_copy, &mut copy_helper);
    assert_eq!(*lg.borrow(), vec!["base", "helper"]);
}

#[test]
fn cell_refresh_b_cases() {
    let lg = log();
    let mut slot_a = Some(8u32);
    let mut slot_c = None;
    let mut task = None;
    let mut flags = [true; 4];
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let l = lg.clone();
    let mut make_task = move |o: u32, w: u32, x: i32, y: i32, lv: i32, f: u8, u: i32| {
        l.borrow_mut()
            .push(format!("task{o}:{w}:{x}:{y}:{lv}:{f}:{u}"));
        21
    };
    let l = lg.clone();
    let mut task_start = move |t: u32| l.borrow_mut().push(format!("start{t}"));
    cell_refresh_b(
        1,
        &mut slot_a,
        &mut slot_c,
        &mut task,
        &mut flags,
        &mut |_| 0,
        &mut scope_enter,
        &mut scope_exit,
        &mut |_, _| panic!("no"),
        &mut |_| panic!("no"),
        &mut make_task,
        &mut task_start,
        &mut || 1u8,
        55,
        2,
        3,
        4,
    );
    assert_eq!(flags, [false, false, false, false]);
    assert_eq!(task, Some(21));
    assert_eq!(*lg.borrow(), vec!["enter36", "task1:55:3:4:2:1:0", "start21", "exit"]);
}

#[test]
fn terrain_update_paths() {
    let lg = log();
    let mut o = TerrainOwner {
        level: 2,
        ref_level: 2,
        ref_world: 9,
        x: 1,
        y: 1,
        node: None,
        children: [false; 4],
    };
    let l = lg.clone();
    let mut scope_enter = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg.clone();
    let mut scope_exit = move || l.borrow_mut().push("exit".into());
    let mut inside = || true;
    let mut visible = || true;
    let l = lg.clone();
    let mut make_node = move |lv: u32, x: u16, y: u16, v: bool| {
        l.borrow_mut().push(format!("make{lv}:{x}:{y}:{v}"));
        TerrainNode {
            block: None,
            flag1: false,
            flag4: true,
            flag5: true,
        }
    };
    let l = lg.clone();
    let mut node_reload_a = move |_: &mut TerrainNode, w: u32, lv: u32, x: u16, y: u16| {
        l.borrow_mut().push(format!("relA{w}:{lv}:{x}:{y}"))
    };
    let l = lg.clone();
    let mut node_step = move |_: &mut TerrainNode| l.borrow_mut().push("step".into());
    terrain_update(
        &mut o,
        false,
        &mut scope_enter,
        &mut scope_exit,
        &mut inside,
        &mut visible,
        &mut make_node,
        &mut |_| panic!("no refresh"),
        &mut |_| panic!("no notify"),
        &mut node_reload_a,
        &mut |_, _, _, _, _| panic!("no reload B"),
        &mut node_step,
        &mut |_| panic!("no teardown"),
        &mut || panic!("no free"),
        &mut |_, _| panic!("no child"),
    );
    assert_eq!(*lg.borrow(), vec!["enter36", "make2:1:1:true", "relA9:2:1:1", "step", "exit"]);
    assert!(o.node.is_some());

    // Outside -> teardown + free.
    let lg2 = log();
    let l = lg2.clone();
    let mut scope_enter2 = move |c: i32| l.borrow_mut().push(format!("enter{c}"));
    let l = lg2.clone();
    let mut scope_exit2 = move || l.borrow_mut().push("exit".into());
    let l = lg2.clone();
    let mut teardown = move |_: &mut TerrainNode| l.borrow_mut().push("teardown".into());
    let l = lg2.clone();
    let mut free_node = move || l.borrow_mut().push("free".into());
    terrain_update(
        &mut o,
        false,
        &mut scope_enter2,
        &mut scope_exit2,
        &mut || false,
        &mut || panic!("no visible"),
        &mut |_, _, _, _| panic!("no make"),
        &mut |_| {},
        &mut |_| {},
        &mut |_, _, _, _, _| {},
        &mut |_, _, _, _, _| {},
        &mut |_| {},
        &mut teardown,
        &mut free_node,
        &mut |_, _| {},
    );
    assert!(o.node.is_none());
    assert_eq!(*lg2.borrow(), vec!["enter36", "teardown", "free", "exit"]);

    // Deeper level -> children only.
    let mut o2 = TerrainOwner {
        level: 3,
        ref_level: 2,
        ref_world: 9,
        x: 0,
        y: 0,
        node: None,
        children: [true, false, true, false],
    };
    let lg3 = log();
    let l = lg3.clone();
    let mut child_update = move |i: usize, f: bool| l.borrow_mut().push(format!("child{i}:{f}"));
    terrain_update(
        &mut o2,
        true,
        &mut |_| {},
        &mut || {},
        &mut || panic!("no"),
        &mut || panic!("no"),
        &mut |_, _, _, _| panic!("no"),
        &mut |_| {},
        &mut |_| {},
        &mut |_, _, _, _, _| {},
        &mut |_, _, _, _, _| {},
        &mut |_| {},
        &mut |_| {},
        &mut || {},
        &mut child_update,
    );
    assert_eq!(*lg3.borrow(), vec!["child0:true", "child2:true"]);
}

#[test]
fn smoother_cases() {
    // threshold exceeded at first step -> append edge 0; then goal.
    let mut s = Smoother {
        start: pt(0.0, 0.0, 0.0),
        goal: pt(9.0, 0.0, 0.0),
        tri_first_mesh: 1,
        tri_last_mesh: 2,
        edges: vec![
            SmoothEdge {
                position: pt(1.0, 0.0, 0.0),
                weight: 0.0,
                mesh_info: 10,
                special: None,
            },
            SmoothEdge {
                position: pt(2.0, 0.0, 0.0),
                weight: 0.0,
                mesh_info: 11,
                special: None,
            },
        ],
        output: Vec::new(),
    };
    // accumulated after edge0 = 1.0 > 0.5 -> append; index2==edgeCount: clear check.
    let mut clear_line = |a: i32, b: i32, _: HermitePoint, _: HermitePoint| {
        assert_eq!((a, b), (1, 1));
        true
    };
    smoother_finish(&mut s, 0.5, &mut clear_line);
    assert_eq!(s.output.len(), 3);
    assert_eq!(s.output[0], (pt(0.0, 0.0, 0.0), 1, false));
    assert_eq!(s.output[1], (pt(1.0, 0.0, 0.0), 10, true));
    assert_eq!(s.output[2], (pt(9.0, 0.0, 0.0), 2, false));

    // Clear line false -> append via the else path.
    let mut s2 = Smoother {
        start: pt(0.0, 0.0, 0.0),
        goal: pt(9.0, 0.0, 0.0),
        tri_first_mesh: 1,
        tri_last_mesh: 2,
        edges: vec![SmoothEdge {
            position: pt(1.0, 0.0, 0.0),
            weight: 1.0,
            mesh_info: 10,
            special: None,
        }],
        output: Vec::new(),
    };
    let mut clear_line2 = |_: i32, _: i32, _: HermitePoint, _: HermitePoint| false;
    smoother_finish(&mut s2, 100.0, &mut clear_line2);
    assert_eq!(s2.output.len(), 3);
    assert_eq!(s2.output[1], (pt(1.0, 0.0, 0.0), 10, true));
}
