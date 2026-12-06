// Tests for d08 (0x004399f0), written from the trace before implementation.
// Prologue: clear the list, reset A; a stale loaded flag (set, not busy, no
// interior) clears and runs reset B. Setting bit 1 refreshes the sky. The
// sky is then set with the interior cell, else the grid cell, else 0. Without
// the player global the result is 0. With a valid grid: offsets from the
// cell centre use range 4096 (3072 when the grid count is 3); inside the
// range and not forced, the preload cross runs (queue check first, half from
// the seam, arms along x then y then the corner) and the result is 0 with
// last updated. Otherwise the full move sequence runs and returns 1. With an
// invalid grid the tail sets grid/last from the position and returns 1 via
// the transition and position-update calls.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn grid_seams(log: &Log) -> GridSeams {
    let l = log.clone();
    GridSeams {
        settings_bit: Box::new(move |_n| false),
        cell_at: Box::new(move |_x, _y| 0),
        player_present: true,
        grids_to_load: 5,
        flag_b98: Box::new(move || false),
        flag_c0c: Box::new(move || false),
        flag_cc10: false,
        half_source: Box::new(move || 0),
        can_queue: Box::new(move |_b| false),
        busy: Box::new(move || false),
        queue_idle: Box::new(move || false),
        queue_active: Box::new(move || false),
        player_cell: 0,
        sentinel_center: (f32::MAX, f32::MAX),
        height_value: 0.0,
        queue_present: false,
        record: Box::new(move |e| l.borrow_mut().push(e.to_string())),
    }
}

fn state() -> GridPosState {
    GridPosState {
        grid_x: i32::MAX,
        grid_y: i32::MAX,
        last_x: 0,
        last_y: 0,
        unk80: 0.0,
        unk84: 0.0,
        interior: None,
        world: Some(3),
        unk7d: false,
        flag_cafc: false,
        flag_f29a: false,
        out_flag: 0,
        center: (0.0, 0.0),
        prev_center: (0.0, 0.0),
        height_out: 0.0,
    }
}

#[test]
fn no_player_returns_zero_after_sky_set() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    seams.player_present = false;
    let mut st = state();
    let r = update_grid_position(&mut st, Some((0.0, 0.0)), false, &mut seams);
    assert_eq!(r, 0);
    assert_eq!(
        *log.borrow(),
        vec!["clear_list".to_string(), "reset_a".to_string(), "sky_set:0".to_string()]
    );
}

#[test]
fn tail_path_sets_grid_from_position() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    let mut st = state();
    let r = update_grid_position(&mut st, Some((4096.0, 8192.0)), false, &mut seams);
    assert_eq!(r, 1);
    assert_eq!((st.grid_x, st.grid_y), (1, 2));
    assert_eq!((st.last_x, st.last_y), (1, 2));
    assert_eq!(
        *log.borrow(),
        vec![
            "clear_list".to_string(),
            "reset_a".to_string(),
            "sky_set:0".to_string(),
            "transition:true".to_string(),
            "update_pos:false".to_string(),
        ]
    );
}

#[test]
fn inside_range_preloads_cross_and_returns_zero() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    seams.flag_b98 = Box::new(move || true);
    seams.half_source = Box::new(move || 4);
    let mut st = state();
    st.grid_x = 0;
    st.grid_y = 0;
    st.last_x = 0;
    st.last_y = 0;
    let r = update_grid_position(&mut st, Some((4196.0, 100.0)), false, &mut seams);
    assert_eq!(r, 0);
    assert_eq!((st.last_x, st.last_y), (1, 0));
    let log = log.borrow();
    let preloads: Vec<&String> = log.iter().filter(|e| e.starts_with("preload")).collect();
    assert_eq!(
        preloads,
        vec![
            "preload:3:-2",
            "preload:3:-1",
            "preload:3:0",
            "preload:3:1",
            "preload:3:2",
        ]
    );
}

#[test]
fn far_move_runs_full_sequence() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    let mut st = state();
    st.grid_x = 0;
    st.grid_y = 0;
    let r = update_grid_position(&mut st, Some((20000.0, 0.0)), true, &mut seams);
    assert_eq!(r, 1);
    assert_eq!((st.grid_x, st.grid_y), (4, 0));
    assert_eq!(st.out_flag, 1);
    assert!(st.unk7d);
    assert_eq!(st.center, (18432.0, 2048.0));
    let log = log.borrow();
    for e in [
        "reset_b",
        "set_center:4:0",
        "load_cells",
        "reload_far",
        "grid_refresh",
        "process",
        "terrain_update",
    ] {
        assert!(log.iter().any(|x| x == e), "missing {e}");
    }
}
