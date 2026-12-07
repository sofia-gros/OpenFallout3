//! B118 下書きのテスト。期待値は scratch の EXPECTATIONS.md (トレース由来) に固定。

use crate::b118_formulas_a::*;
use crate::b118_formulas_c::*;
use crate::b118_state_b::*;
use crate::b118_state_d::*;
use std::cell::RefCell;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn formulas_a_basic() {
    assert_eq!(va_00582700_scale(2.0, 3.0, 4.0), 24.0);
    let (f, s, t) = va_00585210_weights(0.5, 0.25, 50);
    assert!(close(f, 0.525) && close(s, 0.475) && t == f);
    let g = |_: i32| 10.0f32;
    assert_eq!(va_00581950_by_type(&g, 19, 1.0, 2.0, 3.0, 4.0), 22.0);
    assert_eq!(va_00581950_by_type(&g, 20, 1.0, 2.0, 3.0, 4.0), 52.0);
    assert_eq!(va_00581950_by_type(&g, 0, 1.0, 2.0, 3.0, 4.0), 0.0);
    assert_eq!(va_00582720_lerp_count(4, 0.25, 10.0, 2.0), 16.0);
    assert!(close(va_00583840_falloff(8.0, 4.0, 1.0), 6.928203));
    assert_eq!(va_00583840_falloff(8.0, 4.0, 8.0), 0.0);
    assert_eq!(va_00585060_inverted_lerp(2.0, 4.0, 1.0, 3.0), 2.0);
    assert_eq!(va_00585060_inverted_lerp(5.0, 4.0, 1.0, 3.0), 0.0);
    assert_eq!(va_005899a0_positive(-3.0), 0.0);
    assert_eq!(va_005899d0_positive(2.5), 2.5);
    assert_eq!(va_0058a940_split(3.0, 1.0, 0.5), (0.0, 2.5));
    assert_eq!(va_0058a940_split(-3.0, 0.0, 0.5), (-0.75, 0.0));
}

#[test]
fn formulas_a_getters() {
    assert_eq!(va_005815f0_source5(&|_| 7.0, 2.0, 3.0), 17.0);
    assert_eq!(va_005819e0_max_branch(10.0, 0.5, 3.0), 7.0);
    assert_eq!(va_00581a30_mul(2.5, 3.0), 7.5);
    assert_eq!(va_00581a80_add(2.5, 1.5), 4.0);
    assert_eq!(va_00581a60_add_scaled(1.0, 2.0, 0.25), 1.5);
    assert_eq!(va_005827d0_mul(2.0, 4.0), 8.0);
    assert_eq!(va_00585130_int_affine(4, 3, 5), 17);
    assert_eq!(va_00585290_times60(1.5), 90.0);
    assert_eq!(va_00584590_uint_to_float(7), 7.0);
    assert_eq!(va_005852b0_half(3.0), 1.5);
    assert_eq!(va_00585020_weighted(0.0, 2.0, 3.0, 10.0, 100.0), 0.0);
    assert_eq!(va_00585020_weighted(1.0, 2.0, 3.0, 10.0, 100.0), 321.0);
    assert_eq!(va_005815d0_actor10(&|_| 5.0, 2.0, 1.0), 11.0);
    assert_eq!(va_005816a0_obj11(&|_| 5.0, 3.0, 2.0), 17.0);
    assert_eq!(va_00585a00_percent(&|_| 50.0, 4.0, 1.0), 3.0);
    assert_eq!(va_005838d0_complement_lerp(&|_| 25.0, 2.0, 6.0), 5.0);
    assert_eq!(va_005812e0_reverse_affine(10, 0.5, 1.0, 20.0, 0.5), 7.0);
    assert_eq!(va_00584fe0_fixed_scale(10, 0.5, 2.0), 7.0);
    assert_eq!(va_00585000_int_scale(3, 2.5), 7.5);
}

#[test]
fn formulas_a_branches() {
    let input = Va00581ea0Input {
        scale: 2.0,
        offset: 1.0,
        bias: 3,
        yes: 4.0,
        no: 2.0,
        divisor: 100.0,
        head_factor: 0.5,
        tail_factor: 0.25,
    };
    assert_eq!(va_00581ea0_compute(&input, 50, true, true), 20.0);
    assert_eq!(va_00581ea0_compute(&input, 50, false, true), 10.0);
    assert_eq!(va_00581ea0_compute(&input, 50, false, false), 1.25);
    assert_eq!(va_00580ec0_ratio_int(10.0, 4.0), 2);
    assert_eq!(va_00580ec0_ratio_int(4.0, 4.0), 1);
    assert!(va_005859c0_threshold(50, 30.0, 2.0, 100));
    assert!(!va_005859c0_threshold(70, 30.0, 2.0, 100));
    assert_eq!(va_00583800_ratio_square(4.0, 2.0), 0.75);
    assert_eq!(va_00583800_ratio_square(2.0, 4.0), 0.0);
    assert_eq!(va_00585810_combine(50.0, 50.0), 0.25);
    assert_eq!(va_00585810_combine(100.0, 50.0), 0.0);
    assert_eq!(va_00585810_combine(0.0, 100.0), 0.0);
    assert_eq!(va_00581aa0_compare(&[0.0, 1.0, 5.0], &[0.0, 2.0, 5.0]), -1);
    assert_eq!(va_00581aa0_compare(&[0.0, 0.0, 9.0], &[0.0, 5.0, 3.0]), 1);
    assert_eq!(va_00582980_scaled_amount(&|_| 2.0, 3, 2.0, 1.0, 0.5, 1.0), 77.0);
    assert_eq!(va_00582b30_clamp_fraction(&|_| 150.0, 25, true), 100.0);
    assert_eq!(va_00582b30_clamp_fraction(&|_| 150.0, 25, false), 1.0);
    assert_eq!(va_00582b30_clamp_fraction(&|_| -5.0, 25, false), 0.0);
    assert_eq!(va_00582b30_clamp_fraction(&|_| 150.0, 10, true), 1.0);
    assert_eq!(va_00585750_percent_lerp(2.0, 50, 100.0, 4.0, 8.0), 20.0);
    assert_eq!(va_005852d0_clamp_ratio(10.0, 4.0, 1.0, 0.0, 1.0), 7.5);
    assert_eq!(va_005852d0_clamp_ratio(10.0, 4.0, 4.0, 0.0, 1.0), 0.0);
}

#[test]
fn formulas_a_clamp_and_random() {
    let c = Va00581240Consts {
        second_mul: 1.0,
        second_add: 1.0,
        first_mul: 1.0,
        first_add: 1.0,
        third_mul: 1.0,
        third_add: 1.0,
        clamp_lo: 0.0,
        clamp_hi: 100.0,
    };
    assert_eq!(va_00581240_clamped_total(1, 1, 1.0, &c), 6);
    assert_eq!(va_005829d0_random_range(5.0, 5.0, &|_| 99), 5.0);
    assert_eq!(va_005829d0_random_range(2.0, 9.0, &|_| 0), 2.0);
    assert_eq!(va_00580be0_random_wrap(2.0, 30.0, &|_| 0), 2.0);
    // 中間積を f32 で丸める形の判別ケース (全段 f64 では末尾がずれる)。
    assert_eq!(
        va_005829d0_random_range(1.5, 999999.0, &|_| 305419896),
        71112.4375
    );
    assert_eq!(
        va_00580be0_random_wrap(1.262136459350586, 5.660097599029541, &|_| 3268308804),
        4.608819961547852
    );
    assert_eq!(va_00585bc0_min_max(10.0, 0.5, 100.0, 9.0, 0.2), (1.0, 5.0));
    assert_eq!(va_00585bc0_min_max(-4.0, 1.0, 100.0, 9.0, 0.2), (0.0, 0.0));
    let (left, right) = va_00585d40_angle_pair(90.0, 45.0);
    assert!(close(right, 0.7853982) && close(left, -0.7853982));
    assert_eq!(va_00581e60_directional(2.0, true, 3.0, 5.0), 6.0);
    assert_eq!(va_00581e60_directional(2.0, false, 3.0, 5.0), 10.0);
    let (first, second) = va_00584330_pair(None, None, false, 7.0, 2.0, 1.0, 0.5);
    assert_eq!(first, 7.0);
    assert_eq!(second, Some(3.5));
    let (_, second_skip) = va_00584330_pair(None, None, true, 7.0, 2.0, 1.0, 0.5);
    assert_eq!(second_skip, None);
    // 00584330 の value は double チェーンで計算される: base=3.4672098,
    // factor=2.5 (arm 2.5 * 1.0 + 0.0), extra=1e-8 では全段 f32 だと
    // 0x410ab03a になるが、正典の double 演算では 0x410ab03b になる。
    let (first_d, _) = va_00584330_pair(
        Some(&|sel| if sel == 0x38 { 1.0e-8 } else { 0.0 }),
        Some(&|| 2.5),
        true,
        3.4672098,
        1.0,
        0.0,
        0.5,
    );
    assert_eq!(first_d.to_bits(), 0x410ab03b);
    assert_eq!(
        va_00584710_forward_adjusted(&|_, _, _, _, _, _| 10.0, 0, 0.0, 0, 0, 0, 0, 0.5, 2.0),
        21.0
    );
    assert_eq!(
        va_00584790_forward_adjusted(&|_, _, _, _, _| 10.0, 0.0, 0, 0, 0, 2.0),
        20.0
    );
}

#[test]
fn state_b_fill_and_setters() {
    let mut v = vec![1.0f32, 2.0, 3.0];
    va_0058a990_fill(&mut v, true);
    assert_eq!(v, vec![0.0, 0.0, 0.0]);
    va_0058a990_fill(&mut v, false);
    assert_eq!(v, vec![f32::MAX; 3]);
    va_00589e80_zero(&mut v);
    assert_eq!(v, vec![0.0; 3]);
    let mut s = VaSetterF32 { value: 1.0 };
    assert!(!s.va_00589a40_set(1.0));
    assert!(s.va_00589a40_set(2.0) && s.value == 2.0);
    let mut si = VaSetterI32 { field04: 5 };
    assert!(!si.va_00589a20_set(5));
    assert!(si.va_00589a20_set(6) && si.field04 == 6);
    assert_eq!(va_0058ab90_count::<u8>(None), 0);
    assert_eq!(va_0058ab10_count(Some(&[1u8, 2, 3][..])), 3);
    let mut w = vec![1.0f32, 2.0];
    va_0058cd90_scale_all(&mut w, 3.0);
    assert_eq!(w, vec![3.0, 6.0]);
    assert_eq!(va_0058dd90_scaled_copy(&[1.0, 2.0], 0.5), vec![0.5, 1.0]);
    assert_eq!(va_00593770_min_count(3, &[5, 2, 9]), 2);
    let mut d = vec![1.0f32, 2.0];
    assert!(va_00585b00_set(&mut d, 1, 5.0));
    assert!(!va_00585b00_set(&mut d, 1, 5.0));
    let mut arr = vec![0.0f32; 20];
    va_00587f70_store(&mut arr, 15, 7.0);
    assert_eq!(arr[15], 7.0);
    va_00587f70_store(&mut arr, 16, 9.0);
    assert!(arr.iter().all(|x| *x != 9.0));
    va_00587fd0_store(&mut arr, 0, 4.0);
    assert_eq!(arr[0], 4.0);
    assert!(va_0058a080_in_unit_range(&[0.5], 0));
    assert!(!va_0058a080_in_unit_range(&[1.5], 0));
    assert!(!va_0058a080_in_unit_range(&[0.5], 3));
}

#[test]
fn state_b_logic() {
    let pick = VaPickI32 { field10: 10, field14: 14 };
    assert_eq!(pick.va_00593290_pick(1), 14);
    assert_eq!(pick.va_00593290_pick(0), 10);
    let span = VaSpanI32 { field04: 64, field08: 192 };
    assert_eq!(span.va_00593420_units(), 2);
    assert_eq!(VaSpanI32 { field04: 0, field08: 192 }.va_00593420_units(), 0);
    assert_eq!(va_0059b350_modulo(17, 5), 2);
    let calls = RefCell::new(Vec::new());
    let mut test = |i: u32, _v: i32| {
        calls.borrow_mut().push(i);
        i == 1
    };
    assert!(va_0059b360_any(5, 0, &mut test));
    assert_eq!(*calls.borrow(), vec![0, 1]);
    let inits = RefCell::new(0);
    let sends = RefCell::new(Vec::new());
    let weights = [0.5f32, 0.0, 1.5, 1.0];
    let ready = va_005992d0_dispatch(
        false,
        &mut |i| weights.get(i as usize).copied().unwrap_or(0.0),
        &mut || *inits.borrow_mut() += 1,
        &mut |i, w| sends.borrow_mut().push((i, w)),
    );
    assert!(ready);
    assert_eq!(*inits.borrow(), 1);
    assert_eq!(*sends.borrow(), vec![(0, 0.5), (3, 1.0)]);
    let resets = RefCell::new(0);
    let mut toggle = VaToggle { enabled: false };
    toggle.va_005874c0_set(true, &mut |_, _, _, _, _| *resets.borrow_mut() += 1);
    assert!(toggle.enabled && *resets.borrow() == 1);
    toggle.va_005874c0_set(true, &mut |_, _, _, _, _| *resets.borrow_mut() += 1);
    assert_eq!(*resets.borrow(), 1);
    let mut flags = 0u32;
    assert!(va_0059fb90_set_culled(Some(&mut flags), false) && flags == 1);
    assert!(va_0059fb90_set_culled(Some(&mut flags), true) && flags == 0);
    assert!(!va_0059fb90_set_culled(None, true));
    let mut rec = VaRecord { flags: 0, extra_value: Some(0) };
    assert!(va_0059fc20_apply(Some(&mut rec), 0xff));
    assert_eq!(rec.flags, 1);
    assert_eq!(rec.extra_value, Some(0));
    assert!(va_0059fc20_apply(Some(&mut rec), 7));
    assert_eq!(rec.flags, 0);
    assert_eq!(rec.extra_value, Some(7));
    assert!(!va_0059fc20_apply(None, 7));
}

#[test]
fn state_b_timer_settings_globals() {
    let mut timer = VaTimer { next: 0.0 };
    let mut counter = 2u8;
    assert!(timer.va_0059fcf0_tick(0.0, &mut counter, 10.0, 4));
    assert!(timer.va_0059fcf0_tick(5.0, &mut counter, 10.0, 4));
    assert_eq!(timer.next, 20.0);
    assert_eq!(counter, 3);
    assert!(timer.va_0059fcf0_tick(25.0, &mut counter, 10.0, 4));
    assert_eq!(timer.next, 35.0);
    let mut timer2 = VaTimer { next: 20.0 };
    assert!(!timer2.va_0059fcf0_tick(10.0, &mut counter, 10.0, 4));
    let settings: Vec<Option<f32>> = (0..10).map(|i| if i == 3 { Some(2.0) } else { None }).collect();
    // 共有予備グローバル: 設定欠落時のみ 0.0 が書き込まれる (初期値 7.0 で判別)。
    let mut fb = 7.0f32;
    assert_eq!(va_00581730_lookup(&[42], &[Some(3.5)], 0, &mut fb), (42, 3.5));
    assert_eq!(fb, 7.0);
    assert_eq!(va_00581730_lookup(&[42], &[None], 0, &mut fb), (42, 0.0));
    assert_eq!(fb, 0.0);
    fb = 7.0;
    assert_eq!(va_005836d0_setting(&settings, 10, &mut fb), 0.0);
    assert_eq!(fb, 7.0);
    assert_eq!(va_005836d0_setting(&settings, 3, &mut fb), 2.0);
    assert_eq!(fb, 7.0);
    assert_eq!(va_005836d0_setting(&settings, 0, &mut fb), 0.0);
    assert_eq!(fb, 0.0);
    fb = 7.0;
    assert_eq!(va_00583770_setting(&settings, 10, &mut fb), 0.5);
    assert_eq!(va_005837c0_setting(&settings, 10, &mut fb), 1.0);
    assert_eq!(va_00583720_setting(&settings, 3, &mut fb), 2.0);
    assert_eq!(fb, 7.0);
    assert_eq!(va_00583770_setting(&settings, 0, &mut fb), 0.0);
    assert_eq!(fb, 0.0);
    let mult_settings: Vec<Option<f32>> =
        (0..10).map(|i| if i == 5 { Some(2.0) } else { None }).collect();
    fb = 7.0;
    assert_eq!(va_00584110_multiplier(0.5, &mult_settings, 10.0, &mut fb), 2.0);
    assert_eq!(fb, 7.0);
    assert_eq!(va_00584110_multiplier(0.0, &mult_settings, 10.0, &mut fb), 0.0);
    assert_eq!(fb, 0.0);
    assert_eq!(
        va_00584110_value(1, 3.0, 2, 0.5, &mult_settings, 10.0, &mut fb, &|| 99.0),
        12.0
    );
    assert_eq!(
        va_00584110_value(5, 3.0, 1, 0.5, &mult_settings, 10.0, &mut fb, &|| 7.0),
        14.0
    );
    // タイマのカウンタ更新は int 除数で剰余を取る (除数 300: u8 化すると化ける)。
    let mut timer3 = VaTimer { next: 0.0 };
    let mut counter3 = 200u8;
    assert!(timer3.va_0059fcf0_tick(5.0, &mut counter3, 10.0, 300));
    assert_eq!(counter3, 201);
    assert_eq!(va_0058c730_sum_squares(&[1.0, 2.0, 3.0, 4.0], 2, 2), 30.0);
    let m = va_0058dc00_new(2, 3);
    assert_eq!(m.values.len(), 6);
    assert!(m.values.iter().all(|v| *v == 0.0));
    let mut global: Option<VaGlobalValue> = None;
    let inits = RefCell::new(0);
    {
        let v = va_0058f300_access(&mut global, || {
            *inits.borrow_mut() += 1;
            VaGlobalValue { value: 9 }
        });
        assert_eq!(*v, 9);
    }
    let _ = va_0058f300_access(&mut global, || VaGlobalValue { value: 0 });
    assert_eq!(*inits.borrow(), 1);
    assert_eq!(va_0058a820_global_value(None), 0);
    assert_eq!(va_0058a820_global_value(Some(&VaGlobalValue { value: 42 })), 42);
    let fallback = [1.0, 2.0, 3.0];
    let entry = [4.0, 5.0, 6.0];
    assert_eq!(va_00599260_pick(Some(&entry), &fallback), &entry);
    assert_eq!(va_00599260_pick(None, &fallback), &fallback);
    let seen = RefCell::new((0, 0, 0));
    va_00581b50_forward(3, 4, &mut |a, b, c| *seen.borrow_mut() = (a, b, c));
    assert_eq!(*seen.borrow(), (3, 4, 0));
    assert_eq!(va_00599880_rotation(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])[0][0], 1.0);
    assert_eq!(va_0059c3d0_query(None), 0);
    assert_eq!(va_0059c3d0_query(Some(&|| 7u16)), 7);
    assert_eq!(va_0059c3f0_query(Some(&|| 0x1_0005i32)), 5);
    let mut out: Option<i32> = None;
    assert!(!va_00596870_chain(false, &mut out, &mut |_| true, &mut |_| true));
    assert!(!va_00596870_chain(true, &mut out, &mut |o| { *o = Some(1); true }, &mut |_| false));
    assert_eq!(out, None);
    assert!(va_00596870_chain(true, &mut out, &mut |o| { *o = Some(2); true }, &mut |_| true));
    assert_eq!(out, Some(2));
    let mut owner = VaPositionOwner { position: [0.0; 3], enabled: false };
    owner.va_00588090_reset([1.0, 2.0, 3.0], true);
    assert_eq!(owner.position, [1.0, 2.0, 3.0]);
    assert!(owner.enabled);
    let mut tracker = VaPositionTracker {
        current: [1.0, 2.0, 3.0],
        field174: 0,
        field178: 9.0,
        field189: 0,
    };
    tracker.va_00587580_update([5.0, 6.0, 7.0], [1.0, 2.0, 3.0], &|_| true);
    assert_eq!(tracker.field174, 1);
    assert_eq!(tracker.field178, 0.0);
    assert_eq!(tracker.current, [5.0, 6.0, 7.0]);
    assert_eq!(tracker.field189, 1);
}
