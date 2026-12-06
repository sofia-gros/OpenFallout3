use crate::reatk_b1_5a0000a::mod_f_005abee0::*;
use crate::reatk_b1_5a0000a::mod_f_005b46b0::*;
use crate::reatk_b1_5a0000a::mod_f_005a6440::*;
use crate::reatk_b1_5a0000a::mod_f_005af870::*;

#[test]
fn abee0_both_resolved() {
    let mut evv = EventAction { item: 10, topic: 20, has_next_script: true, next_quest_flag: true };
    let (mut wc, mut gc) = (3, -5);
    let (mut ev, mut rep) = (Vec::new(), Vec::new());
    init_event_action(&mut evv, false, |v| v, |v| Some(v + 1000), |v| Some(v + 2000),
        &mut wc, &mut gc, &mut ev, &mut rep);
    assert_eq!(evv.item, 1010);
    assert_eq!(evv.topic, 2020);
    assert!(!evv.next_quest_flag);
    assert_eq!(wc, 3); // restored
    assert_eq!(gc, 0); // clamped
    assert!(rep.is_empty());
}

#[test]
fn abee0_missing_reports() {
    let mut evv = EventAction { item: 10, topic: 0, has_next_script: false, next_quest_flag: false };
    let (mut wc, mut gc) = (0, 0);
    let (mut ev, mut rep) = (Vec::new(), Vec::new());
    init_event_action(&mut evv, true, |v| v, |_| None, |_| None,
        &mut wc, &mut gc, &mut ev, &mut rep);
    assert_eq!(evv.item, 0);
    assert_eq!(rep.len(), 1); // topic id 0 -> no report
    assert!(rep[0].starts_with("idle_named"));
}

#[test]
fn b46b0_unique_and_recursion() {
    let node = CollectNode {
        properties: Some(vec![Some(7), Some(9), None]),
        children: Some(vec![CollectNode { properties: Some(vec![Some(9), Some(3)]), children: None }]),
    };
    let mut values = vec![7];
    let mut ev = Vec::new();
    collect_property_values(Some(&node), &mut values, &mut ev);
    assert_eq!(values, vec![7, 9, 3]);
    let mut v2 = Vec::new();
    collect_property_values(None, &mut v2, &mut Vec::new());
    assert!(v2.is_empty());
}

fn refinfo(size: f32) -> RefInfo {
    RefInfo { is_marker: false, is_actor: false, sit_sleep: 0, size, form: 0 }
}

fn loc(radius: Vec<i32>, r: Option<RefInfo>, kind: i32) -> LocationInfo {
    LocationInfo { radius_calls: radius, found_ref: r, kind }
}

#[test]
fn a6440_radius_cases() {
    // size 12.7 -> 12 + 20 = 32
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], Some(refinfo(12.7)), 0)), None, 111, 222, 999), 32.0);
    // marker -> 10
    let mut m = refinfo(0.0);
    m.is_marker = true;
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], Some(m), 0)), None, 111, 222, 999), 10.0);
    // actor sit/sleep 9 -> 90
    let mut a = refinfo(0.0);
    a.is_actor = true;
    a.sit_sleep = 9;
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], Some(a), 0)), None, 111, 222, 999), 90.0);
    // form match -> 20
    let mut f = refinfo(50.0);
    f.form = 111;
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], Some(f), 0)), None, 111, 222, 999), 20.0);
    // negative -> clamp 0 -> global default
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], Some(refinfo(-30.0)), 0)), None, 111, 222, 999), 999.0);
    // no location -> 0
    assert_eq!(search_radius(false, None, None, 111, 222, 999), 0.0);
    // preset radius wins (second call value)
    assert_eq!(search_radius(false, Some(loc(vec![5, 42], None, 0)), None, 111, 222, 999), 42.0);
    // no ref + kind 3 -> 10
    assert_eq!(search_radius(false, Some(loc(vec![0, 0], None, 3)), None, 111, 222, 999), 10.0);
}

fn seams() -> InteractSeams {
    InteractSeams {
        self_object: Some(1), lookup_list: None, object_list: None,
        parent_test: None, predicate: Box::new(|_| true),
        holder_flags: Some(0), embedded_mgr: Some(8), default_mgr: Some(9),
        param_special: None,
    }
}

#[test]
fn af870_default_dispatch() {
    let s = seams();
    let mut ev = Vec::new();
    dispatch_interaction(&s, &mut ev);
    assert_eq!(ev, vec!["dispatch:9:1:1".to_string()]);
}

#[test]
fn af870_lookup_list_and_special() {
    let mut s = seams();
    s.lookup_list = Some(InteractList { items: vec![Some(4)] });
    s.holder_flags = Some(1);
    s.param_special = Some(vec![0, 33]);
    let mut ev = Vec::new();
    dispatch_interaction(&s, &mut ev);
    assert_eq!(ev, vec!["action:4:33:1:1".to_string(), "dispatch:8:4:1".to_string()]);
}

#[test]
fn af870_empty_lookup_returns() {
    let mut s = seams();
    s.lookup_list = Some(InteractList { items: vec![] });
    let mut ev = Vec::new();
    dispatch_interaction(&s, &mut ev);
    assert!(ev.is_empty());
}

#[test]
fn af870_second_choice() {
    let mut s = seams();
    s.object_list = Some(InteractList { items: vec![Some(4), Some(6)] });
    s.predicate = Box::new(|_| false);
    let mut ev = Vec::new();
    dispatch_interaction(&s, &mut ev);
    assert_eq!(ev, vec!["dispatch:9:6:1".to_string()]);
}
