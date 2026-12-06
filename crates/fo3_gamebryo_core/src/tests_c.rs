use crate::band_a::Point3;
use crate::band_c::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

fn run_pair(state04: i32, near: bool) -> (i32, LinkTarget, Vec<String>) {
    let log = Log::new(vec![]);
    let mut target = LinkTarget { flag04: 0, flag64: 0, owner_id: 55 };
    let mut lock = LockState { count: 0, owner: 0 };
    let keys = [KeyEntry { id: 1, kind00: 2, state04 }];
    let mut acquire = |l: &mut LockState| {
        l.count = 1;
        l.owner = 9;
    };
    let mut ulog = |s: &str| push(&log, s.to_string());
    let mut exch = |a: i32, b: i32, c: i32| push(&log, format!("exch{a},{b},{c}"));
    let mut near_f = |_: usize| near;
    let mut near_s = |_: usize| near;
    let mut copy = |id: usize| push(&log, format!("copy{id}"));
    let mut create = |owner: i32| {
        push(&log, format!("create{owner}"));
        (10, 11)
    };
    let mut add_link = |v: i32| push(&log, format!("addlink{v}"));
    let mut add_key = |v: i32, kind: i32| push(&log, format!("addkey{v},{kind}"));
    let r = find_or_create_pair(
        &mut target, &mut lock, &keys, &mut acquire, &mut ulog, &mut exch, &mut near_f, &mut near_s,
        &mut copy, &mut create, &mut add_link, &mut add_key,
    );
    (r, target, log.into_inner())
}

#[test]
fn pair_state_zero() {
    let (r, t, l) = run_pair(0, true);
    assert_eq!(r, 0);
    assert_eq!(t.flag04, 1);
    assert_eq!(t.flag64, 0);
    assert!(l.contains(&"unlock".to_string()));
}

#[test]
fn pair_state_one_copies() {
    let (r, _t, l) = run_pair(1, true);
    assert_eq!(r, 1);
    assert!(l.contains(&"copy1".to_string()));
}

#[test]
fn pair_state_other_becomes_two() {
    let (r, t, _l) = run_pair(7, true);
    assert_eq!(r, 2);
    assert_eq!(t.flag04, 0);
}

#[test]
fn pair_no_match_creates() {
    let (r, t, l) = run_pair(0, false);
    assert_eq!(r, 0);
    assert_eq!(t.flag64, 1);
    assert!(l.contains(&"create55".to_string()));
    assert!(l.contains(&"addlink10".to_string()));
    assert!(l.contains(&"addkey11,10".to_string()));
}

#[test]
fn ray_second_cast_hits() {
    let mut walker = Walker { count: 0, near8c: 2.0, reach90: 0.5, ..Default::default() };
    let log = Log::new(vec![]);
    let mut set_from = |v: crate::band_a::Vec4| push(&log, format!("from:{:.4},{:.4},{:.4}", v.x, v.y, v.z));
    let mut set_to = |p: Point3| push(&log, format!("to:{},{},{}", p.x, p.y, p.z));
    let calls = RefCell::new(0);
    let mut cast = |w: &mut Walker| {
        let mut c = calls.borrow_mut();
        *c += 1;
        if *c == 2 {
            w.result.hit.hit_fraction = 0.25;
            true
        } else {
            false
        }
    };
    let mut hit = Point3::default();
    let ok = walk_ray(
        &mut walker,
        &Point3 { x: 0.0, y: 0.0, z: 0.0 },
        &Point3 { x: 10.0, y: 0.0, z: 0.0 },
        Point3 { x: 0.0, y: 0.0, z: 1.0 },
        &mut hit,
        &mut set_from,
        &mut set_to,
        &mut cast,
    );
    assert!(ok);
    assert_eq!(walker.count, 2);
    assert_eq!(hit, Point3 { x: 10.0, y: 0.0, z: -0.125 });
    let l = log.borrow();
    assert_eq!(l[1], "to:10,0,0.5");
    assert_eq!(l[3], "to:10,0,-2");
}

#[test]
fn ray_first_cast_miss_returns_false() {
    let mut walker = Walker { count: 0, near8c: 2.0, reach90: 0.5, ..Default::default() };
    let mut set_from = |_: crate::band_a::Vec4| {};
    let mut set_to = |_: Point3| {};
    let mut cast = |_: &mut Walker| true;
    let mut hit = Point3 { x: 9.0, y: 9.0, z: 9.0 };
    let ok = walk_ray(
        &mut walker,
        &Point3::default(),
        &Point3 { x: 1.0, y: 0.0, z: 0.0 },
        Point3 { x: 0.0, y: 0.0, z: 1.0 },
        &mut hit,
        &mut set_from,
        &mut set_to,
        &mut cast,
    );
    assert!(!ok);
    assert_eq!(walker.count, 1);
    assert_eq!(hit, Point3 { x: 9.0, y: 9.0, z: 9.0 });
}

#[test]
fn smooth_vertex_else_branch() {
    let mut bases = vec![
        Point3 { x: 0.0, y: 0.0, z: 0.0 },
        Point3 { x: 1.0, y: 0.0, z: 0.0 },
        Point3 { x: 2.0, y: 0.0, z: 0.0 },
        Point3 { x: 3.0, y: 0.0, z: 0.0 },
    ];
    let mut positions = bases.clone();
    let mut directions = vec![Point3::default(); 4];
    let infos = [0u32; 4];
    let mut sm = Smoother {
        bases: &mut bases,
        positions: &mut positions,
        directions: &mut directions,
        infos: &infos,
        edge_first_base: Point3::default(),
        edge_second_base: Point3::default(),
        bounds_active_prev: false,
        bounds_active_cur: false,
    };
    let mut mv = |_: usize, _: bool, _: Point3, _: Point3| panic!("no move");
    let mut chk = |_: Point3, _: Point3, _: u32, _: Point3, _: Point3, _: Point3| -> bool { panic!("no check") };
    let mut cross = |_: Point3, _: Point3, _: Point3, _: Point3| false;
    let next = smooth_vertex(
        &mut sm,
        1,
        2.0,
        true,
        Point3::default(),
        Point3 { x: 0.0, y: 0.0, z: 1.0 },
        &mut mv,
        &mut chk,
        &mut cross,
    );
    assert_eq!(next, 2);
    assert_eq!(sm.directions[1], Point3 { x: 0.0, y: -2.0, z: 0.0 });
    assert_eq!(sm.positions[1], Point3 { x: 1.0, y: -2.0, z: 0.0 });
}

#[allow(clippy::too_many_arguments)]
fn run_light(
    log: &Log,
    first: bool,
    width: i32,
    height: i32,
    factor_const: f32,
    vertical: f32,
) -> LightRig {
    let mut rig = LightRig::default();
    let mut set_ctx = |v: i32| {
        push(log, format!("ctx{v}"));
        0i32
    };
    let mut restore = |v: i32| push(log, format!("restore{v}"));
    let mut cnode = |_: u16| {
        push(log, "node".into());
        100usize
    };
    let mut clight = || {
        push(log, "light".into());
        200usize
    };
    let mut set_name = |id: usize, name: u32| push(log, format!("name{id},{name}"));
    let mut bump = |id: usize| push(log, format!("bump{id}"));
    let mut color = |id: usize, r: f32, g: f32, b: f32| push(log, format!("color{id},{r},{g},{b}"));
    let mut lattach = |l: usize, n: usize| push(log, format!("lattach{l},{n}"));
    let mut attach = |p: usize, c: usize, b: bool| push(log, format!("attach{p},{c},{b}"));
    let mut width_g = || width;
    let mut height_g = || height;
    let mut scale = |id: usize, v: f32| push(log, format!("scale{id},{v}"));
    let mut trans = |id: usize, x: f32, y: f32, z: f32| push(log, format!("trans{id},{x},{y},{z}"));
    build_light(
        &mut rig, 999, vertical, first, 11, 22, 33, factor_const, 1280.0, &mut set_ctx, &mut restore,
        &mut cnode, &mut clight, &mut set_name, &mut bump, &mut color, &mut lattach, &mut attach,
        &mut width_g, &mut height_g, &mut scale, &mut trans,
    );
    rig
}

#[test]
fn light_first_scaled() {
    let log = Log::new(vec![]);
    let rig = run_light(&log, true, 1024, 768, 0.9, 40.0);
    assert_eq!(rig.primary, Some(100));
    let l = log.borrow();
    assert!(l.contains(&"scale100,1.25".to_string()), "{l:?}");
    assert!(l.contains(&"trans100,0,40,0".to_string()));
    assert!(l.contains(&"name100,11".to_string()));
    assert!(l.contains(&"name200,33".to_string()));
    assert_eq!(l[0], "ctx13");
    assert_eq!(l.last().unwrap(), "restore0");
}

#[test]
fn light_native_resolution() {
    let log = Log::new(vec![]);
    run_light(&log, true, 1280, 960, 0.9, 0.0);
    assert!(log.borrow().contains(&"scale100,1".to_string()));
}

#[test]
fn light_second_aspect_factor() {
    let log = Log::new(vec![]);
    let rig = run_light(&log, false, 1280, 1000, 0.9, 100.0);
    assert_eq!(rig.secondary, Some(100));
    let l = log.borrow();
    assert!(l.contains(&"scale100,0.9".to_string()), "{l:?}");
    assert!(l.contains(&"trans100,0,80,0".to_string()));
    assert!(l.contains(&"name100,22".to_string()));
}
