use crate::wv_b27::m2::StrArray;
use crate::wv_b27::m4::*;
use std::cell::Cell;

#[test]
fn globals() {
    let mut present = true;
    let mut ev = vec![];
    global_string_delete(&mut present, &mut ev);
    assert!(!present);
    assert_eq!(ev, vec!["delete_global_string"]);
    let mut owner = 0;
    assert!(owner_set(&mut owner, 42));
    assert_eq!(owner, 42);
    let mut ev = vec![];
    buffer_destruct(&mut ev);
    assert_eq!(ev, vec!["free_buffer"]);
}

#[test]
fn velocity() {
    let mut state = VelocityState { scale: 1.0, ..Default::default() };
    let mut particles = vec![[0.0; 3]];
    let mut ev = vec![];
    // no target -> slot94
    velocity_update(&mut state, 1.0, None, &mut particles, &mut ev);
    assert_eq!(ev, vec!["slot94"]);
    // first sample seeds; dt measured from seed time in the same call: last_time set to time first, so dt = 0
    let mut ev = vec![];
    velocity_update(&mut state, 2.0, Some([3.0, 0.0, 0.0]), &mut particles, &mut ev);
    assert_eq!(state.last_position, [3.0, 0.0, 0.0]);
    assert_eq!(state.delta, 0.0);
    // second sample: dt = 1, next velocity = (6-3)/1 = 3, change 3 applied
    velocity_update(&mut state, 3.0, Some([6.0, 0.0, 0.0]), &mut particles, &mut ev);
    assert_eq!(particles[0], [3.0, 0.0, 0.0]);
    assert_eq!(state.velocity, [3.0, 0.0, 0.0]);
    // empty particle set returns immediately
    let mut empty: Vec<[f32; 3]> = vec![];
    velocity_update(&mut state, 4.0, None, &mut empty, &mut ev);
}

#[test]
fn describes() {
    let mut strings = StrArray { size: 0, max_size: 0, grow_by: 2, values: vec![] };
    let mut ev = vec![];
    bounds_describe(&mut strings, &|| 10, &|| 11, &|| 12, &mut ev);
    assert_eq!(strings.values, vec![10, 11, 12]);
    assert_eq!(ev[0], "base_describe");
    let mut ev = vec![];
    object_describe(&mut strings, &|| 20, &|| 21, &|| 22, &mut ev);
    assert_eq!(strings.values, vec![10, 11, 12, 20, 21, 22]);
    // counted describe returns the count
    let mut ev = vec![];
    let n = counted_describe(&mut strings, &|| 30, &|| 7, &|c| 100 + c as usize, &mut ev);
    assert_eq!(n, 7);
    assert_eq!(&strings.values[strings.values.len() - 2..], &[30, 107]);
}

#[test]
fn pool() {
    let links = Cell::new(2);
    let mut ev = vec![];
    pool_clear(&[Some(5), None], &|_| {
        let n = links.get();
        links.set(n - 1);
        n > 0
    }, 42, &mut ev);
    assert_eq!(ev, vec![("node_step", 5), ("node_step", 5), ("free_node", 5), ("free_array", 0), ("unregister", 42)]);
}
