use fo3_script::reatk_6e_b1a::m01::*;
use fo3_script::reatk_6e_b1a::m09::*;
use fo3_script::reatk_6e_b1a::Log;
use std::cell::RefCell;
use std::rc::Rc;

// 006e02f0: lookup receives (data, index, found); create_ref receives
// (base, where); the per-cell call is a real seam call; pos.z is added in
// double (binary: fld DWORD then fadd QWORD 1000.0 at 0xdb8c48, file
// offset 0x9b7648, LE 0000000000408f40 = 1000.0 f64).
#[test]
fn vv142_test_cells_passes_lookup_args_and_calls_cells() {
    let mut st = TestCells { counter: 1, grid_interior: false, interior_present: false, cells: vec![true, false, true] };
    let mut log: Log = vec![];
    let cell_calls = Rc::new(RefCell::new(Vec::new()));
    let cc = cell_calls.clone();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sn = seen.clone();
    let mut last_pos = [0.0f32; 3];
    test_cells(
        5, &mut st, &mut log,
        &mut || 3,
        &mut || 7,
        &mut |i| cc.borrow_mut().push(i),
        &mut |data, index, found| { sn.borrow_mut().push((data, index, found)); 9 },
        &mut |base, wh| { assert_eq!((base, wh), (6, 9)); 11 },
        &mut |_| [1.0, 2.0, 3.0],
        &mut |_, p| last_pos = p,
        4, 5, 6,
    );
    assert_eq!(*cell_calls.borrow(), vec![0, 2]);
    assert_eq!(*seen.borrow(), vec![(5, 4, 7); 5]);
    assert_eq!(last_pos, [1.0, 2.0, 1003.0]);
}

// 006e5520: body (a0) and title (a1) reach both the custom dialog and
// MessageBox seams.
#[test]
fn vv142_error_box_passes_text_and_title() {
    let mut st = ErrorBox {
        suppressed: 0, custom_enabled: true, os_present: true, svc_present: true,
        svc_flags: 0, is_owner_thread: true, silent_flag: false, silent_value: 0,
        val_e0: 10, val_ec: 20, val_f8: 30, os_field: 40,
    };
    let mut log: Log = vec![];
    let got = Rc::new(RefCell::new(String::new()));
    let g = got.clone();
    let r = error_box("the body", "the title", 4, &mut st, &mut log,
        &mut |a0, v1, v2, v3, osf, tail| { *g.borrow_mut() = format!("{a0}|{v1}|{v2}|{v3}|{osf}|{tail}"); true },
        &mut |_, _, _| 99);
    assert_eq!(r, 6);
    assert_eq!(*got.borrow(), "the body|10|20|0|40|0");

    let mut log2: Log = vec![];
    let mb = Rc::new(RefCell::new(String::new()));
    let m = mb.clone();
    let r2 = error_box("b2", "t2", 0, &mut st, &mut log2,
        &mut |_, _, _, _, _, _| false,
        &mut |a0, a1, a2| { *m.borrow_mut() = format!("{a0}|{a1}|{a2}"); 7 });
    assert_eq!(r2, 7);
    assert_eq!(*mb.borrow(), "b2|t2|0");
}
