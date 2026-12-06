//! 0x004fb3f0 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m10::*;

fn st() -> LoadState {
    LoadState { deleted: false, disabled: false, base_present: true, base_type: 0, cell_toggle: false,
        scene: 0, created_scene: 0, source_scene: 0, prim: false, transform_source: false, global_716c4: false, base_special_id: false,
        immediate: 0, needs_reset: false, destructible: false, modifier_value: 0.0, damaged: false,
        tex_swap: false, base_special: false, is_actor: false, collision: false, havok_disabled: false,
        random_phase: false, random_value: 0, flag150: false, check_6a20: false, world_diff: [0.0; 3],
        enable_chain: false, flag15c: false, flagb8: false, had_extra_11f20: false,
        linked_present: false, link_missing: false, base_flag30: false, bounds_ok: false,
        scale: 1.0, events: Vec::new(), position: [0.0; 3] }
}

#[test]
fn deleted_or_disabled_returns_zero() {
    let mut s = st(); s.deleted = true;
    assert_eq!(load_3d(&mut s), 0);
    let mut s = st(); s.disabled = true;
    assert_eq!(load_3d(&mut s), 0);
}

#[test]
fn existing_scene_returned_without_creation() {
    let mut s = st(); s.scene = 42;
    assert_eq!(load_3d(&mut s), 42);
    assert_eq!(s.events, vec!["prepare_4000"]);
}

#[test]
fn type35_header_events() {
    let mut s = st(); s.base_type = 35; s.cell_toggle = true; s.scene = 5;
    load_3d(&mut s);
    assert_eq!(s.events[0], "water_343b0");
    assert!(s.events.contains(&"cell_toggle_enable"));
}

#[test]
fn creation_from_base_when_no_scene() {
    let mut s = st(); s.created_scene = 9;
    assert_eq!(load_3d(&mut s), 9);
    assert!(s.events.contains(&"create_from_base"));
    assert!(s.events.contains(&"fac30_scene"));
}

#[test]
fn immediate_creation_uses_direct_attach() {
    let mut s = st(); s.created_scene = 9; s.immediate = 1;
    load_3d(&mut s);
    assert!(s.events.contains(&"direct_attach"));
    assert!(s.events.contains(&"scene_addref"));
    assert!(!s.events.contains(&"fac30_scene"));
}

#[test]
fn transform_source_path_sets_flag_and_resets_transform() {
    let mut s = st(); s.prim = true; s.transform_source = true; s.created_scene = 7; s.source_scene = 7;
    load_3d(&mut s);
    assert!(s.events.contains(&"source_prepare"));
    assert!(s.events.contains(&"source_zero_w"));
    assert!(s.events.contains(&"flag_5f60_4"));
}

#[test]
fn collision_flag_and_havok_branch() {
    let mut s = st(); s.created_scene = 3; s.collision = true;
    load_3d(&mut s);
    assert!(s.events.contains(&"flag_5f60_2_true"));
    assert!(s.events.contains(&"havok_4f37d0"));
    let mut s = st(); s.created_scene = 3; s.collision = true; s.havok_disabled = true;
    load_3d(&mut s);
    assert!(s.events.contains(&"havok_4ef270"));
}

#[test]
fn set_animation_called_during_creation() {
    let mut s = st(); s.created_scene = 3;
    load_3d(&mut s);
    assert!(s.events.contains(&"set_animation_call"));
}

#[test]
fn flag15c_and_flagb8_tail() {
    let mut s = st(); s.scene = 5; s.flag15c = true; s.flagb8 = true;
    load_3d(&mut s);
    assert!(s.events.contains(&"finalizer_5e54d0"));
    assert!(s.events.contains(&"b2b300_50"));
}

#[test]
fn immediate_clears_tls() {
    let mut s = st(); s.scene = 5; s.immediate = 1;
    load_3d(&mut s);
    assert!(s.events.contains(&"clear_tls"));
}

#[test]
fn was_null_type35_bounds_failure_logs() {
    let mut s = st(); s.created_scene = 8; s.base_type = 35; s.bounds_ok = false;
    load_3d(&mut s);
    assert!(s.events.contains(&"update_bounds"));
    assert!(s.events.contains(&"log_bounds_fail"));
}

#[test]
fn was_null_linked_attach_when_missing() {
    let mut s = st(); s.created_scene = 8; s.linked_present = true; s.link_missing = true;
    load_3d(&mut s);
    assert!(s.events.contains(&"linked_attach"));
}
