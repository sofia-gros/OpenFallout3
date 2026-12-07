use fo3_gamebryo_core::reatk_b1_7e0000a::m01::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m02::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m03::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m05::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m08::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m09::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m10::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m11::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::m12::*;
use fo3_gamebryo_core::reatk_b1_7e0000a::{Pt, Stream};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn vv86_1510_step_double_precision() {
    // turn_speed 259, dt 0.008: the double chain gives 0.036163222 while a
    // single-precision chain gives 0.036163226 (found by exhaustive search).
    let mut st = Q1510 { flags: 0, other_flags: 0, target: 10.0, timer: 1.0, active_byte: 1, dir_byte: true };
    let input = Q1510In { heading: 0.0, can_turn: true, running: false, flag_f8: false,
        turn_speed: 259.0, mult_walk_flag: 1.0, mult_walk: 1.0, mult_run_flag: 1.0, mult_run: 1.0,
        clamp_bound: 1000.0 };
    let mut log = Vec::new();
    let h = v007e1510(&mut st, &input, 0.008, &|v, _b| v, &mut log);
    assert_eq!(h, 0.036163222f32);
    assert_ne!(h, 0.036163226f32);
}

#[test]
fn vv86_25c0_degrees_double_formula() {
    let mut st = M25c0 { flags60: 0, timer_on: false, f_b8: 0.0, f_8c: 1.0, state: 0, f_90: 0.0 };
    let input = M25c0In { mode: 0, move_flags_raw: 0, special: false, special_ok: false,
        has_position: true, flag_c0: false, flag_c1: false, has_ref: false,
        heading_from_pos: 0.0, heading_from_ref: 0.0, process_heading: 0.0,
        dir: Pt::default(), movement_flags: 0, back_ok: false, side5_blocked: false,
        side6_blocked: false, speed_seam: 0.0 };
    let mut st2 = st;
    // angle 0.5 rad -> degrees = (0.5f64 * 57.2957763671875) as f32 = 28.647888;
    // below 45 so flags = 1.
    let _ = v007e25c0(&mut st2, &input, 0.1, &|v| v, &|_a, _b| (0.5, 1.0));
    assert_eq!(st2.flags60 & 0x3f, 1);
    let _ = st;
}

#[test]
fn vv86_2bb0_first_term_double_formula() {
    let inp = E2bb0In { special: false, tether: Pt::new(10.0, 0.0, 0.0), delta: Pt::new(3.0, 4.0, 5.0),
        blocked: Pt::default(), ignore_tether: false, actor_pos: Pt::default(),
        height: -3.4028234663852886e38, ground: 0.0, controller_scale: None,
        move_mode: 0, move_flags: 0, heading: 0.0 };
    let yaw = |_a: f32| [2.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let (out, _t) = v007e2bb0(&inp, &|p| p, &|_| 0.0, &|_| [0.0; 9], &yaw);
    let expect = ((3.0f64 * 2.0f64) + (4.0f32 * 0.0) as f64 + (5.0f32 * 0.0) as f64) as f32;
    assert_eq!(out.x, expect);
    assert_eq!(out.y, 4.0);
}

#[test]
fn vv86_4e10_fmin_and_push_double_formula() {
    let mut log = Vec::new();
    let inp = E4e10In { request_limit: None, origin: Pt::default(), actor_pos: Pt::new(200.0, 0.0, 0.0),
        incomplete: true, reach: 100.0, solution_count: 1, last_point: Pt::new(10.0, 0.0, 0.0),
        door_flag: false, result_flags: (false, false), actor_pos_after: Pt::new(200.0, 0.0, 0.0) };
    // f_min = (100f64 * 0.6f32 as f64) as f32 = 60; f_cell = 10 < 60 -> false.
    assert!(!v007e4e10(&inp, &mut log));
    let mut log = Vec::new();
    let inp2 = E4e10In { actor_pos: Pt::new(100.0, 0.0, 0.0), actor_pos_after: Pt::new(100.0, 0.0, 0.0), ..inp };
    // f_dist = 100 < 128 -> push log with (128f64 - 100f64) as f32 = 28.
    let _ = v007e4e10(&inp2, &mut log);
    assert!(log.iter().any(|x| x == "push:28"), "{:?}", log);
}

#[test]
fn vv86_5680_zero_vec_fields() {
    let mut st = A5680::default();
    let input = A5680In { a1: 0.0, a2: 0.0, wp_count: 3, wp_flag40: true, last_kind: 0, last_f4: false,
        override_m74: 0.0, override_m68: 0.0, c_mac_flag: 0.0, c_mac_kind3: 0.0, c_m18: 0.0,
        c_len_mul: 1.0, proc_pos: Pt::new(1.0, 2.0, 3.0), proc_flag_f8: true, wp_length: 0.0,
        movement_pos: None, heading_ok: true, proc_heading: 0.0, dir_angle: 0.0, tail_result: 0,
        zero_vec: Pt::new(9.0, 8.0, 7.0) };
    let mut log = Vec::new();
    let _ = v007e5680(&mut st, &input, &mut log);
    assert_eq!(st.m1c, Pt::new(9.0, 8.0, 7.0));
    assert_eq!(st.ma0, Pt::new(9.0, 8.0, 7.0));
    assert_eq!(st.m40, Pt::new(1.0, 2.0, 3.0));
}

#[test]
fn vv86_6340_limit_double_sqrt_formula() {
    let mut st = E6340 { avoid_state: 0, state: 0, last: Pt::default(), tether: Pt::new(3.0, 4.0, 0.0),
        last_delta: Pt::default(), last_min_delta: 0.0, block_time: 0.0, movement_blocked: false };
    let mut log = Vec::new();
    let mut items: [(f32, f32, f32); 0] = [];
    // moved length = 5 -> limit0 = 5 (f64 sqrt formula), limit = 25; distance2 to
    // tether from actor at origin = 25; not blocked (limit !< dist2 with equal) and
    // dot check 0 < 0 false -> returns true.
    let r = v007e6340(&mut st, 0.1, Pt::default(), false, 0.0, 0.0, false, false, &mut items, &mut log);
    assert!(r);
}

#[test]
fn vv86_eb1b0_list_size_always_written() {
    let input = Eb1b0In { save_flag: false, version: 0x6a, value90: 1, value98: 2,
        refs: [None; 4], conditions: None, debug_on: false, debug_header: None };
    let mut out = Stream::default(); let mut log = Vec::new(); let mut rep = Vec::new();
    v007eb1b0(&input, &mut out, &mut log, &mut rep);
    // 4 (value90) + 1 (value98) + 4*4 (refs) + 2 (list size, always) = 23
    assert_eq!(out.data.len(), 23);
    assert_eq!(*out.sizes.last().unwrap(), 2);
}

#[test]
fn vv86_ef4a0_time_product_double() {
    let mut sel = F4a0Self { world: 3, cell: None, cell_flagged: false, form_kind: Some(0x99),
        is_special_form: false, is_actor_like: false, kind9: false, base_value: 30.0,
        stored_index: -1, has_text: true, text_value: Some(-4000000.25), index08: 9 };
    let other = F4a0Other { present: true, is_actor_like: false, world: 3, cell: None, cell_flagged: false };
    let mut apply = |_e: i32, _v: f32, _b: bool| true;
    let mut lookup = Vec::new();
    let ok = v007ef4a0(&mut sel, &other, 5.0, 0.0, 0, &|| false, &mut apply, &mut lookup);
    assert!(ok);
    // f64: -4000000.25 * -1000 = 4000000250 -> as u32 -> as i32 = -294967046;
    // stored = 0 - (-294967046) = 294967046. f32 product would give 294967040.
    assert_eq!(sel.stored_index, 294_967_046);
}

#[test]
fn vv86_f0610_stamp_is_float_clock() {
    let mut st = F0610::default();
    let consts = F0610Consts { arg_default: 3.0, timeout_mul: 1, reroll_hi: 2, reroll_lo: 1,
        base_range: 10.0, outer_add: 5.0 };
    let mut entries: [Entry; 0] = [];
    let mut log = Vec::new();
    let mut r = || 0;
    v007f0610(&mut st, &mut entries, 0, None, false, 0, 0.0, Pt::default(), None, 0,
              &|| 42.5, None, None, &consts, &mut r, &|_| 0.0, &mut log);
    assert_eq!(st.stamp, 42.5);
}

#[test]
fn vv86_f0c70_empty_records_recompute_and_300_query() {
    // Empty records: the recompute branch is still taken.
    let mut st = F0c70 { cached: Pt::new(1.0, 0.0, 0.0), sentinel: Pt::new(9.0, 9.0, 9.0),
        records: vec![], index: 0 };
    let mut log = Vec::new();
    let queries = Rc::new(RefCell::new(Vec::new()));
    let q2 = queries.clone();
    let out = v007f0c70(&mut st, &|| Pt::default(), &|p| Pt::new(p.x + 10.0, p.y, p.z),
        &move |r, _p| q2.borrow_mut().push(r), 77.0, &mut log);
    assert_eq!(out.x, 11.0);
    assert_eq!(*queries.borrow(), vec![77.0]);
    // Sentinel case: the 300.0f cell query fires.
    let mut st = F0c70 { cached: Pt::new(9.0, 9.0, 9.0), sentinel: Pt::new(9.0, 9.0, 9.0),
        records: vec![], index: 0 };
    let mut log = Vec::new();
    let queries = Rc::new(RefCell::new(Vec::new()));
    let q2 = queries.clone();
    let _ = v007f0c70(&mut st, &|| Pt::new(5.0, 0.0, 0.0), &|p| p,
        &move |r, _p| q2.borrow_mut().push(r), 77.0, &mut log);
    assert_eq!(*queries.borrow(), vec![300.0]);
}

#[test]
fn vv86_fbff0_fallback_distance_double_sqrt() {
    let opts = QueryOpts { mode: 0, stop_at_first: 0, coordinate_mode: 0, needs_uv: false,
        needs_normal: false, needs_color: false, needs_tangent: false, front_only: false };
    let mut hit = |_s: Pt, _d: Pt, _a: Pt, _b: Pt, _c: Pt, _f: bool| None;
    let (res, any) = v007fbff0(Pt::default(), Pt::new(1.0, 0.0, 0.0), Pt::new(3.0, 4.0, 0.0),
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 1.0, &[], 0, &[], None, None, None, &opts, &mut hit);
    assert!(any);
    assert_eq!(res[0].distance, ((9.0f64 + 16.0) as f64).sqrt() as f32);
    assert_eq!(res[0].distance, 5.0);
}
