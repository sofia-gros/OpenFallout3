// Tests for d02, written from the trace before the implementation.
// 0x00438c80: context tag 26; corner = center - (grids >> 1) per axis.
// postpone = first busy check, busy = second busy check (both evaluated).
// Flag10 set true; optional queue reset; double loop over the grid calling
// prepare(gx, gy, cornerX+gx, cornerY+gy), then lookup(create=false); cells
// held by the buffers are push-buffered; the manager poll runs once per cell
// regardless of busy. Optional queue arg0; if the manager is active:
// prior = poll, set true, triple-zero event, set false, set prior.
// Flag10 false; settings update(0) only when settings bit1 is clear; optional
// queue reset again; second double loop (only when a world exists): cells in
// state 5 get set_flag(!postpone), are push-buffered, their node updates, and
// a zero child count triggers the timed update. Every looked-up cell is added
// at the head of the cell list. Optional queue arg0; the saved reference is
// released (decrement, destroy on zero, cleared); the out flag becomes 1.
// 0x0043c1c0: a present target receives exactly one call; none means no call.
// 0x0043cb10: null form or the blocked bit (flags08 bit 5) returns at once.
// Otherwise: busy flag 1; the touch runs only when the settings bit is set
// (saved = ~tls & 1, tls |= 1); set-flag true; manager register; field 0x26
// set; two clears; drain loop; the player-flag-clear arm sets the negated ref
// check; sub-calls run only when flags24 bit 0 is clear; field 0x50 cleared;
// restore(saved) only when the settings bit is set; busy flag 0.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn grid_seams(log: &Log) -> GridSeams {
    let l = log.clone();
    GridSeams {
        grids_to_load: 2,
        busy_check: Box::new(move || {
            l.borrow_mut().push("busy".to_string());
            false
        }),
        set_flag10: Box::new(move |_b| {}),
        queue_present: false,
        queue_event: Box::new(move |_name| {}),
        prepare_cell: Box::new(move |_gx, _gy, _x, _y| {}),
        lookup_cell: Box::new(move |x, y| (x * 10 + y) as u32),
        holds: Box::new(move |_cell| false),
        mgr_active: Box::new(move || false),
        mgr_poll: Box::new(move || false),
        mgr_set_active: Box::new(move |_b| {}),
        mgr_event: Box::new(move || {}),
        settings_bit1: Box::new(move || true),
        settings_update: Box::new(move |_v| {}),
        world_present: Box::new(move || true),
        cell_state: Box::new(move |_cell| 0),
        cell_set_flag: Box::new(move |_cell, _b| {}),
        cell_node: Box::new(move |cell| cell + 500),
        node_update_a: Box::new(move |_node| {}),
        node_child_count: Box::new(move |_node| 1),
        node_update_b: Box::new(move |_node, _t| {}),
        ref_decrement: Box::new(move |_id| 1),
        ref_destroy: Box::new(move |_id| {}),
    }
}

#[test]
fn grid_second_pass_state5_cell_flow() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let calls: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    let mut busy_iter = vec![true, false].into_iter();
    seams.busy_check = Box::new(move || busy_iter.next().unwrap_or(false));
    let c = calls.clone();
    seams.cell_state = Box::new(move |cell| if cell == 11 { 5 } else { 0 });
    let c2 = calls.clone();
    seams.cell_set_flag = Box::new(move |cell, b| {
        c2.borrow_mut().push(format!("setflag:{cell}:{b}"));
    });
    let c3 = calls.clone();
    seams.node_update_b = Box::new(move |node, t| {
        c3.borrow_mut().push(format!("upd_b:{node}:{t}"));
    });
    seams.node_child_count = Box::new(move |_node| 0);
    let mut st = GridState {
        center_x: 3,
        center_y: 4,
        buffered: Vec::new(),
        cell_list: Vec::new(),
        saved_ref: Some(9),
        out_flag: 0,
    };
    refresh_grid_cells(&mut st, &mut seams);
    // corner = (3-1, 4-1) = (2,3); cells are (x*10+y): 23,24,33,34.
    let _ = c;
    assert_eq!(st.out_flag, 1);
    assert_eq!(st.saved_ref, None);
    // AddHead order: last visited cell first.
    assert_eq!(st.cell_list, vec![34, 33, 24, 23]);
}

#[test]
fn grid_state5_cell_gets_flag_and_updates() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let calls: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    let mut busy_iter = vec![true, false].into_iter();
    seams.busy_check = Box::new(move || busy_iter.next().unwrap_or(false));
    seams.cell_state = Box::new(move |cell| if cell == 23 { 5 } else { 0 });
    let c2 = calls.clone();
    seams.cell_set_flag = Box::new(move |cell, b| {
        c2.borrow_mut().push(format!("setflag:{cell}:{b}"));
    });
    let c3 = calls.clone();
    seams.node_update_b = Box::new(move |node, t| {
        c3.borrow_mut().push(format!("upd_b:{node}:{t}"));
    });
    seams.node_child_count = Box::new(move |_node| 0);
    let mut st = GridState {
        center_x: 3,
        center_y: 4,
        buffered: Vec::new(),
        cell_list: Vec::new(),
        saved_ref: None,
        out_flag: 0,
    };
    refresh_grid_cells(&mut st, &mut seams);
    // postpone is true (first busy check), so set_flag receives false.
    assert_eq!(*calls.borrow(), vec!["setflag:23:false".to_string(), "upd_b:523:0".to_string()]);
    assert_eq!(st.buffered, vec![23]);
}

#[test]
fn grid_mgr_active_sequence_and_settings_update() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let calls: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = grid_seams(&log);
    seams.grids_to_load = 0;
    seams.mgr_active = Box::new(move || true);
    let c = calls.clone();
    seams.mgr_poll = Box::new(move || {
        c.borrow_mut().push("poll".to_string());
        true
    });
    let c = calls.clone();
    seams.mgr_set_active = Box::new(move |b| c.borrow_mut().push(format!("set:{b}")));
    let c = calls.clone();
    seams.mgr_event = Box::new(move || c.borrow_mut().push("event".to_string()));
    let c = calls.clone();
    seams.settings_bit1 = Box::new(move || false);
    seams.settings_update = Box::new(move |v| c.borrow_mut().push(format!("upd:{v}")));
    let mut st = GridState {
        center_x: 0,
        center_y: 0,
        buffered: Vec::new(),
        cell_list: Vec::new(),
        saved_ref: None,
        out_flag: 0,
    };
    refresh_grid_cells(&mut st, &mut seams);
    assert_eq!(
        *calls.borrow(),
        vec![
            "poll".to_string(),
            "set:true".to_string(),
            "event".to_string(),
            "set:false".to_string(),
            "set:true".to_string(),
            "upd:0".to_string(),
        ]
    );
}

#[test]
fn notify_target_only_when_present() {
    let mut calls = Vec::new();
    notify_target(None, &mut |id| calls.push(id));
    assert!(calls.is_empty());
    notify_target(Some(7), &mut |id| calls.push(id));
    assert_eq!(calls, vec![7]);
}

fn form(flags08: u32, flags24: u32) -> ActivateForm {
    ActivateForm {
        flags08,
        flags24,
        field26: 0,
        field50: 9,
    }
}

fn activate_seams(events: &Rc<RefCell<Vec<String>>>) -> ActivateSeams {
    let e = events.clone();
    ActivateSeams {
        settings_bit1: true,
        player_flag: 0,
        register: Box::new(move || e.borrow_mut().push("register".to_string())),
        next_pending: Box::new(move || false),
        step: Box::new(move |_v| {}),
        ref_check: Box::new(move || true),
    }
}

#[test]
fn activate_blocked_and_null_return_early() {
    let events: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = activate_seams(&events);
    let mut st = ActivateState {
        busy_flag: 0,
        tls: 0,
    };
    let mut ev = Vec::new();
    assert!(!activate_form(None, &mut st, &mut seams, &mut ev));
    let mut f = form(1 << 5, 0);
    assert!(!activate_form(Some(&mut f), &mut st, &mut seams, &mut ev));
    assert!(ev.is_empty());
    assert_eq!(st.busy_flag, 0);
}

#[test]
fn activate_full_sequence() {
    let events: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = activate_seams(&events);
    let mut pending = 2;
    seams.next_pending = Box::new(move || {
        if pending > 0 {
            pending -= 1;
            true
        } else {
            false
        }
    });
    let mut st = ActivateState {
        busy_flag: 0,
        tls: 0,
    };
    let mut f = form(0, 0);
    let mut ev = Vec::new();
    assert!(activate_form(Some(&mut f), &mut st, &mut seams, &mut ev));
    assert_eq!(
        ev,
        vec![
            "set_flag:true",
            "clear_a",
            "clear_b",
            "step:0",
            "step:0",
            "set_bool:false",
            "sub_a",
            "call_a",
            "finalize",
            "sub_b",
            "call_b",
            "restore:1",
        ]
    );
    assert_eq!(f.field26, 1);
    assert_eq!(f.field50, 0);
    assert_eq!(st.busy_flag, 0);
    assert_eq!(st.tls, 1);
    assert_eq!(*events.borrow(), vec!["register".to_string()]);
}

#[test]
fn activate_flags24_bit_skips_sub_calls() {
    let events: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = activate_seams(&events);
    seams.settings_bit1 = false;
    let mut st = ActivateState {
        busy_flag: 0,
        tls: 0,
    };
    let mut f = form(0, 1);
    let mut ev = Vec::new();
    assert!(activate_form(Some(&mut f), &mut st, &mut seams, &mut ev));
    assert_eq!(
        ev,
        vec!["set_flag:true", "clear_a", "clear_b", "set_bool:false", "finalize"]
    );
}
