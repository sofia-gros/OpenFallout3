// Tests for d11 (0x0043a040), written from the trace before implementation.
// Same cell: the position update runs and the function returns. Otherwise
// the unload sequence runs (busy-gated UI refresh, scene flag clear and
// reset, render flush, the cc10 unload pair, the UI load gate), the previous
// cell is flagged and detached, an unlisted new cell evicts the last buffer
// entry, and the interior is replaced. For a present cell with no saved
// grid, the saved grid is captured and every loaded type-6 cell is
// unflagged; then the grid is recomputed from the position, the cell loads,
// the sky polls, transitions run for a non-empty non-type-3 cell and again
// when the checker passes, the world is set, the portal sky and scene queue
// run, and the tail sequence completes. Without a previous interior the
// render/grid cleanup runs. The busy tail and the lock block follow, then
// the loading image is set from a non-empty cell name (else cleared), and
// the final call runs when the settings bit is clear.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn cell_info(id: u32) -> CellInfo {
    CellInfo {
        obj: None,
        name: None,
        flags24: 0,
        ty26: 0,
        item_count: 0,
        node: 500 + id,
        node_child_count: 1,
    }
}

fn seams(log: &Log) -> ChangeSeams {
    let l = log.clone();
    ChangeSeams {
        busy: Box::new(move || false),
        render_present: Box::new(move || false),
        flag_cc10: false,
        call_35070: Box::new(move |_b| false),
        settings_bit1: Box::new(move || false),
        menu_event: Box::new(move || false),
        menus_done: Box::new(move || false),
        contains_cell: Box::new(move |_c| true),
        cell_info: Box::new(move |id| cell_info(id)),
        data_present: false,
        scene_present: false,
        grids_to_load: 0,
        grid_cell: Box::new(move |_x, _y| None),
        root_controller: Box::new(move || None),
        checker: Box::new(move |_c| false),
        scene_available: Box::new(move || false),
        third_person: Box::new(move || false),
        menus_present: false,
        menus_mode: 0,
        flag_f621: true,
        lock_check: Box::new(move || false),
        record: Box::new(move |e| l.borrow_mut().push(e.to_string())),
    }
}

fn state() -> ChangeState {
    ChangeState {
        interior: None,
        saved_x: i32::MAX,
        saved_y: i32::MAX,
        grid_x: 0,
        grid_y: 0,
        cells38: Vec::new(),
        buffer_count: 0,
        world_space: 0,
        portal: false,
        sky_flush: false,
    }
}

#[test]
fn same_cell_updates_position_and_returns() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    let mut st = state();
    st.interior = Some(5);
    change_interior_cell(&mut st, Some(5), (0.0, 0.0), &mut s);
    assert_eq!(
        *log.borrow(),
        vec![
            "ui_refresh".to_string(),
            "scene_flag:false".to_string(),
            "scene_reset:0".to_string(),
            "update_pos:false".to_string(),
        ]
    );
}

#[test]
fn full_switch_sequence() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.cell_info = Box::new(move |id| {
        let mut ci = cell_info(id);
        if id == 9 {
            ci.item_count = 2;
            ci.ty26 = 1;
            ci.name = Some("CellName".to_string());
            ci.node_child_count = 0;
        }
        ci
    });
    s.checker = Box::new(move |_c| true);
    s.flag_f621 = false;
    let mut st = state();
    st.interior = Some(4);
    st.saved_x = 3;
    change_interior_cell(&mut st, Some(9), (8192.0, 4096.0), &mut s);
    assert_eq!(st.interior, Some(9));
    assert_eq!((st.grid_x, st.grid_y), (2, 1));
    let log = log.borrow();
    let expect_order = [
        "ui_refresh",
        "prev_set:true",
        "mgr_add_player",
        "cell_load",
        "sky_poll",
        "transition:true",
        "cell_world",
        "cell_set:true",
        "transition:true",
        "attach_cell",
        "global_load:1",
        "mgr_d",
        "proc_a",
        "call:00433ea0",
        "queue_reset",
        "data_call",
        "node_update_a",
        "node_update_b",
        "cell_d60c0:true",
        "call:00433570",
        "lock:0",
        "call:00619550:0",
        "ctx:0x1d",
        "load_image:CellName",
        "set_image",
        "final_call",
    ];
    let mut pos = 0;
    for e in expect_order {
        let found = log.iter().skip(pos).position(|x| x == e);
        assert!(found.is_some(), "missing or out of order: {e}");
        pos += found.unwrap() + 1;
    }
}

#[test]
fn first_entry_captures_saved_grid_and_unflags_type6() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.data_present = true;
    s.grids_to_load = 1;
    s.grid_cell = Box::new(move |_x, _y| Some(30));
    s.cell_info = Box::new(move |id| {
        let mut ci = cell_info(id);
        if id == 30 {
            ci.ty26 = 6;
        }
        ci
    });
    let mut st = state();
    st.grid_x = 7;
    st.grid_y = 8;
    change_interior_cell(&mut st, Some(9), (0.0, 0.0), &mut s);
    assert_eq!((st.saved_x, st.saved_y), (7, 8));
    assert!(log.borrow().iter().any(|e| e == "loaded_set:false:30"));
    assert!(log.borrow().iter().any(|e| e == "root_update:0"));
    // No previous interior: the render/grid cleanup tail runs.
    assert!(log.borrow().iter().any(|e| e == "grid_clear"));
}
