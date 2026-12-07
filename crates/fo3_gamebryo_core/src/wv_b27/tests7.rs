use crate::wv_b27::m6::Bound;
use crate::wv_b27::m7::*;

#[test]
fn full_bound() {
    let mut bound = Some(Bound { center: [0.0; 3], radius: 0.0 });
    let mut ev = vec![];
    bound_recompute_full(&mut bound, false, true, Some(Bound { center: [1.0; 3], radius: 3.0 }), &[Bound { center: [2.0; 3], radius: 4.0 }], &[], &mut ev);
    assert_eq!(bound.unwrap().radius, 3.0);
    assert_eq!(ev, vec!["provider_call", "provider_get_bound", "link_get_bound", "expand_bound"]);
    // controller without provider -> fallback adopts child
    let mut bound = None;
    let mut ev = vec![];
    bound_recompute_full(&mut bound, false, true, None, &[], &[Some(Bound { center: [1.0; 3], radius: 2.0 })], &mut ev);
    assert_eq!(bound.unwrap().radius, 2.0);
}

#[test]
fn jack() {
    let mut ev = vec![];
    let (pos, colors, flags) = jack_build(2.0, [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]], &mut ev);
    assert_eq!(pos[1], [2.0, 0.0, 0.0]);
    assert_eq!(pos[3], [0.0, 2.0, 0.0]);
    assert_eq!(pos[5], [0.0, 0.0, 2.0]);
    assert_eq!(colors[2], [0.0, 1.0, 0.0, 1.0]);
    assert_eq!(flags, [1, 0, 1, 0, 1, 0]);
}

#[test]
fn pump() {
    let target = PumpTarget { field40: 6, has_callback4c: true, has_callback48: false };
    let mut busy = true;
    let mut ev = vec![];
    assert!(work_pump(&target, &mut busy, 10, 20, 1.0, &|| panic!("cb"), &|| panic!("pop"), &|| panic!("clk"), &mut ev));
    // busy path returns true without touching anything
    let mut busy = false;
    let items = std::cell::Cell::new(0);
    let mut ev = vec![];
    let result = work_pump(&target, &mut busy, 10, 20, 1.0, &|| false, &|| {
        let n = items.get();
        items.set(n + 1);
        if n < 2 { Some(n as usize) } else { None }
    }, &|| 0, &mut ev);
    assert!(!result); // pre-callback set the result
    assert!(!busy);
    assert_eq!(ev.iter().filter(|e| e.0 == "process").count(), 2);
    // time limit: clock jumps past the limit after the first item
    let target2 = PumpTarget { field40: 0, has_callback4c: false, has_callback48: false };
    let mut busy = false;
    let clock_calls = std::cell::Cell::new(0);
    let mut ev = vec![];
    let result = work_pump(&target2, &mut busy, 10, 5, 1.0, &|| panic!("cb"), &|| Some(9), &|| {
        let n = clock_calls.get();
        clock_calls.set(n + 1);
        if n == 0 { 0 } else { 1000 }
    }, &mut ev);
    assert!(result);
    assert_eq!(ev, vec![("process", 9), ("release_item", 9)]);
}
