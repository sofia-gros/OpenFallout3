use crate::reatk_b1_560000a::band_c_00561740::*;
use crate::reatk_b1_560000a::band_c_0056a180::*;
use crate::reatk_b1_560000a::band_c_0056c910::*;
use crate::reatk_b1_560000a::band_c_00571c40::*;
use crate::reatk_b1_560000a::band_c_0057b550::*;
use crate::reatk_b1_560000a::band_c_0057b700::*;

#[test]
fn pool_size_classes() {
    let mut slots = [None, None];
    assert_eq!(pool_for_size(32.0, false, &mut slots), None);
    assert_eq!(pool_for_size(32.0, true, &mut slots), Some(32.0));
    assert_eq!(pool_for_size(33.0, true, &mut slots), Some(256.0));
}

#[test]
fn indexed_singletons() {
    let mut slots = [None, None];
    assert_eq!(indexed_singleton(2, true, 1.0, 2.0, &mut slots), None);
    assert_eq!(indexed_singleton(0, true, 1.0, 2.0, &mut slots), Some(1.0));
    assert_eq!(indexed_singleton(1, false, 1.0, 2.0, &mut slots), None);
}

#[test]
fn sky_colors_mode0() {
    let mut sky = SkyColors { colors: [[0.0; 3]; 10], saved: [0.0; 3], aux: vec![[9.0; 3]] };
    update_sky_colors(0, false, [0.2, 0.3, 0.4], 0.0, 0.0, 0.0, None, false, &mut |_| [0.0; 3], &|_, _, _| [0.0; 3], &mut sky);
    assert_eq!(sky.colors[4], [0.95, 0.85, 0.85]);
    assert_eq!(sky.colors[3], [0.35, 0.35, 0.43]);
    assert_eq!(sky.colors[0], [0.2, 0.3, 0.4]);
    assert_eq!(sky.aux[0], [0.1, 0.1, 0.1]);
}

#[test]
fn modifier_init_defaults() {
    assert_eq!(init_modifier(None).start_value, 0.0);
    let m = init_modifier(Some(3.5));
    assert_eq!((m.start_value, m.array_length), (3.5, 0));
}

#[test]
fn face_nodes_events() {
    let mut ev = Vec::new();
    assert!(build_face_nodes(true, Some(7), &mut ev));
    assert_eq!(ev.len(), 10);
    assert_eq!(ev[6], "swap_geometry_a");
    assert_eq!(ev[7], "swap_geometry_b");
    assert_eq!(ev[9], "facegen_flag_b");
    let mut ev2 = Vec::new();
    build_face_nodes(false, Some(8), &mut ev2);
    assert_eq!(ev2.len(), 6);
}

#[test]
fn teardown_sequence() {
    let mut ev = Vec::new();
    teardown_order(Some(true), &[true, false, true], &mut ev);
    assert_eq!(ev[0], "del_20");
    assert_eq!(ev[3], "del_28");
    assert!(ev.contains(&"notify_holder".to_string()));
    assert_eq!(ev.iter().filter(|e| *e == "free_payload").count(), 1);
}
