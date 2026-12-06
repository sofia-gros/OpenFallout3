use reatk_b1_500000b2::eval_e::*;
use std::cell::Cell;

// ---- 00515270 ----
struct Sneak {
    valid: bool,
    flags_seq: Vec<u32>,
    calls: usize,
    name: String,
}
impl SneakActor for Sneak {
    fn valid(&self) -> bool {
        self.valid
    }
    fn flags(&mut self) -> u32 {
        let v = self.flags_seq[self.calls.min(self.flags_seq.len() - 1)];
        self.calls += 1;
        v
    }
    fn name(&self) -> String {
        self.name.clone()
    }
}
#[test]
fn sneak_set() {
    let mut a = Sneak { valid: true, flags_seq: vec![0x400, 0x400], calls: 0, name: "NpcA".into() };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00515270(Some(&mut a), true, &mut log, &mut out));
    assert_eq!(out, 1.0);
    assert_eq!(a.calls, 2);
    assert_eq!(log, vec!["NpcA is sneaking".to_string()]);
}
#[test]
fn sneak_second_call_blocks() {
    let mut a = Sneak { valid: true, flags_seq: vec![0x400, 0x800], calls: 0, name: "NpcA".into() };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00515270(Some(&mut a), false, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(a.calls, 2);
    assert!(log.is_empty());
}
#[test]
fn sneak_short_circuit() {
    let mut a = Sneak { valid: true, flags_seq: vec![0x000], calls: 0, name: "NpcA".into() };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00515270(Some(&mut a), true, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(a.calls, 1);
    assert_eq!(log, vec!["NpcA is not sneaking".to_string()]);
}

// ---- 00513ee0 ----
struct Vats {
    essential: bool,
    area_calls: usize,
    seen_angle: f32,
    seen_target: Option<usize>,
}
impl VatsActor for Vats {
    fn is_essential_actor(&self) -> bool {
        self.essential
    }
    fn right_area_free(&mut self, target: Option<usize>, angle: f32) -> f32 {
        self.area_calls += 1;
        self.seen_angle = angle;
        self.seen_target = target;
        2.5
    }
}
#[test]
fn vats_essential() {
    let mut v = Vats { essential: true, area_calls: 0, seen_angle: 0.0, seen_target: None };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00513ee0(Some(&mut v), Some(77), false, &mut log, &mut out));
    assert_eq!(out, 2.5);
    assert_eq!(v.area_calls, 1);
    assert_eq!(v.seen_angle, 1.5707963705062866f32);
    assert_eq!(v.seen_target, Some(77));
}
#[test]
fn vats_not_essential() {
    let mut v = Vats { essential: false, area_calls: 0, seen_angle: 0.0, seen_target: None };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00513ee0(Some(&mut v), Some(77), false, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(v.area_calls, 0);
}
#[test]
fn vats_absent_logs() {
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00513ee0(None, None, true, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(log, vec!["VATSRightAreaFree >> 0.00".to_string()]);
}

// ---- 00510230 ----
fn form(t: u8, race: Option<usize>, token: usize) -> Form10230 {
    Form10230 { form_type: t, race, token }
}
#[test]
fn race_match() {
    let b = form(42, Some(7), 1);
    let o = form(7, None, 7);
    let mut r = 9.0;
    let mut log = Vec::new();
    assert!(eval_00510230(Some(&b), Some(&o), false, &mut log, &mut r));
    assert_eq!(r, 1.0);
}
#[test]
fn race_mismatch() {
    let b = form(42, Some(7), 1);
    let o = form(7, None, 9);
    let mut r = 9.0;
    let mut log = Vec::new();
    assert!(eval_00510230(Some(&b), Some(&o), false, &mut log, &mut r));
    assert_eq!(r, 0.0);
}
#[test]
fn race_wrong_base_type() {
    let b = form(41, Some(7), 1);
    let o = form(7, None, 7);
    let mut r = 9.0;
    let mut log = Vec::new();
    assert!(eval_00510230(Some(&b), Some(&o), false, &mut log, &mut r));
    assert_eq!(r, 0.0);
}
#[test]
fn race_wrong_other_type() {
    let b = form(42, Some(7), 1);
    let o = form(8, None, 7);
    let mut r = 9.0;
    let mut log = Vec::new();
    assert!(eval_00510230(Some(&b), Some(&o), false, &mut log, &mut r));
    assert_eq!(r, 0.0);
}
#[test]
fn race_other_absent() {
    let b = form(42, Some(7), 1);
    let mut r = 9.0;
    let mut log = Vec::new();
    assert!(eval_00510230(Some(&b), None, false, &mut log, &mut r));
    assert_eq!(r, 0.0);
}

// ---- 00511420 ----
#[test]
fn guard_true() {
    let calls = Cell::new(0);
    let check = || {
        calls.set(calls.get() + 1);
        true
    };
    let f = GuardForm { kind: 42, condition_check: Some(&check) };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00511420(Some(&f), false, &mut log, &mut out));
    assert_eq!(out, 1.0);
    assert_eq!(calls.get(), 1);
}
#[test]
fn guard_wrong_kind_no_call() {
    let calls = Cell::new(0);
    let check = || {
        calls.set(calls.get() + 1);
        true
    };
    let f = GuardForm { kind: 41, condition_check: Some(&check) };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00511420(Some(&f), false, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(calls.get(), 0);
}
#[test]
fn guard_no_condition() {
    let f = GuardForm { kind: 42, condition_check: None };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00511420(Some(&f), false, &mut log, &mut out));
    assert_eq!(out, 0.0);
}
#[test]
fn guard_false_logs() {
    let check = || false;
    let f = GuardForm { kind: 42, condition_check: Some(&check) };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00511420(Some(&f), true, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(log, vec!["Is Guard >> 0.00".to_string()]);
}
#[test]
fn guard_absent() {
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_00511420(None, false, &mut log, &mut out));
    assert_eq!(out, 0.0);
}

// ---- 005133f0 ----
#[test]
fn water_true() {
    let get = || Some(5usize);
    let q = |t: usize| t == 5;
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_005133f0(&get, &q, false, &mut log, &mut out));
    assert_eq!(out, 1.0);
}
#[test]
fn water_none_no_query() {
    let calls = Cell::new(0);
    let get = || None;
    let q = |_: usize| {
        calls.set(calls.get() + 1);
        true
    };
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_005133f0(&get, &q, false, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(calls.get(), 0);
}
#[test]
fn water_false_logs() {
    let get = || Some(5usize);
    let q = |_: usize| false;
    let mut out = 9.0;
    let mut log = Vec::new();
    assert!(eval_005133f0(&get, &q, true, &mut log, &mut out));
    assert_eq!(out, 0.0);
    assert_eq!(log, vec!["IsWaterActivator >> 0.00".to_string()]);
}
