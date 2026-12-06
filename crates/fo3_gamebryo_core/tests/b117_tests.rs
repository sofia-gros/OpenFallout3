// Expectations derived from the canon traces BEFORE implementation.
use fo3_gamebryo_core::b117::model::{Bag, Vec3};
use fo3_gamebryo_core::b117::m1_small::*;
use fo3_gamebryo_core::b117::m2_small::*;

#[test]
fn t_7e11c0_eq_two() {
    let mut b = Bag::new(); b.set_i32(0xd0, 2);
    assert!(is_value_two_7e11c0(&b));
    b.set_i32(0xd0, 3);
    assert!(!is_value_two_7e11c0(&b));
}

#[test]
fn t_7e1260_copy_vec() {
    let mut b = Bag::new();
    b.set_f32(0x34, 1.5); b.set_f32(0x38, -2.0); b.set_f32(0x3c, 3.25);
    let mut out = Vec3::default();
    let r = copy_position_7e1260(&b, &mut out);
    assert_eq!(r, 1);
    assert_eq!(out, Vec3 { x: 1.5, y: -2.0, z: 3.25 });
}

#[test]
fn t_7e23d0_gated_float() {
    let mut b = Bag::new(); b.set_f32(0xb4, 9.5);
    assert_eq!(gated_float_7e23d0(&b), 0.0);
    b.set_i32(0x0c, 1);
    assert_eq!(gated_float_7e23d0(&b), 9.5);
}

#[test]
fn t_7e8f30_clear_mask() {
    let mut b = Bag::new(); b.set_u32(0x94, 0b1111);
    clear_bits_7e8f30(&mut b, 0b0101);
    assert_eq!(b.u32_at(0x94), 0b1010);
}

#[test]
fn t_7e90a0_duration_clamp() {
    let mut b = Bag::new(); b.set_f32(0x18, 2.0); b.set_f32(0x1c, 5.5);
    assert_eq!(duration_7e90a0(&b), 3.5);
    b.set_f32(0x1c, 1.0);
    assert_eq!(duration_7e90a0(&b), 0.0);
}

#[test]
fn t_7eaf20_eq_field() {
    let mut b = Bag::new(); b.set_i32(0xb0, 7);
    assert!(equals_field_7eaf20(&b, 7));
    assert!(!equals_field_7eaf20(&b, 8));
}

#[test]
fn t_7ee180_clear_if_eq() {
    let mut b = Bag::new(); b.set_i32(0x08, 4);
    clear_if_equal_7ee180(&mut b, 4);
    assert_eq!(b.i32_at(0x08), 0);
    b.set_i32(0x08, 4);
    clear_if_equal_7ee180(&mut b, 5);
    assert_eq!(b.i32_at(0x08), 4);
}

#[test]
fn t_7ef170_fraction_diff() {
    // scale seam = 100: first=1.25 -> whole 1, frac 25; second=3.10f32 is
    // 3.0999999 in binary, so (3.10-1)*100 = 209.99.. truncates to 209,
    // which wraps to -47 as a signed char; whole 3.
    // result = |3-1| = 2; fractionSecond(-47) > fractionFirst(25)? no
    // -> result -= 25 - (-47) = 72 -> -70
    let r = fraction_diff_7ef170(1.25, 3.10, 100.0);
    assert_eq!(r, -70.0);
    // first=2.5 (whole2 frac50), second=2.75 (frac (2.75-2)*100=75, whole2): result 0; 75>50 -> += 25
    assert_eq!(fraction_diff_7ef170(2.5, 2.75, 100.0), 25.0);
}

#[test]
fn t_7f3270_accumulate() {
    let mut b = Bag::new(); b.set_i32(0x84, 10);
    add_to_field_7f3270(&mut b, 5);
    assert_eq!(b.i32_at(0x84), 15);
}

#[test]
fn t_7ef480_table_lookup() {
    let mut b = Bag::new(); b.set_i32(0x08, -1);
    assert_eq!(table_lookup_7ef480(&b, |_| panic!("must not be called")), -1);
    b.set_i32(0x08, 3);
    assert_eq!(table_lookup_7ef480(&b, |k| k * 10), 30);
}

#[test]
fn t_7f3280_record_size() {
    // (100 + 12) as u16 = 112; mode < 0x6c -> +8 = 120; mode >= 0x6c -> +16 = 128
    assert_eq!(record_size_7f3280(|| 100, 0x10), 120);
    assert_eq!(record_size_7f3280(|| 100, 0x6c), 128);
}

#[test]
fn t_7e9600_record_fetch() {
    // records: three words each at +8,+0xc,+0x10 within a 0x14-stride record model
    let recs: Vec<[u32; 3]> = vec![[1, 2, 3], [4, 5, 6]];
    let mut out = Bag::new();
    assert!(fetch_record_7e9600(Some(&recs), 1, &mut out));
    assert_eq!(out.u32_at(0), 4); assert_eq!(out.u32_at(4), 5); assert_eq!(out.u32_at(8), 6);
    assert!(!fetch_record_7e9600(Some(&recs), 2, &mut out));
    assert!(!fetch_record_7e9600(None, 0, &mut out));
}

#[test]
fn t_7e9f20_list_contains() {
    // nodes: (item, next index or -1)
    let nodes: Vec<(i32, i32)> = vec![(5, 1), (7, 2), (9, -1)];
    assert_eq!(list_contains_7e9f20(&nodes, 7), 1);
    assert_eq!(list_contains_7e9f20(&nodes, 4), 0);
    assert_eq!(list_contains_7e9f20(&[], 4), 0);
}

#[test]
fn t_7f9250_ctor_zeroes() {
    let mut b = Bag::new();
    for off in [4u32, 8, 0x0c, 0x2c, 0x44] { b.set_u32(off, 0xdead); }
    init_zeroes_7f9250(&mut b);
    // word fields are fully zeroed; the byte fields at 4 and 0x0c are
    // single bytes in the canon layout, so only their low byte is checked
    for off in [8u32, 0x2c, 0x44] { assert_eq!(b.u32_at(off), 0); }
    assert_eq!(b.u8_at(4), 0);
    assert_eq!(b.u8_at(0x0c), 0);
}

#[test]
fn t_7f96a0_free_values() {
    let mut vals: [u32; 8] = [10, 0, 30, 0, 0, 0, 0, 80];
    let mut freed: Vec<u32> = Vec::new();
    free_string_values_7f96a0(&mut vals, |p| freed.push(p));
    assert_eq!(freed, vec![10, 30, 80]);
    assert!(vals.iter().all(|&v| v == 0));
}

#[test]
fn t_7f9d50_wait_handle() {
    let mut b = Bag::new(); b.set_u32(0x08, 42); // handle
    let mut waited: Vec<u32> = Vec::new();
    wait_and_clear_7f9d50(&mut b, |h| waited.push(h));
    assert_eq!(waited, vec![42]);
    assert_eq!(b.u32_at(0x08), 0);
    assert!(!b.bool_at(0x20)); // pending cleared
    // no handle: nothing happens
    wait_and_clear_7f9d50(&mut b, |h| waited.push(h));
    assert_eq!(waited.len(), 1);
}

#[test]
fn t_7eeee0_sandbox_window() {
    use fo3_gamebryo_core::b117::m5_large::sandbox_in_window_7eeee0;
    // activity -1 always true
    assert!(sandbox_in_window_7eeee0(-1, 5, 8.0, 4.0, 9, 3.0));
    // window: start day 5 @8h, duration 20h -> end day 6 @4h
    assert!(sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 5, 9.0));
    assert!(!sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 5, 7.0)); // before start
    assert!(sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 6, 3.0));
    assert!(!sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 6, 4.0)); // at end hour
    assert!(!sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 7, 1.0)); // past end day
    assert!(!sandbox_in_window_7eeee0(1, 5, 8.0, 20.0, 4, 12.0)); // before start day
}

#[test]
fn t_7fadb0_hash() {
    use fo3_gamebryo_core::b117::m4_mid::string_hash_7fadb0;
    // "a": hash = 97; 97 % 16 = 1. Case-insensitive: "A" same.
    assert_eq!(string_hash_7fadb0(b"a", 16), 1);
    assert_eq!(string_hash_7fadb0(b"A", 16), 1);
    // "ab": hash = 97*33 + 98 = 3299; 3299 % 16 = 3
    assert_eq!(string_hash_7fadb0(b"ab", 16), 3);
    assert_eq!(string_hash_7fadb0(b"", 16), 0);
}

#[test]
fn t_7e1110_rotation() {
    use fo3_gamebryo_core::b117::m5_large::rotation_matrix_7e1110;
    let mut b = Bag::new();
    // scale/step = 1, angle 0 -> index 0; sin=0, cos=1 via tables keyed by index
    rotation_matrix_7e1110(&mut b, 0.0, 2.0, 2.0, &|_| 0.0, &|_| 1.0);
    assert_eq!(b.f32_at(0x00), 1.0);
    assert_eq!(b.f32_at(0x04), 0.0);
    assert_eq!(b.f32_at(0x0c), 0.0); // -0.0 == 0.0
    assert_eq!(b.f32_at(0x20), 1.0);
}

#[test]
fn t_7e0320_advance() {
    use fo3_gamebryo_core::b117::m5_large::advance_state_7e0320;
    let mut b = Bag::new();
    b.set_u32(0x6c, 3); // state != 6
    b.set_u32(0x24, 0); // no handler
    b.set_u32(0x34, 0xff12);
    let mut finished: Vec<i32> = Vec::new();
    advance_state_7e0320(&mut b, &mut |_| true, &mut |v| finished.push(v), Vec3::default());
    assert_eq!(finished, vec![1]);
    assert_eq!(b.u32_at(0x3c), 0xff00);
    assert!(b.bool_at(0x77));
    assert_eq!(b.u8_at(0x6a) & 2, 2);
}
