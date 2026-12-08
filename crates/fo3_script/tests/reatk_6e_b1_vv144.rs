use fo3_script::reatk_6e_b1::m05::*;

// 006e28b0 boundary cases for the float store of h: the binary stores h
// as float after the initial addition (fstp DWORD at 0x6e28d4) and after
// each subtraction in the day loop (fstp DWORD at 0x6e2944), so the
// comparisons against 24.0 see the float-rounded value, not the double
// sum. The deltas below are exact floats: with time_scale 1.0 the step
// (product divided by the double 3600.0, stored as float) is exactly
// 2^-21 resp. 2^-19.

fn state(hour: f32) -> ClockState {
    ClockState {
        year: 0.0,
        month: 0.0,
        day: 0.0,
        hour,
        days_passed: 0.0,
        time_scale: 1.0,
        counter: 0,
    }
}

// The true sum 24.0 + 2^-21 lies strictly between 24.0 and the next
// float above it (24.0 + 2^-19); stored as float it rounds to exactly
// 24.0, so the day branch is not taken. Holding h as a double would
// take the branch (counter 1, day 1).
#[test]
fn vv144_clock_advance_sum_between_24_and_next_float() {
    let mut st = state(24.0);
    clock_advance(&mut st, 0.00171661376953125, |_m| 31); // step = 2^-21
    assert_eq!(st.counter, 0);
    assert_eq!(st.day, 0.0);
    assert_eq!(st.hour, 24.0);
    assert_eq!(st.days_passed, (2f64.powi(-21) / 24.0) as f32);
}

// Starting at 48.0 + 2^-21: the initial store rounds h to 48.0, one
// subtraction lands exactly on 24.0 (stored as float) and the loop
// ends after one day. Holding h as a double would leave a remainder
// of 24.0 + 2^-21 after the first subtraction and loop a second time
// (day 2, hour 2^-21).
#[test]
fn vv144_clock_advance_loop_remainder_rounds_to_24() {
    let mut st = state(48.0);
    clock_advance(&mut st, 0.00171661376953125, |_m| 31); // step = 2^-21
    assert_eq!(st.counter, 1);
    assert_eq!(st.day, 1.0);
    assert_eq!(st.hour, 24.0);
}

// Sanity: a sum that is exactly the next float above 24.0 does take
// the branch, in both shapes.
#[test]
fn vv144_clock_advance_sum_at_next_float_takes_branch() {
    let mut st = state(24.0);
    clock_advance(&mut st, 0.006866455078125, |_m| 31); // step = 2^-19
    assert_eq!(st.counter, 1);
    assert_eq!(st.day, 1.0);
    assert_eq!(st.hour, 2f32.powi(-19));
}
