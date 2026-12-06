use crate::actor_vtable_layout::*;
use crate::process_model::VtableLayout;

fn check(l: &VtableLayout, n: usize, slot: usize, target: usize) {
    assert_eq!(l.slots.len(), n);
    assert_eq!(l.slot_target(slot), Some(target));
    assert_eq!(l.byte_offset_target(slot * 4), Some(target));
    assert_eq!(l.byte_offset_target(slot * 4 + 1), None);
}
#[test]
fn actor_family_layouts() {
    check(&ACTOR, 307, 154, 0x00720f20);
    check(&ACTOR, 307, 244, 0x00721280);
    check(&ACTOR, 307, 247, 0x007215f0);
    check(&ACTOR_CASTER, 20, 0, 0x00721690);
    check(&ACTOR_CASTER, 20, 4, 0x007216c0);
    check(&ACTOR_BASE, 12, 9, 0x00721720);
    check(&CHARACTER, 309, 269, 0x00728250);
    check(&CHARACTER, 309, 307, 0x00728f50);
    check(&CREATURE, 307, 235, 0x00729fe0);
    check(&PLAYER, 311, 301, 0x00729960);
    check(&MAGIC_CASTER, 20, 0, 0x006afd80);
}
#[test]
fn task_layouts() {
    check(&DETECTION_TASK, 7, 2, 0x00724d00);
    check(&DETECTION_TASK, 7, 5, 0x00725180);
    check(&PACKAGE_TASK, 7, 5, 0x00726210);
}
