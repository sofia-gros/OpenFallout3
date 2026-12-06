// Tests for d13 (0x0043a670), written from the trace before implementation.
// With a world, the terrain pair runs on the point. The reload flag clears,
// the name (when present) feeds the name call, then the root flag set. A
// temporary scene matching the main cell key clears the main node; the
// scene is flagged, activated when not contained (else flag-set), and the
// mode-gated saved-grid restoration runs: with a saved grid and the loaded
// flag, the grid is restored and the reload runs; without it, grid and old
// become the sentinel; with no saved grid a failed check does the same. The
// main node is then cleared and the player added. An interior with a grid
// resets it. The root drop reset uses the seam flag. The position update
// receives the negated sky poll. The cell at the grid is checker-tested into
// a transition. Mode false adds the global load 4 and the process triple.
// The sound placement toggles the global flag around it. The texture pair
// refreshes only when a scene exists and is not done. The tail writes the
// centre from the grid with the seam constant, copies it to the previous
// centre, derives the busy flag from the world check, and the final call
// runs when the mode is clear.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn seams(log: &Log) -> ReloadSeams {
    let l = log.clone();
    ReloadSeams {
        world_present: Box::new(move || false),
        name_text: Box::new(move |_n| 0),
        scene_tmp: Box::new(move || None),
        scene_key: Box::new(move |_s| 0),
        main_key: Box::new(move || 0),
        contains: Box::new(move |_s| true),
        mode: Box::new(move || false),
        reload_check: Box::new(move |_p| true),
        interior_grid: Box::new(move |_c| None),
        drop_flag: Box::new(move || false),
        sky_poll: Box::new(move || false),
        cell_at: Box::new(move |_x, _y| 0),
        checker: Box::new(move |_c| false),
        root_present: Box::new(move || false),
        playing: Box::new(move || false),
        scene_done: Box::new(move |_s| true),
        tex_val_a: Box::new(move || 0),
        tex_val_b: Box::new(move || 0),
        menus_present: false,
        menus_mode: 0,
        flag_f621: true,
        lock_check: Box::new(move || false),
        center_const: 4096.0,
        height_now: 0.0,
        world_check: Box::new(move || false),
        name_str: Box::new(move |_n| String::new()),
        record: Box::new(move |e| l.borrow_mut().push(e.to_string())),
    }
}

fn state() -> ReloadState {
    ReloadState {
        name: None,
        interior: None,
        saved_x: i32::MAX,
        saved_y: i32::MAX,
        grid_x: 0,
        grid_y: 0,
        old_x: 0,
        old_y: 0,
        loaded_flag: false,
        wait_flag: false,
        flag_217: true,
        flag_7ba0: true,
        flag_cf81: false,
        center: (0.0, 0.0),
        prev_center: (0.0, 0.0),
        height_out: 0.0,
        flag_cafc: true,
        flag_f29a: true,
        flag_f29b: false,
    }
}

#[test]
fn minimal_run() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    let mut st = state();
    reload_current_cell(&mut st, (5.0, 6.0), &mut s);
    assert!(!st.flag_217);
    assert!(st.flag_cf81);
    assert!(!st.flag_cafc);
    assert!(!st.flag_f29a);
    assert_eq!(st.center, (2048.0, 2048.0));
    assert_eq!(st.prev_center, st.center);
    let log = log.borrow();
    for e in [
        "root_54380:1",
        "update_pos:true",
        "global_load:4",
        "proc_a",
        "sky_mode:0",
        "final_call",
    ] {
        assert!(log.iter().any(|x| x == e), "missing {e}");
    }
    assert!(!log.iter().any(|x| x.starts_with("terrain")));
}

#[test]
fn scene_and_saved_grid_restore() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.scene_tmp = Box::new(move || Some(9));
    s.scene_key = Box::new(move |_s| 9);
    s.main_key = Box::new(move || 9);
    s.contains = Box::new(move |_s| false);
    let mut st = state();
    st.saved_x = 2;
    st.saved_y = 3;
    st.loaded_flag = true;
    reload_current_cell(&mut st, (5.0, 6.0), &mut s);
    assert_eq!((st.grid_x, st.grid_y), (2, 3));
    assert_eq!((st.saved_x, st.saved_y), (i32::MAX, i32::MAX));
    let log = log.borrow();
    let order = [
        "main_clear:0",
        "scene_set:true",
        "activate_scene:9",
        "call:008d7dc0:0",
        "reload_grid",
        "main_c",
        "main_add_player",
    ];
    let mut pos = 0;
    for e in order {
        let found = log.iter().skip(pos).position(|x| x == e);
        assert!(found.is_some(), "missing or out of order: {e}");
        pos += found.unwrap() + 1;
    }
}

#[test]
fn saved_grid_without_loaded_clears_to_sentinel() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut s = seams(&log);
    s.scene_tmp = Box::new(move || Some(9));
    let mut st = state();
    st.saved_x = 2;
    st.saved_y = 3;
    st.loaded_flag = false;
    st.grid_x = 5;
    st.grid_y = 6;
    reload_current_cell(&mut st, (5.0, 6.0), &mut s);
    assert_eq!((st.grid_x, st.grid_y), (i32::MAX, i32::MAX));
    assert_eq!((st.old_x, st.old_y), (i32::MAX, i32::MAX));
}
