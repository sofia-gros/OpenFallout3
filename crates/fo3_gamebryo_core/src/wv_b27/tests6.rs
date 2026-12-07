use crate::wv_b27::m2::StrArray;
use crate::wv_b27::m6::*;

#[test]
fn far() {
    let mut state = FarState::default();
    let mut ev = vec![];
    far_smooth(&mut state, false, 0.01, 30.0, 60.0, 100.0, &|| 500.0, &mut ev);
    assert!(!state.initialized);
    // enabled, dt inside the dead band [1/60, 1/30]: nothing
    far_smooth(&mut state, true, 0.02, 30.0, 60.0, 100.0, &|| 500.0, &mut ev);
    assert!(state.initialized);
    assert!(ev.is_empty());
    // dt below band: t = (1/0.001 - 30)/60 huge -> g = cur = 500; far starts 500 -> d = 0, no push
    far_smooth(&mut state, true, 0.001, 30.0, 60.0, 100.0, &|| 500.0, &mut ev);
    assert!(ev.is_empty());
    // far jumps to 900: d = 400 > 10 -> far += 400 * 0.001 = 500.4
    far_smooth(&mut state, true, 0.001, 30.0, 60.0, 100.0, &|| 900.0, &mut ev);
    assert_eq!(ev.len(), 1);
    assert!((ev[0] - 500.4).abs() < 0.001);
}

#[test]
fn drain() {
    let mut list = DrainList { count: 3, capacity: 150 };
    let times = std::cell::Cell::new(0u32);
    let mut ev = vec![];
    timed_drain(&mut list, 100, &|| {
        let t = times.get();
        times.set(t + 10);
        t
    }, &mut ev);
    assert_eq!(list.count, 0);
    assert_eq!(list.capacity, 100);
    assert_eq!(ev.iter().filter(|e| e.0 == "remove_tail").count(), 3);
    // budget exhausted immediately: deadline = start (first clock = 0) -> now starts 0, 0 < 0 false -> nothing removed
    let mut list = DrainList { count: 5, capacity: 50 };
    let mut ev = vec![];
    timed_drain(&mut list, 0, &|| 0, &mut ev);
    assert_eq!(list.count, 5);
}

#[test]
fn misc_small() {
    let mut ev = vec![];
    sized_deleting_destructor(1, &mut ev);
    assert_eq!(ev, vec![("base_teardown", 0), ("sized_delete", 0xb8)]);
    assert_eq!(normalized_value(true, 7.0, 0.0, 1.0, 0.5), 7.0);
    assert_eq!(normalized_value(false, 7.0, 10.0, 20.0, 0.25), 12.5);
}

#[test]
fn viewer() {
    let mut strings = StrArray { size: 0, max_size: 0, grow_by: 2, values: vec![] };
    let mut ev = vec![];
    viewer_describe(&mut strings, 42, 1, &|| 1, &|v| v as usize, &|t| if t { 100 } else { 200 }, &mut ev);
    assert_eq!(strings.values, vec![1, 42, 100]);
    let mut ev = vec![];
    viewer_describe(&mut strings, 42, 0, &|| 1, &|v| v as usize, &|_| panic!("line"), &mut ev);
    assert_eq!(strings.values.len(), 5);
}

#[test]
fn clear_and_bound() {
    let mut object = ClearObject { slots: [Some(1), None, Some(3), None, None, None, None, None], nodes: vec![7, 8], count: 2 };
    let mut ev = vec![];
    guarded_clear(&mut object, &mut ev);
    assert_eq!(object.count, 0);
    assert!(object.slots.iter().all(|s| s.is_none()));
    assert_eq!(ev.iter().filter(|e| e.0 == "free_slot").count(), 2);
    assert_eq!(ev.iter().filter(|e| e.0 == "free_node").count(), 2);
    // bound: provider path
    let mut bound = Some(Bound { center: [0.0; 3], radius: 1.0 });
    let mut ev = vec![];
    bound_recompute(&mut bound, false, true, true, Some(Bound { center: [5.0; 3], radius: 9.0 }), &[], &mut ev);
    assert_eq!(bound.unwrap().radius, 9.0);
    // fallback: adopt first nonzero child, expand over the rest
    let mut bound = None;
    let mut ev = vec![];
    bound_recompute(&mut bound, false, false, false, None, &[Some(Bound { center: [1.0; 3], radius: 0.0 }), Some(Bound { center: [2.0; 3], radius: 4.0 }), Some(Bound { center: [3.0; 3], radius: 5.0 })], &mut ev);
    assert_eq!(bound.unwrap().radius, 4.0);
    assert_eq!(ev, vec!["alloc_bound", "expand_bound"]);
}

#[test]
fn request() {
    let mut out = String::new();
    let ok = request_describe(&mut out, true, Some("n"), 0xffff_ffff, 0xffff_ffff, &[Some(1), None, Some(2)], &|off, size| format!("A{off}:{size}"), &|_, _| panic!("b"), &|| panic!("c"), &|t| if t == 1 { Some("T1".into()) } else { None }, "|");
    assert!(ok);
    assert_eq!(out, "A2147483647:1073741823|T1");
    let mut out = String::new();
    request_describe(&mut out, false, None, 0, 0, &[], &|_, _| panic!("a"), &|_, _| panic!("b"), &|| "C".to_string(), &|_| None, "|");
    assert_eq!(out, "C");
}
