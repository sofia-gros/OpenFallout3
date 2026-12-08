//! Trace-derived expectations for m01..m04 (written from the canon traces).
use fo3_script::reatk_6e_b1d2::m01::*;
use fo3_script::reatk_6e_b1d2::m02::*;
use fo3_script::reatk_6e_b1d2::m03::*;
use fo3_script::reatk_6e_b1d2::m04::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

// ---------- m01 ----------
#[test]
fn remove_pair_found_removes_both_in_order() {
    let log = new_log();
    let l = log.clone();
    let mut find = || Some(3usize);
    let mut rf = |i: usize| push(&l, format!("first:{i}"));
    let l2 = log.clone();
    let mut rs = |i: usize| push(&l2, format!("second:{i}"));
    assert!(remove_paired_entry(&mut find, &mut rf, &mut rs));
    assert_eq!(log.borrow().as_slice(), ["first:3", "second:3"]);
}

#[test]
fn remove_pair_missing_does_nothing() {
    let mut find = || None;
    let mut rf = |_: usize| panic!("must not remove");
    let mut rs = |_: usize| panic!("must not remove");
    assert!(!remove_paired_entry(&mut find, &mut rf, &mut rs));
    let mut find2 = || None;
    let mut re = |_: usize| panic!("must not remove");
    let mut rp = |_: usize| panic!("must not remove");
    assert!(!remove_keyed_pair(&mut find2, &mut re, &mut rp));
}

// ---------- m02: 006fc700 ----------
struct VoiceCase {
    sub: Vec<Option<i32>>,
    computed: i32,
    current: i32,
    leaf: Option<usize>,
    handle: usize,
    probe_result: i32,
}

fn run_voice(case: VoiceCase, host: bool, player: bool, arg: bool) -> Vec<String> {
    let log = new_log();
    let sub = Rc::new(RefCell::new(case.sub));
    let l = log.clone();
    let mut fx = VoiceFx {
        sub_field: &mut || {
            push(&l, "sub".into());
            sub.borrow_mut().remove(0)
        },
        compute_value: &mut || {
            push(&l, "compute".into());
            case.computed
        },
        current_value: &mut || {
            push(&l, "current".into());
            case.current
        },
        set_value: &mut |v| push(&l, format!("set:{v}")),
        fetch_leaf: &mut || {
            push(&l, "leaf".into());
            case.leaf
        },
        apply_to: &mut |t, v| push(&l, format!("apply:{t}:{v}")),
        player_node: &mut |second| {
            push(&l, format!("pnode:{second}"));
            if second { 200 } else { 100 }
        },
        self_node: &mut || {
            push(&l, "snode".into());
            300
        },
        lookup_handle: &mut |n, _m, _mode| {
            push(&l, format!("lookup:{n}"));
            case.handle
        },
        probe: &mut |n, _t, _mode| {
            push(&l, format!("probe:{n}"));
            case.probe_result
        },
    };
    propagate_voice_value(host, player, arg, 999, &mut fx);
    let out = log.borrow().clone();
    out
}

#[test]
fn voice_no_host_returns_immediately() {
    let out = run_voice(
        VoiceCase { sub: vec![], computed: 5, current: 5, leaf: None, handle: 0, probe_result: 0 },
        false, false, true,
    );
    assert!(out.is_empty());
}

#[test]
fn voice_sub_zero_returns_after_two_reads() {
    let out = run_voice(
        VoiceCase { sub: vec![Some(7), Some(0)], computed: 5, current: 5, leaf: None, handle: 0, probe_result: 0 },
        true, false, true,
    );
    assert_eq!(out, ["sub", "sub"]);
}

#[test]
fn voice_same_value_and_no_arg_returns() {
    let out = run_voice(
        VoiceCase { sub: vec![Some(7), Some(7)], computed: 5, current: 5, leaf: None, handle: 0, probe_result: 0 },
        true, false, false,
    );
    assert_eq!(out, ["sub", "sub", "compute", "current"]);
}

#[test]
fn voice_player_full_path() {
    let out = run_voice(
        VoiceCase { sub: vec![Some(7), Some(7)], computed: 5, current: 9, leaf: Some(50), handle: 60, probe_result: 1 },
        true, true, false,
    );
    assert_eq!(
        out,
        [
            "sub", "sub", "compute", "current", "set:5", "leaf", "apply:50:5",
            "pnode:false", "lookup:100", "apply:60:5", "probe:100", "apply:60:5",
            "pnode:true", "lookup:200", "apply:60:5", "probe:200", "apply:60:5",
        ]
    );
}

#[test]
fn voice_non_player_no_handle_probe_zero_handle() {
    let out = run_voice(
        VoiceCase { sub: vec![Some(7), Some(7)], computed: 5, current: 9, leaf: None, handle: 0, probe_result: 1 },
        true, false, true,
    );
    // arg=true: current not consulted; handle 0 -> no apply; probe true -> apply to 0
    assert_eq!(
        out,
        ["sub", "sub", "compute", "set:5", "leaf", "snode", "lookup:300", "probe:300", "apply:0:5"]
    );
}

// ---------- m02: 006fa340 ----------
#[test]
fn dispatch_busy_returns() {
    let log = new_log();
    let l = log.clone();
    let mut fx = DispatchFx {
        proc_reset_a: &mut || push(&l, "ra".into()),
        proc_set_flag: &mut |_| push(&l, "sf".into()),
        proc_reset_b: &mut || push(&l, "rb".into()),
        current_package: &mut || None,
        package_busy_check: &mut |_| false,
        self_notify: &mut || push(&l, "notify".into()),
        make_package: &mut |_| 1,
        package_init: &mut |_, _| push(&l, "init".into()),
        package_add_flags: &mut |_, _| push(&l, "flags".into()),
        make_temp_a: &mut || 2,
        temp_a_set_target: &mut |_, _| push(&l, "ta".into()),
        package_attach_a: &mut |_, _| push(&l, "aa".into()),
        drop_temp: &mut |_| push(&l, "drop".into()),
        make_temp_b: &mut || 3,
        package_attach_b: &mut |_, _| push(&l, "ab".into()),
        package_set_type: &mut |_, _| push(&l, "type".into()),
        package_data_clear: &mut |_, _| push(&l, "dc".into()),
        package_data_set_target: &mut |_, _| push(&l, "dt".into()),
        package_data_set_flag: &mut |_, _| push(&l, "df".into()),
        proc_begin: &mut || push(&l, "begin".into()),
        proc_set_self: &mut |_| push(&l, "pself".into()),
        self_dispatch: &mut |_, _, _| push(&l, "dispatch".into()),
        manager_notify: &mut || push(&l, "mgr".into()),
    };
    dispatch_target_package(1, 10, 20, &mut fx);
    assert!(log.borrow().is_empty());
    dispatch_target_package(0, 10, 20, &mut fx);
    assert_eq!(
        log.borrow().as_slice(),
        ["ra", "sf", "rb", "init", "flags", "ta", "aa", "drop", "ab", "drop", "type", "dc", "dt", "df", "begin", "pself", "dispatch", "mgr"]
    );
}

// ---------- m03: 006fce90 ----------
struct TravelCase {
    current: Option<(usize, i32)>,
    location: Option<usize>,
    ref_field: usize,
    process_value: f32,
    combat: bool,
    busy: bool,
}

fn run_travel(case: TravelCase, a5: Option<usize>, a6: Option<usize>, a7: f32, a8: f32) -> Vec<String> {
    let log = new_log();
    let l = log.clone();
    let mut fx = TravelFx {
        is_busy: &mut |_| case.busy,
        combat_state: &mut || case.combat,
        current_package: &mut || case.current,
        make_package: &mut |_, _, _| {
            push(&l, "make".into());
            70
        },
        package_set_target: &mut |_, _| push(&l, "ptarget".into()),
        package_location: &mut |_| case.location,
        make_location: &mut || {
            push(&l, "makeloc".into());
            71
        },
        package_attach_location: &mut |_, _| push(&l, "attachloc".into()),
        location_set_target: &mut |_, _| push(&l, "loctarget".into()),
        location_set_distance: &mut |_, d| push(&l, format!("locdist:{d}")),
        process_reset: &mut || push(&l, "reset".into()),
        make_descriptor: &mut || {
            push(&l, "makedesc".into());
            72
        },
        descriptor_set_radius: &mut |_, r| push(&l, format!("radius:{r}")),
        descriptor_set_ref: &mut |_, _| push(&l, "dref".into()),
        descriptor_set_form: &mut |_, _| push(&l, "dform".into()),
        package_set_flag80: &mut |_, _| push(&l, "f80".into()),
        package_attach_descriptor: &mut |_, _| push(&l, "attachdesc".into()),
        package_set_ref_field: &mut |_, _| push(&l, "setref".into()),
        package_ref_field: &mut |_| case.ref_field,
        process_value: &mut || case.process_value,
        process_set_value: &mut |v| push(&l, format!("setval:{v}")),
        package_setup_default: &mut |_, _, _| push(&l, "setup".into()),
        descriptor_finalize: &mut |_| push(&l, "fin".into()),
        release_to_pool: &mut |_| push(&l, "pool".into()),
        process_on_start: &mut |_| push(&l, "onstart".into()),
        package_set_flag_a8: &mut |_, v| push(&l, format!("fa8:{v}")),
        package_set_type: &mut |_, t| push(&l, format!("type:{t}")),
        package_timer: &mut |_| 5,
        package_timer_base: &mut |_| 30,
        package_set_timer_base: &mut |_, v| push(&l, format!("tbase:{v}")),
        package_set_flag94: &mut |_, _| push(&l, "f94".into()),
        package_set_flag81: &mut |_, v| push(&l, format!("f81:{v}")),
        package_mask_flags: &mut |_, m| push(&l, format!("mask:{m:x}")),
        start_package: &mut |_, r, _| push(&l, format!("start:{r}")),
    };
    start_travel_package(0, false, 10, 20, true, true, true, a5, a6, a7, a8, &mut fx);
    let out = log.borrow().clone();
    out
}

#[test]
fn travel_reuse_and_ref_path() {
    let out = run_travel(
        TravelCase { current: Some((70, 0x16)), location: Some(71), ref_field: 0, process_value: 1.0, combat: false, busy: false },
        None, Some(88), 3.9, 2.5,
    );
    assert_eq!(
        out,
        ["ptarget", "loctarget", "locdist:3", "reset", "makedesc", "radius:2", "dref", "f80", "attachdesc", "setref", "fin", "pool", "fa8:true", "type:19", "tbase:25", "f94", "f81:true", "mask:f9ffffff", "start:true"]
    );
}

#[test]
fn travel_default_setup_sets_value_and_notifies() {
    let out = run_travel(
        TravelCase { current: None, location: None, ref_field: 0, process_value: 0.0, combat: true, busy: false },
        None, None, -1.0, -1.0,
    );
    assert_eq!(
        out,
        ["make", "ptarget", "makeloc", "attachloc", "loctarget", "reset", "makedesc", "setval:20", "setup", "fin", "pool", "onstart", "fa8:true", "type:19", "tbase:25", "f94", "f81:true", "mask:f9ffffff", "start:false"]
    );
}

// ---------- m04: 006fd240 ----------
#[test]
fn damage_full_path() {
    let log = new_log();
    let l = log.clone();
    let mut fx = DamageFx {
        self_blocked: &mut || false,
        player_field: &mut || 500,
        actor_value: &mut |_, _, _| -2.0,
        flag_check: &mut || false,
        attacker_check: &mut |_| {
            push(&l, "acheck".into());
            true
        },
        self_check: &mut || true,
        process_notify: &mut |_, d| {
            push(&l, format!("notify:{d}"));
            60
        },
        notify_trigger: &mut |_| push(&l, "trigger".into()),
        has_process: &mut || true,
        extra_check: &mut || false,
        process_apply: &mut |_, d| push(&l, format!("papply:{d}")),
        apply_value: &mut |k, v, _| push(&l, format!("apply:{k}:{v}")),
        report_damage: &mut |d, _| push(&l, format!("report:{d}")),
        self_value: &mut |_| 10.0,
        finish_check: &mut |_| true,
    };
    // d = (-(-3)) * (-2) = -6; d = -d = 6 > 0 -> positive branch runs.
    let result = apply_actor_damage(-3.0, 4.0, Some(9), 5.0, &mut fx);
    assert!(result);
    assert_eq!(
        log.borrow().as_slice(),
        ["acheck", "acheck", "notify:6", "trigger", "papply:6", "apply:16:-6", "report:-3", "apply:22:-4"]
    );
}

#[test]
fn damage_positive_branch() {
    let log = new_log();
    let l = log.clone();
    let mut fx = DamageFx {
        self_blocked: &mut || false,
        player_field: &mut || 500,
        actor_value: &mut |_, _, _| 2.0,
        flag_check: &mut || false,
        attacker_check: &mut |_| {
            push(&l, "acheck".into());
            true
        },
        self_check: &mut || true,
        process_notify: &mut |_, d| {
            push(&l, format!("notify:{d}"));
            60
        },
        notify_trigger: &mut |_| push(&l, "trigger".into()),
        has_process: &mut || true,
        extra_check: &mut || false,
        process_apply: &mut |_, d| push(&l, format!("papply:{d}")),
        apply_value: &mut |k, v, _| push(&l, format!("apply:{k}:{v}")),
        report_damage: &mut |d, _| push(&l, format!("report:{d}")),
        self_value: &mut |_| 0.0,
        finish_check: &mut |_| false,
    };
    // d = -(3*2) = -6; d = 6 > 0
    let result = apply_actor_damage(3.0, 0.0, Some(9), 5.0, &mut fx);
    assert!(!result);
    assert_eq!(
        log.borrow().as_slice(),
        ["acheck", "acheck", "notify:6", "trigger", "papply:6", "apply:16:-6", "report:3"]
    );
}

// ---------- m04: 006fd3d0 ----------
#[test]
fn entry_update_full_path() {
    let log = new_log();
    let l = log.clone();
    let mut fx = EntryFx {
        get_entry: &mut || Some(EntryInfo { id: 1, ref_id: 42, ref_flags: 0, inner: 7 }),
        get_target: &mut || Some(99),
        process_present: &mut || true,
        process_ready: &mut || true,
        holder_ready: &mut |_| false,
        is_form: &mut |_| true,
        self_key: &mut || 5,
        get_node: &mut |_| Some(([1.0, 2.0, 3.0], [0.0, 0.0, 0.0])),
        build_result: &mut |_, _, _, _, _| 77,
        notify_result: &mut |r| push(&l, format!("notify:{r}")),
        process_flag_set: &mut |a, _, _| push(&l, format!("flagset:{a}")),
        self_check: &mut || true,
        process_handle: &mut |_| 78,
        handle_trigger: &mut |h| push(&l, format!("trigger:{h}")),
    };
    update_entry_target(&mut fx);
    assert_eq!(log.borrow().as_slice(), ["notify:77", "flagset:1", "trigger:78"]);
}

#[test]
fn entry_update_flagged_ref_returns() {
    let log = new_log();
    let l = log.clone();
    let mut fx = EntryFx {
        get_entry: &mut || Some(EntryInfo { id: 1, ref_id: 42, ref_flags: 0x20, inner: 7 }),
        get_target: &mut || Some(99),
        process_present: &mut || panic!("must not be called"),
        process_ready: &mut || true,
        holder_ready: &mut |_| false,
        is_form: &mut |_| true,
        self_key: &mut || 5,
        get_node: &mut |_| None,
        build_result: &mut |_, _, _, _, _| 77,
        notify_result: &mut |r| push(&l, format!("notify:{r}")),
        process_flag_set: &mut |_, _, _| push(&l, "flagset".into()),
        self_check: &mut || true,
        process_handle: &mut |_| 78,
        handle_trigger: &mut |h| push(&l, format!("trigger:{h}")),
    };
    update_entry_target(&mut fx);
    assert!(log.borrow().is_empty());
}

// VV-143 (006fd240): the actor-value seam receives the bool check result,
// and a true check result suppresses the process apply.
#[test]
fn damage_flag_check_gates_process_apply() {
    let log = new_log();
    let l = log.clone();
    let mut fx = DamageFx {
        self_blocked: &mut || false,
        player_field: &mut || 500,
        actor_value: &mut |_, _, flag: bool| {
            push(&l, format!("avalue:{flag}"));
            2.0
        },
        flag_check: &mut || true,
        attacker_check: &mut |_| true,
        self_check: &mut || false,
        process_notify: &mut |_, _| 60,
        notify_trigger: &mut |_| {},
        has_process: &mut || true,
        extra_check: &mut || false,
        process_apply: &mut |_, d| push(&l, format!("papply:{d}")),
        apply_value: &mut |k, v, _| push(&l, format!("apply:{k}:{v}")),
        report_damage: &mut |d, _| push(&l, format!("report:{d}")),
        self_value: &mut |_| 0.0,
        finish_check: &mut |_| true,
    };
    let result = apply_actor_damage(3.0, 0.0, None, 5.0, &mut fx);
    assert!(result);
    assert_eq!(log.borrow().as_slice(), ["avalue:true", "apply:16:-6", "report:3"]);
}
