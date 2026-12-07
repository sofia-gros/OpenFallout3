use crate::wv_b39::m1::*;

#[test]
fn destruct_with_free() {
    let mut events = Vec::new();
    deleting_destruct_a(1, 0x40, &mut events);
    assert_eq!(events, vec![("destruct_body", 0), ("free", 0x40), ("free_tag", 0x15)]);
    let mut events2 = Vec::new();
    deleting_destruct_b(3, 0x58, &mut events2);
    assert_eq!(events2, vec![("destruct_body", 0), ("free", 0x58), ("free_tag", 0x21)]);
}

#[test]
fn destruct_without_free() {
    let mut events = Vec::new();
    deleting_destruct_a(0, 0x40, &mut events);
    assert_eq!(events, vec![("destruct_body", 0)]);
    let mut events2 = Vec::new();
    deleting_destruct_b(2, 0x58, &mut events2);
    assert_eq!(events2, vec![("destruct_body", 0)]);
}
