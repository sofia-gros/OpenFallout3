use crate::wv_b27::m9::*;

#[test]
fn frustum() {
    let mut state = FrustumState { last_fov: 0.0, flag_b8: false };
    let mut target = FrustumTarget { m100: 0.0, m104: 4.0, m108: 6.0, m10c: 2.0, ratio: 0.0, m110: 0.0 };
    let mut ev = vec![];
    // fov 0 matches last -> early return, arg4 stores reciprocal
    let out = frustum_setup(&mut state, &mut target, false, 0.0, false, true, 1.0, 1.0, 0.5, 2.0, &|| 100.0, None, &mut ev);
    assert!(out.is_none());
    assert_eq!(target.m110, 0.0);
    // real setup: hdr = 0.5 * 2 * 1 = 1 rad; start = 6-2 = 4, len = 4-0 = 4, aspect 1, size 0.75
    let out = frustum_setup(&mut state, &mut target, false, 0.5, false, false, 2.0, 1.0, 0.5, 2.0, &|| 100.0, None, &mut ev);
    let tile = out.unwrap();
    assert_eq!(target.ratio, 200.0);
    let t = 1.0f32.tan();
    assert!((tile.right - t * 0.75).abs() < 1e-6);
    assert!((tile.top - t * 0.75).abs() < 1e-6);
    assert_eq!(state.last_fov, 0.5);
}

#[test]
fn construct() {
    let mut ev = vec![];
    let graph = scene_graph_construct("Test", true, false, 7.0, 0.0, 1.0, 0.5, 2.0, 90.0, &mut ev);
    assert_eq!(graph.names, vec!["TestRoot Node".to_string(), "TestRoot CameraNode".to_string(), "TestRoot Camera".to_string()]);
    assert_eq!(graph.flags, 0x800 | 0x2000);
    assert_eq!(graph.bound.unwrap().radius, 1.0);
    // enabled -> normalized returns the fixed constant 7; reciprocal = 7 / 2
    assert_eq!(graph.reciprocal, 3.5);
    assert_eq!(graph.camera_transform, [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    // with a camera argument: no camera creation events
    let mut ev = vec![];
    let graph = scene_graph_construct("X", false, true, 7.0, 0.0, 1.0, 0.5, 2.0, 90.0, &mut ev);
    assert!(ev.contains(&"adopt_camera"));
    assert!(!ev.contains(&"create_camera"));
    assert_eq!(graph.names.len(), 2);
}
