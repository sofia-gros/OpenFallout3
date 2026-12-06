//! 0x004e1370 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m05::*;
use std::collections::VecDeque;

fn st() -> AttachState {
    AttachState { ref_present: true, has_3d: true, base_marker: false, parent_default: false,
        setting: false, has_linked: false, base_type: 0, is_player: false, force: false, skip: false,
        linked: None, try_results: VecDeque::new(), links: Vec::new(), map_entries: Vec::new(),
        planes: VecDeque::new(), loading: false, is_actor: false, tail_extra: false,
        events: Vec::new(), n_flag: false }
}

#[test]
fn missing_ref_or_3d_returns() {
    let mut s = st(); s.ref_present = false; attach_3d(&mut s); assert!(s.events.is_empty());
    let mut s = st(); s.has_3d = false; attach_3d(&mut s); assert!(s.events.is_empty());
}

#[test]
fn marker_base_or_default_parent_returns() {
    let mut s = st(); s.base_marker = true; attach_3d(&mut s); assert!(s.events.is_empty());
    let mut s = st(); s.parent_default = true; attach_3d(&mut s); assert!(s.events.is_empty());
}

#[test]
fn disabled_and_no_force_only_tail_runs() {
    let mut s = st(); s.tail_extra = true; s.has_linked = false;
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["graph_remove_extra"]);
}

#[test]
fn tail_skipped_when_linked_present() {
    let mut s = st(); s.tail_extra = true; s.has_linked = true;
    attach_3d(&mut s);
    assert!(s.events.is_empty());
}

#[test]
fn enabled_type_excluded_stays_disabled() {
    // setting on, no linked, type 42 is in excluded set -> enabled stays false
    let mut s = st(); s.setting = true; s.base_type = 42;
    attach_3d(&mut s);
    assert!(s.events.is_empty());
}

#[test]
fn enabled_type_other_enters_and_defaults_for_non_actor() {
    let mut s = st(); s.setting = true; s.base_type = 10;
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["attach_default_node"]);
}

#[test]
fn actor_default_uses_actor_node_and_loading_uses_detach() {
    let mut s = st(); s.force = true; s.is_actor = true;
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["attach_default_actor"]);
    let mut s = st(); s.force = true; s.is_actor = true; s.loading = true;
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["detach_ref_default_actor"]);
}

#[test]
fn linked_direct_success() {
    let mut s = st(); s.force = true; s.linked = Some(7); s.try_results = VecDeque::from(vec![true]);
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["mark_visited:7", "try_attach:7"]);
}

#[test]
fn linked_chain_false_candidate_marked_before_true_after() {
    let mut s = st(); s.force = true; s.linked = Some(7);
    s.try_results = VecDeque::from(vec![false, false, true]);
    s.links = vec![LinkItem { owner: true, cand_false: Some(8), cand_true: Some(9) }];
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["mark_visited:7", "try_attach:7", "mark_visited:8", "try_attach:8", "try_attach:9", "mark_visited:9"]);
}

#[test]
fn skip_suppresses_linked_phase() {
    let mut s = st(); s.force = true; s.skip = true; s.linked = Some(7);
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["attach_default_node"]);
}

#[test]
fn single_containing_plane_attaches() {
    let mut s = st(); s.force = true; s.planes = VecDeque::from(vec![false, true, false]);
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["graph_remove_3d", "plane_attach"]);
}

#[test]
fn two_containing_planes_take_p_branch() {
    let mut s = st(); s.force = true; s.planes = VecDeque::from(vec![true, true]);
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["graph_detach_3d"]);
}

#[test]
fn map_scene_node_try_success_breaks() {
    let mut s = st(); s.setting = true; s.base_type = 10;
    s.map_entries = vec![MapEntry { key: Some(3), node: true, visited: false, scene_node: true, owner: true, matches_owner: false, other_target: false, matches2: false }];
    s.try_results = VecDeque::from(vec![true]);
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["try_attach:3"]);
}

#[test]
fn map_owner_match_attaches_other_target() {
    let mut s = st(); s.setting = true; s.base_type = 10;
    s.map_entries = vec![MapEntry { key: Some(3), node: true, visited: false, scene_node: false, owner: true, matches_owner: true, other_target: true, matches2: false }];
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["attach_other_target", "mark_cell:3"]);
}

#[test]
fn map_non_scene_matches2_queues_graph() {
    let mut s = st(); s.setting = true; s.base_type = 10;
    s.map_entries = vec![MapEntry { key: Some(3), node: true, visited: false, scene_node: false, owner: true, matches_owner: false, other_target: false, matches2: true }];
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["queue_graph", "graph_remove_3d", "attach_default_node"]);
}

#[test]
fn map_visited_entry_skipped() {
    let mut s = st(); s.setting = true; s.base_type = 10;
    s.map_entries = vec![MapEntry { key: Some(3), node: true, visited: true, scene_node: true, owner: true, matches_owner: false, other_target: false, matches2: false }];
    attach_3d(&mut s);
    assert_eq!(s.events, vec!["attach_default_node"]);
}
