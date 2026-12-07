use crate::wv_b35::m2::*;

#[test]
fn nested_and_service() {
    assert_eq!(nested_forward(1, 10, &|b| b + 5, &|a, b| a * 1000 + b), 1015);
    let mut sink = Vec::new();
    service_forward(3, 9, &mut sink);
    assert_eq!(sink, vec![(3, 9)]);
}

#[test]
fn vec4_and_probe() {
    let mut fields = [0.0; 4];
    copy_vec4(&mut fields, &[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(fields, [1.0, 2.0, 3.0, 4.0]);
    let table = [5, -1, 7, 3, -2, 9, 1, 0];
    let at = |i: i32| table[i as usize];
    assert_eq!(hash_probe(0, 4, &at), 0);
    assert_eq!(hash_probe(16, 2, &at), 4);
}

#[test]
fn name_check_short_circuit() {
    let cmp = |a: &str, b: &str| if a == b { 0 } else { 1 };
    assert_eq!(is_unreserved_name("hkFoo", &cmp), 1);
    assert_eq!(is_unreserved_name("hkClassEnum", &cmp), 0);
}

#[test]
fn range_paths() {
    let mut bounds = Vec::new();
    let mut codes = Vec::new();
    range_apply(1, 2, &mut bounds, &|| 55, &mut codes);
    assert_eq!(bounds, vec![(1, 2)]);
    range_apply(-1, 2, &mut bounds, &|| 55, &mut codes);
    assert_eq!(codes, vec![55]);
}

#[test]
fn xml_scope_paths() {
    let mut events = Vec::new();
    assert_eq!(xml_read(&|| 0, &|| 7, &mut events), 7);
    assert_eq!(events.iter().filter(|e| **e == "scope_cleanup").count(), 1);
    let mut events2 = Vec::new();
    assert_eq!(xml_read(&|| 3, &|| 7, &mut events2), 3);
}

#[test]
fn picks_and_bag() {
    assert_eq!(float_pick(-1.0, 0.5), 1.5);
    assert_eq!(float_pick(1.0, 0.5), 0.5);
    assert_eq!(float_pick(1.0, -0.5), 4.5);
    let mut process = Vec::new();
    let mut events = Vec::new();
    assert_eq!(bag_process(3, &|i| (i * 10) as usize, &mut process, 0, &mut events), 1);
    assert_eq!(process, vec![0, 10, 20]);
    let mut slot = Vec::new();
    call_slot9(&mut slot);
    assert_eq!(slot, vec![9]);
}

#[test]
fn pair_record_and_removal() {
    let out = record_write_pair([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], 0.25);
    assert_eq!(out[0], 0x17);
    assert_eq!(f32::from_le_bytes(out[28..32].try_into().unwrap()), 8.0);
    let mut data = vec![10, 20, 30];
    let mut freed = Vec::new();
    remove_value(&mut data, 20, &mut freed);
    assert_eq!(data, vec![10, 30]);
    assert_eq!(freed, vec![20]);
    remove_value(&mut data, 99, &mut freed);
    assert_eq!(data.len(), 2);
}
