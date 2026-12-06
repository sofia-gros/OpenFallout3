//! Tests for band_b. Expected values derived in MAPPING.md (band B).
use crate::band_b::*;

#[derive(Default)]
struct GuardMock {
    enabled: bool,
    holder_flag: bool,
    check_result: bool,
    calls: Vec<&'static str>,
    tls_seen_at_fetch: i32,
}
impl GuardedApplySeams for GuardMock {
    fn enabled(&mut self) -> bool {
        self.calls.push("enabled");
        self.enabled
    }
    fn fetch_holder(&mut self, arg: i32) -> bool {
        assert_eq!(arg, 1);
        self.calls.push("fetch");
        self.holder_flag
    }
    fn check(&mut self) -> bool {
        self.calls.push("check");
        self.check_result
    }
    fn apply_virtual(&mut self, _v: f32) {
        self.calls.push("apply");
    }
    fn forward(&mut self, _n: u32) {
        self.calls.push("forward");
    }
}

#[test]
fn guarded_disabled() {
    let mut tls = 7i32;
    let mut m = GuardMock::default();
    guarded_apply(&mut tls, &2.0, 3, &mut m);
    assert_eq!(tls, 7);
    assert_eq!(m.calls, ["enabled"]);
}

#[test]
fn guarded_holder_flag_off() {
    let mut tls = 0i32;
    let mut m = GuardMock {
        enabled: true,
        ..Default::default()
    };
    guarded_apply(&mut tls, &2.0, 3, &mut m);
    assert_eq!(m.calls, ["enabled", "fetch"]);
}

#[test]
fn guarded_nonpositive_short_circuits_check() {
    let mut tls = 0i32;
    let mut m = GuardMock {
        enabled: true,
        holder_flag: true,
        ..Default::default()
    };
    guarded_apply(&mut tls, &-1.0, 3, &mut m);
    assert_eq!(m.calls, ["enabled", "fetch", "apply", "forward"]);
}

#[test]
fn guarded_positive_check_fails() {
    let mut tls = 0i32;
    let mut m = GuardMock {
        enabled: true,
        holder_flag: true,
        check_result: false,
        ..Default::default()
    };
    guarded_apply(&mut tls, &2.0, 3, &mut m);
    assert_eq!(m.calls, ["enabled", "fetch", "check"]);
}

#[test]
fn guarded_positive_check_passes() {
    let mut tls = 0i32;
    let mut m = GuardMock {
        enabled: true,
        holder_flag: true,
        check_result: true,
        ..Default::default()
    };
    guarded_apply(&mut tls, &2.0, 3, &mut m);
    assert_eq!(m.calls, ["enabled", "fetch", "check", "apply", "forward"]);
}

// ---- condition eval ----
#[derive(Default)]
struct CondMock {
    resolve: bool,
    entry: EvalEntry,
    eval_result: Option<f64>,
    compare_result: bool,
    compare_args: Vec<(i32, f32, f32)>,
    eval_args: Vec<(RefId, RefId)>,
    actor: bool,
    actor_target: RefId,
    secondary: RefId,
}
impl ConditionSeams for CondMock {
    fn resolve_param(&mut self, _d: &ConditionData) -> bool {
        self.resolve
    }
    fn entry(&mut self, _f: u16) -> EvalEntry {
        self.entry
    }
    fn eval(&mut self, actual: RefId, parameter: RefId, _p: u32) -> Option<f64> {
        self.eval_args.push((actual, parameter));
        self.eval_result
    }
    fn compare(&mut self, op: i32, e: f32, c: f32) -> bool {
        self.compare_args.push((op, e, c));
        self.compare_result
    }
    fn is_actor(&mut self, _r: RefId) -> bool {
        self.actor
    }
    fn actor_target(&mut self, _r: RefId) -> RefId {
        self.actor_target
    }
    fn secondary_of(&mut self, _r: RefId) -> RefId {
        self.secondary
    }
}

fn cond(mode: u32, function: u16, flags: u8) -> Condition {
    Condition {
        flags,
        value: 5.0,
        global_value: None,
        data: ConditionData {
            function,
            param: 11,
            param2: 0,
        },
        mode,
        object: 13,
    }
}

fn mock_ok() -> CondMock {
    CondMock {
        entry: EvalEntry {
            has_eval: true,
            needs_ref: false,
        },
        eval_result: Some(5.0),
        compare_result: true,
        ..Default::default()
    }
}

#[test]
fn cond_mode0_basic() {
    let mut m = mock_ok();
    let (r, s) = cond(0, 1, 0).evaluate(21, 22, &mut m);
    assert!(r && !s);
    assert_eq!(m.eval_args, [(21, 11)]);
    assert_eq!(m.compare_args, [(0, 5.0, 5.0)]);
}

#[test]
fn cond_mode1_swaps() {
    let mut m = mock_ok();
    cond(1, 1, 0).evaluate(21, 22, &mut m);
    assert_eq!(m.eval_args, [(22, 11)]);
}

#[test]
fn cond_mode2_object() {
    let mut m = mock_ok();
    cond(2, 1, 0).evaluate(21, 22, &mut m);
    assert_eq!(m.eval_args, [(13, 11)]);
}

#[test]
fn cond_mode3_actor_target() {
    let mut m = mock_ok();
    m.actor = true;
    m.actor_target = 31;
    cond(3, 1, 0).evaluate(21, 22, &mut m);
    assert_eq!(m.eval_args, [(31, 11)]);
}

#[test]
fn cond_mode4_secondary() {
    let mut m = mock_ok();
    m.secondary = 41;
    cond(4, 1, 0).evaluate(21, 22, &mut m);
    assert_eq!(m.eval_args, [(41, 11)]);
}

#[test]
fn cond_param_fallback_to_subject() {
    let mut m = mock_ok();
    m.resolve = true;
    let mut c = cond(0, 1, 0);
    c.data.param = 0;
    c.evaluate(21, 22, &mut m);
    assert_eq!(m.eval_args, [(21, 22)]);
}

#[test]
fn cond_needs_ref_blocks() {
    let mut m = mock_ok();
    m.entry.needs_ref = true;
    let (r, _) = cond(3, 1, 0).evaluate(21, 22, &mut m); // not actor -> actual 0
    assert!(!r);
    assert!(m.eval_args.is_empty());
}

#[test]
fn cond_special_104c_cmp2() {
    let mut m = mock_ok();
    m.compare_result = false;
    // flags: cmp op = 2 -> flags>>5 = 2 -> flags = 64
    let (_, s) = cond(0, 0x4c, 64).evaluate(21, 22, &mut m);
    assert!(s);
}

#[test]
fn cond_special_104c_cmp1_no() {
    let mut m = mock_ok();
    m.compare_result = false;
    let (_, s) = cond(0, 0x4c, 32).evaluate(21, 22, &mut m);
    assert!(!s);
}

#[test]
fn cond_special_1193() {
    let mut m = mock_ok();
    m.compare_result = false;
    let (_, s) = cond(0, 0x193, 0).evaluate(21, 22, &mut m);
    assert!(s);
}

#[test]
fn cond_global_value_used() {
    let mut m = mock_ok();
    let mut c = cond(0, 1, 4); // flags&4
    c.global_value = Some(9.0);
    c.evaluate(21, 22, &mut m);
    assert_eq!(m.compare_args, [(0, 5.0, 9.0)]);
}

// ---- process target ----
#[derive(Default)]
struct ProcMock {
    mode_value: u32,
    mode_calls: u32,
    linked_value: RefId,
    linked_calls: u32,
    secondary_value: RefId,
    secondary_calls: u32,
    link_owner_value: Option<RefId>,
    link_target_value: RefId,
}
impl ProcessSeams for ProcMock {
    fn mode(&mut self) -> u32 {
        self.mode_calls += 1;
        self.mode_value
    }
    fn linked(&mut self) -> RefId {
        self.linked_calls += 1;
        self.linked_value
    }
    fn secondary(&mut self, _i: RefId) -> RefId {
        self.secondary_calls += 1;
        self.secondary_value
    }
    fn link_owner(&mut self, _i: RefId) -> Option<RefId> {
        self.link_owner_value
    }
    fn link_target(&mut self, _i: RefId) -> RefId {
        self.link_target_value
    }
}

#[test]
fn proc_no_process() {
    let mut m = ProcMock::default();
    assert_eq!(process_target(false, 99, 7, &mut m), 7);
    assert_eq!(m.mode_calls, 0);
}

#[test]
fn proc_mode2_passthrough() {
    let mut m = ProcMock {
        mode_value: 2,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 7);
    assert_eq!(m.mode_calls, 1);
}

#[test]
fn proc_mode0_linked_twice() {
    let mut m = ProcMock {
        mode_value: 0,
        linked_value: 9,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 9);
    assert_eq!(m.mode_calls, 2);
    assert_eq!(m.linked_calls, 2);
}

#[test]
fn proc_mode6_secondary() {
    let mut m = ProcMock {
        mode_value: 6,
        secondary_value: 5,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 5);
    assert_eq!(m.secondary_calls, 2);
}

#[test]
fn proc_mode4_owner_match_target() {
    let mut m = ProcMock {
        mode_value: 4,
        link_owner_value: Some(99),
        link_target_value: 11,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 11);
}

#[test]
fn proc_mode4_target_absent_returns_input() {
    let mut m = ProcMock {
        mode_value: 4,
        link_owner_value: Some(99),
        link_target_value: 0,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 7);
}

#[test]
fn proc_mode4_owner_mismatch() {
    let mut m = ProcMock {
        mode_value: 5,
        link_owner_value: Some(55),
        link_target_value: 11,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 0);
}

#[test]
fn proc_mode3_input() {
    let mut m = ProcMock {
        mode_value: 3,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 7);
}

#[test]
fn proc_mode1_none() {
    let mut m = ProcMock {
        mode_value: 1,
        ..Default::default()
    };
    assert_eq!(process_target(true, 99, 7, &mut m), 0);
}
