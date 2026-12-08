use fo3_script::reatk_6e_wvf6e::m02::*;

// 006e2b00 boundary cases for the float store of the product: the
// binary multiplies by the double 24.0 (fmul at 0x6e2b1b), stores the
// product as float (fstp DWORD at 0x6e2b21), reloads it and only then
// passes it, as a double, to floor. Flooring the unrounded double
// product gives a different result when the product lies just below
// an integer that the float store rounds up to.

// value * 24.0 = 4.9999998807907104 in double; the float store rounds
// it to exactly 5.0, so the result is 5 (unrounded floor would be 4).
#[test]
fn vv144_query_unsigned_value_scaled_product_rounds_up_to_integer() {
    assert_eq!(query_unsigned_value_scaled(Some(f32::from_bits(0x3e555555))), 5);
}

// value * 24.0 = 24.999999046325684 in double; the float store rounds
// it to exactly 25.0, so the result is 25 (unrounded floor: 24).
#[test]
fn vv144_query_unsigned_value_scaled_product_rounds_up_to_25() {
    assert_eq!(query_unsigned_value_scaled(Some(f32::from_bits(0x3f855555))), 25);
}

// Away from the boundary the shape is unchanged.
#[test]
fn vv144_query_unsigned_value_scaled_ordinary_values() {
    assert_eq!(query_unsigned_value_scaled(Some(2.5)), 60);
    assert_eq!(query_unsigned_value_scaled(None), 24);
}
