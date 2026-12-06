// Tests for 0x009c9120; expected values written from the MAPPING derivation
// table (trace only) before the implementation was run.
use crate::sc_vec::*;
use crate::sc_closest::*;
use crate::sc_process::*;
use std::cell::RefCell;
use std::rc::Rc;

fn ident() -> Transform {
    Transform { cols: [Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0),
                       Vec4::new(0.0,0.0,1.0,0.0)], translation: Vec4::default() }
}
fn approx(a: f32, b: f32) -> bool { (a - b).abs() < 1e-6 }

#[test]
fn transform_point_scales_and_translates() {
    let t = Transform { cols: [Vec4::new(2.0,0.0,0.0,0.0), Vec4::new(0.0,2.0,0.0,0.0),
                               Vec4::new(0.0,0.0,2.0,0.0)], translation: Vec4::new(10.0,0.0,0.0,0.0) };
    assert_eq!(transform_point(&t, &Vec4::new(1.0,0.0,0.0,99.0)), Vec4::new(12.0,0.0,0.0,0.0));
}

#[test]
fn perpendicular_cases() {
    assert_eq!(perpendicular(&Vec4::new(3.0,1.0,2.0,0.0)), Vec4::new(2.0,0.0,-3.0,0.0));
    assert_eq!(perpendicular(&Vec4::new(3.0,2.0,1.0,0.0)), Vec4::new(2.0,-3.0,0.0,0.0));
    assert_eq!(perpendicular(&Vec4::new(0.0,3.0,0.0,0.0)), Vec4::new(0.0,0.0,-3.0,0.0));
}

#[test]
fn closest_hit_simple() {
    let mut seam = |_: &Vec4, _: &Vec4, _: &Vec4| Vec4::new(0.5,0.0,0.0,0.0);
    let cp = get_closest_point(&Vec4::default(), 0.5,
        &[Vec4::new(0.5,0.0,0.0,0.0), Vec4::new(2.0,0.0,0.0,0.0)], 0.5,
        &ident(), 0.1, &mut seam).unwrap();
    assert_eq!(cp.normal, Vec4::new(-1.0,0.0,0.0,-0.5));
    assert_eq!(cp.position, Vec4::new(0.0,0.0,0.0,0.0));
}

#[test]
fn closest_hit_w_scaling() {
    let mut seam = |_: &Vec4, _: &Vec4, _: &Vec4| Vec4::default();
    let cp = get_closest_point(&Vec4::new(0.0,3.0,4.0,10.0), 2.0,
        &[Vec4::default(), Vec4::new(1.0,0.0,0.0,0.0)], 3.0,
        &ident(), 1.0, &mut seam).unwrap();
    assert!(approx(cp.normal.x,0.0) && approx(cp.normal.y,0.6) && approx(cp.normal.z,0.8));
    assert_eq!(cp.normal.w, 0.0);
    assert!(approx(cp.position.y,1.8) && approx(cp.position.z,2.4) && approx(cp.position.w,6.0));
    assert_eq!(cp.position.x, 0.0);
}

#[test]
fn closest_hit_zero_distance() {
    let mut seam = |_: &Vec4, _: &Vec4, _: &Vec4| Vec4::new(1.0,1.0,1.0,0.0);
    let cp = get_closest_point(&Vec4::new(1.0,1.0,1.0,0.0), 0.25,
        &[Vec4::default(), Vec4::new(0.0,3.0,0.0,0.0)], 0.75,
        &ident(), 0.5, &mut seam).unwrap();
    assert_eq!(cp.normal, Vec4::new(0.0,0.0,-1.0,-1.0));
    assert_eq!(cp.position, Vec4::new(1.0,1.0,0.25,0.0));
}

#[test]
fn closest_miss_boundary_and_far() {
    let mut seam = |_: &Vec4, _: &Vec4, _: &Vec4| Vec4::new(1.0,0.0,0.0,0.0);
    assert!(get_closest_point(&Vec4::default(), 0.5,
        &[Vec4::default(), Vec4::new(2.0,0.0,0.0,0.0)], 0.5,
        &ident(), 0.0, &mut seam).is_none());
    let mut seam2 = |_: &Vec4, _: &Vec4, _: &Vec4| Vec4::new(2.0,0.0,0.0,0.0);
    assert!(get_closest_point(&Vec4::default(), 0.5,
        &[Vec4::default(), Vec4::new(3.0,0.0,0.0,0.0)], 0.5,
        &ident(), 0.1, &mut seam2).is_none());
}

#[test]
fn closest_seam_receives_world_capsule_points() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let s2 = seen.clone();
    let mut seam = move |_: &Vec4, b0: &Vec4, b1: &Vec4| { s2.borrow_mut().push((*b0, *b1)); Vec4::new(12.0,0.0,0.0,0.0) };
    let t = Transform { cols: [Vec4::new(2.0,0.0,0.0,0.0), Vec4::new(0.0,2.0,0.0,0.0),
                               Vec4::new(0.0,0.0,2.0,0.0)], translation: Vec4::new(10.0,0.0,0.0,0.0) };
    let _ = get_closest_point(&Vec4::default(), 0.5,
        &[Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0)], 0.5,
        &t, 0.1, &mut seam);
    let v = seen.borrow();
    assert_eq!(v[0], (Vec4::new(12.0,0.0,0.0,0.0), Vec4::new(10.0,2.0,0.0,0.0)));
}

fn run_process(id: u16, hit: bool, add_ret: u16) -> (SphereCapsuleAgent, CollisionOutput, Vec<String>) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let e1 = events.clone(); let e2 = events.clone(); let e3 = events.clone();
    let mut timer = move |s: &'static str| e1.borrow_mut().push(s.to_string());
    let mut seam = move |_: &Vec4, _: &Vec4, _: &Vec4|
        if hit { Vec4::new(0.5,0.0,0.0,0.0) } else { Vec4::new(9.0,0.0,0.0,0.0) };
    let mut add = move |_: &ContactPoint| { e2.borrow_mut().push("add".to_string()); add_ret };
    let mut rem = move |id: u16| e3.borrow_mut().push(format!("remove{}", id));
    let mut agent = SphereCapsuleAgent { contact_point_id: id };
    let mut out = CollisionOutput::new(4);
    process_collision(&mut agent, &Vec4::default(), 0.5,
        &[Vec4::new(0.5,0.0,0.0,0.0), Vec4::new(2.0,0.0,0.0,0.0)], 0.5,
        &ident(), 0.1, &mut out, &mut timer, &mut seam, &mut add, &mut rem);
    let ev = events.borrow().clone();
    (agent, out, ev)
}

#[test]
fn process_hit_new_id() {
    let (agent, out, ev) = run_process(0xffff, true, 42);
    assert_eq!(out.first_free, 1);
    assert_eq!(out.points[0].contact_point_id, 42);
    assert_eq!(agent.contact_point_id, 42);
    assert_eq!(ev, vec!["TtSphereCapsule", "add", "Et"]);
}

#[test]
fn process_hit_existing_id() {
    let (agent, out, ev) = run_process(7, true, 99);
    assert_eq!(out.first_free, 1);
    assert_eq!(out.points[0].contact_point_id, 7);
    assert_eq!(agent.contact_point_id, 7);
    assert_eq!(ev, vec!["TtSphereCapsule", "Et"]);
}

#[test]
fn process_hit_add_fails_aborts() {
    let (agent, out, ev) = run_process(0xffff, true, 0xffff);
    assert_eq!(out.first_free, 0);
    assert_eq!(agent.contact_point_id, 0xffff);
    assert_eq!(ev, vec!["TtSphereCapsule", "add", "Et"]);
}

#[test]
fn process_miss_existing_id_removes() {
    let (agent, out, ev) = run_process(7, false, 99);
    assert_eq!(out.first_free, 0);
    assert_eq!(agent.contact_point_id, 0xffff);
    assert_eq!(ev, vec!["TtSphereCapsule", "remove7", "Et"]);
}

#[test]
fn process_miss_no_id() {
    let (agent, out, ev) = run_process(0xffff, false, 99);
    assert_eq!(out.first_free, 0);
    assert_eq!(agent.contact_point_id, 0xffff);
    assert_eq!(ev, vec!["TtSphereCapsule", "Et"]);
}
