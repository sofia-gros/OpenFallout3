use fo3_gamebryo_core::b117::model::{Bag, Vec3};
use fo3_gamebryo_core::b117::m1_small::*;
use fo3_gamebryo_core::b117::m2_small::*;
use fo3_gamebryo_core::b117::m3_mid::*;
use fo3_gamebryo_core::b117::m4_mid::*;
use fo3_gamebryo_core::b117::m5_large::*;
use fo3_gamebryo_core::b117::m6_more::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn vv86_007e0180_extra_and_enabled_offsets() {
    let seen = Rc::new(RefCell::new(Bag::new()));
    let s2 = seen.clone();
    let mut build = |_a: u32, _r: &mut Bag, _x: i32, _y: i32, _z: i32, _f: f32, _e: i32| {};
    let mut submit = move |r: &Bag| { *s2.borrow_mut() = r.clone(); true };
    let ok = submit_mover_request_extra_7e0180(1, 2, 3, 4, 7.5, 0.5, 6, &mut build, &mut submit);
    assert!(ok);
    let bag = seen.borrow();
    assert_eq!(bag.f32_at(0x8c), 7.5);
    assert!(bag.bool_at(0x99));
    assert!(!bag.w.contains_key(&0x58));
    assert!(!bag.w.contains_key(&0x5c));
}

#[test]
fn vv86_007e0fe0_full_init() {
    let mut obj = Bag::new();
    init_handler_base_7e0fe0(&mut obj, 1, 2, 0, 0, Vec3 { x: 9.0, y: 8.0, z: 7.0 });
    assert_eq!(obj.u32_at(0xc8), 5);
    assert_eq!(obj.f32_at(0x8c), 1.0);
    assert_eq!(obj.f32_at(0x94), -1.0);
    assert_eq!(obj.f32_at(0x114), 10.0);
    assert_eq!(obj.f32_at(0x118), 20.0);
    assert_eq!(obj.f32_at(0x1c), 9.0);
    assert_eq!(obj.f32_at(0x34 + 4), 8.0);
    assert_eq!(obj.f32_at(0x4c + 8), 7.0);
    let mut obj2 = Bag::new();
    init_handler_base_7e0fe0(&mut obj2, 1, 2, 3, 0, Vec3::default());
    assert_eq!(obj2.u32_at(0xc8), 0);
}

#[test]
fn vv86_007e19c0_fc4_cleared() {
    let mut obj = Bag::new();
    obj.set_f32(0xc4, 3.25);
    let mut dec = |_r: u32| 1;
    let mut rel = |_r: u32| {};
    let mut start = |_v: f32, _a: i32, _z: i32| true;
    assert!(reset_and_start_7e19c0(&mut obj, 1.0, 2, &mut dec, &mut rel, &mut start));
    assert!(obj.w.contains_key(&0xc4));
    assert_eq!(obj.f32_at(0xc4), 0.0);
}

#[test]
fn vv86_007e9640_integer_print_args() {
    let mut obj = Bag::new();
    obj.set_u32(0x04, 77);
    obj.set_u32(0x0c, 5); // related present
    obj.set_u32(0x14, 4_000_000_001);
    obj.set_u32(0x18, 3_000_000_002);
    let captured: Rc<RefCell<Vec<(u32, Vec<PrintArg>)>>> = Rc::new(RefCell::new(Vec::new()));
    let c2 = captured.clone();
    let mut pos = |_r: u32| Vec3 { x: 1.0, y: 2.0, z: 3.0 };
    let mut print = move |_w: u32, _a: i32, _b: i32, fmt: u32, args: &[PrintArg]| {
        c2.borrow_mut().push((fmt, args.to_vec()));
    };
    print_position_7e9640(&obj, 1, 2, 3, &mut pos, &mut print);
    let cap = captured.borrow();
    assert_eq!(cap.len(), 2);
    assert_eq!(cap[1].0, 1);
    assert_eq!(cap[1].1, vec![PrintArg::U32(4_000_000_001), PrintArg::U32(3_000_000_002)]);
}

#[test]
fn vv86_007ee280_register_call() {
    let mut obj = Bag::new();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let c2 = calls.clone();
    let mut reg = move |v: u32, b: bool| c2.borrow_mut().push((v, b));
    store_arg_7ee280(&mut obj, 4242, &mut reg);
    assert_eq!(obj.u32_at(0x08), 4242);
    assert_eq!(*calls.borrow(), vec![(4242, true)]);
}

#[test]
fn vv86_007ee1f0_resolved_ref_field() {
    let mut obj = Bag::new();
    let vals = Rc::new(RefCell::new(vec![10u32, 20, 30]));
    let v2 = vals.clone();
    let mut read4 = move || v2.borrow_mut().remove(0);
    let mut resolve = || 0xABCDu32;
    load_owner338_7ee1f0(&mut obj, &mut read4, &mut resolve);
    assert_eq!(obj.u32_at(0x04), 10);
    assert_eq!(obj.u32_at(0x10), 20);
    assert_eq!(obj.u32_at(0x0c), 30);
    assert_eq!(obj.u32_at(0x08), 0xABCD);
}

#[test]
fn vv86_007eed10_double_scale() {
    let mut obj = Bag::new();
    let mut kind = |_l: u32| 0;
    let mut found = |_l: u32| 55u32;
    let mut proc_of = |_a: u32| 0u32;
    let mut proc_tgt = |_p: u32| 0u32;
    let mut linked = |_a: u32| 0u32;
    let mut extra = |_t: u32| Some(16_777_216.0f32);
    select_target_7eed10(&mut obj, 1, 2, &mut kind, &mut found, &mut proc_of, &mut proc_tgt, &mut linked, &mut extra, 100_000_000, 0.9999999999f64);
    // f64 product = 16777215.998.. -> truncated 16777215; an f32 scale rounds to 1.0 giving 16777216.
    assert_eq!(obj.i32_at(0x1c), 100_000_000 - 16_777_215);
}

#[test]
fn vv86_007f2650_count_zero_only_with_data() {
    let mut obj = Bag::new();
    obj.set_u32(0x0c, 7); // count, data (0x08) absent
    let mut destroy = |_e: u32| {};
    let mut free = |_d: u32| {};
    destroy_array_7f2650(&mut obj, true, &mut destroy, &mut free);
    assert_eq!(obj.u32_at(0x0c), 7);
    let mut obj2 = Bag::new();
    obj2.set_u32(0x08, 100);
    obj2.set_u32(0x0c, 2);
    destroy_array_7f2650(&mut obj2, false, &mut destroy, &mut free);
    assert_eq!(obj2.u32_at(0x0c), 0);
}

#[test]
fn vv86_007f2770_order_preserving_remove() {
    let mut v = vec![(1u32, 9u32), (2, 9), (3, 4)];
    remove_by_id_7f2770(&mut v, 9);
    assert_eq!(v, vec![(3, 4)]);
    let mut w = vec![(9u32, 0u32), (9, 0)];
    remove_by_id_7f2770(&mut w, 9);
    assert!(w.is_empty());
}

#[test]
fn vv86_007f3370_first_fields_are_reads() {
    // All five fields (0x80/0x84/0x90 plus 0x94/0x98 at version >= 0x6c)
    // are reads: the read seam fills them in stream order and no write
    // seam call happens at all. The preset 111/222 must be overwritten
    // by the read values, never written out.
    let mut obj = Bag::new();
    obj.set_u32(0x94, 111);
    obj.set_u32(0x98, 222);
    let reads = Rc::new(RefCell::new(vec![1000u32, 2000, 3000, 4000, 5000, 6000, 7000]));
    let r2 = reads.clone();
    let mut read4 = move || r2.borrow_mut().remove(0);
    let written = Rc::new(RefCell::new(Vec::new()));
    let w2 = written.clone();
    let mut write4 = move |v: u32| w2.borrow_mut().push(v);
    let mut base = || {};
    save_package_v_7f3370(&mut obj, 0x6c, &mut base, &mut write4, &mut read4);
    assert_eq!(obj.u32_at(0x80), 1000);
    assert_eq!(obj.u32_at(0x84), 2000);
    assert_eq!(obj.u32_at(0x90), 3000);
    assert_eq!(obj.u32_at(0x94), 4000);
    assert_eq!(obj.u32_at(0x98), 5000);
    assert_eq!(obj.u32_at(0x88), 6000);
    assert_eq!(obj.u32_at(0x8c), 7000);
    assert!(written.borrow().is_empty());
    assert!(reads.borrow().is_empty());
}

#[test]
fn vv92_007f3370_below_version_skips_94_98_reads() {
    // Below 0x6c the 0x94/0x98 reads do not happen: those fields keep
    // their preset values, only five reads are consumed, and still
    // nothing is written out.
    let mut obj = Bag::new();
    obj.set_u32(0x94, 111);
    obj.set_u32(0x98, 222);
    let reads = Rc::new(RefCell::new(vec![1000u32, 2000, 3000, 4000, 5000]));
    let r2 = reads.clone();
    let mut read4 = move || r2.borrow_mut().remove(0);
    let written = Rc::new(RefCell::new(Vec::new()));
    let w2 = written.clone();
    let mut write4 = move |v: u32| w2.borrow_mut().push(v);
    let mut base = || {};
    save_package_v_7f3370(&mut obj, 0x6b, &mut base, &mut write4, &mut read4);
    assert_eq!(obj.u32_at(0x80), 1000);
    assert_eq!(obj.u32_at(0x84), 2000);
    assert_eq!(obj.u32_at(0x90), 3000);
    assert_eq!(obj.u32_at(0x94), 111);
    assert_eq!(obj.u32_at(0x98), 222);
    assert_eq!(obj.u32_at(0x88), 4000);
    assert_eq!(obj.u32_at(0x8c), 5000);
    assert!(written.borrow().is_empty());
    assert!(reads.borrow().is_empty());
}
