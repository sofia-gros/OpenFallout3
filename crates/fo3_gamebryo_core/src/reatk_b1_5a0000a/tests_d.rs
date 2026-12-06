use crate::reatk_b1_5a0000a::mod_d_005a0330::*;

#[test]
fn a0330_construct() {
    let mut ev = Vec::new();
    let st = tree_node_construct(0, 14, 2, 0, false, true, &mut ev);
    assert_eq!(st.flags, 2);
    assert_eq!(st.billboard_flags, 9); // (14 & !6) | 1
    assert_eq!(st.first.as_ref().unwrap().len(), 2);
    assert!(st.second.is_none());
    assert!(st.collision_attached);
    assert_eq!(st.last, 0.0);
    let mut ev2 = Vec::new();
    let st2 = tree_node_construct(0, 0, 0, 0, false, false, &mut ev2);
    assert!(!st2.collision_attached);
}
