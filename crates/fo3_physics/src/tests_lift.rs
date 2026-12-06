use crate::lift::*;
use std::collections::{HashMap, VecDeque};

const K: Consts = Consts {
    hk_to_ni: 2.0,
    ni_to_hk: 0.5,
    vel_z: 7.0,
    aabb_sentinel_min: 1e30,
    aabb_sentinel_max: -1e30,
};

#[derive(Default)]
struct Mock {
    log: Vec<String>,
    disabled: bool,
    body: Option<usize>,
    refr: Option<usize>,
    transforms: VecDeque<Transform4>,
    snap: Point3,
    types: Vec<i32>,
    collected: Option<Collected>,
    aabbs: HashMap<u32, Aabb>,
    own: Aabb,
    ready: bool,
    value: i32,
    wrapper_bodies: HashMap<usize, Option<usize>>,
    grow_to: u32,
}

fn tf(x: f32, y: f32, z: f32) -> Transform4 {
    Transform4 { trans: Vec4 { x, y, z, w: 0.0 }, ..Default::default() }
}

fn v4(x: f32, y: f32, z: f32) -> Vec4 {
    Vec4 { x, y, z, w: 0.0 }
}

impl Host for Mock {
    fn is_disabled(&mut self, _w: usize) -> bool {
        self.log.push("is_disabled".into());
        self.disabled
    }
    fn body_of(&mut self, _w: usize) -> Option<usize> {
        self.body
    }
    fn resolve_refr(&mut self, collidable_body: Option<usize>) -> Option<usize> {
        self.log.push(format!("resolve_refr_{collidable_body:?}"));
        self.refr
    }
    fn get_transform(&mut self, _w: usize) -> Transform4 {
        self.log.push("get_transform".into());
        self.transforms.pop_front().expect("transform queue")
    }
    fn matrix_convert(&mut self, _src: &Transform4) -> [f32; 9] {
        self.log.push("matrix_convert".into());
        [0.0; 9]
    }
    fn ground_snap(&mut self, _refr: Option<usize>, _from: Point3) -> Point3 {
        self.log.push("ground_snap".into());
        self.snap
    }
    fn constraint_count(&mut self, _body: usize) -> i32 {
        self.log.push("constraint_count".into());
        self.types.len() as i32
    }
    fn constraint_type(&mut self, _body: usize, index: i32) -> i32 {
        self.log.push(format!("constraint_type_{index}"));
        self.types[index as usize]
    }
    fn collect_entities(&mut self, _body: usize) -> Collected {
        self.log.push("collect".into());
        self.collected.take().expect("collected")
    }
    fn broadphase_aabb(&mut self, entity_handle: u32) -> Aabb {
        self.log.push(format!("aabb_{entity_handle}"));
        self.aabbs[&entity_handle]
    }
    fn set_position(&mut self, target: Option<usize>, v: Vec4) {
        self.log
            .push(format!("set_position_{target:?}_({},{},{},{})", v.x, v.y, v.z, v.w));
    }
    fn wrapper_body(&mut self, w: usize) -> Option<usize> {
        self.wrapper_bodies.get(&w).copied().flatten()
    }
    fn mark(&mut self, w: usize) {
        self.log.push(format!("mark_{w}"));
    }
    fn wake(&mut self, body: usize) {
        self.log.push(format!("wake_{body}"));
    }
    fn set_linear(&mut self, body: usize, v: Vec4) {
        self.log.push(format!("set_linear_{body}_({},{},{},{})", v.x, v.y, v.z, v.w));
    }
    fn set_angular(&mut self, body: usize, v: Vec4) {
        self.log.push(format!("set_angular_{body}_({},{},{},{})", v.x, v.y, v.z, v.w));
    }
    fn own_aabb(&mut self, _w: usize) -> Aabb {
        self.log.push("own_aabb".into());
        self.own
    }
    fn refr_ready(&mut self, _r: usize) -> bool {
        self.log.push("refr_ready".into());
        self.ready
    }
    fn refr_value(&mut self, _r: usize) -> i32 {
        self.log.push("refr_value".into());
        self.value
    }
    fn refr_resolve(&mut self, _r: usize, value: i32) -> i32 {
        self.log.push(format!("refr_resolve_{value}"));
        value + 1
    }
    fn refr_notify(&mut self, _r: usize, value: i32) {
        self.log.push(format!("refr_notify_{value}"));
    }
    fn grow_out(&mut self, element_size: u32) -> u32 {
        self.log.push(format!("grow_{element_size}"));
        self.grow_to
    }
    fn free_local(&mut self, bytes: u32, memory_class: u32) {
        self.log.push(format!("free_{bytes}_{memory_class}"));
    }
}

fn base_mock() -> Mock {
    let mut m = Mock::default();
    m.body = Some(7);
    m.snap = Point3 { x: 11.0, y: 22.0, z: 33.0 };
    m.transforms.push_back(tf(5.0, 10.0, 15.0));
    m.own = Aabb { min: v4(0.0, 0.0, -3.0), max: v4(0.0, 0.0, 5.0) };
    m.wrapper_bodies.insert(1, Some(7));
    m
}

#[test]
fn null_wrapper_returns_silently() {
    let mut m = base_mock();
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, None, &mut out);
    assert!(m.log.is_empty());
    assert!(out.items.is_empty());
}

#[test]
fn disabled_wrapper_returns_after_check() {
    let mut m = base_mock();
    m.disabled = true;
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert_eq!(m.log, ["is_disabled"]);
}

#[test]
fn unconstrained_lift_arithmetic() {
    // Precondition: body present, zero constraints, snap (11,22,33),
    // own AABB z in [-3, 5]. Derivation in MAPPING.md.
    let mut m = base_mock();
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert_eq!(
        m.log,
        [
            "is_disabled",
            "resolve_refr_Some(7)",
            "get_transform",
            "matrix_convert",
            "ground_snap",
            "constraint_count",
            "own_aabb",
            "set_position_Some(1)_(5.5,11,24.5,0)",
            "mark_1",
            "wake_7",
            "set_linear_7_(0,0,7,0)",
            "mark_1",
        ]
    );
    assert!(out.items.is_empty());
}

#[test]
fn all_type_11_stays_unconstrained() {
    // Precondition: two constraints, both type 11.
    let mut m = base_mock();
    m.types = vec![11, 11];
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert_eq!(
        m.log.iter().filter(|s| s.starts_with("constraint_type")).count(),
        2
    );
    assert!(m.log.iter().any(|s| s == "own_aabb"));
    assert!(!m.log.iter().any(|s| s == "collect"));
}

#[test]
fn scan_breaks_before_third_fetch() {
    // Precondition: types [11, 3, 3]; the third is never fetched.
    let mut m = base_mock();
    m.types = vec![11, 3, 3];
    m.collected = Some(Collected { entities: vec![], heap_capacity: None });
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert_eq!(
        m.log.iter().filter(|s| s.starts_with("constraint_type")).count(),
        2
    );
    assert!(m.log.iter().any(|s| s == "collect"));
    assert!(!m.log.iter().any(|s| s == "own_aabb"));
}

fn constrained_mock() -> Mock {
    let mut m = base_mock();
    m.types = vec![3];
    m.transforms.push_back(tf(100.0, 100.0, 100.0));
    m.transforms.push_back(tf(100.0, 100.0, 100.0));
    let e1 = Entity { handle: 36, user_data: Some(1) };
    let e2 = Entity { handle: 40, user_data: Some(2) };
    m.aabbs.insert(36, Aabb { min: v4(-1.0, -2.0, -3.0), max: v4(4.0, 5.0, 6.0) });
    m.aabbs.insert(40, Aabb { min: v4(0.0, -10.0, 2.0), max: v4(3.0, 3.0, 20.0) });
    m.collected = Some(Collected { entities: vec![e1, e2], heap_capacity: Some(4) });
    m.wrapper_bodies.insert(2, Some(8));
    m.refr = Some(9);
    m.ready = true;
    m.value = 41;
    m
}

#[test]
fn constrained_group_lift_and_notify_order() {
    // Preconditions and derivation in MAPPING.md: offset.z becomes 26,
    // p = (201,202,226), SetPositionNi = (100.5,101,113).
    let mut m = constrained_mock();
    let mut out = OutArray::new(8);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    // Only the other wrapper's entity is appended.
    assert_eq!(out.items.len(), 1);
    assert_eq!(out.items[0].handle, 40);
    // Both wrappers repositioned, self first.
    let pos: Vec<&String> =
        m.log.iter().filter(|s| s.starts_with("set_position")).collect();
    assert_eq!(
        pos,
        [
            "set_position_Some(1)_(100.5,101,113,0)",
            "set_position_Some(2)_(100.5,101,113,0)"
        ]
    );
    // Linear and angular helpers run for both, in order.
    assert!(m.log.iter().any(|s| s == "set_linear_8_(0,0,7,0)"));
    assert!(m.log.iter().any(|s| s == "set_angular_8_(0,0,0,0)"));
    assert!(m.log.iter().any(|s| s == "set_angular_7_(0,0,0,0)"));
    // Broadphase AABBs fetched in entity order.
    let aabbs: Vec<&String> = m.log.iter().filter(|s| s.starts_with("aabb_")).collect();
    assert_eq!(aabbs, ["aabb_36", "aabb_40"]);
    // Notify (resolved 42) precedes the local-array free (16 bytes, class 0x17=23).
    let notify = m.log.iter().position(|s| s == "refr_notify_42").unwrap();
    let free = m.log.iter().position(|s| s == "free_16_23").unwrap();
    assert!(notify < free);
    assert_eq!(m.log.last().unwrap(), "free_16_23");
    assert!(!m.log.iter().any(|s| s == "own_aabb"));
}

#[test]
fn append_grows_out_array_once() {
    // Precondition: out is at capacity when the append happens.
    let mut m = base_mock();
    m.types = vec![3];
    m.transforms.push_back(tf(100.0, 100.0, 100.0));
    let e = Entity { handle: 36, user_data: Some(2) };
    m.aabbs.insert(36, Aabb { min: v4(0.0, 0.0, 0.0), max: v4(1.0, 1.0, 1.0) });
    m.collected = Some(Collected { entities: vec![e], heap_capacity: None });
    m.wrapper_bodies.insert(2, Some(8));
    m.grow_to = 4;
    let mut out = OutArray::new(0);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert_eq!(m.log.iter().filter(|s| s == &"grow_4").count(), 1);
    assert_eq!(out.items.len(), 1);
    assert_eq!(out.capacity, 4);
    // No heap capacity reported: no free call.
    assert!(!m.log.iter().any(|s| s.starts_with("free_")));
}

#[test]
fn absent_refr_skips_notify_but_still_frees() {
    let mut m = constrained_mock();
    m.refr = None;
    let mut out = OutArray::new(8);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert!(!m.log.iter().any(|s| s.starts_with("refr_")));
    assert_eq!(m.log.last().unwrap(), "free_16_23");
}

#[test]
fn no_body_takes_unconstrained_path() {
    // Precondition: wrapper without a body; canon UB recorded in MAPPING.md,
    // model treats the constraint count as zero.
    let mut m = base_mock();
    m.body = None;
    m.wrapper_bodies.insert(1, None);
    let mut out = OutArray::new(4);
    reposition_0056dba0(&mut m, &K, Some(1), &mut out);
    assert!(m.log.iter().any(|s| s == "resolve_refr_None"));
    assert!(!m.log.iter().any(|s| s == "constraint_count"));
    assert!(m.log.iter().any(|s| s == "own_aabb"));
    // No body: velocity helper no-ops after the set-position call.
    assert!(!m.log.iter().any(|s| s.starts_with("set_linear")));
}
