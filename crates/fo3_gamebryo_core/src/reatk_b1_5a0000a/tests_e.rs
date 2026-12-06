use crate::reatk_b1_5a0000a::mod_e_005b5ea0::*;
use crate::reatk_b1_5a0000a::mod_e_005a85f0::*;

#[test]
fn b5ea0_ensure() {
    let mut present = false;
    let mut ev = Vec::new();
    ensure_global_object(&mut present, &mut ev);
    assert_eq!(ev, vec!["push_context:7".to_string(), "create_object:5".to_string(), "pop_context".to_string()]);
    ensure_global_object(&mut present, &mut ev);
    assert_eq!(ev.len(), 3);
}

fn pkg(kind: i8) -> PackageState {
    PackageState { kind, data: None, has_location: false, has_target: false, flags: 0, unk24: 5 }
}

#[test]
fn a85f0_type3_fallthrough() {
    let mut st = pkg(0);
    let mut ev = Vec::new();
    set_package_type(&mut st, 3, false, true, &mut ev);
    assert_eq!(st.data, Some(3));
    assert!(st.has_target && st.has_location);
    assert!(ev.contains(&"target_set_mode:2".to_string()));
    assert_eq!(st.unk24, 0);
    assert_eq!(st.kind, 3);
}

#[test]
fn a85f0_type17_maps_to_0_and_same_type_noop() {
    let mut st = pkg(1);
    let mut ev = Vec::new();
    set_package_type(&mut st, 17, true, true, &mut ev);
    assert_eq!(st.kind, 0);
    let mut st2 = pkg(4);
    let mut ev2 = Vec::new();
    set_package_type(&mut st2, 4, true, true, &mut ev2);
    assert!(ev2.is_empty());
}

#[test]
fn a85f0_type9_temp_location() {
    let mut st = pkg(0);
    let mut ev = Vec::new();
    set_package_type(&mut st, 9, true, false, &mut ev);
    assert_eq!(st.data, Some(9));
    assert!(ev.contains(&"set_subdata:temp_location".to_string()));
}

#[test]
fn a85f0_type16_flag() {
    let mut st = pkg(0);
    let mut ev = Vec::new();
    set_package_type(&mut st, 16, true, true, &mut ev);
    assert_eq!(st.flags & 0x800000, 0x800000);
    assert_eq!(st.data, Some(16));
}
