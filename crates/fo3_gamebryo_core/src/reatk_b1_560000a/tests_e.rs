use crate::reatk_b1_560000a::band_e_0056ae40::*;
use crate::reatk_b1_560000a::band_e_0056c5e0::*;

#[test]
fn dispatch_branches() {
    let mut st = DispatchState { counter: 0, paired: false, notified_code: None, secondary_notified: false };
    dispatch_source(true, true, 0, true, Some((false, true, Some(true), true)), false, None, &mut st);
    assert_eq!(st.counter, 1);
    assert_eq!(st.notified_code, Some(1));
    let mut st2 = DispatchState { counter: 0, paired: false, notified_code: None, secondary_notified: false };
    dispatch_source(true, false, 0x14, true, Some((false, false, None, false)), false, Some(true), &mut st2);
    assert!(st2.secondary_notified);
    let mut st3 = DispatchState { counter: 0, paired: false, notified_code: None, secondary_notified: false };
    dispatch_source(true, false, 0x15, true, Some((false, false, None, false)), false, Some(true), &mut st3);
    assert!(!st3.secondary_notified);
}

#[test]
fn attach_events() {
    let mut ev = Vec::new();
    attach_component(true, true, &|a, b, c, d| ((a as u32) << 24) | ((b as u32) << 16) | ((c as u32) << 8) | d as u32, &mut ev);
    assert_eq!(ev, vec!["attach", "register:1487754792"]); // 0x58ad5628
    let mut ev2 = Vec::new();
    attach_component(false, true, &|_, _, _, _| 0, &mut ev2);
    assert!(ev2.is_empty());
}
