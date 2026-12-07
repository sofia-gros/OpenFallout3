use crate::g1f::*;
use crate::g1g::*;

fn station(id: u32) -> Station {
    Station { id, disabled: false, range_type: 1, radius: 100.0, worldspace: None,
        exterior_worldspace: None, has_exterior: false, parent_cell: None,
        direct_dist: 0.0, path_dist: 0.0, path_ok: false, path_spaces: Vec::new(),
        interior_path_ok: false, interior_path_spaces: Vec::new() }
}

#[test]
fn radio_scan() {
    let listener = Listener { worldspace: Some(5), parent_cell: Some(9) };
    let mut ev = Vec::new();
    // empty list -> nothing
    let out = scan_radio(&listener, true, &[], true, &mut ev);
    assert!(out.stations.is_empty());
    // EVERYWHERE: present, distance -1, head-insert order reversed
    let out = scan_radio(&listener, true, &[station(1), station(2)], true, &mut ev);
    assert_eq!(out.stations, vec![2, 1]);
    assert_eq!(out.distances, vec![-1.0, -1.0]);
    // no parent cell -> early return
    let out = scan_radio(&listener, false, &[station(1)], true, &mut ev);
    assert!(out.stations.is_empty());
    // disabled + listener in worldspace -> skipped; disabled + interior listener -> processed
    let mut s = station(3); s.disabled = true;
    let out = scan_radio(&listener, true, &[s], true, &mut ev);
    assert!(out.stations.is_empty());
    let interior = Listener { worldspace: None, parent_cell: Some(9) };
    let mut s = station(3); s.disabled = true;
    let out = scan_radio(&interior, true, &[s], true, &mut ev);
    assert_eq!(out.stations, vec![3]);
}

#[test]
fn radio_radius_boundaries() {
    let listener = Listener { worldspace: Some(5), parent_cell: Some(9) };
    let mut ev = Vec::new();
    for (dist, present) in [(99.0f32, true), (100.0, false), (101.0, false)] {
        let mut s = station(1);
        s.range_type = 0; s.has_exterior = true; s.exterior_worldspace = Some(5); s.direct_dist = dist;
        let out = scan_radio(&listener, true, &[s], true, &mut ev);
        assert_eq!(!out.stations.is_empty(), present, "dist {dist}");
    }
    // radius type with no exterior worldspace -> error event, absent
    let mut s = station(1);
    s.range_type = 0; s.has_exterior = true; s.exterior_worldspace = None;
    let out = scan_radio(&listener, true, &[s], true, &mut ev);
    assert!(out.stations.is_empty());
    assert!(ev.iter().any(|e| e.contains("not in exterior")));
}

#[test]
fn radio_worldspace_and_interior() {
    let mut ev = Vec::new();
    // WORLDSPACE same worldspace
    let listener = Listener { worldspace: Some(5), parent_cell: Some(9) };
    let mut s = station(1); s.range_type = 2; s.worldspace = Some(5);
    let out = scan_radio(&listener, true, &[s], true, &mut ev);
    assert_eq!(out.stations, vec![1]);
    // interior listener, path crosses another worldspace -> vetoed
    let interior = Listener { worldspace: None, parent_cell: Some(9) };
    let mut s = station(1); s.range_type = 2; s.worldspace = Some(5);
    s.path_ok = true; s.path_spaces = vec![Some(5), Some(7)];
    let out = scan_radio(&interior, true, &[s], true, &mut ev);
    assert!(out.stations.is_empty());
    // INTERIORS same-cell shortcut: path spaces are empty in canon -> present
    // (pre-run cross-check #2)
    let mut s = station(1); s.range_type = 3; s.parent_cell = Some(9);
    s.interior_path_spaces = vec![Some(5)];
    let out = scan_radio(&interior, true, &[s], true, &mut ev);
    assert_eq!(out.stations, vec![1]);
    // CELL mismatch
    let mut s = station(1); s.range_type = 4; s.parent_cell = Some(8);
    let out = scan_radio(&interior, true, &[s], true, &mut ev);
    assert!(out.stations.is_empty());
}

fn door_base() -> DoorIn {
    DoorIn { ref_present: true, has_teleport: true, ..Default::default() }
}

#[test]
fn door_guards() {
    let mut ev = Vec::new();
    assert!(!activate_door(&DoorIn::default(), &mut ev));
    let mut d = door_base(); d.ref_disabled = true;
    assert!(!activate_door(&d, &mut ev));
    // random destination missing -> message + false
    let mut d = door_base(); d.has_teleport = false; d.can_random = true; d.random_found = false;
    assert!(!activate_door(&d, &mut ev));
    assert!(ev.iter().any(|e| e == "msg:no-destination"));
    // no teleport, no actor -> link-activate + true
    let mut d = door_base(); d.has_teleport = false;
    let mut ev = Vec::new();
    assert!(activate_door(&d, &mut ev));
    assert!(ev.iter().any(|e| e == "link-activate"));
}

#[test]
fn door_lock_paths() {
    // player, locked, key object present, no key -> pick attempt + false
    let mut d = door_base();
    d.has_actor = true; d.actor_is_player = true; d.has_lock = true; d.lock_locked = true;
    d.lock_has_key = true; d.busy_ref_null = true; d.has_lock_key = false;
    let mut ev = Vec::new();
    assert!(!activate_door(&d, &mut ev));
    assert!(ev.iter().any(|e| e == "pick-attempt"));
    // player with the key -> key-used sequence returns true
    let mut d2 = d.clone(); d2.has_lock_key = true;
    let mut ev = Vec::new();
    assert!(activate_door(&d2, &mut ev));
    assert!(ev.iter().any(|e| e == "msg:key-used"));
    // non-player without skeleton key -> false; with skeleton -> unlock seq, falls through
    let mut d3 = d.clone(); d3.actor_is_player = false; d3.actor_flag218 = true; d3.has_skeleton = false;
    let mut ev = Vec::new();
    assert!(!activate_door(&d3, &mut ev));
    let mut d4 = d3.clone(); d4.has_skeleton = true;
    let mut ev = Vec::new();
    // unlock sequence falls through to the teleport fast path, which returns
    // actor_is_player (false for an npc) — expectation corrected pre-rerun.
    assert!(!activate_door(&d4, &mut ev));
    assert!(ev.iter().any(|e| e == "process-call:actor,0,2,1,0,1"));
    assert!(ev.iter().any(|e| e == "process:move"));
    // already open -> lock branch skipped entirely
    let mut d5 = d.clone(); d5.already_open = true;
    let mut ev = Vec::new();
    assert!(activate_door(&d5, &mut ev));
    assert!(!ev.iter().any(|e| e == "pick-attempt"));
}

#[test]
fn door_teleport_paths() {
    // fast path: sound + move; player returns true, npc returns false
    let mut d = door_base();
    d.has_actor = true; d.actor_is_player = true; d.has_sound = true; d.ref_flag1d0 = true;
    let mut ev = Vec::new();
    assert!(activate_door(&d, &mut ev));
    assert_eq!(ev.iter().filter(|e| *e == "audio:flush").count(), 4);
    let mut d2 = d.clone(); d2.actor_is_player = false;
    let mut ev = Vec::new();
    assert!(!activate_door(&d2, &mut ev));
    assert!(ev.iter().any(|e| e == "sound:set-pos"));
    // blocked process state 4 -> teleport branch; player sets last-door
    let mut d3 = d.clone(); d3.process_state608 = 4;
    let mut ev = Vec::new();
    assert!(activate_door(&d3, &mut ev));
    assert!(ev.iter().any(|e| e == "player:last-door=set"));
    // npc teleport branch with matching cell
    let mut d4 = d3.clone(); d4.actor_is_player = false; d4.cell_matches = true; d4.cast_again = true;
    let mut ev = Vec::new();
    assert!(activate_door(&d4, &mut ev));
    assert!(ev.iter().any(|e| e == "activator:set-z-cell"));
    assert!(ev.iter().any(|e| e == "move-actor"));
}

#[test]
fn door_canon_fixes_vv100() {
    // (a) skeleton unlock anim event fires only when the actor has an
    // animation part (canon gates it on the part being non-null)
    let mut d = door_base();
    d.has_actor = true; d.actor_is_player = false; d.has_lock = true; d.lock_locked = true;
    d.actor_flag218 = true; d.has_skeleton = true;
    let mut ev = Vec::new();
    assert!(!activate_door(&d, &mut ev));
    assert!(!ev.iter().any(|e| e == "anim:unlock"));
    let mut d2 = d.clone(); d2.has_anim_part = true;
    let mut ev = Vec::new();
    assert!(!activate_door(&d2, &mut ev));
    assert!(ev.iter().any(|e| e == "anim:unlock"));
    // (b) player teleport branch: two separate calls in canon order
    // between activating=1 and activating=0 (no merged event)
    let mut d3 = door_base();
    d3.has_actor = true; d3.actor_is_player = true; d3.process_state608 = 4;
    let mut ev = Vec::new();
    assert!(activate_door(&d3, &mut ev));
    assert!(!ev.iter().any(|e| e == "door:load"));
    let pos = |s: &str| ev.iter().position(|e| e == s).unwrap();
    assert!(pos("player:activating=1") < pos("player:door-load-call"));
    assert!(pos("player:door-load-call") < pos("door:load-with-ref"));
    assert!(pos("door:load-with-ref") < pos("player:activating=0"));
}
