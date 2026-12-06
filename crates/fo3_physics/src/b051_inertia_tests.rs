//! 慣性計算群のテスト。期待値はトレース由来の独立リテラル。
use super::*;
#[test]
fn pair_values() { let p = pair_output(3.0, 4.0); assert_eq!((p.m00, p.m04, p.vec), (12.0, 7.0, [0.0; 4])); }
#[test]
fn box_rejects_nonpositive() { let mut o = MassProperties { inertia: [9.0; 12], center: [9.0; 4], buffer_size: 9.0, viscosity_friction: 9.0 }; assert_eq!(box_mass_properties([1.0, 2.0, 3.0], 0.0, 8.0, &mut o), 1); assert_eq!(o.inertia[0], 9.0); }
#[test]
fn box_diagonals() { let mut o = MassProperties { inertia: [0.0; 12], center: [1.0; 4], buffer_size: 0.0, viscosity_friction: 0.0 }; assert_eq!(box_mass_properties([1.0, 2.0, 3.0], 6.0, 8.0, &mut o), 0); assert_eq!((o.inertia[0], o.inertia[5], o.inertia[10]), (26.0, 20.0, 10.0)); assert_eq!(o.buffer_size, 48.0); assert_eq!(o.viscosity_friction, 6.0); }
#[test]
fn add_and_subtract_offset() { let mut m = [0.0; 16]; add_offset_inertia([1.0, 2.0, 3.0], 2.0, &mut m); assert_eq!((m[0], m[5], m[10], m[1], m[6], m[8]), (26.0, 20.0, 10.0, -4.0, -12.0, -6.0)); let mut n = [0.0; 16]; subtract_offset_inertia([1.0, 2.0, 3.0], 2.0, &mut n); assert_eq!((n[0], n[1]), (-26.0, 4.0)); }
#[test]
fn clamp_and_set_diagonal() { let mut v = [1.0, 9.0, 4.0]; clamp_diagonals(3.0, &mut v); assert_eq!(v, [3.0, 3.0, 3.0]); let mut m = [0.0; 16]; m[0] = 2.0; m[5] = 7.0; m[10] = 3.0; set_diagonal_to_max(&mut m); assert_eq!((m[0], m[5], m[10], m[1]), (7.0, 7.0, 7.0, 0.0)); }
#[test]
fn cubic_guards() { assert_eq!(cubic_span(5.0, 0.0, 1.0, 1.0), Err(1)); assert_eq!(cubic_span(1.0, 2.0, 3.0, 1.0), Err(1)); let ok = cubic_span(3.0, 2.0, 1.0, 1.0).unwrap(); assert_eq!((ok.first.m00, ok.second.m00, ok.m04), (81.0, 16.0, 20.0)); }
