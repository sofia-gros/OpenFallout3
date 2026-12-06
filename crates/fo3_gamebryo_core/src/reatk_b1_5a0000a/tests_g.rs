use crate::reatk_b1_5a0000a::mod_g_005bc9c0::*;
use crate::reatk_b1_5a0000a::mod_g_005a0740::*;

#[test]
fn bc9c0_copy_order() {
    let src = CopySource { f24: 3, map_ptr_entries: vec![(1, 10)], map_entries: vec![(2, 20)] };
    let mut ev = Vec::new();
    let tail = copy_object_state(&src, &mut ev);
    assert_eq!(tail, 0);
    assert_eq!(ev[0], "copy_f24:3");
    assert_eq!(ev[1], "sub_copy:s28:A");
    assert!(ev.contains(&"map_ptr_insert:1:10".to_string()));
    assert!(ev.contains(&"map_insert:2:20".to_string()));
    assert_eq!(ev[ev.len() - 1], "sub_copy:sE4:D");
}

#[test]
fn slot_assign_twins() {
    let mut arr = vec![Some(5), None];
    let mut ev = Vec::new();
    assert!(assign_slot(true, Some(&mut arr), 2, 0, Some(9), || Some(3), &mut ev));
    assert_eq!(arr[0], Some(9));
    assert_eq!(ev[0], "attach:3:5");
    let mut arr2 = vec![None];
    let mut ev2 = Vec::new();
    assert!(!assign_slot(true, Some(&mut arr2), 1, 5, Some(9), || Some(3), &mut ev2));
    assert!(!assign_slot(false, Some(&mut arr2), 1, 0, Some(9), || Some(3), &mut ev2));
    assert!(!assign_slot(true, Some(&mut arr2), 1, 0, None, || Some(3), &mut ev2));
}
