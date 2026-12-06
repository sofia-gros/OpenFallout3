use fo3_ui::counts::*;
use fo3_ui::find::*;
use fo3_ui::menu_mode::*;
use fo3_ui::seam::TileProps;
use std::collections::HashMap;

#[derive(Default)]
struct RecTile {
    floats: HashMap<u32, f32>,
    bools: HashMap<u32, bool>,
    log: Vec<(u32, f32)>,
}
impl TileProps for RecTile {
    fn get_f32(&mut self, id: u32) -> f32 {
        *self.floats.get(&id).unwrap_or(&0.0)
    }
    fn set_f32(&mut self, id: u32, value: f32, _notify: bool) {
        self.floats.insert(id, value);
        self.log.push((id, value));
    }
    fn get_bool(&mut self, id: u32) -> bool {
        *self.bools.get(&id).unwrap_or(&false)
    }
}

#[test]
fn push_mode_basic() {
    let mut s = ModeStack::default();
    let mut n = 0;
    let r = push_menu_mode(&mut s, 5, &mut || n += 1);
    assert_eq!(r, 0);
    assert_eq!(s.modes[0], 5);
    assert_eq!(s.state, 3);
    assert_eq!(n, 1);
}

#[test]
fn push_mode_after_1001() {
    let mut s = ModeStack::default();
    s.modes[0] = 1001;
    let mut n = 0;
    let r = push_menu_mode(&mut s, 7, &mut || n += 1);
    assert_eq!(r, 1);
    assert_eq!(s.modes[1], 7);
    assert_eq!(n, 1);
}

#[test]
fn push_mode_value3_shift() {
    let mut s = ModeStack::default();
    s.modes[0] = 9;
    s.modes[1] = 8;
    let mut n = 0;
    let r = push_menu_mode(&mut s, 3, &mut || n += 1);
    assert_eq!(s.modes[0], 3);
    assert_eq!(s.modes[1], 9);
    assert_eq!(s.modes[2], 8);
    assert_eq!(r, 2);
    assert_eq!(n, 0);
}

#[test]
fn push_mode_full() {
    let mut s = ModeStack::default();
    s.modes = [1; 10];
    let r = push_menu_mode(&mut s, 5, &mut || {});
    assert_eq!(r, -1);
}

#[test]
fn keyboard_release_shift() {
    let mut s = KeyboardState {
        modifiers: 0xffff,
        shifted: true,
    };
    let mut notes = Vec::new();
    let r = keyboard_event(
        &mut s,
        2,
        0x2a,
        &mut |_, _| 0,
        &mut || true,
        &mut |v| notes.push(v),
    );
    assert_eq!(r, 0);
    assert_eq!(s.modifiers & 4, 0);
    assert!(!s.shifted);
    assert_eq!(notes, vec![0]);
}

#[test]
fn keyboard_backspace() {
    let mut s = KeyboardState::default();
    let mut notes = Vec::new();
    let r = keyboard_event(
        &mut s,
        1,
        0x0e,
        &mut |_, _| 8,
        &mut || true,
        &mut |v| notes.push(v),
    );
    assert_eq!(r, 0x80000000);
    assert_eq!(notes, vec![0x80000000]);
}

#[test]
fn keyboard_left_arrow() {
    let mut s = KeyboardState::default();
    let mut notes = Vec::new();
    let r = keyboard_event(
        &mut s,
        1,
        0xcb,
        &mut |_, _| 0,
        &mut || true,
        &mut |v| notes.push(v),
    );
    assert_eq!(r, 0x80000001);
    assert_eq!(notes, vec![0x80000001]);
}

#[test]
fn keyboard_pipe_ignored() {
    let mut s = KeyboardState::default();
    let r = keyboard_event(&mut s, 1, 0x2b, &mut |_, _| 0x7c, &mut || true, &mut |_| {});
    assert_eq!(r, 0);
}

#[test]
fn keyboard_press_shift() {
    let mut s = KeyboardState::default();
    let r = keyboard_event(&mut s, 1, 0x2a, &mut |_, _| 0, &mut || true, &mut |_| {});
    assert_eq!(r, 0);
    assert_eq!(s.modifiers & 4, 4);
    assert!(s.shifted);
}

#[test]
fn controller_gates_closed() {
    let g = PadGates::default();
    let p = PadSnap::default();
    assert_eq!(controller_action_state(&g, &p, &p, 9, false), 1);
}

#[test]
fn controller_trigger_states() {
    let g = PadGates {
        present: true,
        blocked_ui: false,
        input_blocked: false,
    };
    let mut prev = PadSnap::default();
    let mut cur = PadSnap::default();
    cur.left_trigger = 10;
    assert_eq!(controller_action_state(&g, &prev, &cur, 13, false), 2);
    prev.left_trigger = 10;
    assert_eq!(controller_action_state(&g, &prev, &cur, 13, false), 0);
    cur.left_trigger = 0;
    assert_eq!(controller_action_state(&g, &prev, &cur, 13, false), 1);
    prev.left_trigger = 0;
    assert_eq!(controller_action_state(&g, &prev, &cur, 13, false), -1);
}

#[test]
fn controller_digital_states() {
    let g = PadGates {
        present: true,
        blocked_ui: false,
        input_blocked: false,
    };
    let mut prev = PadSnap::default();
    let mut cur = PadSnap::default();
    cur.buttons = 0x1000;
    assert_eq!(controller_action_state(&g, &prev, &cur, 9, false), 2);
    prev.buttons = 0x1000;
    assert_eq!(controller_action_state(&g, &prev, &cur, 9, false), 0);
    cur.buttons = 0;
    assert_eq!(controller_action_state(&g, &prev, &cur, 9, false), 1);
    prev.buttons = 0;
    assert_eq!(controller_action_state(&g, &prev, &cur, 9, false), -1);
}

#[test]
fn controller_thumbstick() {
    let g = PadGates {
        present: true,
        blocked_ui: false,
        input_blocked: false,
    };
    let mut prev = PadSnap::default();
    let mut cur = PadSnap::default();
    cur.left_y = 9000;
    assert_eq!(controller_action_state(&g, &prev, &cur, 1, true), 2);
    prev.left_y = 9000;
    assert_eq!(controller_action_state(&g, &prev, &cur, 1, true), 0);
    cur.left_y = 0;
    assert_eq!(controller_action_state(&g, &prev, &cur, 1, true), 1);
}

#[test]
fn find_by_name_hit_and_miss() {
    let items = vec![
        FindItem {
            name: "a".into(),
        },
        FindItem {
            name: "b".into(),
        },
    ];
    let mut hash = |s: &str| if s == "a" { 1 } else { 2 };
    assert_eq!(find_by_name(&items, 2, &mut hash), Some(1));
    assert_eq!(find_by_name(&items, 9, &mut hash), None);
}

#[test]
fn count_minus_prop_works() {
    let mut tile = RecTile::default();
    tile.floats.insert(7, 1.0);
    assert_eq!(
        count_items_minus_prop(&[true, true, false, true], &mut tile, 7),
        2
    );
    tile.floats.insert(7, 0.0);
    assert_eq!(
        count_items_minus_prop(&[true, true, false, true], &mut tile, 7),
        3
    );
    assert_eq!(count_values(&[true, false, true]), 2);
}

#[test]
fn barter_find_matches_first_value() {
    let nodes = vec![
        BarterNode {
            item: Some(BarterItem {
                key: 5,
                first: Some(3),
            }),
        },
        BarterNode {
            item: Some(BarterItem {
                key: 5,
                first: Some(4),
            }),
        },
    ];
    let key = BarterItem {
        key: 5,
        first: None,
    };
    // 先頭値なしは 0 として比較するため、どちらにも一致しない
    assert_eq!(barter_find(&nodes, &key), None);
    let key2 = BarterItem {
        key: 5,
        first: Some(4),
    };
    assert_eq!(barter_find(&nodes, &key2).unwrap().first, Some(4));
}

#[test]
fn map_lookup_stops_at_empty() {
    let entries = vec![
        Some(MapEntry {
            key: 3,
            value: 30,
        }),
        None,
        Some(MapEntry {
            key: 4,
            value: 40,
        }),
    ];
    assert_eq!(map_lookup(&entries, 3), Some(30));
    assert_eq!(map_lookup(&entries, 4), None);
    assert_eq!(map_lookup(&entries, 0), None);
}
