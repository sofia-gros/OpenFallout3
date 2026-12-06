//! 0x004e8c70 trace-only expectations (written before implementation).
use fo3_gamebryo_core::reatk_b1_e0000f::m01::*;
use std::cell::Cell;

fn base() -> WeightState {
    WeightState { has_container: false, changes_weight: None, container_weight: 0.0, is_actor: false, is_player: false, player_extra_weight: 0.0 }
}

#[test]
fn no_container_no_actor_is_zero() {
    let calls = Cell::new(0);
    let cap = || { calls.set(calls.get() + 1); 50.0f64 };
    assert_eq!(container_weight(&base(), &cap), 0.0);
    assert_eq!(calls.get(), 0);
}

#[test]
fn changes_weight_preferred_over_container() {
    let mut s = base(); s.has_container = true; s.changes_weight = Some(12.5); s.container_weight = 99.0;
    let cap = || 50.0f64;
    assert_eq!(container_weight(&s, &cap), 12.5);
}

#[test]
fn container_weight_used_without_changes() {
    let mut s = base(); s.has_container = true; s.container_weight = 33.25;
    let cap = || 50.0f64;
    assert_eq!(container_weight(&s, &cap), 33.25);
}

#[test]
fn nonplayer_actor_capped_and_cap_called_twice() {
    // trace: if (result > cap()) result = (float)cap();  -> two seam calls in branch
    let mut s = base(); s.has_container = true; s.container_weight = 80.0; s.is_actor = true;
    let calls = Cell::new(0);
    let cap = || { calls.set(calls.get() + 1); 50.0f64 };
    assert_eq!(container_weight(&s, &cap), 50.0);
    assert_eq!(calls.get(), 2);
}

#[test]
fn nonplayer_actor_under_cap_calls_cap_once() {
    let mut s = base(); s.has_container = true; s.container_weight = 10.0; s.is_actor = true;
    let calls = Cell::new(0);
    let cap = || { calls.set(calls.get() + 1); 50.0f64 };
    assert_eq!(container_weight(&s, &cap), 10.0);
    assert_eq!(calls.get(), 1);
}

#[test]
fn player_actor_adds_extra_weight_without_cap() {
    let mut s = base(); s.has_container = true; s.container_weight = 80.0; s.is_actor = true; s.is_player = true; s.player_extra_weight = 7.5;
    let calls = Cell::new(0);
    let cap = || { calls.set(calls.get() + 1); 50.0f64 };
    assert_eq!(container_weight(&s, &cap), 87.5);
    assert_eq!(calls.get(), 0);
}

#[test]
fn non_actor_never_capped() {
    let mut s = base(); s.has_container = true; s.container_weight = 500.0;
    let cap = || 50.0f64;
    assert_eq!(container_weight(&s, &cap), 500.0);
}
