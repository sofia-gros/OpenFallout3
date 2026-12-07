use fo3_gamebryo_core::reatk_b1_7e0000::m12::*;
use std::cell::Cell;

#[test]
fn t_f1410_adds_eight_to_seam_result() {
    assert_eq!(v007f1410(&|| 0), 8);
    assert_eq!(v007f1410(&|| 100), 108);
    // Returns the seam's result plus 8, not a constant.
    assert_eq!(v007f1410(&|| 12345), 12353);
}

#[test]
fn t_f1410_wraps_as_unsigned_short() {
    assert_eq!(v007f1410(&|| u16::MAX), 7);
    assert_eq!(v007f1410(&|| 65530), 2);
}

#[test]
fn t_f1410_calls_seam_exactly_once() {
    let calls = Cell::new(0u32);
    let r = v007f1410(&|| {
        calls.set(calls.get() + 1);
        40
    });
    assert_eq!(r, 48);
    assert_eq!(calls.get(), 1);
}

#[test]
fn t_f9320_resets_only_vtable_to_first_base() {
    let mut obj = VtableObj { vtable: 0xDEAD_BEEF, payload: 42 };
    v007f9320(&mut obj);
    assert_eq!(obj.vtable, 0x00e2_0034);
    assert_eq!(obj.payload, 42);
}

#[test]
fn t_f9940_resets_only_vtable_to_second_base() {
    let mut obj = VtableObj { vtable: 0x00e2_0034, payload: -7 };
    v007f9940(&mut obj);
    assert_eq!(obj.vtable, 0x00e2_00a8);
    assert_eq!(obj.payload, -7);
}

#[test]
fn t_ec1570_resets_every_field() {
    let mut p = PlayerState { a: 1, b: 2, c: 3, d: 4, e: 5, f: 9.5, g: -1.25, h: 3.75, i: 6, j: true };
    v00ec1570(&mut p);
    assert_eq!(
        p,
        PlayerState { a: 0, b: 0, c: 0, d: 0, e: 0, f: 1.0, g: 0.0, h: 0.0, i: 0, j: false }
    );
}

#[test]
fn t_ec1570_scale_is_exactly_one_not_zero() {
    let mut p = PlayerState { a: 0, b: 0, c: 0, d: 0, e: 0, f: 0.0, g: 8.0, h: 8.0, i: 0, j: false };
    v00ec1570(&mut p);
    assert_eq!(p.f, 1.0f32);
    assert_eq!(p.g, 0.0f32);
    assert_eq!(p.h, 0.0f32);
}
