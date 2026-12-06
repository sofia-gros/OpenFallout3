use crate::big_a::*;

fn loc(x: f32, y: f32, z: f32, water: Option<f32>) -> Location {
    Location { point: Point3::new(x, y, z), cell_water: water }
}

#[test]
fn type2_bounds_and_underwater() {
    let mut s = Search::new();
    s.underwater_ok = true;
    let mut req = Request {
        e_type: 2,
        actor_radius: 10.0,
        goal: loc(100.0, 50.0, 30.0, Some(40.0)),
        start: loc(0.0, 0.0, 10.0, Some(20.0)),
        path: vec![],
    };
    let mut res = Result::default();
    let rc = s.build_path(&mut req, &mut res);
    assert_eq!(rc, 1);
    assert_eq!(s.actor_radius, 32.0);
    assert_eq!(s.bounds_min, Point3::new(0.0, -25.0, 10.0));
    assert_eq!(s.bounds_max, Point3::new(100.0, 75.0, 30.0));
    assert_eq!(res.locations.len(), 2);
    assert_eq!(s.events, vec!["init", "underwater", "cleanup"]);
}

#[test]
fn type2_init_failure_no_cleanup() {
    let mut s = Search::new();
    s.init_ok = false;
    let mut req = Request {
        e_type: 2,
        actor_radius: 40.0,
        goal: loc(1.0, 2.0, 3.0, None),
        start: loc(0.0, 0.0, 0.0, None),
        path: vec![],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 2);
    assert_eq!(s.actor_radius, 40.0);
    assert_eq!(s.events, vec!["init"]);
}

#[test]
fn type2_not_underwater_uses_raycast() {
    let mut s = Search::new();
    s.raycast_results.push_back(true);
    let mut req = Request {
        e_type: 2,
        actor_radius: 32.0,
        goal: loc(10.0, 0.0, 50.0, Some(40.0)), // goal z above water
        start: loc(0.0, 0.0, 10.0, Some(20.0)),
        path: vec![],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 1);
    assert_eq!(s.events, vec!["init", "raycast", "cleanup"]);
}

#[test]
fn type1_loop_fail_then_pass() {
    let mut s = Search::new();
    s.raycast_results.push_back(false);
    s.raycast_results.push_back(true);
    let item = |x: f32| PathItem {
        location: loc(x, 0.0, 0.0, None),
        mesh_center: Some(Point3::new(10.0, 20.0, 30.0)),
    };
    let mut req = Request {
        e_type: 1,
        actor_radius: 32.0,
        goal: loc(5.0, 5.0, 5.0, None),
        start: loc(0.0, 0.0, 0.0, None),
        path: vec![item(99.0), item(0.0)],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 1);
    assert_eq!(req.path.len(), 1); // only first removed by the failed cast
    assert_eq!(res.locations.len(), 2);
    assert_eq!(res.locations[0].location.point, Point3::new(5.0, 5.0, 5.0));
    assert_eq!(res.locations[1].location.point, Point3::new(1.0, 2.0, 3.0));
    assert_eq!(res.locations[1].flag_set, Some(false));
    assert_eq!(
        s.events,
        vec!["compute_bounds", "init", "raycast", "raycast", "cleanup"]
    );
}

#[test]
fn type0_loop_drains_to_empty_status2() {
    let mut s = Search::new();
    s.raycast_results.push_back(false);
    let mut req = Request {
        e_type: 0,
        actor_radius: 32.0,
        goal: loc(5.0, 5.0, 5.0, None),
        start: loc(0.0, 0.0, 0.0, None),
        path: vec![PathItem { location: loc(1.0, 0.0, 0.0, None), mesh_center: None }],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 2);
    assert!(req.path.is_empty());
}

#[test]
fn passed_but_no_mesh_clears_path() {
    let mut s = Search::new();
    s.raycast_results.push_back(true);
    let mut req = Request {
        e_type: 1,
        actor_radius: 32.0,
        goal: loc(5.0, 5.0, 5.0, None),
        start: loc(0.0, 0.0, 0.0, None),
        path: vec![PathItem { location: loc(1.0, 0.0, 0.0, None), mesh_center: None }],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 2);
    assert!(req.path.is_empty());
    assert!(s.events.iter().any(|e| e == "path_clear"));
}

#[test]
fn common_init_failure_returns2_without_cleanup() {
    let mut s = Search::new();
    s.init_ok = false;
    let mut req = Request {
        e_type: 1,
        actor_radius: 32.0,
        goal: loc(5.0, 5.0, 5.0, None),
        start: loc(0.0, 0.0, 0.0, None),
        path: vec![],
    };
    let mut res = Result::default();
    assert_eq!(s.build_path(&mut req, &mut res), 2);
    assert_eq!(s.events, vec!["compute_bounds", "init"]);
}
