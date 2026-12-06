use crate::wv_b15_m21::*;

#[test]
fn typed_add() {
    let mut entries = vec![
        TypedEntry { key: 5, flags: 0x10, target: None },
        TypedEntry { key: 5, flags: 0x40, target: None },
        TypedEntry { key: 6, flags: 0x10, target: None },
    ];
    let mut ev = vec![];
    // 0x20: removes the class-0x10 same-key entry but the 0x40 one blocks
    assert!(!add_typed_entry(&mut entries, 5, 0x20, &|| Some(1), &mut ev));
    assert_eq!(entries.len(), 2);
    assert_eq!(ev, vec![("remove_entry", 5)]);
    // the 0x40 entry still blocks a second 0x20 add for key 5
    let mut ev = vec![];
    assert!(!add_typed_entry(&mut entries, 5, 0x20, &|| Some(9), &mut ev));
    // a fresh key succeeds
    let mut ev = vec![];
    assert!(add_typed_entry(&mut entries, 7, 0x20, &|| Some(9), &mut ev));
    assert_eq!(entries.last().unwrap().target, Some(9));
    // 0x10 blocked by class 0x10
    let mut ev = vec![];
    assert!(!add_typed_entry(&mut entries, 6, 0x10, &|| Some(1), &mut ev));
    // 0x30 exact
    let mut ev = vec![];
    assert!(add_typed_entry(&mut entries, 6, 0x30, &|| Some(1), &mut ev));
    let mut ev = vec![];
    assert!(!add_typed_entry(&mut entries, 6, 0x30, &|| Some(1), &mut ev));
    // unknown type and missing mesh
    let mut ev = vec![];
    assert!(!add_typed_entry(&mut entries, 1, 0x77, &|| Some(1), &mut ev));
    let mut ev = vec![];
    assert!(!add_typed_entry(&mut entries, 1, 0x40, &|| None, &mut ev));
}

#[test]
fn curved() {
    let constants = SweepConstants {
        base_forward: [1.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        scale: 10.0,
        retreat_scale: 0.5,
        dot_threshold: 0.0,
    };
    let sincos = &|_: f32| (0.0f32, 1.0f32);
    // all succeed: destination = (10,0,0) - retreat (0.5*1*1,0,0)... radius 2: retreat = 1*2*0.5 = 1 -> (9,0,0)
    let out = curved_swept_offset(0.0, [0.0; 3], [20.0, 0.0, 0.0], 2.0, &constants, sincos, &|_, _| (true, [0.0; 3]), &|_, _| (true, [0.0; 3]));
    assert_eq!(out, [9.0, 0.0, 0.0]);
    // end trace fails -> zero
    let out = curved_swept_offset(0.0, [0.0; 3], [20.0, 0.0, 0.0], 2.0, &constants, sincos, &|from, _| (from[0] != 20.0, [0.0; 3]), &|_, _| (true, [0.0; 3]));
    assert_eq!(out, [0.0; 3]);
    // dot below threshold -> zero: end behind origin
    let out = curved_swept_offset(0.0, [0.0; 3], [-20.0, 0.0, 0.0], 2.0, &constants, sincos, &|_, _| (true, [0.0; 3]), &|_, _| (true, [0.0; 3]));
    assert_eq!(out, [0.0; 3]);
    // first trace fails -> destination = hit (4,0,0); retreat 1 -> (3,0,0)
    let out = curved_swept_offset(0.0, [0.0; 3], [20.0, 0.0, 0.0], 2.0, &constants, sincos, &|from, _| {
        if from == [0.0; 3] { (false, [4.0, 0.0, 0.0]) } else { (true, [0.0; 3]) }
    }, &|_, _| (true, [0.0; 3]));
    assert_eq!(out, [3.0, 0.0, 0.0]);
}

#[test]
fn curve_pass() {
    let settings = CurveSettings { start_curve: true, end_curve: true, start_angle: 0.0, end_angle: 0.0, scale: 1.0 };
    let mut data = CurveData { first: 0, last: 0, total: 3, samples: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]] };
    let length = &|a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).abs() * 5000.0;
    let mut ev = vec![];
    let valid = curve_tangent_pass(&settings, &mut data, &|| Some((0, 2)), &|| true, length, &|_, _, _, _| [7.0; 3], &|_, _, _| [8.0; 3], &mut ev);
    assert!(valid);
    assert_eq!(ev, vec![("reset_data", 0), ("set_start_tangent", 0), ("set_end_tangent", 2)]);
    // no range -> true
    let mut ev = vec![];
    assert!(curve_tangent_pass(&settings, &mut data, &|| None, &|| panic!("no process"), length, &|_, _, _, _| [0.0; 3], &|_, _, _| [0.0; 3], &mut ev));
    // invalid + empty -> false immediately
    let mut empty = CurveData { first: 0, last: 0, total: 0, samples: vec![] };
    let mut ev = vec![];
    assert!(!curve_tangent_pass(&settings, &mut empty, &|| Some((0, 0)), &|| false, length, &|_, _, _, _| [0.0; 3], &|_, _, _| [0.0; 3], &mut ev));
    assert_eq!(ev, vec![("reset_data", 0)]);
    // short gaps -> no tangents
    let length0 = &|_: [f32; 3], _: [f32; 3]| 10.0f32;
    let mut ev = vec![];
    assert!(curve_tangent_pass(&settings, &mut data, &|| Some((0, 2)), &|| true, length0, &|_, _, _, _| [0.0; 3], &|_, _, _| [0.0; 3], &mut ev));
    assert_eq!(ev, vec![("reset_data", 0)]);
}

#[test]
fn element_load() {
    let mut ev = vec![];
    let elements = load_element_array(&|| 42, &|id| if id == 42 { Some(7) } else { None }, &|| 2, &mut ev);
    assert_eq!(elements, vec![Some(7), Some(7)]);
    assert_eq!(ev, vec![("set_size", 2), ("alloc_element", 0), ("load_element", 7), ("alloc_element", 0), ("load_element", 7)]);
}
