// Trace expectations written from the canon traces BEFORE the implementations.
// Each expectation states the call order / return value the trace dictates.
use fo3_gamebryo_core::reatk_b1_6e0000d3::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m02::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m03::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m04::*;
use fo3_gamebryo_core::reatk_b1_6e0000d3::m09::*;

// ---- m01: 0x006fb820 animation start ----
// Trace: if this==player or v74() is none -> nothing happens.
#[test]
fn fb820_player_or_no_ctx_does_nothing() {
    let mut fx = AnimFx::default();
    let st = AnimStartState { is_player: true, has_anim_obj: true, proc: None, field_fc: 0, path_check: false, path_source: String::new(), base_key: 0, name: "n".into(), form_id: 1 };
    start_animation(7, &st, &mut fx);
    assert!(fx.log.is_empty());
}
// Trace: check_724400 true -> only mgr_6f3680(this).
#[test]
fn fb820_fast_path() {
    let mut fx = AnimFx { ctx: Some(3), fast: true, ..Default::default() };
    let st = AnimStartState { is_player: false, has_anim_obj: false, proc: None, field_fc: 0, path_check: false, path_source: String::new(), base_key: 0, name: "n".into(), form_id: 1 };
    start_animation(7, &st, &mut fx);
    assert_eq!(fx.log, vec!["v74", "check724400", "mgr6f3680:7"]);
}
// Trace: slow path with process kind 0, inner present: group = table[inner]; v108 x3 in order 0,1,2;
// base_init flag = !mode; path block truncates at last backslash.
#[test]
fn fb820_slow_path_group_from_table_and_path() {
    let mut fx = AnimFx { ctx: Some(3), fast: false, table: vec![0, 0, 0, 0, 42], mode: true, init_ok: true, ..Default::default() };
    let st = AnimStartState { is_player: false, has_anim_obj: true, proc: Some(ProcInfo { kind: 0, inner: Some(4) }), field_fc: 1, path_check: true, path_source: "a\\b\\c".into(), base_key: 9, name: "nm".into(), form_id: 5 };
    start_animation(7, &st, &mut fx);
    assert_eq!(fx.log, vec![
        "v74", "check724400", "call4e8150null", "v108:0:0", "v108:1:0", "v108:2:0",
        "makebase", "animforgroup:42", "actorbase", "v74", "v8b:0", "baseinit:!mode=false",
        "base464600:9:a\\b",
    ]);
}
// Trace: base_init failure -> error_log(name, form_id).
#[test]
fn fb820_init_failure_logs() {
    let mut fx = AnimFx { ctx: Some(3), init_ok: false, ..Default::default() };
    let st = AnimStartState { is_player: false, has_anim_obj: false, proc: None, field_fc: 2, path_check: false, path_source: String::new(), base_key: 0, name: "nm".into(), form_id: 5 };
    start_animation(7, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "errorlog:nm:5"));
}
// Trace: process kind 0/1 without inner and check_6f7110 true -> group = 1; other kinds -> group stays 0.
#[test]
fn fb820_group_fallback_and_other_kind() {
    let mut fx = AnimFx { ctx: Some(3), fallback: true, ..Default::default() };
    let st = AnimStartState { is_player: false, has_anim_obj: false, proc: Some(ProcInfo { kind: 1, inner: None }), field_fc: 2, path_check: false, path_source: String::new(), base_key: 0, name: "n".into(), form_id: 1 };
    start_animation(7, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "animforgroup:1"));
    let mut fx2 = AnimFx { ctx: Some(3), fallback: true, ..Default::default() };
    let st2 = AnimStartState { proc: Some(ProcInfo { kind: 5, inner: None }), ..st.clone() };
    start_animation(7, &st2, &mut fx2);
    assert!(fx2.log.iter().any(|l| l == "animforgroup:0"));
}

// ---- m01: 0x006f5830 gate predicate ----
// Trace order: vf22c(1) -> vf4a4 -> flag bit26 inverted -> proc vf3e0==9 -> vf1e4 unk116 != 0xFF.
#[test]
fn f5830_gate() {
    let base = GateState { vf22c_1: false, vf4a4: false, flags: 0, proc_vf3e0: None, vf1e4: None };
    assert!(gate_6f5830(&base)); // flags=0 -> ~(0)>>26 low bit = 1 -> passes
    assert!(!gate_6f5830(&GateState { vf22c_1: true, ..base.clone() }));
    assert!(!gate_6f5830(&GateState { vf4a4: true, ..base.clone() }));
    assert!(!gate_6f5830(&GateState { flags: 1 << 26, ..base.clone() }));
    assert!(!gate_6f5830(&GateState { proc_vf3e0: Some(9), ..base.clone() }));
    assert!(gate_6f5830(&GateState { proc_vf3e0: Some(8), ..base.clone() }));
    assert!(!gate_6f5830(&GateState { vf1e4: Some(0x10), ..base.clone() }));
    assert!(gate_6f5830(&GateState { vf1e4: Some(0xFF), ..base.clone() }));
}

// ---- m02: 0x006e8340 owner reset ----
// Trace: saved byte restored into state unk04 at the end; flag bit restored to its prior state:
// wasClear=true (bit 0) -> final flags &= ~1; wasClear=false -> final flags |= 1.
#[test]
fn e8340_flag_restore_and_order() {
    let mut fx = ResetFx::default();
    let mut st = ResetState { saved_byte: 0x5a, flags244: 0, has_cell: true, node_true: Some((true, true)), node_false: Some((true, false)) };
    reset_owner(true, &mut st, &mut fx);
    assert_eq!(st.flags244 & 1, 0);
    assert_eq!(fx.log.first().map(|s| s.as_str()), Some("setbyte04:0"));
    assert!(fx.log.iter().any(|l| l == "detach:true"));
    assert!(!fx.log.iter().any(|l| l == "detach:false")); // second node has no parent
    assert!(fx.log.iter().any(|l| l == "call619c40")); // reset=true
    assert_eq!(fx.log.last().map(|s| s.as_str()), Some("setstateunk04:90"));
    let mut fx2 = ResetFx::default();
    let mut st2 = ResetState { saved_byte: 1, flags244: 1, has_cell: false, node_true: None, node_false: None };
    reset_owner(false, &mut st2, &mut fx2);
    assert_eq!(st2.flags244 & 1, 1);
    assert!(!fx2.log.iter().any(|l| l == "call619c40"));
    assert!(!fx2.log.iter().any(|l| l == "cellremove"));
}

// ---- m03: 0x006f85a0 dialogue package install ----
// Trace: no reference after start -> false. Type 0x16 reference -> owner from extra list.
// Final: evaluation stored, returns true; mode forced to 1 when not already 1.
#[test]
fn f85a0_no_reference_returns_false() {
    let mut fx = InteractFx::default();
    let w = InteractWorld { current: None, reference: None, ..Default::default() };
    let src = PackageSource::default();
    assert!(!install_dialogue_package(1, &w, &src, &mut fx));
    assert_eq!(fx.log, vec!["stopcurrent", "startpackage:1"]);
}
#[test]
fn f85a0_full_install() {
    let mut fx = InteractFx { evaluation: 77, ..Default::default() };
    let w = InteractWorld { current: Some(2), reference: Some(2), ref_is_actor: true, target_has_process: true, target_is_self: false, target_is_player: false, target_busy: false, mode: 0, self_id: 1, player_id: 99, ..Default::default() };
    let src = PackageSource { value: 5, descriptor: 6, topic_key: 7, ..Default::default() };
    assert!(install_dialogue_package(1, &w, &src, &mut fx));
    assert!(fx.log.iter().any(|l| l == "setmode:1"));
    assert!(fx.log.iter().any(|l| l == "pkgeval:77"));
    // target is neither player nor self and source has no 3cc0/4020: target gets default package + talk state 1
    assert!(fx.log.iter().any(|l| l == "targettalkstate:1"));
}

// ---- m04: 0x006eb1a0 world init ----
// Trace: settings loop marks the first matching files; fallback only when check fails and none found;
// rate in 1..=199 -> global = 1000/rate.
#[test]
fn eb1a0_settings_and_rate() {
    let mut fx = InitFx { files: vec![Some(10), None], rate_ms: -1.0, ..Default::default() };
    let mut settings: [Setting; 10] = Default::default();
    settings[0] = Setting { is_string: true, value: "a".into() };
    settings[1] = Setting { is_string: true, value: "b".into() };
    settings[2] = Setting { is_string: false, value: "c".into() };
    let st = InitState { settings, check_4ac0: true, rate: 50, ..Default::default() };
    init_world(3, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "filemark:10:true"));
    assert!(!fx.log.iter().any(|l| l.starts_with("fallbackmark")));
    assert_eq!(fx.rate_ms, 20.0);
}
#[test]
fn eb1a0_fallback_and_rate_out_of_range() {
    let mut fx = InitFx { fallback_file: Some(8), rate_ms: -1.0, ..Default::default() };
    let st = InitState { check_4ac0: false, rate: 200, ..Default::default() };
    init_world(3, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "fallbackmark:8:true"));
    assert_eq!(fx.rate_ms, -1.0); // untouched outside 1..=199
}

// ---- m09: 0x006fd620 guard chain ----
// Trace: timer > 0 -> early return; bit21 -> return; no f8 -> return; b missing -> return;
// b busy flag -> v266(None) and return.
#[test]
fn fd620_early_returns() {
    let mut fx = GuardFx { timer: 0.5, ..Default::default() };
    let st = GuardState { field08: 0, has_f8: true, field_fc: 0, ..Default::default() };
    run_guard(1, &st, &mut fx);
    assert!(fx.log.is_empty());
    let mut fx2 = GuardFx { b: Some(4), b_busy: true, ..Default::default() };
    run_guard(1, &st, &mut fx2);
    assert_eq!(fx2.log, vec!["v266:none"]);
}
// Trace: fallthrough ends with v401 when b_799540 else v394(e); then 79b040 when !7650b0 else 79b4f0.
#[test]
fn fd620_fallthrough() {
    let mut fx = GuardFx { b: Some(4), b_flag: true, global_ok: false, ..Default::default() };
    let st = GuardState { field08: 0, has_f8: true, field_fc: 0, ..Default::default() };
    run_guard(1, &st, &mut fx);
    assert_eq!(fx.log, vec!["v401", "b79b040"]);
    let mut fx2 = GuardFx { b: Some(4), b_flag: false, global_ok: true, ..Default::default() };
    run_guard(1, &st, &mut fx2);
    assert_eq!(fx2.log, vec!["v394:none", "b79b4f0"]);
}
