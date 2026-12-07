use crate::wv_b27::m1::OwnedParts;
use crate::wv_b27::m8::*;

#[test]
fn sequence() {
    let mut state = SequenceState { flags: 0x88, speed: 1.0, duration: 2.0, ..Default::default() };
    let mut interval_seen = 0.0f32;
    // no keys -> only last_time updates
    sequence_advance(&mut state, 5.0, 0, true, true, 0.0, -1.0, -2.0, false, &|_| panic!("u"), &|_, _, _, _, _, _| panic!("a"));
    assert_eq!(state.last_time, 5.0);
    // normal advance: delta from last 5 -> time 5 gives delta 0... use time 6
    let advanced = std::cell::RefCell::new(vec![]);
    sequence_advance(&mut state, 6.0, 3, true, true, 0.25, -1.0, -2.0, true, &|ci| { *ci = 0.5; true }, &|a, b, c, d, e, f| advanced.borrow_mut().push((a, b, c, d, e, f)));
    assert_eq!(state.phase, 1.0);
    // interval = 1 - 0 = 1; advance(interval + cbtime = 1.25, end = phase 1, prev 0, 0, duration 2, ci 0.5)
    assert_eq!(advanced.borrow().as_slice(), [(1.25, 1.0, 0.0, 0.0, 2.0, 0.5)]);
    let _ = interval_seen;
}

#[test]
fn submit() {
    let mut pending = vec![1, 2, 3];
    let mut ev = vec![];
    queue_submit(&mut pending, 2, &mut ev);
    assert_eq!(pending, vec![1, 3]);
    assert_eq!(ev, vec![("lock", 0), ("list_append", 2), ("pending_remove", 2), ("unlock", 0)]);
    let mut ev = vec![];
    queue_submit(&mut pending, 9, &mut ev);
    assert_eq!(pending, vec![1, 3]);
}

#[test]
fn teardown_call() {
    let mut parts = OwnedParts { has_node: true, has_owned: true, has_user_data: true };
    let mut ev = vec![];
    explicit_teardown(&mut parts, &mut ev);
    assert_eq!(ev, vec!["release_node", "delete_owned", "delete_user_data"]);
}

#[test]
fn emission() {
    let mut ring = Ring { particles: vec![
        RingParticle { flags: 0, time: 1.0 },
        RingParticle { flags: 1, time: 2.0 },
        RingParticle { flags: 0, time: 3.0 },
    ], cursor: 0 };
    let mut ev = vec![];
    // window: emit 0..10, start 4, end 6, rate 1 -> duration 4, elapsed 6
    // total = 4, previous = 6, added wraps -> huge; use rate 0.5: total 2, prev 3, added wraps.
    // Simpler: start 8, end 9: duration 8, elapsed 9 -> total 8, prev 9 -> wraps. Use start 2, end 1? end < emit_end and start > emit_start and end >= emit_start for elapsed...
    // start=5, end=3 is invalid (end<start but body doesn't care): duration = 5, elapsed = 3, total = 5, prev = 3, added = 2.
    let times = emission_control(&mut ring, true, 0.0, 5.0, 3.0, 0.0, 10.0, 1.0, 10, 100, &mut ev);
    // limit = 10*2 = 20; remaining 3; count2 = min(20, 2*3=6) = 6; steps = 6/3 = 2
    assert_eq!(times.len(), 2);
    // ages: previous 3 -> 4: 5 - 4 = 1; -> 5: 5 - 5 = 0
    assert_eq!(times, vec![1.0, 0.0]);
    assert_eq!(ev.iter().filter(|e| e.0 == "emit").count(), 3);
    // outside the window -> nothing
    let mut ev = vec![];
    let times = emission_control(&mut ring, true, 0.0, 0.0, 3.0, 0.0, 10.0, 1.0, 10, 100, &mut ev);
    assert!(times.is_empty());
}
