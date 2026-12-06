//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m02::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn e6030_scale() {
    let o = scaled_vec((1.0, 2.0, -1.0));
    assert!((o.0 - 6.9990401f32).abs() < 1e-5);
    assert!((o.2 + 6.9990401f32).abs() < 1e-5);
}
#[test]
fn e6280_locks() {
    let mut log = Log::new();
    locked_dispatch(true, true, 5, &mut log);
    assert_eq!(log, ["lock", "method", "sub", "lock"]);
    let mut log = Log::new();
    locked_dispatch(true, false, 5, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    locked_dispatch(false, true, 5, &mut log);
    assert!(log.is_empty());
}
#[test]
fn e6730_update_gate() {
    let mut log = Log::new();
    gated_update(false, true, true, &mut log);
    assert_eq!(log, ["update1", "base"]);
    let mut log = Log::new();
    gated_update(true, true, true, &mut log);
    assert_eq!(log, ["base"]);
    let mut log = Log::new();
    gated_update(false, false, true, &mut log);
    assert_eq!(log, ["base"]);
}
#[test]
fn e6770_names() {
    // first call, own name non-empty -> global placeholder
    let mut re = false;
    let out = resolve_name(&mut re, Some("abc"), false, false, None, None);
    assert_eq!(out, NameOut::Global);
    assert!(!re);
    // reentry set -> skip first block; base present, base name empty, other name used
    let mut re = true;
    let out = resolve_name(&mut re, None, true, false, Some(""), Some("other"));
    assert_eq!(out, NameOut::Name(Some("other".to_string())));
    // nothing -> global
    let mut re = true;
    let out = resolve_name(&mut re, None, false, false, None, None);
    assert_eq!(out, NameOut::Global);
}
#[test]
fn e6a20_bit() {
    assert_eq!(flag_bit20(true, 0xfffff), 0);
    assert_eq!(flag_bit20(false, 1 << 20), 1);
    assert_eq!(flag_bit20(false, 0), 0);
}
#[test]
fn e6a40_set_clear() {
    assert_eq!(apply_bit20(0, true, false), 0x100000);
    assert_eq!(apply_bit20(0x100000, false, false), 0);
    assert_eq!(apply_bit20(0x100000, false, true), 0x100000);
}
#[test]
fn e6c50_paths() {
    let base = C50 { flag5: false, is_container_type: true, npc_range_le1: false, unk60_zero: false,
        call_nonzero: false, v1d0_nonzero: false, has_container: true, has_list: true, list_ok: true,
        extra_a: false, extra_b: false, call518_ok: false, extra_flag: false, vfc_ok: false };
    let mut log = Log::new();
    assert!(container_check(&base, &mut log));
    let mut log = Log::new();
    assert!(!container_check(&C50 { flag5: true, ..base }, &mut log));
    // npc range, unk60 nonzero, call nonzero -> container path
    let c = C50 { is_container_type: false, npc_range_le1: true, unk60_zero: false, call_nonzero: true, ..base };
    let mut log = Log::new();
    assert!(container_check(&c, &mut log));
    // falls to extra part: a present, call518 fails, b present -> mark event
    let c = C50 { is_container_type: false, npc_range_le1: false, has_container: false,
        extra_a: true, extra_b: true, call518_ok: false, extra_flag: true, vfc_ok: false, ..base };
    let mut log = Log::new();
    assert!(!container_check(&c, &mut log));
    assert_eq!(log, ["mark80000000", "v140"]);
}
#[test]
fn e6ea0_record() {
    let mut log = Log::new();
    set_key_record(0x27, Some(true), 3, true, &mut log);
    assert_eq!(log, ["mark", "set", "remove"]);
    let mut log = Log::new();
    set_key_record(0x27, None, 3, true, &mut log);
    assert_eq!(log, ["mark", "create", "add", "set"]);
    let mut log = Log::new();
    set_key_record(0x27, None, 3, false, &mut log);
    assert_eq!(log, ["mark"]);
    let mut log = Log::new();
    set_key_record(0x26, Some(false), 3, true, &mut log);
    assert!(log.is_empty());
}
#[test]
fn e6f90_entry() {
    let mut log = Log::new();
    set_entry_82(Some(false), 1, 2, true, &mut log);
    assert_eq!(log, ["mark", "set"]);
    let mut log = Log::new();
    set_entry_82(Some(true), 1, 2, true, &mut log);
    assert_eq!(log, ["mark", "set", "remove"]);
    let mut log = Log::new();
    set_entry_82(None, 1, 0, true, &mut log);
    assert_eq!(log, ["mark"]);
    let mut log = Log::new();
    set_entry_82(None, 1, 2, true, &mut log);
    assert_eq!(log, ["mark", "create", "add", "set"]);
}
#[test]
fn e7070_conditions() {
    // type 0x27, flag=true, base has i=2, a missing -> return 2
    let has = |i: u32| i == 2;
    assert_eq!(condition_index(0x27, true, &has, None, None), 2);
    // all pass -> -1
    let has = |_: u32| true;
    let a = |_: u32| true;
    assert_eq!(condition_index(0x27, true, &has, Some(&a), None), -1);
    // other type, flag -> 0
    assert_eq!(condition_index(0x10, true, &has, None, None), 0);
    // other type, no flag, neither a nor b -> 0
    assert_eq!(condition_index(0x10, false, &has, None, None), 0);
    // other type, no flag, a present but fails at 0, b missing -> 0 (returns i=0)
    let a0 = |_: u32| false;
    assert_eq!(condition_index(0x10, false, &has, Some(&a0), None), 0);
}
#[test]
fn e71a0_loop() {
    // entry present and zero on i=1 only
    let entries: Vec<Option<bool>> = (0..30).map(|i| if i == 1 { Some(true) } else { None }).collect();
    let mut log = Log::new();
    let (iters, removed) = clear_all_keys(true, 0x27, &entries, &mut log);
    assert_eq!((iters, removed), (30, 1));
    let mut log = Log::new();
    let (iters, _) = clear_all_keys(true, 0x26, &entries, &mut log);
    assert_eq!(iters, 0);
}
#[test]
fn e7300_health() {
    assert_eq!(set_health(5.0, None, None), HealthOut::NoForm);
    assert_eq!(set_health(5.0, Some(5.0), Some(9.0)), HealthOut::Removed);
    assert_eq!(set_health(7.0, Some(5.0), Some(9.0)), HealthOut::Stored(7.0));
    assert_eq!(set_health(7.0, Some(5.0), None), HealthOut::Created(7.0));
    assert_eq!(set_health(5.0, Some(5.0), None), HealthOut::NoChange);
}
#[test]
fn e74b0_record() {
    let mut log = Log::new();
    assert!(!get_or_create_record(true, &mut log));
    assert!(log.is_empty());
    let mut log = Log::new();
    assert!(get_or_create_record(false, &mut log));
    assert_eq!(log, ["create", "add", "mark20000"]);
}
#[test]
fn e7540_chain() {
    let mut log = Log::new();
    notify_owner(true, true, &mut log);
    assert_eq!(log, ["clear", "child_call", "cleanup", "mark20000"]);
    let mut log = Log::new();
    notify_owner(false, false, &mut log);
    assert_eq!(log, ["clear", "mark20000"]);
}
