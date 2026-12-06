//! 0x004f0de0 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m08::*;

fn ev(s: &InitState) -> Vec<&str> { s.events.iter().map(|x| x.as_str()).collect() }

fn st() -> InitState {
    InitState { initialized: false, check_a: false, base_type: 0, base_deleted: false, base_present: true,
        pos_finite: [true; 3], pos_inf: [false; 3], rot_finite: [true; 3], rot_inf: [false; 3],
        health: 1.0, max_health: 100, type41_extra: 0, has_39f90: false, scale: 1.0,
        scale_extra: false, world: false, is_actor: false, actor_ready: false, has_actor_state: false,
        check_7d80: false, is_npc: false, npc_flag: false, base_data_check: false, check_7a00: false,
        essential: false, check_edf90: false, linked: false, linked_extra510: false, linked_disabled: false,
        disabled: false, check_564e60: false, parent_cell: false, parent_interior: false,
        check_b010: false, extra110: false, warning_count_after: 0, container: false, selection_check: false,
        base_549580: false, position: [1.0, 2.0, 3.0], rotation: [0.0, 0.0, 0.5],
        warning_count: 7, events: Vec::new() }
}

#[test]
fn initialized_returns_immediately() {
    let mut s = st(); s.initialized = true;
    initialize_ref(&mut s);
    assert!(s.events.is_empty());
}

#[test]
fn check_a_triggers_fixup_first() {
    let mut s = st(); s.check_a = true;
    initialize_ref(&mut s);
    assert_eq!(s.events[0], "fixup_a");
    assert_eq!(s.events[1], "warn_state_on");
}

#[test]
fn corrupt_position_reset_to_zero() {
    let mut s = st(); s.pos_finite = [true, false, true];
    initialize_ref(&mut s);
    assert_eq!(s.position, [0.0, 0.0, 0.0]);
    assert!(ev(&s).contains(&"log_corrupt_pos"));
}

#[test]
fn inf_rotation_reset_to_zero() {
    let mut s = st(); s.rot_inf = [false, true, false];
    initialize_ref(&mut s);
    assert_eq!(s.rotation, [0.0, 0.0, 0.0]);
    assert!(ev(&s).contains(&"log_corrupt_rot"));
}

#[test]
fn valid_transform_kept_and_rotation_wrapped_event() {
    let mut s = st();
    initialize_ref(&mut s);
    assert_eq!(s.position, [1.0, 2.0, 3.0]);
    assert!(ev(&s).contains(&"wrap_rot_z"));
}

#[test]
fn health_scaled_by_max_when_not_one() {
    let mut s = st(); s.health = 0.5; s.max_health = 100;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"set_health:50"));
}

#[test]
fn health_one_no_set() {
    let mut s = st();
    initialize_ref(&mut s);
    assert!(!ev(&s).iter().any(|e| e.starts_with("set_health")));
}

#[test]
fn type41_single_extra_sets_component() {
    let mut s = st(); s.base_type = 41; s.type41_extra = 1;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"set_component"));
}

#[test]
fn warning_restore_order_at_end_of_header_phase() {
    let mut s = st(); s.warning_count_after = 2; s.parent_cell = true; s.parent_interior = true;
    initialize_ref(&mut s);
    let off = ev(&s).iter().position(|e| *e == "warn_state_off").unwrap();
    assert_eq!(ev(&s)[off + 1], "log_warn_interior");
    assert_eq!(s.warning_count, 7);
}

#[test]
fn no_warnings_no_log() {
    let mut s = st();
    initialize_ref(&mut s);
    assert!(!ev(&s).iter().any(|e| e.starts_with("log_warn")));
}

#[test]
fn container_selection_flow() {
    let mut s = st(); s.container = true; s.selection_check = true;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"sel_init"));
    assert!(ev(&s).contains(&"extra_b8e0"));
}

#[test]
fn disabled_with_base_check_notifies_world() {
    let mut s = st(); s.base_549580 = true; s.disabled = true; s.world = true;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"world_notify"));
}

#[test]
fn actor_unready_initializes_and_state_event() {
    let mut s = st(); s.is_actor = true; s.actor_ready = false; s.has_actor_state = false; s.check_7d80 = true;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"init_actor"));
    assert!(ev(&s).contains(&"actor_state_event"));
}

#[test]
fn non_actor_edf90_sets_ref_vector() {
    let mut s = st(); s.check_edf90 = true;
    initialize_ref(&mut s);
    assert!(ev(&s).contains(&"set_ref_vector"));
}
