use fo3_script::reatk_6e_b1::m05::*;

// 006e28b0: step / hour / days_passed are computed with double literals
// (3600.0 and 24.0) and stored back as float.
#[test]
fn vv142_clock_advance_uses_double() {
    let mut st = ClockState { year: 0.0, month: 0.0, day: 0.0, hour: 0.0, days_passed: 0.0, time_scale: 1.0, counter: 0 };
    clock_advance(&mut st, 1800.0, |_m| 31);
    // step = 1800/3600 = 0.5 exactly; days_passed += 0.5/24 in double.
    assert_eq!(st.hour, 0.5);
    assert_eq!(st.days_passed, (0.5f64 / 24.0) as f32);
    let mut st2 = ClockState { year: 0.0, month: 0.0, day: 0.0, hour: 23.0, days_passed: 0.0, time_scale: 3.0, counter: 0 };
    clock_advance(&mut st2, 3600.0, |_m| 31);
    assert_eq!(st2.counter, 1);
    assert_eq!(st2.hour, (26.0f64 - 24.0) as f32);
}
