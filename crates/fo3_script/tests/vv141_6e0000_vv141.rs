//! VV-141 regression tests for the two corrected rows:
//! the message row (exact text constant and 2.0) and the compound
//! availability row (embedded-check fallback in both slot-135
//! branches).

use std::cell::Cell;
use fo3_script::vv141_6e0000::part03::maybe_show_message;
use fo3_script::vv141_6e0000::part04::{compound_available, LinkedFlag};

#[test]
fn message_text_is_the_full_measured_path() {
    let shown: Cell<Option<(String, f32)>> = Cell::new(None);
    let mut show = |text: &str, value: f32| {
        shown.set(Some((text.to_string(), value)));
    };
    maybe_show_message(
        true,
        &mut || true,
        &mut || true,
        &mut || false,
        &mut || 5.0f64,
        1.0,
        &mut show,
    );
    let (text, value) = shown.take().expect("message must be shown");
    // Binary-measured constant: 65 bytes, single backslash separators.
    assert_eq!(
        text,
        "Interface\\Icons\\Message Icons\\glow_message_vaultboy_surprised.dds"
    );
    assert_eq!(text.len(), 65);
    assert!(!text.contains("\\\\"));
    assert_eq!(value, 2.0);
}

#[test]
fn message_gates() {
    // Player value below the threshold makes the condition true, so
    // nothing is shown even while active.
    let calls = Cell::new(0);
    {
        let mut show = |_: &str, _: f32| calls.set(calls.get() + 1);
        maybe_show_message(
            true,
            &mut || true,
            &mut || true,
            &mut || false,
            &mut || 0.5f64,
            1.0,
            &mut show,
        );
    }
    assert_eq!(calls.get(), 0);
    // Busy forces the condition false, so an active player is shown
    // the message.
    {
        let mut show = |_: &str, _: f32| calls.set(calls.get() + 1);
        maybe_show_message(
            true,
            &mut || true,
            &mut || true,
            &mut || true,
            &mut || 0.5f64,
            1.0,
            &mut show,
        );
    }
    assert_eq!(calls.get(), 1);
    // Inactive player: nothing shown.
    {
        let mut show = |_: &str, _: f32| calls.set(calls.get() + 1);
        maybe_show_message(
            true,
            &mut || true,
            &mut || false,
            &mut || false,
            &mut || 5.0f64,
            1.0,
            &mut show,
        );
    }
    assert_eq!(calls.get(), 1);
    // No component: nothing shown.
    {
        let mut show = |_: &str, _: f32| calls.set(calls.get() + 1);
        maybe_show_message(
            false,
            &mut || true,
            &mut || true,
            &mut || false,
            &mut || 5.0f64,
            1.0,
            &mut show,
        );
    }
    assert_eq!(calls.get(), 1);
}

struct CompoundRun {
    result: bool,
    embedded_calls: i32,
    slot104_calls: i32,
}

fn run_compound(
    first: bool,
    slot135_value: bool,
    linked: LinkedFlag,
    embedded: bool,
    slot104_value: bool,
) -> CompoundRun {
    let embedded_calls = Cell::new(0);
    let slot104_calls = Cell::new(0);
    // The linked flag seam can only hand out its value once per call
    // site; clone the scenario value by matching on a copy flag.
    let linked_kind = match &linked {
        LinkedFlag::Absent => 0,
        LinkedFlag::Missing => 1,
        LinkedFlag::Present(_) => 2,
    };
    let linked_bool = match &linked {
        LinkedFlag::Present(b) => *b,
        _ => false,
    };
    let result = compound_available(
        &mut || first,
        &mut || slot135_value,
        &mut || match linked_kind {
            0 => LinkedFlag::Absent,
            1 => LinkedFlag::Missing,
            _ => LinkedFlag::Present(linked_bool),
        },
        &mut || {
            embedded_calls.set(embedded_calls.get() + 1);
            embedded
        },
        &mut |arg: i32| {
            assert_eq!(arg, 0);
            slot104_calls.set(slot104_calls.get() + 1);
            slot104_value
        },
    );
    CompoundRun {
        result,
        embedded_calls: embedded_calls.get(),
        slot104_calls: slot104_calls.get(),
    }
}

#[test]
fn compound_first_check_short_circuits() {
    let run = run_compound(true, false, LinkedFlag::Absent, false, false);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 0);
}

#[test]
fn compound_slot135_true_branches() {
    let run = run_compound(false, true, LinkedFlag::Present(true), false, false);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 0);
    let run = run_compound(false, true, LinkedFlag::Present(false), true, true);
    assert!(!run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 0);
    let run = run_compound(false, true, LinkedFlag::Missing, true, true);
    assert!(!run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 0);
    // No link: the embedded check result is returned directly.
    let run = run_compound(false, true, LinkedFlag::Absent, true, false);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 1);
    assert_eq!(run.slot104_calls, 0);
    let run = run_compound(false, true, LinkedFlag::Absent, false, true);
    assert!(!run.result);
    assert_eq!(run.embedded_calls, 1);
    assert_eq!(run.slot104_calls, 0);
}

#[test]
fn compound_slot135_false_branches() {
    // Present true: returns true without the final check.
    let run = run_compound(false, false, LinkedFlag::Present(true), false, false);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 0);
    // Present false: falls through to the slot-104 check.
    let run = run_compound(false, false, LinkedFlag::Present(false), false, true);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 1);
    // Missing target: condition is false, embedded check not called,
    // slot-104 decides.
    let run = run_compound(false, false, LinkedFlag::Missing, true, false);
    assert!(!run.result);
    assert_eq!(run.embedded_calls, 0);
    assert_eq!(run.slot104_calls, 1);
    // No link: the condition is the embedded check result. This is
    // the corrected branch.
    let run = run_compound(false, false, LinkedFlag::Absent, true, false);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 1);
    assert_eq!(run.slot104_calls, 0);
    let run = run_compound(false, false, LinkedFlag::Absent, false, true);
    assert!(run.result);
    assert_eq!(run.embedded_calls, 1);
    assert_eq!(run.slot104_calls, 1);
    let run = run_compound(false, false, LinkedFlag::Absent, false, false);
    assert!(!run.result);
    assert_eq!(run.embedded_calls, 1);
    assert_eq!(run.slot104_calls, 1);
}
