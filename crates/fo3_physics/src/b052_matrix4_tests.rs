//! 4x4 行列下書きのテスト。期待値は台帳トレースから独立に置いたリテラル。
use crate::b052_matrix4::*;

fn sample() -> Matrix4 {
    Matrix4 { data: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0] }
}

#[test]
fn scalar_pair_divides_by_ten() {
    assert_eq!(scalar_pair(27.0), (27.0, 2.0));
    assert_eq!(scalar_pair(9.0), (9.0, 0.0));
}

#[test]
fn transpose_round_trip_via_literals() {
    let m = sample();
    let mut out = [0.0; 16];
    transpose_to(&m, &mut out);
    assert_eq!(out, [1.0, 5.0, 9.0, 13.0, 2.0, 6.0, 10.0, 14.0, 3.0, 7.0, 11.0, 15.0, 4.0, 8.0, 12.0, 16.0]);
    let mut back = Matrix4::zero();
    transpose_from(&mut back, &out);
    assert_eq!(back.data, m.data);
}

#[test]
fn clear_fourth_column_and_add_subtract() {
    let mut m = sample();
    clear_fourth_column(&mut m);
    assert_eq!((m.data[3], m.data[7], m.data[11], m.data[15]), (0.0, 0.0, 0.0, 1.0));
    let other = Matrix4 { data: [1.0; 16] };
    add_assign(&mut m, &other);
    assert_eq!(m.data[0], 2.0);
    subtract_assign(&mut m, &other);
    assert_eq!(m.data[0], 1.0);
}

#[test]
fn scale_rows_uses_first_component_only() {
    let mut m = Matrix4 { data: [1.0; 16] };
    scale_rows_by_first(&mut m, &[3.0, 100.0, 100.0, 100.0]);
    assert_eq!(m.data, [3.0; 16]);
}

#[test]
fn fourth_column_near_checks_first_three() {
    let mut m = Matrix4::zero();
    m.data[15] = 1.0;
    assert!(fourth_column_near(&m, 0.0, 1.0));
    m.data[7] = 0.5;
    assert!(!fourth_column_near(&m, 0.0, 1.0));
}

#[test]
fn dot_and_multiply_with_identity_swapped() {
    assert_eq!(dot4(&[1.0, 2.0, 3.0, 4.0], &[1.0, 0.0, 0.0, 0.0]), 1.0);
    let identity_cols = Matrix4 { data: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] };
    let right = [2.0f32; 16];
    let mut out = [0.0; 16];
    multiply_with_swapped_columns(&identity_cols, &right, &mut out);
    assert_eq!(out, [2.0; 16]);
}
