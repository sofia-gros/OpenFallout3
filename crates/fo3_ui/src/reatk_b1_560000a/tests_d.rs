use crate::reatk_b1_560000a::band_d_00567610::*;

#[test]
fn topic_copy_order() {
    let mut ev = Vec::new();
    let mut copied = Vec::new();
    copy_topic_info(true, &[11, 12], &[21], Some(PerkKind::ActorValue), false, &mut ev, &mut copied);
    assert_eq!(copied, vec![21]);
    assert!(ev.contains(&"set_actor_value".to_string()));
    assert!(!ev.contains(&"copy_unk38".to_string()));
    let mut ev2 = Vec::new();
    copy_topic_info(false, &[], &[], None, false, &mut ev2, &mut Vec::new());
    assert!(ev2.is_empty());
}
