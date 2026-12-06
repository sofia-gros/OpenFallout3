//! Tests for module group F. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_f_005a0140::*;
use crate::reatk_b1_5a0000::measured_f_005ade90::*;

#[derive(Default)]
struct AdjRec { log: Vec<String>, exists: bool, enabled: bool, member: bool }
impl AdjustSeams for AdjRec {
    fn tls_enter(&mut self) { self.log.push("enter".into()); }
    fn tls_exit(&mut self) { self.log.push("exit".into()); }
    fn table_exists(&mut self) -> bool { self.exists }
    fn checker_enabled(&mut self) -> bool { self.enabled }
    fn membership(&mut self) -> bool { self.member }
    fn table_adjust(&mut self, _v: f32) { self.log.push("adjust".into()); }
    fn post_routine(&mut self, _v: &mut f32, _a: i32) { self.log.push("post".into()); }
}

#[test]
fn adjust_cases() {
    let mut v = -1.0f32;
    let mut rec = AdjRec { exists: true, enabled: true, member: false, log: vec![] };
    adjust_actor_value(&mut v, 0, &mut rec);
    assert_eq!(rec.log, vec!["enter", "adjust", "post", "exit"]);
    // value > 0 and membership false -> no adjust
    let mut v2 = 5.0f32;
    let mut rec2 = AdjRec { exists: true, enabled: true, member: false, log: vec![] };
    adjust_actor_value(&mut v2, 0, &mut rec2);
    assert_eq!(rec2.log, vec!["enter", "exit"]);
    // disabled checker -> no adjust even for value <= 0
    let mut v3 = -1.0f32;
    let mut rec3 = AdjRec { exists: true, enabled: false, member: true, log: vec![] };
    adjust_actor_value(&mut v3, 0, &mut rec3);
    assert_eq!(rec3.log, vec!["enter", "exit"]);
}

struct CondRec { results: std::collections::HashMap<usize, (bool, bool)> }
impl ConditionSeams for CondRec {
    fn eval_condition(&mut self, index: usize, deferred: &mut bool) -> bool {
        let (r, d) = self.results[&index];
        *deferred = d;
        r
    }
    fn replace_object(&mut self) {}
}

fn cond(t: i32, flags: u32) -> Condition { Condition { cond_type: t, flags } }

#[test]
fn condition_cases() {
    // empty list -> true, deferred false
    let mut rec = CondRec { results: Default::default() };
    let mut def = true;
    assert!(evaluate_conditions(&[], false, &mut def, &mut rec));
    assert!(!def);
    // single AND condition false -> false
    let mut rec = CondRec { results: [(0, (false, false))].into_iter().collect() };
    let mut def = false;
    assert!(!evaluate_conditions(&[cond(0, 0)], false, &mut def, &mut rec));
    // two AND conditions true -> true
    let mut rec = CondRec { results: [(0, (true, false)), (1, (true, false))].into_iter().collect() };
    let mut def = false;
    assert!(evaluate_conditions(&[cond(0, 0), cond(0, 0)], false, &mut def, &mut rec));
    // OR group: first (flagged) false, second (flagged) true, third (unflagged) true
    // group result true -> passed stays true
    let mut rec = CondRec { results: [(0, (false, false)), (1, (true, false)), (2, (true, false))].into_iter().collect() };
    let mut def = false;
    assert!(evaluate_conditions(&[cond(0, 1), cond(0, 1), cond(0, 0)], false, &mut def, &mut rec));
    // OR group all false -> passed false
    let mut rec = CondRec { results: [(0, (false, false)), (1, (false, false))].into_iter().collect() };
    let mut def = false;
    assert!(!evaluate_conditions(&[cond(0, 1), cond(0, 0)], false, &mut def, &mut rec));
    // limited skip: type 0x10 < 0x44 -> skipped counts as true without eval
    let mut rec = CondRec { results: Default::default() };
    let mut def = false;
    assert!(evaluate_conditions(&[cond(0x10, 0)], true, &mut def, &mut rec));
    // deferred then final reset: single condition deferred=true, result=true
    // -> passed true; (passed||failed) resets deferred to false
    let mut rec = CondRec { results: [(0, (true, true))].into_iter().collect() };
    let mut def = false;
    assert!(evaluate_conditions(&[cond(0, 0)], false, &mut def, &mut rec));
    assert!(!def);
}
