use std::cell::RefCell;
use std::rc::Rc;
use fo3_combat::wv_b30::m01::{
    construct_targeting_procedure, ProcedureObject, ProcedureSeams, LOCATION_OBJECT_SIZE,
    TARGET_OBJECT_SIZE,
};

#[test]
fn constructor_trace_matches_canon_order() {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut obj = ProcedureObject::default();

    let l1 = log.clone();
    let mut construct_base = move |o: &mut ProcedureObject| {
        l1.borrow_mut().push("base".to_string());
        // Base construction leaves a pre-existing flags word behind so
        // the test can prove the body only ORs bits 2 and 4 into it.
        o.set_word(0x1c, 0x10);
    };
    let l2 = log.clone();
    let mut set_mode = move |_: &mut ProcedureObject, mode: i32| {
        l2.borrow_mut().push(format!("set_mode:{mode:#x}"));
    };
    let l3 = log.clone();
    let mut allocate = move |size: usize| -> u32 {
        l3.borrow_mut().push(format!("alloc:{size:#x}"));
        if size == LOCATION_OBJECT_SIZE {
            0x1000
        } else {
            0x2000
        }
    };
    let l4 = log.clone();
    let mut release = move |h: u32| {
        l4.borrow_mut().push(format!("release:{h:#x}"));
    };
    let l5 = log.clone();
    let mut construct_location = move |h: u32| {
        l5.borrow_mut().push(format!("loc_ctor:{h:#x}"));
    };
    let l6 = log.clone();
    let mut init_location = move |h: u32, r: u32| {
        l6.borrow_mut().push(format!("loc_init:{h:#x},{r:#x}"));
    };
    let l7 = log.clone();
    let mut register_location = move |_: &mut ProcedureObject, h: u32| {
        l7.borrow_mut().push(format!("loc_register:{h:#x}"));
    };
    let l8 = log.clone();
    let mut destroy_location = move |h: u32| {
        l8.borrow_mut().push(format!("loc_dtor:{h:#x}"));
    };
    let l9 = log.clone();
    let mut construct_target = move |h: u32| {
        l9.borrow_mut().push(format!("tgt_ctor:{h:#x}"));
    };
    let l10 = log.clone();
    let mut register_target = move |o: &mut ProcedureObject, h: u32| {
        l10.borrow_mut().push(format!("tgt_register:{h:#x}"));
        // The canon registration callee stores the handle into the
        // target slot at offset 0x30.
        o.set_word(0x30, h);
    };
    let l11 = log.clone();
    let mut destroy_target = move |h: u32| {
        l11.borrow_mut().push(format!("tgt_dtor:{h:#x}"));
    };
    let l12 = log.clone();
    let mut target_set_value = move |h: u32, v: i32| {
        l12.borrow_mut().push(format!("tgt_value:{h:#x},{v}"));
    };
    let l13 = log.clone();
    let mut target_set_ref = move |h: u32, r: u32| {
        l13.borrow_mut().push(format!("tgt_ref:{h:#x},{r:#x}"));
    };
    let l14 = log.clone();
    let mut target_setup = move |h: u32, v: u32| {
        l14.borrow_mut().push(format!("tgt_setup:{h:#x},{v:#x}"));
    };

    let mut seams = ProcedureSeams {
        construct_base: &mut construct_base,
        set_mode: &mut set_mode,
        allocate: &mut allocate,
        release: &mut release,
        construct_location: &mut construct_location,
        init_location: &mut init_location,
        register_location: &mut register_location,
        destroy_location: &mut destroy_location,
        construct_target: &mut construct_target,
        register_target: &mut register_target,
        destroy_target: &mut destroy_target,
        target_set_value: &mut target_set_value,
        target_set_ref: &mut target_set_ref,
        target_setup: &mut target_setup,
    };

    construct_targeting_procedure(&mut obj, 0x77, 11, 22, 33, &mut seams);

    assert_eq!(
        *log.borrow(),
        vec![
            "base",
            "set_mode:0x17",
            "alloc:0xc",
            "loc_ctor:0x1000",
            "loc_init:0x1000,0x77",
            "loc_register:0x1000",
            "loc_dtor:0x1000",
            "release:0x1000",
            "alloc:0x10",
            "tgt_ctor:0x2000",
            "tgt_register:0x2000",
            "tgt_dtor:0x2000",
            "release:0x2000",
            "tgt_value:0x2000,0",
            "tgt_ref:0x2000,0x77",
            "tgt_setup:0x2000,0x80",
        ]
    );

    // Derived stores and base-word updates, at canon offsets.
    assert_eq!(obj.word_at(0x80), 0.0f32.to_bits());
    assert_eq!(obj.word_at(0x84), 0);
    assert_eq!(obj.word_at(0x88), 11);
    assert_eq!(obj.word_at(0x8c), 22);
    assert_eq!(obj.word_at(0x1c), 0x10 | 2 | 4);
    assert_eq!(obj.word_at(0x18), 0x14);
    assert_eq!(obj.word_at(0x30), 0x2000);
    assert_eq!(obj.word_at(0x90), (-1i32) as u32);
    assert_eq!(obj.word_at(0x94), 33);
    assert_eq!(obj.word_at(0x98), 0);
    // Object size constants are the canon sub-object sizes.
    assert_eq!(LOCATION_OBJECT_SIZE, 0x0c);
    assert_eq!(TARGET_OBJECT_SIZE, 0x10);
}
