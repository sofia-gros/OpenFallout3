// VV-139 regression tests for the 23 MISMATCH rows found by RA-146.
// Each test pins the corrected trace element: argument lists, constant
// values (with the binary file offsets noted), arithmetic types, and
// getter evaluation counts (counting seams, since a seam may carry
// state and the call count is observable).

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use fo3_script::vv139_520000::part01::*;
use fo3_script::vv139_520000::part04::*;
use fo3_script::vv139_520000::part05::*;
use fo3_script::vv139_520000::part06::*;
use fo3_script::vv139_520000::part07::*;
use fo3_script::vv139_520000::part08::*;
use fo3_script::vv139_520000::part11::*;
use fo3_script::vv139_520000::part12::*;
use fo3_script::vv139_520000::part13::*;
use fo3_script::vv139_520000::part14::*;
use fo3_script::vv139_520000::part15::*;
use fo3_script::vv139_520000::part17::*;
use fo3_script::vv139_520000::part19::*;
use fo3_script::vv139_520000::part20::*;
use fo3_script::vv139_520000::part22::*;
use fo3_script::vv139_520000::part23::*;

// 0x00526140: the tail evaluation receives (reference, target, 0, result).
#[test]
fn evaluate_receives_target_argument() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |t: &mut Option<usize>, c: &mut i32| {
        *t = Some(42);
        *c = 7;
        true
    };
    let mut cast_actor = || Some(9usize);
    let mut set_value = |_: usize, _: usize, _: f32| {};
    let mut evaluate = move |r: usize, t: usize, z: i32, _res: &mut f64| {
        seen_c.borrow_mut().push((r, t, z));
        true
    };
    let mut result = 0.0f64;
    assert!(set_value_and_evaluate(
        &mut extract,
        &mut cast_actor,
        &mut set_value,
        &mut evaluate,
        5,
        &mut result
    ));
    assert_eq!(*seen.borrow(), vec![(5, 42, 0)]);
}

// 0x00526360: StartConv receives 9 arguments after the receiver:
// (partner, p1, p2, flag_a, flag_b, 0, value, 0, 0).
#[test]
fn start_conversation_passes_zero_before_value() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |t: &mut Option<usize>,
                       v: &mut i32,
                       s1: &mut Option<String>,
                       s2: &mut Option<String>,
                       fa: &mut bool,
                       fb: &mut bool| {
        *t = Some(20);
        *v = 33;
        *s1 = None;
        *s2 = None;
        *fa = true;
        *fb = false;
        true
    };
    let mut is_disabled = |_: usize| false;
    let mut is_actor = |_: usize| true;
    let mut owner_of = |_: usize| -> Option<usize> { None };
    let mut life_state = |_: usize| 0i32;
    let mut player_form = |_: usize, _: usize, _: i32, _: i32, _: i32| panic!("no player form");
    let mut start_conv = move |a: usize,
                               b: usize,
                               _p1: Option<String>,
                               _p2: Option<String>,
                               fa: bool,
                               fb: bool,
                               z1: i32,
                               v: i32,
                               z2: i32,
                               z3: i32| {
        seen_c.borrow_mut().push((a, b, fa, fb, z1, v, z2, z3));
    };
    let mut package_of = |_: usize| -> Option<usize> { None };
    let mut package_kind = |_: usize| 0i32;
    let mut set_player_package = |_: usize| panic!("no package");
    let mut target_form = |_: usize, _: usize, _: i32, _: i32, _: i32| panic!("no target form");
    assert!(start_conversation(
        &mut extract,
        Some(10),
        &mut is_disabled,
        &mut is_actor,
        &mut owner_of,
        &mut life_state,
        999,
        &mut player_form,
        &mut start_conv,
        &mut package_of,
        &mut package_kind,
        &mut set_player_package,
        &mut target_form,
    ));
    assert_eq!(*seen.borrow(), vec![(10, 20, true, false, 0, 33, 0, 0)]);
}

// 0x005282c0: process field 0x20 is a float store of (manager time - 1.0),
// the subtraction itself in double (binary: fsubl of the double 1.0 at
// file offset 0x9b22a8, then fstps).
#[test]
fn equip_item_stores_field20_as_float() {
    let stored = Rc::new(RefCell::new(Vec::new()));
    let stored_c = stored.clone();
    let mut extract = |f: &mut Option<usize>| {
        *f = Some(50);
        true
    };
    let mut cast_actor = || Some(10usize);
    let mut in_conversation = |_: usize| false;
    let mut stop_slot = |_: usize| panic!("no stop");
    let mut process_of = |_: usize| Some(60usize);
    let mut old_item = |_: usize| -> Option<usize> { None };
    let mut extra_apply = |_: usize, _: usize, _: i32| {};
    let mut unequip_slot = |_: usize, _: usize, _: usize| panic!("no unequip");
    let mut clear_slot = |_: usize, _: i32| {};
    let mut equip_slot = |_: usize, _: usize, _: usize| {};
    let mut form_field18 = |_: usize| 0i32;
    let mut form_apply = |_: usize, _: f32| panic!("no form apply");
    let mut actor_value = |_: usize| 0.0f32;
    let mut actor_field3c = |_: usize| 0i32;
    let mut actor_field28 = |_: usize| 0usize;
    let mut slot_1f4 = |_: usize, _: usize| 0usize;
    let mut combine = |_: usize, _: i32, _: usize| 0.0f32;
    let mut set_state_value = |_: usize, _: f32| {};
    let mut form_set_flag = |_: usize, _: i32| {};
    let mut slot_2f4 = |_: usize, _: usize, _: i32, _: i32| {};
    let mut process_field28 = |_: usize| 1i32;
    let mut set_field20 = move |p: usize, v: f32| stored_c.borrow_mut().push((p, v));
    let mut manager_time = || 2.5f64;
    let mut manager_call_a = |_: usize, _: i32| {};
    let mut manager_call_b = |_: usize, _: i32, _: i32, _: i32, _: i32| {};
    let mut set_player_byte = || panic!("no player byte");
    assert!(equip_item(
        &mut extract,
        &mut cast_actor,
        &mut in_conversation,
        &mut stop_slot,
        &mut process_of,
        &mut old_item,
        &mut extra_apply,
        &mut unequip_slot,
        &mut clear_slot,
        &mut equip_slot,
        &mut form_field18,
        &mut form_apply,
        &mut actor_value,
        &mut actor_field3c,
        &mut actor_field28,
        &mut slot_1f4,
        &mut combine,
        &mut set_state_value,
        &mut form_set_flag,
        &mut slot_2f4,
        &mut process_field28,
        &mut set_field20,
        &mut manager_time,
        &mut manager_call_a,
        &mut manager_call_b,
        999,
        &mut set_player_byte,
    ));
    assert_eq!(*stored.borrow(), vec![(60, 1.5f32)]);
}

// 0x00528730: when the high-process control is missing at the tail, the
// AI error prints and the player finish still runs (canon jumps to the
// shared end, it does not return early).
#[test]
fn move_actor_to_missing_control_still_finishes_player() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    let mut player_check = |_: i32| false;
    let mut is_high = |_: usize| true;
    let mut manager_notify = |_: usize, _: i32| {};
    // First control read (initial high block) yields a control; the
    // tail re-read yields none.
    let control_calls = Rc::new(Cell::new(0u32));
    let cc = control_calls.clone();
    let mut control_of = move |_: usize| {
        let n = cc.get() + 1;
        cc.set(n);
        if n == 1 {
            Some(70usize)
        } else {
            None
        }
    };
    let mut control_check = |_: usize| false;
    let mut release = |_: usize| panic!("no release");
    let mut form_of = |_: usize| -> Option<usize> { None };
    let mut form_flags = |_: usize| 0u32;
    let mut link_of = |_: usize| -> Option<usize> { None };
    let mut rotation_of = |_: usize| [0.0f32; 3];
    let mut position_of = |_: usize| [0.0f32; 3];
    let mut submit_node = |_: MoveNode| panic!("no node");
    let mut global_call = || panic!("no global");
    let ev2 = ev.clone();
    let mut player_finish = move |a: usize| ev2.borrow_mut().push(format!("finish{}", a));
    let mut read_flag = |_: usize| false;
    let mut set_position = |_: usize, _: &[f32; 3]| {};
    let mut manager_check = |_: usize, _: i32| false;
    let mut set_rotation_z = |_: usize, _: f32| panic!("no rot");
    let mut set_value_float = |_: usize, _: f32| panic!("no float set");
    let mut hit_of = |_: usize| -> Option<usize> { None };
    let mut set_hit_position = |_: usize, _: [f32; 3]| panic!("no hit");
    let mut hit_matrix = |_: usize| [0.0f32; 9];
    let mut set_hit_matrix = |_: usize, _: [f32; 9]| panic!("no hit matrix");
    let mut hit_activate = |_: usize, _: i32| panic!("no hit activate");
    let mut hit_reset = |_: usize| panic!("no hit reset");
    let mut free_call = |_: usize, _: Option<usize>, _: Option<usize>| {};
    let mut actor_form = |_: usize| -> Option<usize> { None };
    let mut actor_slot = |_: usize| panic!("no slot");
    let mut fetch_object = |_: usize| -> Option<usize> { None };
    let mut object_set_position = |_: usize, _: &[f32; 3]| panic!("no obj pos");
    let mut control_resume = |_: usize| panic!("no resume");
    let mut reattach = |_: usize| panic!("no reattach");
    let mut control_attach = |_: usize, _: usize, _: i32| panic!("no attach");
    let ev3 = ev.clone();
    let mut error_print = move |s: &str| ev3.borrow_mut().push(format!("error:{}", s));
    move_actor_to(
        Some(10),
        Some(20),
        [0.0; 3],
        999,
        &mut player_check,
        &mut is_high,
        &mut manager_notify,
        &mut control_of,
        &mut control_check,
        &mut release,
        &mut form_of,
        &mut form_flags,
        &mut link_of,
        &mut rotation_of,
        &mut position_of,
        &mut submit_node,
        &mut global_call,
        &mut player_finish,
        &mut read_flag,
        &mut set_position,
        &mut manager_check,
        &mut set_rotation_z,
        &mut set_value_float,
        &mut hit_of,
        &mut set_hit_position,
        &mut hit_matrix,
        &mut set_hit_matrix,
        &mut hit_activate,
        &mut hit_reset,
        &mut free_call,
        &mut actor_form,
        &mut actor_slot,
        &mut fetch_object,
        &mut object_set_position,
        &mut control_resume,
        &mut reattach,
        &mut control_attach,
        &mut error_print,
    );
    let log = events.borrow();
    assert_eq!(log.len(), 2);
    assert!(log[0].starts_with("error:AI:"));
    assert_eq!(log[1], "finish10");
}

// 0x0052a4b0: getters and apply are integer-typed (binary shows no
// floating-point instruction in the body); order A, C, B.
#[test]
fn apply_process_values_uses_ints_in_acb_order() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |t: &mut Option<usize>| {
        *t = Some(20);
        true
    };
    let mut is_actor = |_: usize| true;
    let mut process_of = |_: usize| Some(60usize);
    let mut get_a = |_: usize| 10i32;
    let mut get_c = |_: usize| 30i32;
    let mut get_b = |_: usize| 20i32;
    let mut apply = move |t: usize, o: usize, a: i32, c: i32, b: i32| {
        seen_c.borrow_mut().push((t, o, a, c, b));
    };
    assert!(apply_process_values(
        &mut extract,
        Some(10),
        &mut is_actor,
        &mut process_of,
        &mut get_a,
        &mut get_c,
        &mut get_b,
        &mut apply,
    ));
    assert_eq!(*seen.borrow(), vec![(20, 10, 10, 30, 20)]);
}

// 0x0052a830: without a target, the actor slot's last two arguments are
// the float -1.0f twice (binary: the float at file offset 0x9b22b8, LE
// bytes 00 00 80 bf, stored into both argument slots).
#[test]
fn cast_text_no_target_passes_minus_one_floats() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |a: &mut i32, b: &mut i32| {
        *a = 3;
        *b = 4;
        true
    };
    let mut cast_actor = |_: usize| Some(10usize);
    let mut process_of = |_: usize| Some(60usize);
    let mut target_of = |_: usize| -> Option<usize> { None };
    let mut target_apply = |_: usize, _: i32, _: i32| panic!("no target apply");
    let mut target_field_c0 = |_: usize| 0i32;
    let mut process_target = |_: usize| -> Option<usize> { None };
    let mut cast_inner = |_: usize| -> Option<usize> { None };
    let mut inner_of = |_: usize| 0usize;
    let mut inner_set_b = |_: usize, _: i32| panic!("no inner b");
    let mut inner_set_a = |_: usize, _: i32| panic!("no inner a");
    let mut set_cast_flag = |_: usize, _: bool| panic!("no flag");
    let mut actor_slot = move |ac: usize,
                               z1: i32,
                               z2: i32,
                               z3: i32,
                               one: i32,
                               a: i32,
                               b: i32,
                               f1: f32,
                               f2: f32| {
        seen_c.borrow_mut().push((ac, z1, z2, z3, one, a, b, f1, f2));
    };
    assert!(set_target_cast_text(
        &mut extract,
        Some(10),
        999,
        &mut cast_actor,
        &mut process_of,
        &mut target_of,
        &mut target_apply,
        &mut target_field_c0,
        &mut process_target,
        &mut cast_inner,
        &mut inner_of,
        &mut inner_set_b,
        &mut inner_set_a,
        &mut set_cast_flag,
        &mut actor_slot,
    ));
    assert_eq!(*seen.borrow(), vec![(10, 0, 0, 0, 1, 3, 4, -1.0f32, -1.0f32)]);
}

// 0x0052af20: actor present but no owner target -> returns true, no apply.
#[test]
fn owner_target_absent_still_returns_true() {
    let mut extract = |v: &mut f32| {
        *v = 2.0;
        true
    };
    let mut cast_actor = || Some(10usize);
    let mut owner_of = |_: usize| Some(60usize);
    let mut owner_target = |_: usize| -> Option<usize> { None };
    let mut apply = |_: usize, _: usize, _: f32, _: bool| panic!("no apply");
    assert!(apply_owner_target_value(
        &mut extract,
        &mut cast_actor,
        &mut owner_of,
        &mut owner_target,
        &mut apply,
    ));
}

// 0x0052bd20: x = 1.0 - t / 100.0 is computed in double (binary: fdivl
// against the double 100.0 at file offset 0x9b9130), narrowed to float.
#[test]
fn refraction_x_uses_double_division() {
    let captured = Rc::new(RefCell::new(Vec::new()));
    let cap = captured.clone();
    let mut extract = |v: &mut f32| {
        *v = 5.0;
        true
    };
    let mut cast_actor = |_: usize| Some(10usize);
    let mut process_of = |_: usize| Some(60usize);
    let mut process_apply = |_: usize, _: f32| {};
    let t = 6.7033854f32;
    let mut sample_inner = |_: f32, _: f32| 0.0f32;
    let mut sample = move |_: f32, _: f32| t;
    let mut actor_call_410 = |_: usize, _: f32| {};
    let mut remap_input_a = || 0.0f32;
    let mut remap_input_b = || 0.0f32;
    let mut remap = move |_a: f32, _b: f32, _c: f32, _d: f32, x: f32| {
        cap.borrow_mut().push(x);
        x
    };
    let mut actor_call_380 = |_: usize, _: i32, _: f32| {};
    let mut actor_refresh = |_: usize| panic!("no refresh");
    let mut object_name = |_: usize| "obj".to_string();
    let mut print_line = |_: String| panic!("no print");
    assert!(set_refraction(
        &mut extract,
        Some(10),
        999,
        &mut cast_actor,
        &mut process_of,
        &mut process_apply,
        true,
        2,
        &mut sample_inner,
        &mut sample,
        &mut actor_call_410,
        &mut remap_input_a,
        &mut remap_input_b,
        &mut remap,
        &mut actor_call_380,
        &mut actor_refresh,
        false,
        &mut object_name,
        &mut print_line,
    ));
    let expected = (1.0 - t as f64 / 100.0) as f32;
    let float_path = 1.0f32 - t / 100.0f32;
    assert_ne!(expected, float_path, "test value must separate the paths");
    assert_eq!(*captured.borrow(), vec![expected]);
}

// 0x0052ec90: the form check runs before the object null check, so it
// is called even when the object is missing.
#[test]
fn create_reference_checks_form_before_object() {
    let checks = Rc::new(Cell::new(0u32));
    let cc = checks.clone();
    let mut extract = |f: &mut Option<usize>, c: &mut i32, o: &mut Option<usize>| {
        *f = Some(50);
        *c = 4;
        *o = None;
        true
    };
    let mut form_check = move |_: usize| {
        cc.set(cc.get() + 1);
        true
    };
    let mut form_type = |_: usize| 0x2ai32;
    let mut allocate = |_: i32| -> Option<usize> { panic!("no alloc without object") };
    let mut set_owner = |_: usize, _: usize| {};
    let mut init_count = |_: usize, _: i32| {};
    let mut flag_call = |_: usize, _: i32| {};
    let mut object_cell = |_: usize| 0usize;
    let mut set_cell = |_: usize, _: usize| {};
    let mut set_base = |_: usize, _: usize| {};
    let mut base_data_check = |_: usize| false;
    let mut base_data_apply = |_: usize, _: usize| {};
    let mut cell_flags = |_: usize| 0u32;
    let mut world_of = |_: usize| -> Option<usize> { None };
    let mut field_1c = |_: usize| 0i32;
    let mut position_of = |_: usize| [0.0f32; 3];
    let mut rotation_of = |_: usize| [0.0f32; 3];
    let mut place = |_: i32, _: [f32; 3], _: [f32; 3], _: Option<usize>, _: Option<usize>, _: usize, _: i32, _: i32| {};
    let mut clear_flag_bit = |_: usize, _: u32| {};
    let mut id_of = |_: usize| 0u32;
    let mut convert = |_: &u32, _: &mut f64| {};
    let mut result = 1.0f64;
    assert!(create_reference(
        &mut extract,
        &mut form_check,
        &mut form_type,
        &mut allocate,
        &mut set_owner,
        &mut init_count,
        &mut flag_call,
        &mut object_cell,
        &mut set_cell,
        &mut set_base,
        &mut base_data_check,
        &mut base_data_apply,
        &mut cell_flags,
        &mut world_of,
        &mut field_1c,
        &mut position_of,
        &mut rotation_of,
        &mut place,
        &mut clear_flag_bit,
        &mut id_of,
        &mut convert,
        None,
        &mut result,
    ));
    assert_eq!(checks.get(), 1);
    assert_eq!(result, 0.0);
}

// 0x00530c50: the type 0x34 component add receives the actor context
// (and the trailing 0): (context, value, &collection, 0).
#[test]
fn component_add_receives_context() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |f: &mut Option<usize>, v: &mut i32, fl: &mut i32| {
        *f = Some(50);
        *v = 5;
        *fl = 0;
        true
    };
    let mut actor_context = |_: usize, _: i32| 77usize;
    let mut collection_new = || {};
    let mut component_add = move |ctx: usize, v: i32, _c: &mut Vec<(usize, i32)>, z: i32| {
        seen_c.borrow_mut().push((ctx, v, z));
    };
    let mut collection_add = |_: usize, _: i32, _: i32| panic!("no collection add");
    let mut form_type = |_: usize| 0x34u8;
    let mut form_eligible = |_: usize| panic!("no eligibility on the 0x34 path");
    let nodes: [ItemListNode; 0] = [];
    let mut list_head = |_: usize| panic!("no list");
    let mut error_print = |_: &str| panic!("no error");
    let mut script_name = || -> String { panic!("no script name") };
    let mut collection_apply = |_: usize, _: bool| {};
    let mut is_actor = |_: usize| false;
    let mut can_update = |_: usize| panic!("short-circuited");
    let mut extra_of = |_: usize, _: bool| panic!("no extra");
    let mut base_apply = |_: usize, _: usize| panic!("no base apply");
    let mut collection_drop = || {};
    let mut collected: Vec<(usize, i32)> = Vec::new();
    assert!(add_item_to_actor(
        &mut extract,
        Some(10),
        999,
        &mut actor_context,
        &mut collection_new,
        &mut collection_add,
        &mut component_add,
        &mut form_type,
        &mut form_eligible,
        &nodes,
        &mut list_head,
        &mut error_print,
        &mut script_name,
        &mut collection_apply,
        &mut is_actor,
        &mut can_update,
        &mut extra_of,
        &mut base_apply,
        &mut collection_drop,
        &mut collected,
    ));
    assert_eq!(*seen.borrow(), vec![(77, 5, 0)]);
}

// 0x00531b50: the "psh" branch compares only two characters, so "ps"
// and "psx" take it while "p" does not.
#[test]
fn shader_state_ps_prefix_takes_psh_branch() {
    fn run(text: &str) -> (ShaderState, u32) {
        let mut state = ShaderState {
            counter: 0,
            mode: 9,
            level: 0,
            flags: 0,
            sc_bool: false,
            opt_bool: false,
            psh_bool: false,
            t_value: 0,
        };
        let owned = text.to_string();
        let mut extract = |t: &mut String| {
            *t = owned.clone();
            true
        };
        let mut mode_call = |_: i32| panic!("no mode call");
        let mut toggle_query = || panic!("no toggle");
        let mut toggle_apply = |_: bool| panic!("no toggle apply");
        let mut apply_call = || panic!("no apply");
        let applies = Rc::new(Cell::new(0u32));
        let ap = applies.clone();
        let mut shader_apply = move || ap.set(ap.get() + 1);
        let mut free_call = |_: i32| panic!("no free");
        let mut target_identity = |_: usize| 0usize;
        let items: [(usize, usize, bool); 0] = [];
        let mut set_shadow = |_: usize, _: bool| panic!("no shadow");
        assert!(set_shader_state(
            &mut extract,
            &mut state,
            &mut mode_call,
            &mut toggle_query,
            &mut toggle_apply,
            &mut apply_call,
            &mut shader_apply,
            &mut free_call,
            None,
            &mut target_identity,
            &items,
            &mut set_shadow,
        ));
        let n = applies.get();
        (state, n)
    }
    let (state, applies) = run("psx");
    assert!(state.psh_bool);
    assert_eq!(state.flags & 0x20, 0x20);
    assert_eq!(applies, 1);
    let (state, applies) = run("ps");
    assert!(state.psh_bool);
    assert_eq!(applies, 1);
    let (state, applies) = run("p");
    assert!(!state.psh_bool);
    assert_eq!(applies, 0);
}

// 0x00532410: the notification call receives axis and value:
// (object, 0x1007, axis, value).
#[test]
fn move_reference_notify_passes_axis_and_value() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_c = seen.clone();
    let mut extract = |a: &mut u8, v: &mut f32| {
        *a = 2;
        *v = 1.5;
        true
    };
    let mut movable = |_: usize| true;
    let mut print_line = |_: String| panic!("no print");
    let mut registry_contains = |_: u32| panic!("no registry");
    let mut error_print = |_: String| panic!("no error");
    let mut editor_id = |_: usize| -> String { panic!("no editor") };
    let mut id_of = |_: usize| -> u32 { panic!("no id") };
    let mut notify = move |o: Option<usize>, code: u32, axis: u8, value: f32| {
        seen_c.borrow_mut().push((o, code, axis, value));
    };
    let mut direct_move = |_: Option<usize>, _: u8, _: f32| panic!("no direct move");
    assert!(move_reference_axis(
        &mut extract,
        Some(10),
        77,
        &mut movable,
        false,
        &mut print_line,
        &mut registry_contains,
        &mut error_print,
        &mut editor_id,
        &mut id_of,
        2,
        &mut notify,
        &mut direct_move,
    ));
    assert_eq!(*seen.borrow(), vec![(Some(10), 0x1007, 2, 1.5f32)]);
}

// 0x00532690: the child getter is evaluated up to three times: the
// condition, the animation call's receiver, and the field read.
#[test]
fn play_animation_group_reads_child_three_times() {
    let calls = Rc::new(Cell::new(0u32));
    let cc = calls.clone();
    let mut extract = |g: &mut i32, f: &mut i32| {
        *g = 5;
        *f = 0;
        true
    };
    let mut set_flag = |_: usize, _: u32| {};
    let mut child_of = move |_: usize| {
        cc.set(cc.get() + 1);
        Some(80usize)
    };
    let mut is_ready = |_: usize| true;
    let mut cast_actor = |_: usize| Some(10usize);
    let mut group_id = |_: usize, _: i32, _: i32, _: i32, _: i32| 1u16;
    let mut child_field = |_: usize| 3i32;
    let mut start_child = |_: usize, _: u16, _: i32, _: i32, _: i32| {};
    let mut actor_state = |_: usize| 0i32;
    let mut set_actor_state = |_: usize, _: i32, _: i32| {};
    let mut node_of = |_: usize| -> Option<usize> { panic!("no node") };
    let mut model_of = |_: usize| -> Option<usize> { panic!("no model") };
    let mut model_check = |_: usize| panic!("no model check");
    let mut inner_name = |_: usize| -> String { panic!("no inner") };
    let mut model_name = |_: usize| -> String { panic!("no name") };
    let mut find_controller = |_: &str| -> Option<usize> { panic!("no controller") };
    let mut table_name = |_: i32| -> String { panic!("no table") };
    let mut find_sequence = |_: usize, _: &str| -> Option<usize> { panic!("no sequence") };
    let mut sequence_count = |_: usize| 0u32;
    let mut sequence_at = |_: usize, _: u32| 0usize;
    let mut sequence_name = |_: usize| -> String { panic!("no seq name") };
    let mut compare = |_: &str, _: &str| 0i32;
    let mut deactivate = |_: usize, _: usize, _: f32| panic!("no deactivate");
    let mut start_sequence = |_: usize, _: usize, _: i32, _: i32, _: f32, _: f32, _: i32| {
        panic!("no start sequence")
    };
    let mut sequence_fields: [f32; 0] = [];
    let mut controller_flags: [u16; 0] = [];
    let mut error_print = |_: String| panic!("no error");
    let mut editor_id = |_: usize| -> String { panic!("no editor") };
    let mut script_editor_id = || -> String { panic!("no script editor") };
    let mut id_of = |_: usize| 0u32;
    let mut finish = |_: usize, _: i32| {};
    assert!(play_animation_group(
        &mut extract,
        Some(10),
        &mut set_flag,
        &mut child_of,
        &mut is_ready,
        &mut cast_actor,
        &mut group_id,
        &mut child_field,
        &mut start_child,
        &mut actor_state,
        &mut set_actor_state,
        &mut node_of,
        &mut model_of,
        &mut model_check,
        &mut inner_name,
        &mut model_name,
        &mut find_controller,
        &mut table_name,
        &mut find_sequence,
        &mut sequence_count,
        &mut sequence_at,
        &mut sequence_name,
        &mut compare,
        &mut deactivate,
        &mut start_sequence,
        &mut sequence_fields,
        &mut controller_flags,
        &mut error_print,
        &mut editor_id,
        &mut script_editor_id,
        &mut id_of,
        &mut finish,
    ));
    assert_eq!(calls.get(), 3);
}

// 0x00532f00: the object script getter and the entry script getter are
// each evaluated twice (condition and assignment).
#[test]
fn show_script_variables_reads_script_getters_twice() {
    let obj_calls = Rc::new(Cell::new(0u32));
    let oc = obj_calls.clone();
    let mut object_script = move |_: usize| {
        oc.set(oc.get() + 1);
        Some(50usize)
    };
    let entry_calls = Rc::new(Cell::new(0u32));
    let ec = entry_calls.clone();
    let mut entry_script = move |_: usize| {
        ec.set(ec.get() + 1);
        Some(51usize)
    };
    let mut object_locals = |_: usize| -> Option<usize> { None };
    let mut has_container = |_: usize| true;
    let mut container_of = |_: usize| 60usize;
    let mut container_count = |_: usize| 1i32;
    let mut container_entry = |_: usize, _: i32| Some(70usize);
    let mut entry_locals = |_: usize| -> Option<usize> { None };
    let nodes = [QuestListNode { item: None, next: None }];
    let mut head_of = |_: usize| 0usize;
    let variables: [QuestVariable; 0] = [];
    let mut script_name = |_: usize| "S".to_string();
    let mut has_variable = |_: usize, _: u32| false;
    let mut variable_value = |_: usize, _: u32, _: i32| 0.0f64;
    let mut encode_id = |_: &mut u32, _: &mut f64| {};
    let mut integer_typed = |_: usize| false;
    let global_nodes = [GlobalListNode { item: None, next: None }];
    let globals: [GlobalVariable; 0] = [];
    let mut print_line = |_: String| {};
    assert!(show_script_variables(
        Some(10),
        &mut object_script,
        &mut object_locals,
        &mut has_container,
        &mut container_of,
        &mut container_count,
        &mut container_entry,
        &mut entry_script,
        &mut entry_locals,
        &nodes,
        &mut head_of,
        &variables,
        &mut script_name,
        &mut has_variable,
        &mut variable_value,
        &mut encode_id,
        &mut integer_typed,
        &global_nodes,
        0,
        &globals,
        &mut print_line,
    ));
    assert_eq!(obj_calls.get(), 2);
    assert_eq!(entry_calls.get(), 2);
}

// 0x00533300: the empty-list line names the quest itself, not its script.
#[test]
fn quest_empty_line_uses_quest_name() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let lc = lines.clone();
    let mut extract = |q: &mut Option<usize>| {
        *q = Some(10);
        true
    };
    let mut script_of = |_: usize| Some(50usize);
    let mut locals_of = |_: usize| -> Option<usize> { None };
    let nodes = [QuestListNode { item: None, next: None }];
    let mut list_head = |_: usize| 0usize;
    let variables: [QuestVariable; 0] = [];
    let mut script_name = |_: usize| "SCRIPTNAME".to_string();
    let mut quest_name = |_: usize| "QUESTNAME".to_string();
    let mut has_variable = |_: usize, _: u32| false;
    let mut variable_value = |_: usize, _: u32, _: i32| 0.0f64;
    let mut encode_id = |_: &mut u32, _: &mut f64| {};
    let mut is_running = |_: usize| false;
    let mut current_stage = |_: usize| 0i32;
    let mut priority = |_: usize| 0i32;
    let mut print_line = move |s: String| lc.borrow_mut().push(s);
    assert!(show_quest_state(
        &mut extract,
        &mut script_of,
        &mut locals_of,
        &nodes,
        &mut list_head,
        &variables,
        &mut script_name,
        &mut quest_name,
        &mut has_variable,
        &mut variable_value,
        &mut encode_id,
        &mut is_running,
        &mut current_stage,
        &mut priority,
        &mut print_line,
    ));
    assert_eq!(
        lines.borrow()[0],
        "No script variables on quest QUESTNAME"
    );
}

// 0x00534210: speech time is set to -1.0f (binary: the float at file
// offset 0x9b22b8, LE bytes 00 00 80 bf), not 0.0.
#[test]
fn say_topic_sets_speech_time_minus_one() {
    use fo3_script::vv139_520000::part18::say_topic;
    let captured = Rc::new(RefCell::new(Vec::new()));
    let cap = captured.clone();
    let mut extract = |t: &mut Option<usize>,
                       o1: &mut i32,
                       b: &mut Option<usize>,
                       o3: &mut i32,
                       o4: &mut i32| {
        *t = Some(30);
        *o1 = 0;
        *b = None;
        *o3 = 0;
        *o4 = 0;
        true
    };
    let mut cast_actor = |_: usize| Some(10usize);
    let mut limit = 5i32;
    let mut process_of = |_: usize| Some(60usize);
    let mut use_special_speech = |_: usize, _: i32| false;
    let mut set_speech_time = move |a: usize, v: f32| cap.borrow_mut().push((a, v));
    let mut reset_dialogue = |_: usize, _: i32| {};
    let mut after_dialogue_reset = |_: usize| {};
    let mut actor_check = |_: usize| false;
    let mut get_dialogue_value = |_: usize, _: i32| 7i32;
    let mut clear_dialogue_value = |_: usize, _: i32| {};
    let mut set_dialogue_value = |_: usize, _: i32| {};
    let mut update_dialogue = |_: usize| {};
    let mut set_topic = |_: usize, _: usize| panic!("no topic set");
    let mut get_response = |_: usize, _: usize, _: bool, _: bool, _: bool, _: bool| -> Option<usize> {
        panic!("no response")
    };
    let mut response_info = |_: usize| panic!("no info");
    let mut apply_info = |_: usize, _: usize| panic!("no apply info");
    let mut start_speech = |_: usize, _: usize, _: usize, _: bool, _: bool, _: bool, _: bool| -> usize {
        panic!("no speech")
    };
    let mut sound_call = |_: usize, _: usize, _: u32| panic!("no sound");
    let mut form_id = |_: usize| -> u32 { panic!("no form id") };
    let mut player_state = || false;
    let mut dialogue_state = |_: usize| false;
    let mut actor_mode_check = |_: usize| false;
    let mut actor_mode = |_: usize| 0i32;
    let mut response_call_a = |_: usize| panic!("no response a");
    let mut response_call_b = |_: usize| panic!("no response b");
    let mut response_call_c = |_: usize, _: bool| panic!("no response c");
    let mut topic_apply = |_: usize, _: usize, _: i32| panic!("no topic apply");
    let mut response_call_d = |_: usize| panic!("no response d");
    let mut submit_response = |_: usize| panic!("no submit");
    let mut speak_through_process = |_: usize, _: usize, _: usize, _: bool, _: i32, _: bool, _: bool| {};
    let mut reset_speech_flag = |_: usize, _: i32| panic!("no flag reset");
    let mut make_temporary = |_: i32, _: i32| panic!("no temporary");
    let mut temporary_init = |_: usize| panic!("no temp init");
    let mut temporary_set_base = |_: usize, _: usize| panic!("no temp base");
    let mut temporary_set_position = |_: usize, _: [f32; 3]| panic!("no temp pos");
    let mut speech_scene = |_: usize| -> [f32; 3] { panic!("no scene") };
    let mut release_temporary = |_: usize, _: i32| panic!("no release");
    let mut subject_voice = |_: usize| panic!("no voice");
    let mut can_use_associated = |_: usize| panic!("no associated check");
    let mut associated_voice = |_: usize| panic!("no associated voice");
    let mut result = 0.0f64;
    assert!(say_topic(
        &mut extract,
        Some(10),
        &mut cast_actor,
        &mut limit,
        &mut process_of,
        &mut use_special_speech,
        &mut set_speech_time,
        &mut reset_dialogue,
        &mut after_dialogue_reset,
        &mut actor_check,
        &mut get_dialogue_value,
        &mut clear_dialogue_value,
        &mut set_dialogue_value,
        &mut update_dialogue,
        &mut set_topic,
        &mut get_response,
        &mut response_info,
        &mut apply_info,
        &mut start_speech,
        &mut sound_call,
        &mut form_id,
        &mut player_state,
        &mut dialogue_state,
        &mut actor_mode_check,
        &mut actor_mode,
        &mut response_call_a,
        &mut response_call_b,
        &mut response_call_c,
        &mut topic_apply,
        &mut response_call_d,
        &mut submit_response,
        &mut speak_through_process,
        &mut reset_speech_flag,
        &mut make_temporary,
        &mut temporary_init,
        &mut temporary_set_base,
        &mut temporary_set_position,
        &mut speech_scene,
        &mut release_temporary,
        &mut subject_voice,
        &mut can_use_associated,
        &mut associated_voice,
        &mut result,
    ));
    assert_eq!(*captured.borrow(), vec![(10, -1.0f32)]);
    assert_eq!(limit, 5);
}

// 0x00534b20: the current-process getter is evaluated twice at the
// entrance (condition, idle pick) and three more times in the tail
// (condition, SetIdle receiver, SetFlag receiver).
#[test]
fn play_picked_idle_reads_current_process_five_times() {
    let calls = Rc::new(Cell::new(0u32));
    let cc = calls.clone();
    let mut cast_actor = || Some(10usize);
    let mut current_process = move |_: usize| {
        cc.set(cc.get() + 1);
        Some(60usize)
    };
    let mut process_value = |_: usize| 0usize;
    let mut pick_idle = |_: usize, _: usize| Some(80usize);
    let mut anim_holder = |_: usize| Some(90usize);
    let mut holder_check = |_: usize| true;
    let mut holder_idle = |_: usize| -> Option<usize> { None };
    let mut idle_of_ref = |_: usize| 0usize;
    let mut holder_target = |_: usize| -> Option<usize> { None };
    let mut target_type = |_: usize| 0i32;
    let mut target_sub = |_: usize| -> Option<usize> { None };
    let mut sub_check = |_: usize| false;
    let mut set_idle = |_: usize, _: usize| {};
    let mut set_flag = |_: usize, _: i32| {};
    let mut editor_id = |_: usize| -> String { panic!("no print") };
    let mut form_id = |_: usize| -> u32 { panic!("no print") };
    let mut model_path = |_: usize| -> String { panic!("no print") };
    let mut print_line = |_: String| panic!("no print");
    assert!(play_picked_idle(
        &mut cast_actor,
        &mut current_process,
        &mut process_value,
        &mut pick_idle,
        &mut anim_holder,
        &mut holder_check,
        &mut holder_idle,
        &mut idle_of_ref,
        &mut holder_target,
        &mut target_type,
        &mut target_sub,
        &mut sub_check,
        &mut set_idle,
        &mut set_flag,
        false,
        &mut editor_id,
        &mut form_id,
        &mut model_path,
        &mut print_line,
    ));
    assert_eq!(calls.get(), 5);
}

// 0x00534fe0: Set334 receives -1.0f (binary: the float at file offset
// 0x9b22b8, LE bytes 00 00 80 bf), not 0.0.
#[test]
fn movement_flag_set334_passes_minus_one() {
    let captured = Rc::new(RefCell::new(Vec::new()));
    let cap = captured.clone();
    let mut extract = |v: &mut i32| {
        *v = 1;
        true
    };
    let mut cast_actor = |_: usize| Some(10usize);
    let mut set_flag_428 = |_: usize, _: i32| {};
    let mut field_fc = |_: usize| 3i32;
    let mut control_of = |_: usize| Some(70usize);
    let mut control_set_60c = |_: usize, _: i32| panic!("fc==3 skips the pair");
    let mut control_set_710 = |_: usize, _: i32| panic!("fc==3 skips the pair");
    let mut actor_call_1080 = |_: usize, _: i32| {};
    let mut actor_call_4d30 = |_: usize| {};
    let mut control_set_334 = move |c: usize, v: f32| cap.borrow_mut().push((c, v));
    assert!(set_movement_flag(
        &mut extract,
        Some(10),
        &mut cast_actor,
        &mut set_flag_428,
        &mut field_fc,
        &mut control_of,
        &mut control_set_60c,
        &mut control_set_710,
        &mut actor_call_1080,
        &mut actor_call_4d30,
        &mut control_set_334,
    ));
    assert_eq!(*captured.borrow(), vec![(70, -1.0f32)]);
}

// 0x00535100: the name getter is evaluated twice per printed line
// (the null check and the print argument).
#[test]
fn shader_effect_reads_name_twice() {
    let calls = Rc::new(Cell::new(0u32));
    let cc = calls.clone();
    let lines = Rc::new(RefCell::new(Vec::new()));
    let lc = lines.clone();
    let mut extract = |s: &mut Option<usize>, d: &mut f32| {
        *s = Some(30);
        *d = -1.0;
        true
    };
    let mut form_of = |_: usize| Some(40usize);
    let mut form_check = |_: Option<usize>, _: i32| true;
    let mut node_of = |_: usize| Some(50usize);
    let mut push_context = |_: i32| 0i32;
    let mut pop_context = |_: i32| {};
    let mut create_effect = |_: usize, _: Option<usize>, _: f32| 80usize;
    let mut effect_valid = |_: usize| true;
    let mut queue_effect = |_: usize| {};
    let mut destroy_effect = |_: usize, _: bool| panic!("valid effect");
    let mut name_of = move |_: usize| {
        cc.set(cc.get() + 1);
        Some("NAME".to_string())
    };
    let mut print_line = move |s: String| lc.borrow_mut().push(s);
    assert!(apply_shader_effect(
        &mut extract,
        Some(10),
        999,
        &mut form_of,
        &mut form_check,
        &mut node_of,
        &mut push_context,
        &mut pop_context,
        &mut create_effect,
        &mut effect_valid,
        &mut queue_effect,
        &mut destroy_effect,
        true,
        &mut name_of,
        &mut print_line,
    ));
    assert_eq!(calls.get(), 2);
    assert_eq!(
        lines.borrow()[0],
        "Shader effect has been applied to NAME"
    );
}

// 0x005381d0: the process getter is evaluated twice (condition and
// the weapon call's receiver).
#[test]
fn weapon_repair_reads_process_twice() {
    let calls = Rc::new(Cell::new(0u32));
    let cc = calls.clone();
    let repaired = Rc::new(RefCell::new(Vec::new()));
    let rc2 = repaired.clone();
    let mut extract = |p: &mut f32| {
        *p = 50.0;
        true
    };
    let mut is_actor = |_: usize| true;
    let mut process_of = move |_: usize| {
        cc.set(cc.get() + 1);
        Some(60usize)
    };
    let mut weapon_of = |_: usize| Some(70usize);
    let mut entry_health = |_: usize, fresh: bool| if fresh { 10.0f32 } else { 5.0f32 };
    let mut form_of = |_: usize| 0usize;
    let mut maximum_of = |_: usize| 100.0f64;
    let mut repair = move |e: usize, h: f32, x: usize, head: usize, b: bool| {
        rc2.borrow_mut().push((e, h, x, head, b));
    };
    let mut extras_token = |_: usize| 3usize;
    let mut list_head = |_: usize| 4usize;
    let mut damage = |_: usize, _: usize, _: f32, _: bool| panic!("positive delta repairs");
    assert!(repair_or_damage_weapon(
        &mut extract,
        Some(10),
        &mut is_actor,
        &mut process_of,
        &mut weapon_of,
        &mut entry_health,
        &mut form_of,
        &mut maximum_of,
        &mut repair,
        &mut extras_token,
        &mut list_head,
        &mut damage,
    ));
    assert_eq!(calls.get(), 2);
    // health = 100.0f * (float)(60.0 / 100.0) in float arithmetic.
    assert_eq!(*repaired.borrow(), vec![(70, 60.000004f32, 3, 4, true)]);
}

// 0x00539280: the delta is normalised by the canon helper seam (float
// arithmetic inside the helper), and the bound application converts
// the unsigned value exactly with a single float narrowing at the
// end (binary: integer load plus the 4294967296.0f correction at file
// offset 0x9b4144, multiply by the float fraction, one float store).
// For value 16777217 and fraction 0.3f the result is 5033165.5; a
// float-first computation would give 5033165.0.
#[test]
fn spawn_uses_normalize_seam_and_exact_bound_conversion() {
    let norm_calls = Rc::new(Cell::new(0u32));
    let nc = norm_calls.clone();
    let places = Rc::new(RefCell::new(Vec::new()));
    let pc = places.clone();
    let bounds = Rc::new(RefCell::new(Vec::new()));
    let bc = bounds.clone();
    let mut rotation_of = |_: usize| [0.0f32; 3];
    let mut position_of = |_: usize| [0.0f32; 3];
    let mut node_of = |_: usize| -> Option<usize> { panic!("distance is zero") };
    let mut node_matrix = |_: usize| -> SpawnMatrix { panic!("distance is zero") };
    let mut node_position = |_: usize| -> [f32; 3] { panic!("distance is zero") };
    let mut random_next = |_: u32| 0u32;
    let mut item_type = |_: usize| 0x10i32;
    let mut placeable = |_: usize| true;
    let mut bound_of = |_: usize| Some(88usize);
    let mut bound_value = |_: usize| 16777217u32;
    let mut normalize = move |d: &mut [f32; 3]| {
        nc.set(nc.get() + 1);
        assert_eq!(*d, [100.0, 0.0, 0.0]);
        *d = [1.0, 0.0, 0.0];
    };
    let mut manager_check = |_: [f32; 3]| true;
    let mut ground_query = |_: [f32; 3], _: [f32; 3]| true;
    let mut item_radius = |_: usize| 10.0f32;
    let mut cell_of = |_: usize| 0usize;
    let mut world_of = |_: usize| -> Option<usize> { None };
    let mut place = move |_: usize,
                          pos: [f32; 3],
                          _: [f32; 3],
                          _: usize,
                          _: Option<usize>,
                          _: i32,
                          _: i32,
                          _: i32|
          -> Option<usize> {
        pc.borrow_mut().push(pos);
        Some(500)
    };
    let mut apply_bound = move |_: usize, v: f32| bc.borrow_mut().push(v);
    let mut source_level = |_: usize, _: i32| -> i32 { panic!("not leveled") };
    let mut leveled_list = |_: usize, _: i32, _: i32, _: i32| -> Vec<SpawnEntry> {
        panic!("not leveled")
    };
    let result = spawn_references(
        Some(10),
        Some(20),
        2,
        0,
        0,
        0.3,
        &mut rotation_of,
        &mut position_of,
        &mut node_of,
        &mut node_matrix,
        &mut node_position,
        &mut random_next,
        &mut item_type,
        &mut placeable,
        &mut bound_of,
        &mut bound_value,
        &mut normalize,
        &mut manager_check,
        &mut ground_query,
        &mut item_radius,
        &mut cell_of,
        &mut world_of,
        &mut place,
        &mut apply_bound,
        &mut source_level,
        &mut leveled_list,
    );
    assert_eq!(result, Some(500));
    assert_eq!(norm_calls.get(), 1);
    assert_eq!(*places.borrow(), vec![[0.0, 0.0, 0.0], [90.0, 0.0, 0.0]]);
    assert_eq!(*bounds.borrow(), vec![5033165.5f32, 5033165.5f32]);
}

// 0x0053be90: the lock getter is evaluated twice (existence and the
// locked check), and the aux base getter runs once per suffix check
// that reaches it (short-circuited like canon).
#[test]
fn show_path_repeats_lock_and_aux_getters() {
    let lock_calls = Rc::new(Cell::new(0u32));
    let lc2 = lock_calls.clone();
    let aux_calls = Rc::new(Cell::new(0u32));
    let ac = aux_calls.clone();
    let lines = Rc::new(RefCell::new(Vec::new()));
    let lc = lines.clone();
    let mut extract = |a: &mut i32, b: &mut i32, c: &mut i32| {
        *a = 1;
        *b = 0;
        *c = 0;
        true
    };
    let mut build_path = |_: usize, _: usize, _: bool| true;
    let mut loc_from_ref = |r: usize| r;
    let mut loc_from_parts = |_: [f32; 3], _: usize, _: usize| 0usize;
    let mut space_count = || 1u32;
    let mut space_has_world = |_: u32| false;
    let mut space_world = |_: u32| 0usize;
    let mut space_cell = |_: u32| 0usize;
    let mut entry_ref = |_: u32| 30usize;
    let mut entry_position = |_: u32| [0.0f32; 3];
    let mut editor_id = |id: usize| format!("E{}", id);
    let mut form_id = |_: usize| 0u32;
    let mut ref_position = |_: usize| [0.0f32; 3];
    let mut ref_scene_position = |_: usize| [0.0f32; 3];
    let mut is_on_navmesh = |_: usize, _: i32| true;
    let mut loc_point = |_: usize| [0.0f32; 3];
    let mut loc_navmesh = |_: usize| 0usize;
    let mut detailed_build = |_: [f32; 3], _: usize, _: [f32; 3], _: usize, _: bool| -> Option<Vec<i32>> {
        Some(Vec::new())
    };
    let mut start_point = || [0.0f32; 3];
    let mut finish_point = || [0.0f32; 3];
    let mut path_length = || 100.0f32;
    let mut list_empty = || true;
    let mut aux_of = |_: usize| 40usize;
    let mut aux_base = move |_: usize| {
        ac.set(ac.get() + 1);
        41usize
    };
    let mut locked_state = move |_: usize| {
        lc2.set(lc2.get() + 1);
        Some(true)
    };
    let mut is_disabled = |r: usize| r == 30;
    let mut extra_check = |_: usize| false;
    let mut player_speed = || 10.0f32;
    let mut global_value = |_: i32| 1.0f32;
    let mut draw_line = |_: [f32; 3], _: [f32; 3], _: i32| 1usize;
    let mut submit = |_: usize, _: f32| {};
    let mut print_line = move |s: String| lc.borrow_mut().push(s);
    assert!(show_path(
        &mut extract,
        Some(20),
        10,
        &mut build_path,
        &mut loc_from_ref,
        &mut loc_from_parts,
        &mut space_count,
        &mut space_has_world,
        &mut space_world,
        &mut space_cell,
        &mut entry_ref,
        &mut entry_position,
        &mut editor_id,
        &mut form_id,
        &mut ref_position,
        &mut ref_scene_position,
        &mut is_on_navmesh,
        &mut loc_point,
        &mut loc_navmesh,
        &mut detailed_build,
        &mut start_point,
        &mut finish_point,
        &mut path_length,
        &mut list_empty,
        &mut aux_of,
        &mut aux_base,
        &mut locked_state,
        &mut is_disabled,
        &mut extra_check,
        &mut player_speed,
        &mut global_value,
        &mut draw_line,
        &mut submit,
        &mut print_line,
    ));
    assert_eq!(lock_calls.get(), 2);
    // Disabled check short-circuits on the reference itself, so the
    // aux base getter only runs for the extra check.
    assert_eq!(aux_calls.get(), 1);
    assert!(lines
        .borrow()
        .iter()
        .any(|l| l == "Activate Door E30 (00000000) (-Locked-Disabled)"));
}

// 0x0053f850: in the coord / index 0 path the process getter is
// evaluated three times (condition, extra check, token read).
#[test]
fn body_data_coord_reads_process_three_times() {
    let calls = Rc::new(Cell::new(0u32));
    let cc = calls.clone();
    let tokens = Rc::new(RefCell::new(Vec::new()));
    let tc = tokens.clone();
    let mut globals = BodyGlobals { flag_3a00: 0, value_3a10: 0 };
    let mut extract = |k: &mut String, i: &mut i32, v: &mut i32| {
        *k = "coord".to_string();
        *i = 0;
        *v = 0;
        true
    };
    let mut body_of = |_: usize, _: i32| Some(5usize);
    let mut print_line = |_: &str| panic!("no print");
    let mut table_entry = |_: i32, _: i32| -> String { panic!("no table") };
    let mut special = |_: i32| -> String { panic!("no special") };
    let mut display = |_: String| panic!("no display");
    let mut set_value = |_: usize, _: i32, _: f32| panic!("no set value");
    let mut get_weight = |_: usize, _: i32| 0.0f32;
    let mut set_weights = |_: usize, _: [f32; 17], _: f32| panic!("no weights");
    let mut get_other = |_: usize, _: i32| 0.0f32;
    let mut set_other = |_: usize, _: [f32; 17], _: f32| panic!("no other weights");
    let mut set_mode = |_: usize, _: f32, _: bool, _: bool, _: bool, _: bool, _: bool| {
        panic!("no mode")
    };
    let mut right_attach = |_: usize, _: i32| Some(90usize);
    let mut set_attach = |_: usize, _: Option<usize>, _: bool, _: bool, _: bool| panic!("no attach");
    let mut is_actor = |_: usize| true;
    let mut cell_of = |_: usize| 0usize;
    let mut node_of = |_: usize| Some(50usize);
    let mut node_root = |_: usize| Some(60usize);
    let mut process_of = move |_: usize| {
        cc.set(cc.get() + 1);
        Some(70usize)
    };
    let mut process_extra = |_: usize| Some(80usize);
    let mut extra_token = |_: usize| 4242usize;
    let mut attach_body = |_: usize| Some(91usize);
    let mut detach = move |_: usize, t: usize| tc.borrow_mut().push(t);
    let mut controller_of = |_: usize| 0usize;
    let mut reset_right = |_: usize, _: i32| {};
    let mut reset_left = |_: usize, _: i32| {};
    let mut reset_flag = |_: usize, _: i32| {};
    let mut remove_attach = |_: usize, _: usize| {};
    let mut controller_update = |_: usize| {};
    let mut cell_refresh = |_: usize| {};
    let mut cell_bounds = |_: usize, _: &mut u32, _: &mut u32| {};
    let mut cell_place = |_: usize, _: usize, _: usize, _: u32, _: u32| {};
    let mut subject_data = |_: usize| 0usize;
    let mut cell_op = |_: usize| 0usize;
    let mut cell_op_run = |_: usize, _: usize, _: i32, _: i32| {};
    let mut node_update = |_: usize| {};
    let mut left_attach = |_: usize, _: i32| -> Option<usize> { None };
    assert!(set_body_data(
        &mut extract,
        Some(10),
        &mut body_of,
        &mut print_line,
        &mut table_entry,
        &mut special,
        &mut display,
        &mut set_value,
        &mut get_weight,
        &mut set_weights,
        &mut get_other,
        &mut set_other,
        &mut set_mode,
        &mut globals,
        &mut right_attach,
        &mut set_attach,
        &mut is_actor,
        &mut cell_of,
        &mut node_of,
        &mut node_root,
        &mut process_of,
        &mut process_extra,
        &mut extra_token,
        &mut attach_body,
        &mut detach,
        &mut reset_right,
        &mut reset_left,
        &mut reset_flag,
        &mut remove_attach,
        &mut controller_of,
        &mut controller_update,
        &mut cell_refresh,
        &mut cell_bounds,
        &mut cell_place,
        &mut subject_data,
        &mut cell_op,
        &mut cell_op_run,
        &mut node_update,
        &mut left_attach,
    ));
    assert_eq!(calls.get(), 3);
    assert_eq!(*tokens.borrow(), vec![4242]);
}
