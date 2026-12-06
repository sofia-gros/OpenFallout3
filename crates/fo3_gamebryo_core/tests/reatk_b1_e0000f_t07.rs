//! 0x004f9c50 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m07::*;

fn ev(s: &AnimState) -> Vec<&str> { s.events.iter().map(|x| x.as_str()).collect() }

fn st(t: u8) -> AnimState {
    AnimState { has_root: true, deleted: false, base_type: t, is_actor: false, has_biped: false,
        model: String::new(), name: String::new(), race_present: false,
        type40_check: false, has_controllers: false, manager: false, cumulative: false,
        base_check: false, extra_open: false, global_flag2: false, old_open: false, changed: false,
        activated_result: false, seq: None, seq2: None, seq0: None, root_after: true,
        anim_init: false, scale_positive: false, models_present: false, model_path: String::new(),
        process_level: None, anim_unk08: false, controller: false, saved: None,
        events: Vec::new() }
}

#[test]
fn no_root_returns_after_anim_call() {
    let mut s = st(0); s.has_root = false;
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150"]);
}

#[test]
fn deleted_returns() {
    let mut s = st(0); s.deleted = true;
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150"]);
}

#[test]
fn plain_type_no_controllers_updates_zero() {
    let mut s = st(10);
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150", "update_root:0:0"]);
}

#[test]
fn type40_lights_then_default_block() {
    let mut s = st(40); s.type40_check = true;
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150", "set_lights", "update_root:0:0"]);
}

#[test]
fn manager_missing_updates_zero() {
    let mut s = st(10); s.has_controllers = true; s.manager = false;
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150", "update_root:0:0"]);
}

#[test]
fn manager_sequence_plays_and_updates_end() {
    let mut s = st(10); s.has_controllers = true; s.manager = true;
    s.seq = Some(Seq { not_looping: false, end: 2.5 });
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150", "set_flag_10000000", "play_seq", "seq_offset", "update_root:2.5:1"]);
}

#[test]
fn manager_nonlooping_sequence_logs() {
    let mut s = st(10); s.has_controllers = true; s.manager = true;
    s.seq = Some(Seq { not_looping: true, end: 2.5 });
    set_animation(&mut s);
    assert!(ev(&s).contains(&"log_idle"));
    assert!(!ev(&s).contains(&"play_seq"));
}

#[test]
fn manager_no_sequence_not_activated_plays_first() {
    let mut s = st(10); s.has_controllers = true; s.manager = true;
    s.seq = None; s.seq2 = None;
    // seq_at(0) modeled by seq_fallback in state: use seq=None and fallback end via field seq0
    s.seq0 = Some(Seq { not_looping: false, end: 1.25 });
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150", "set_flag_10000000", "mgr_flag8_on", "mgr_play0", "play_seq0", "seq_offset", "update_root:1.25:1", "mgr_play0", "mgr_flag8_off"]);
}

#[test]
fn creature_path_init_and_warn_on_failure() {
    let mut s = st(43); s.is_actor = true; s.model = "creatures\\dog.nif".into(); s.anim_init = false; s.root_after = true;
    set_animation(&mut s);
    assert!(ev(&s).contains(&"create_anim"));
    assert!(ev(&s).contains(&"replace_model_call"));
    assert!(ev(&s).contains(&"log_bad_init"));
    assert!(ev(&s).contains(&"npc_finalize"));
}

#[test]
fn creature_path_root_lost_returns() {
    let mut s = st(43); s.root_after = false;
    set_animation(&mut s);
    assert!(ev(&s).contains(&"log_cleared"));
    assert!(!ev(&s).contains(&"replace_model_call"));
}

#[test]
fn npc_without_biped_breaks() {
    let mut s = st(42); s.has_biped = false;
    set_animation(&mut s);
    assert_eq!(ev(&s), vec!["call_8150"]);
}

#[test]
fn npc_with_biped_runs_and_finalizes_base() {
    let mut s = st(42); s.has_biped = true; s.anim_init = true; s.is_actor = true;
    s.process_level = Some(0); s.controller = true;
    set_animation(&mut s);
    assert!(ev(&s).contains(&"biped_reset"));
    assert!(!ev(&s).contains(&"npc_finalize"));
    assert!(ev(&s).contains(&"anim_attach"));
    assert!(ev(&s).contains(&"controller_flag40"));
}

#[test]
fn skeleton_model_check_logs_for_non_skeleton() {
    let mut s = st(43); s.model = "x\\mesh.nif".into(); s.name = "Dog".into(); s.root_after = false;
    set_animation(&mut s);
    assert!(ev(&s).contains(&"log_skeleton"));
}

#[test]
fn saved_anim_restores_and_clears() {
    let mut s = st(43); s.root_after = true; s.anim_init = true; s.saved = Some(3.5);
    set_animation(&mut s);
    assert!(ev(&s).contains(&"update_saved:3.5"));
    assert!(ev(&s).contains(&"extra_clear_saved"));
}
