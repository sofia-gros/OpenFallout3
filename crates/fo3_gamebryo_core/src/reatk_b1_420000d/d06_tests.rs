// Tests for d06 (0x0043def0), written from the trace before implementation.
// A cell whose bit 0 is clear is discarded (world kept only when the cell is
// interior-flagged, in which case world is cleared instead). No form, or no
// cell and no world, returns 0 after the actor cast of a null result.
// A provided reference: read its set flag, disable, detach parent, set base
// when missing, and a placed reference forces the set flag true.
// A created reference dispatches on form type: 0x2a / 0x2b / default use the
// matching constructor; 0x51 and 0x33 return the special placers' results at
// once. The special-form id with extra2 registers an extra, extra registers
// its value, actor-type references get the flag, and a light cast sets the
// bit-5 flag value. Common tail: base attach when both checks pass, the
// 0xff000000 form-id reset, the marker set, position and angle, target
// resolution (world: float-to-int >> 12 per axis), the missing-target arm
// (detach, enable, world add), the buffered arm (target set, extra steps,
// target clear), the cell add, enable restore with the saved flag, the node
// synchronisation, and the actor tail (v279 when not v164; the 0x200000 flag
// is cleared only for created references).
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn place_seams(log: &Log) -> PlaceSeams {
    let l = log.clone();
    PlaceSeams {
        create_ref: Box::new(move |tag| {
            l.borrow_mut().push(format!("create:{tag}"));
            RefModel::default()
        }),
        special_a: Box::new(move |_form| 777),
        special_b: Box::new(move |_form| 888),
        special_form_id: 0x9999,
        is_node_form: Box::new(move |_f| false),
        light_flags: Box::new(move |_form| None),
        world_cell: Box::new(move |_w, _x, _y| None),
        buffers_contains: Box::new(move |_t| false),
        extra_check: Box::new(move |_r| false),
        extra_has_flag: Box::new(move |_r| false),
        actor_cast: Box::new(move |_r| None),
    }
}

fn form(id: u32, ty: u8) -> FormModel {
    FormModel { id, ty }
}

#[test]
fn non_interior_cell_discarded_returns_zero() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(1, 0x2a)),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 0 }),
        None,
        None,
        0,
        0,
    );
    assert_eq!(r, 0);
    assert!(ev.is_empty());
}

#[test]
fn provided_ref_common_tail() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    let mut refr = RefModel {
        id: 42,
        form_id: 0x0100_0000,
        was_set_initial: true,
        has_parent: true,
        base_form: None,
        is_actor_type: false,
        placed_flag: false,
        has_node_flag: false,
        base_check: false,
        marker_check: true,
        node: None,
    };
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x10)),
        (1.0, 2.0, 3.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 1 }),
        None,
        Some(&mut refr),
        0,
        0,
    );
    assert_eq!(r, 42);
    assert_eq!(
        ev,
        vec![
            "set_enabled:false",
            "parent_detach",
            "set_base",
            "set_marker:true",
            "set_pos",
            "set_angle",
            "set_flag69:true",
            "cell_add:5",
            "set_enabled:true",
        ]
    );
}

#[test]
fn created_default_with_extras_and_light() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    seams.special_form_id = 9;
    seams.light_flags = Box::new(move |_f| Some(0x20));
    seams.create_ref = Box::new(move |_tag| {
        let mut m = RefModel::default();
        m.id = 50;
        m.is_actor_type = true;
        m.placed_flag = true;
        m
    });
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x10)),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 1 }),
        None,
        None,
        3,
        4,
    );
    assert_eq!(r, 50);
    assert_eq!(
        ev,
        vec![
            "extra_list_a:4",
            "set_base",
            "extra_value:3",
            "set_flag_true",
            "set_light_bit:1",
            "set_pos",
            "set_angle",
            "set_flag69:true",
            "cell_add:5",
            "set_enabled:true",
        ]
    );
}

#[test]
fn special_types_return_immediately() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x51)),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 1 }),
        None,
        None,
        0,
        0,
    );
    assert_eq!(r, 777);
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x33)),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 1 }),
        None,
        None,
        0,
        0,
    );
    assert_eq!(r, 888);
}

#[test]
fn world_missing_target_arm() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    let mut refr = RefModel {
        id: 42,
        base_form: Some(1),
        ..RefModel::default()
    };
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x10)),
        (8192.0, 4096.0, 0.0),
        (0.0, 0.0, 0.0),
        None,
        Some(3),
        Some(&mut refr),
        0,
        0,
    );
    assert_eq!(r, 42);
    assert_eq!(
        ev,
        vec![
            "set_enabled:false",
            "set_pos",
            "set_angle",
            "v115:0:true",
            "set_enabled:true",
            "world_add:3",
        ]
    );
}

#[test]
fn buffered_arm_and_actor_tail() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = place_seams(&log);
    seams.buffers_contains = Box::new(move |_t| true);
    seams.extra_check = Box::new(move |_r| true);
    seams.extra_has_flag = Box::new(move |_r| true);
    seams.actor_cast = Box::new(move |_r| Some(ActorInfo { v164: false }));
    seams.create_ref = Box::new(move |_tag| {
        let mut m = RefModel::default();
        m.id = 60;
        m.node = Some(70);
        m
    });
    let mut ev = Vec::new();
    let r = place_reference(
        &mut ev,
        &mut seams,
        Some(form(9, 0x10)),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        Some(CellModel { id: 5, flags: 1 }),
        None,
        None,
        0,
        0,
    );
    assert_eq!(r, 60);
    assert_eq!(
        ev,
        vec![
            "set_base",
            "set_pos",
            "set_angle",
            "set_target:5",
            "x_step1",
            "x_step2",
            "x_step3",
            "extra_clear",
            "set_target:0",
            "set_flag69:true",
            "cell_add:5",
            "set_enabled:false",
            "node_sync",
            "node_flag",
            "scene_add",
            "node_update_a",
            "node_update_b",
            "actor_v279",
            "actor_clear_flag",
        ]
    );
}
