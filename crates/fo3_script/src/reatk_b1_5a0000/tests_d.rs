//! Tests for module group D. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_d_005a3000::*;
use fo3_gamebryo_core::reatk_b1_5a0000::measured_b_005a2f20::ActorValueInfo;


#[test]
fn register_all_actor_values_once() {
    let mut done = false;
    let mut registry: Vec<Option<ActorValueInfo>> = (0..73).map(|_| None).collect();
    let mut named: Vec<(usize, usize)> = vec![];
    register_all_actor_values(&mut done, &mut registry, |idx, names| named.push((idx, names.len())));
    assert!(done);
    // spot checks against the canon table
    let aggr = registry[0].clone().unwrap();
    assert_eq!((aggr.section, aggr.flags, aggr.callback), (3, 0x101, 0x006f9480));
    let luck = registry[11].clone().unwrap();
    assert_eq!(luck.enum_count, 14);
    assert_eq!(luck.values[..4], [14, 32, 33, 34]);
    let unarmed = registry[45].clone().unwrap();
    assert_eq!(unarmed.enum_count, 1);
    assert_eq!(unarmed.values[0], 56);
    let health = registry[16].clone().unwrap();
    assert_eq!((health.section, health.flags, health.derived, health.callback), (1, 0x10c1, 0x00581b10, 0x006f90c0));
    assert_eq!(named, vec![(0, 4), (57, 3), (1, 5), (4, 9)]);
    // second call is a no-op
    let mut named2: Vec<(usize, usize)> = vec![];
    register_all_actor_values(&mut done, &mut registry, |idx, names| named2.push((idx, names.len())));
    assert!(named2.is_empty());
}
