use crate::band_a::Point3;
use crate::band_e2::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

#[test]
fn smooth_single_node() {
    let mut nodes = vec![SmoothNode {
        pos: Point3 { x: 5.0, y: 0.0, z: 0.0 },
        smoothed: Point3::default(),
        left: Point3 { x: 4.0, y: 0.0, z: 0.0 },
        right: Point3 { x: 6.0, y: 0.0, z: 0.0 },
    }];
    let mut closest = |l: Point3, _: Point3, _: Point3, _: Point3| l;
    let mut unitize = |p: &mut Point3| {
        let len = (p.x * p.x + p.y * p.y + p.z * p.z).sqrt();
        if len > 0.0 {
            p.x /= len;
            p.y /= len;
            p.z /= len;
        }
    };
    smooth_path(
        &mut nodes,
        Point3 { x: 0.0, y: 0.0, z: 0.0 },
        Point3 { x: 10.0, y: 0.0, z: 0.0 },
        0.0,
        &mut closest,
        &mut unitize,
    );
    assert!((nodes[0].smoothed.x - 4.02).abs() < 1e-6, "{}", nodes[0].smoothed.x);
}

#[test]
fn smooth_randomness_drift() {
    let mut nodes = vec![SmoothNode {
        pos: Point3 { x: 5.0, y: 0.0, z: 0.0 },
        smoothed: Point3::default(),
        left: Point3 { x: 4.0, y: 0.0, z: 0.0 },
        right: Point3 { x: 6.0, y: 0.0, z: 0.0 },
    }];
    let mut closest = |_: Point3, _: Point3, _: Point3, _: Point3| Point3 { x: 5.0, y: 0.0, z: 0.0 };
    let mut unitize = |_: &mut Point3| {};
    smooth_path(
        &mut nodes,
        Point3::default(),
        Point3 { x: 10.0, y: 0.0, z: 0.0 },
        -0.4,
        &mut closest,
        &mut unitize,
    );
    assert!((nodes[0].smoothed.x - 4.8).abs() < 1e-6, "{}", nodes[0].smoothed.x);
}

#[test]
fn replace_manager_trace() {
    let log = Log::new(vec![]);
    let mut current = Some(3usize);
    let mut close = |id: usize, a: i32| push(&log, format!("close{id},{a}"));
    let mut create = || {
        push(&log, "create".into());
        8usize
    };
    let mut open = |id: usize| push(&log, format!("open{id}"));
    replace_manager(&mut current, &mut close, &mut create, &mut open);
    assert_eq!(current, Some(8));
    assert_eq!(*log.borrow(), vec!["close3,1".to_string(), "create".to_string(), "open8".to_string()]);
}

#[allow(clippy::too_many_arguments)]
fn run_debug(
    log: &Log,
    values: &[i8],
    radius: f32,
    lookup_map: &[Option<(usize, u16)>],
) -> usize {
    let managers = vec![ManagerData {
        vertices: vec![
            Point3 { x: 0.0, y: 0.0, z: 0.0 },
            Point3 { x: 1.0, y: 0.0, z: 0.0 },
            Point3 { x: 0.0, y: 1.0, z: 0.0 },
        ],
        faces: vec![
            FaceData { indices: [0, 1, 2], flags: 0 },
            FaceData { indices: [0, 1, 2], flags: 0x20 },
        ],
    }];
    let next_id = RefCell::new(100usize);
    let mut new_id = || {
        let mut n = next_id.borrow_mut();
        *n += 1;
        *n
    };
    let mut create_node = |_: u16| new_id();
    let mut base = || push(log, "alphabase".into());
    let mut create_alpha = || new_id();
    let mut create_mat = || new_id();
    let mut set_diff = |_: usize, _: Point3| push(log, "diffuse".into());
    let mut set_op = |_: usize, v: f32| push(log, format!("opacity{v}"));
    let mut attach_prop = |_: usize, id: usize| push(log, format!("prop{id}"));
    let mut reserve = |n: usize| push(log, format!("reserve{n}"));
    let mut free_null = || push(log, "freenull".into());
    let map = RefCell::new(lookup_map.to_vec());
    let mut lookup = |i: u32| map.borrow()[i as usize];
    let mut tri = |a: Point3, _: Point3, _: Point3, c: Color4, _: i32| {
        push(log, format!("tri:{},{},{},{}", a.z, c.r, c.g, c.a));
        new_id()
    };
    let mut attach = |_: usize, id: usize, _: i32| push(log, format!("attach{id}"));
    let mut sphere = |_: f32, _: i32, _: Color4| {
        push(log, "sphere".into());
        new_id()
    };
    let mut set_pos = |_: usize, _: Point3| {};
    let mut bx = |_: f32, _: f32, _: f32, _: i32, _: i32, _: Color4| {
        push(log, "box".into());
        new_id()
    };
    let mut prep = |_: usize| push(log, "prep".into());
    let mut sys = |_: usize, _: i32, _: i32| push(log, "sys".into());
    let mut fa = |_: usize| push(log, "fina".into());
    let mut fb = |_: usize, _: f32| push(log, "finb".into());
    build_debug_node(
        values,
        radius,
        Point3 { x: 1.0, y: 2.0, z: 3.0 },
        0.75,
        2.0,
        1.0,
        3.0,
        &managers,
        &mut create_node,
        &mut base,
        &mut create_alpha,
        &mut create_mat,
        &mut set_diff,
        &mut set_op,
        &mut attach_prop,
        &mut reserve,
        &mut free_null,
        &mut lookup,
        &mut tri,
        &mut attach,
        &mut sphere,
        &mut set_pos,
        &mut bx,
        &mut prep,
        &mut sys,
        &mut fa,
        &mut fb,
    )
}

#[test]
fn debug_node_colours() {
    let log = Log::new(vec![]);
    // i0: mgr face0 (flags clear) value -10 -> red 1.0; i1: lookup none;
    // i2: face1 flags bit5 set -> skipped; i3: value 127 sentinel -> skipped after lookup
    run_debug(&log, &[-10, 0, 20, 127], 0.0, &[Some((0, 0)), None, Some((0, 1)), Some((0, 0))]);
    let l = log.borrow();
    assert!(l.contains(&"reserve14".to_string()), "{l:?}");
    assert_eq!(l.iter().filter(|s| *s == "freenull").count(), 4);
    let tris: Vec<&String> = l.iter().filter(|s| s.starts_with("tri:")).collect();
    assert_eq!(tris.len(), 1);
    assert_eq!(tris[0], "tri:5,1,0,0.75");
    assert!(!l.iter().any(|s| s == "sphere"));
    assert_eq!(l.last().unwrap(), "finb");
}

#[test]
fn debug_node_extra_block() {
    let log = Log::new(vec![]);
    run_debug(&log, &[0], 2.0, &[None]);
    let l = log.borrow();
    assert_eq!(l.iter().filter(|s| *s == "sphere").count(), 5);
    assert!(l.contains(&"box".to_string()));
    assert!(l.contains(&"prep".to_string()));
    assert!(l.contains(&"sys".to_string()));
}

#[allow(clippy::too_many_arguments)]
fn run_focus(
    log: &Log,
    ready: bool,
    flags: u32,
    with_sweep: bool,
) -> (Option<usize>, u8, ElemList) {
    let mut list = ElemList {
        data: if with_sweep { Some(vec![10, 11]) } else { None },
        count: if with_sweep { 2 } else { 0 },
        cap: 2,
    };
    let mut current = Some(77usize);
    let mut flag28 = 1u8;
    let mut convert = |v: f32| push(log, format!("convert{v}"));
    let mut init = || push(log, "init".into());
    let mut set_mode = |id: usize, m: i32| push(log, format!("mode{id},{m}"));
    let mut refresh = || push(log, "refresh".into());
    let mut move_to = |id: usize, _: Point3, c: bool| push(log, format!("moveto{id},{c}"));
    let mut after = || push(log, "after".into());
    let mut move_alt = |id: usize, _: Point3, b: bool| push(log, format!("movealt{id},{b}"));
    let mut fin = |id: usize, _: Point3| push(log, format!("final{id}"));
    let mut evalue = |id: usize| {
        push(log, format!("value{id}"));
        id as i32
    };
    let mut ekey = |id: usize| {
        push(log, format!("key{id}"));
        (id * 2) as i32
    };
    let mut find = |_: usize, key: i32| {
        push(log, format!("find{key}"));
        if key == 20 {
            Some(500usize)
        } else {
            None
        }
    };
    let mut apply = |id: usize, v: i32, b: i32| push(log, format!("apply{id},{v},{b}"));
    let mut free = || push(log, "freelist".into());
    let mut realloc = |n: u32, f: i32| push(log, format!("realloc{n},{f}"));
    let mut destroy = || push(log, "listdestroy".into());
    focus_change(
        42,
        Some(7),
        &mut list,
        Point3 { x: 1.0, y: 1.0, z: 1.0 },
        flags,
        ready,
        true,
        &mut current,
        Some(8),
        true,
        true,
        true,
        3,
        &mut convert,
        &mut init,
        &mut set_mode,
        &mut refresh,
        &mut move_to,
        &mut after,
        &mut move_alt,
        &mut fin,
        &mut evalue,
        &mut ekey,
        &mut find,
        &mut apply,
        &mut free,
        &mut realloc,
        &mut destroy,
        &mut flag28,
    );
    (current, flag28, list)
}

#[test]
fn focus_gate_off_only_clears_flag() {
    let log = Log::new(vec![]);
    let (_c, flag, _l) = run_focus(&log, false, 0b1010, false);
    assert_eq!(flag, 0);
    assert!(log.borrow().is_empty());
}

#[test]
fn focus_full_path() {
    let log = Log::new(vec![]);
    let (current, flag, list) = run_focus(&log, true, 0b1010, true);
    assert_eq!(current, Some(42));
    assert_eq!(flag, 0);
    // elem 10 found (key 20) -> applied; elem 11 not found -> kept
    assert_eq!(list.data, Some(vec![11]));
    assert_eq!(list.count, 1);
    let l = log.borrow();
    let expected_prefix: Vec<String> = [
        "convert0", "init", "mode8,7", "refresh", "moveto7,false", "after", "movealt7,true", "final7",
        "value10", "key10", "find20", "apply500,10,1", "value11", "key11", "find22", "freelist",
        "realloc1,1", "listdestroy",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(*l, expected_prefix);
}
