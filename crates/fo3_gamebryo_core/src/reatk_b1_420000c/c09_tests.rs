use super::*;
use std::cell::RefCell;

#[test]
fn reset_actor_only_when_actor() {
    let events = RefCell::new(Vec::new());
    reset_actor(true, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["reset", "notify"]);
    reset_actor(false, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(events.borrow().len(), 2);
}

fn cellh(id: u32, probe: Option<f32>) -> CellH {
    CellH { id, interior: false, height: 10.0, x: 5, y: 6, probe }
}

#[test]
fn water_cell_probe_hit() {
    let h = water_height(Some(cellh(1, Some(3.5))), None, -999.0, 44.0, (0, 0),
        &mut || None, &mut |_, _| None);
    assert_eq!(h, 3.5);
}

#[test]
fn water_cell_interior_returns_global() {
    let mut c = cellh(1, None);
    c.interior = true;
    let h = water_height(Some(c), None, -999.0, 44.0, (0, 0),
        &mut || None, &mut |_, _| None);
    assert_eq!(h, -999.0);
}

#[test]
fn water_neighbor_search() {
    // cell probe misses, not interior: rate = cell height 10;
    // neighbor at (4,5) probes 7.5 -> returned
    let h = water_height(Some(cellh(1, None)), None, -999.0, 44.0, (0, 0),
        &mut || None,
        &mut |x, y| if (x, y) == (4, 5) { Some(cellh(2, Some(7.5))) } else { None });
    assert_eq!(h, 7.5);
    // no neighbor probes -> rate
    let h = water_height(Some(cellh(1, None)), None, -999.0, 44.0, (0, 0),
        &mut || None, &mut |_, _| Some(cellh(1, Some(1.0))));
    assert_eq!(h, 10.0);
}

#[test]
fn water_current_cell_path() {
    let h = water_height(None, Some(cellh(9, Some(2.25))), -999.0, 44.0, (0, 0),
        &mut || None, &mut |_, _| None);
    assert_eq!(h, 2.25);
}

#[test]
fn water_default_when_no_world_cell() {
    let h = water_height(None, None, -999.0, 44.0, (3, 4),
        &mut || None, &mut |_, _| None);
    assert_eq!(h, 44.0);
}

#[test]
fn water_world_cell_height_then_neighbor_miss() {
    let h = water_height(None, None, -999.0, 44.0, (3, 4),
        &mut || Some(cellh(7, None)), &mut |_, _| None);
    assert_eq!(h, 10.0);
}

fn wstate() -> WorldState {
    WorldState { data_present: true, interior: false, busy: false, grid_x: 3, grid_y: 4, player_busy: false }
}

#[test]
fn update_world_reload_sequence() {
    let events = RefCell::new(Vec::new());
    let mut st = wstate();
    update_world((10.0, 20.0), (1.0, 2.0), true, &mut st, 8.5,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "grid_reset", "set_f4c96c", "clear_ref", "terrain_clear", "terrain_load:1:2:15",
        "grid_set:3:4", "step_a:false:0", "step_b:false", "step_c:false", "step_d",
        "mgr:4", "ground_z:8.5", "flag67:false", "fly_to", "flag67:true",
        "ui:1:false", "cells_apply", "proc_a", "proc_b",
        "step_e", "root_update", "step_b:false", "data_update"]);
    assert!(!st.busy);
}

#[test]
fn update_world_reload_busy_player_skips_ui() {
    let events = RefCell::new(Vec::new());
    let mut st = wstate();
    st.player_busy = true;
    update_world((10.0, 20.0), (1.0, 2.0), true, &mut st, 8.5,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(!events.borrow().iter().any(|e| e.starts_with("ui:")));
}

#[test]
fn update_world_no_reload_sequence() {
    let events = RefCell::new(Vec::new());
    let mut st = wstate();
    update_world((10.0, 20.0), (1.0, 2.0), false, &mut st, 8.5,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "grid_set:3:4", "step_c:true", "step_d",
        "step_e", "root_update", "step_b:false", "data_update"]);
}

#[test]
fn update_world_early_returns() {
    let events = RefCell::new(Vec::new());
    let mut st = wstate();
    st.interior = true;
    update_world((0.0, 0.0), (0.0, 0.0), true, &mut st, 0.0,
        &mut |e| events.borrow_mut().push(e.to_string()));
    let mut st2 = wstate();
    st2.busy = true;
    update_world((0.0, 0.0), (0.0, 0.0), true, &mut st2, 0.0,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}
