//! 0x004fc020 trace-only expectations.
use fo3_gamebryo_core::reatk_b1_e0000f::m09::*;

fn st() -> Set3dState {
    Set3dState { same_node: false, has_3d: false, old_has_parent: false, render_state: false,
        render_node: false, is_actor: false, is_player: false, process_level: None, prim: false, base_type: 0,
        has_modifier: false, modifier_value: 0.0, node_24eb0: false, temporary: false,
        special: false, deleted: false, global_e63b0: false, changed4: false, changed_big: false,
        save_check: false, holder: false, holder_object: false, level_x: 2, has_process: false,
        owned: false, other_list: false, fade17: false, node17: false, collision: false,
        has_sound: false, controller: false, parent_cell_attached: false, global_count: 0,
        render_flag4: false, flags: 0, obstacle: false, events: Vec::new() }
}

#[test]
fn same_node_with_replacement_returns_quietly() {
    let mut s = st(); s.same_node = true;
    set_3d(&mut s, true, false);
    assert!(s.events.is_empty());
}

#[test]
fn same_null_node_unregisters() {
    let mut s = st(); s.same_node = true;
    set_3d(&mut s, false, false);
    assert_eq!(s.events, vec!["unregister", "clear_5f00"]);
}

#[test]
fn no_old_no_replacement_unregisters_twice_paths() {
    // trace: else-branch unregister + final !replacement clear_5f00; renderState absent
    let mut s = st();
    set_3d(&mut s, false, false);
    assert_eq!(s.events, vec!["call_f89a0", "unregister", "clear_5f00", "fac30_null"]);
}

#[test]
fn actor_high_process_warn_and_clear() {
    let mut s = st(); s.has_3d = true; s.render_state = true; s.render_node = true; s.is_actor = true; s.process_level = Some(1);
    set_3d(&mut s, false, true);
    assert!(s.events.contains(&"warn_unload"));
    assert!(s.events.contains(&"proc_clear_a"));
    assert!(s.events.contains(&"proc_clear_b"));
    assert!(s.events.contains(&"proc_clear_c"));
    assert!(s.events.contains(&"proc_56180"));
}

#[test]
fn type25_with_3d_and_replacement_early_return() {
    let mut s = st(); s.has_3d = true; s.base_type = 0x25; s.render_state = true; s.old_has_parent = true;
    set_3d(&mut s, true, false);
    assert_eq!(s.events, vec!["render_b_clear"]);
}

#[test]
fn modifier_branches() {
    let mut s = st(); s.has_modifier = true; s.modifier_value = 1.5; s.node_24eb0 = true;
    set_3d(&mut s, false, false);
    assert!(s.events.contains(&"modifier_bd90"));
    let mut s = st(); s.has_modifier = true; s.modifier_value = 1.5; s.node_24eb0 = false; s.has_3d = true;
    set_3d(&mut s, true, false);
    assert!(s.events.contains(&"modifier_bc90"));
}

#[test]
fn old_node_detach_and_cleanup_order() {
    let mut s = st(); s.has_3d = true; s.old_has_parent = true; s.collision = true; s.parent_cell_attached = true;
    set_3d(&mut s, false, false);
    let d = s.events.iter().position(|e| *e == "detach_child").unwrap();
    let reg = s.events.iter().position(|e| *e == "scene_register_old").unwrap();
    let col = s.events.iter().position(|e| *e == "collision_4ef270").unwrap();
    assert!(d < reg && reg < col);
    assert!(s.events.contains(&"fac30_null"));
}

#[test]
fn replacement_attach_flow() {
    let mut s = st(); s.has_3d = true; s.old_has_parent = true; s.base_type = 0x10; s.parent_cell_attached = true;
    set_3d(&mut s, true, false);
    assert!(s.events.contains(&"repl_set_transform"));
    assert!(s.events.contains(&"repl_attach_parent"));
    assert!(s.events.contains(&"repl_assign_ref"));
}

#[test]
fn type25_replacement_skips_assign_ref() {
    let mut s = st(); s.has_3d = true; s.old_has_parent = true; s.base_type = 0x25; s.parent_cell_attached = true;
    // note: has_3d && replacement && type25 returns early before attach (trace), so no assign
    set_3d(&mut s, true, false);
    assert!(!s.events.contains(&"repl_assign_ref"));
}

#[test]
fn obstacle_and_type1c_tail() {
    let mut s = st(); s.obstacle = true; s.base_type = 0x1c;
    set_3d(&mut s, false, false);
    assert!(s.events.contains(&"obstacle_remove"));
    assert!(s.events.contains(&"nav_56780"));
    let mut s = st(); s.obstacle = true;
    set_3d(&mut s, true, false);
    assert!(s.events.contains(&"obstacle_add"));
}
