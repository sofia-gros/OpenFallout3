use crate::reatk_b1_5a0000a::mod_b_005ad080::*;
use crate::reatk_b1_5a0000a::mod_b_005b01f0::*;

#[test]
fn ad080_type5_noop() {
    let mut item = LocationItem { kind: 5, id: 42 };
    let mut rep = Vec::new();
    resolve_location_item(&mut item, false, |_| panic!("no remap"), |_| None, |_, _| None, &mut rep);
    assert_eq!(item, LocationItem { kind: 5, id: 42 });
}

#[test]
fn ad080_type4_fail() {
    let mut item = LocationItem { kind: 4, id: 42 };
    let mut rep = Vec::new();
    resolve_location_item(&mut item, false, |v| v, |_| None, |_, _| None, &mut rep);
    assert_eq!(item.id, 0);
    assert_eq!(rep.len(), 1);
}

#[test]
fn ad080_type1_ok() {
    let mut item = LocationItem { kind: 1, id: 42 };
    let mut rep = Vec::new();
    resolve_location_item(&mut item, false, |v| v + 1, |_| None, |v, _| Some(v * 10), &mut rep);
    assert_eq!(item.id, 430);
    assert!(rep.is_empty());
}

#[test]
fn b01f0_sizes() {
    let mut rep = Vec::new();
    assert_eq!(compute_single_entry_size(true, false, None, &mut rep), 6);
    assert_eq!(compute_single_entry_size(false, false, None, &mut rep), 0);
    assert_eq!(compute_single_entry_size(true, true, Some((0xAA, 7)), &mut rep), 6);
    assert_eq!(rep.len(), 1);
}
