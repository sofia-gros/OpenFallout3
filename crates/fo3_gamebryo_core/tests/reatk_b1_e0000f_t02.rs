//! 0x004e8150 trace-only expectations (written before implementation).
use fo3_gamebryo_core::reatk_b1_e0000f::m02::*;

fn st(gate: bool, process: Option<i32>, extra: i32) -> FlagState {
    FlagState { gate, process_level: process, extra_current: extra, events: Vec::new() }
}

#[test]
fn gate_value_level2_vs260_then_extra() {
    // level 2: vs260 fires, but (unsigned)2 <= 1 is false so the process
    // pointer is nulled and the value falls through to the extra list.
    let mut s = st(true, Some(2), 0);
    assert_eq!(set_process_flag(&mut s, 5), 5);
    assert_eq!(s.events, vec!["set_flag", "vs260", "extra_set"]);
}

#[test]
fn gate_level1_skips_vs260_but_applies() {
    let mut s = st(true, Some(1), 0);
    assert_eq!(set_process_flag(&mut s, 3), 3);
    assert_eq!(s.events, vec!["set_flag", "proc_apply"]);
}

#[test]
fn gate_level0_applies_without_vs260() {
    let mut s = st(true, Some(0), 0);
    assert_eq!(set_process_flag(&mut s, 3), 3);
    assert_eq!(s.events, vec!["set_flag", "proc_apply"]);
}

#[test]
fn gate_negative_level_no_process_apply_falls_to_extra() {
    // (unsigned)level <= 1 fails for level = -1 -> process treated as null
    let mut s = st(true, Some(-1), 0);
    assert_eq!(set_process_flag(&mut s, 4), 4);
    assert_eq!(s.events, vec!["set_flag", "vs260", "extra_set"]);
}

#[test]
fn gate_zero_value_clears_flag_then_extra_clear() {
    let mut s = st(true, None, 7);
    assert_eq!(set_process_flag(&mut s, 0), 0);
    assert_eq!(s.events, vec!["clear_flag", "extra_clear"]);
}

#[test]
fn gate_zero_value_with_process_level2_no_vs260_no_apply() {
    // value==0: vs260 requires value nonzero; proc_apply still runs (level 2 unsigned >1 -> null!) wait: level 2 -> (unsigned)2<=1 false -> no apply
    let mut s = st(true, Some(2), 0);
    assert_eq!(set_process_flag(&mut s, 0), 0);
    assert_eq!(s.events, vec!["clear_flag"]);
}

#[test]
fn no_gate_extra_same_value_no_events() {
    let mut s = st(false, None, 9);
    assert_eq!(set_process_flag(&mut s, 9), 9);
    assert!(s.events.is_empty());
}

#[test]
fn no_gate_extra_set_returns_value() {
    let mut s = st(false, None, 0);
    assert_eq!(set_process_flag(&mut s, 2), 2);
    assert_eq!(s.events, vec!["extra_set"]);
}
