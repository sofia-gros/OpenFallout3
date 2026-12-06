use crate::reatk_b1_5a0000a::mod_c_005ac810::*;
use crate::reatk_b1_5a0000a::mod_c_005a7860::*;
use crate::reatk_b1_5a0000a::mod_c_005a4390::*;

fn sched(m: i8, d: i8, w: i8, h: i8) -> Schedule {
    Schedule { month: m, day: d, weekday: w, hour: h }
}

#[test]
fn ac810_fits() {
    let s = sched(-1, 0, -1, 5);
    assert!(!fits_schedule(Some(&s), 1, 1, 5.0, 0));
    assert!(fits_schedule(Some(&s), 1, 1, 5.5, 0));
    assert!(!fits_schedule(None, 1, 1, 9.0, 0));
    assert!(!fits_schedule(Some(&sched(3, 0, -1, -1)), 2, 1, 9.0, 0));
    assert!(!fits_schedule(Some(&sched(-1, 0, 4, -1)), 1, 1, 9.0, 3));
}

#[test]
fn ac810_collect_dedup_and_location() {
    let seams = CollectSeams {
        weekday_now: 0, today: 2, current_month: 1, current_hour: 0.0,
        excluded: None, actor_context: 55,
        days_in_month: Box::new(|_| 30),
        compare: Box::new(|_, _| 0),
    };
    let cand = SearchCandidate { id: 1, available: true, usable: true, location: -1, schedule: sched(-1, 0, -1, -1) };
    let list = vec![Some(cand.clone()), Some(cand)];
    let mut ev = Vec::new();
    let out = collect_packages(&list, true, 1, 1, 0.0, &seams, &mut ev);
    // Loop runs many day-iterations until day wraps to 0 via month increments? today=99 never matches;
    // day increments daily after hour wrap; months cycle; loop ends when day==0 after decrement path.
    // At minimum the candidate is collected exactly once (dedup).
    assert_eq!(out.iter().flatten().count(), 1);
    assert_eq!(out.iter().flatten().next().unwrap().location, 55);
}

#[test]
fn a7860_groups() {
    let (mut d, mut s) = (false, false);
    let mut ev = Vec::new();
    assert_eq!(set_package_subdata(15, &mut d, &mut s, false, &mut ev), SlotGroup::A);
    assert_eq!(ev, vec!["create_data".to_string()]);
    let (mut d2, mut s2) = (true, true);
    let mut ev2 = Vec::new();
    assert_eq!(set_package_subdata(3, &mut d2, &mut s2, false, &mut ev2), SlotGroup::B);
    assert_eq!(ev2, vec!["destroy_slot".to_string(), "free_slot".to_string()]);
    assert!(!s2);
    let (mut d3, mut s3) = (false, false);
    let mut ev3 = Vec::new();
    assert_eq!(set_package_subdata(99, &mut d3, &mut s3, true, &mut ev3), SlotGroup::None);
    assert!(ev3.is_empty());
    let (mut d4, mut s4) = (true, false);
    let mut ev4 = Vec::new();
    assert_eq!(set_package_subdata(16, &mut d4, &mut s4, true, &mut ev4), SlotGroup::Special);
    assert_eq!(ev4[0], "get_special");
    assert!(ev4.contains(&"assign_value:0".to_string()));
}

fn differ_input(f20: u8) -> DifferInput {
    DifferInput { fields: FormFields { f20, f1c: 0, f22: 0, f24: 0 },
        has34: false, has2c: false, has_tag: false, has30: false, has48: false, has28: false }
}

fn differ_seams(cast_ok: bool) -> DifferSeams {
    DifferSeams {
        cast_ok, base_equal: false,
        cmp34: Box::new(|_, _| false), cmp2c: Box::new(|_, _| false),
        cmp_tag_getter: Box::new(|_, _| false), cmp30: Box::new(|_, _| false),
        cmp38: Box::new(|| false), cmp40: Box::new(|| false),
        cmp48: Box::new(|_, _| false), cmp28: Box::new(|| false),
        cmp_m: Box::new(|_| false),
    }
}

#[test]
fn a4390_differs() {
    assert!(form_differs(&differ_input(1), &differ_input(2), &differ_seams(true)));
    assert!(!form_differs(&differ_input(1), &differ_input(1), &differ_seams(true)));
    assert!(form_differs(&differ_input(1), &differ_input(1), &differ_seams(false)));
    let mut a = differ_input(1);
    a.has34 = true;
    let mut s = differ_seams(true);
    s.cmp34 = Box::new(|_, other_present| !other_present);
    assert!(form_differs(&a, &differ_input(1), &s));
}
