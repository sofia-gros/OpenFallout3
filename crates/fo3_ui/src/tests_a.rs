//! measured_a のテスト (期待値は MAPPING 導出表からのみ)。
use fo3_ui::measured_a::*;
#[test]
fn byte_setter() {
    let s = GateState { enabled: true };
    let mut t = ByteTarget { value: 0 };
    set_byte_006199d0(Some(&s), Some(&mut t), 0xAB);
    assert_eq!(t.value, 0xAB);
    let s2 = GateState { enabled: false };
    set_byte_006199d0(Some(&s2), Some(&mut t), 1);
    assert_eq!(t.value, 0xAB);
    set_byte_006199d0(Some(&s), None, 2);
}
#[test]
fn gated_result_cases() {
    let s = ResultState { enabled: true, result: Some(7i32) };
    assert_eq!(gated_result_00619e90(Some(&s)), Some(7));
    let s2 = ResultState { enabled: false, result: Some(7i32) };
    assert_eq!(gated_result_00619e90(Some(&s2)), None);
    assert_eq!(gated_result_00619e90::<i32>(None), None);
}
#[test]
fn stack_top_cases() {
    let e: [Option<i32>; 10] = [Some(5), Some(7), None, None, None, None, None, None, None, None];
    assert_eq!(stack_top_0061e200(&e), Some(7));
    let full: [Option<i32>; 10] = core::array::from_fn(|i| Some(i as i32));
    assert_eq!(stack_top_0061e200(&full), Some(9));
    let empty: [Option<i32>; 10] = [None; 10];
    assert_eq!(stack_top_0061e200(&empty), None);
}
#[test]
fn menu_top_cases() {
    let m = MenuStack { enabled: true, stack: [5, 7, 0, 0, 0, 0, 0, 0, 0, 0] };
    assert_eq!(menu_top_006191a0(Some(&m)), 7);
    let m2 = MenuStack { enabled: false, stack: [5, 7, 0, 0, 0, 0, 0, 0, 0, 0] };
    assert_eq!(menu_top_006191a0(Some(&m2)), 0);
    assert_eq!(menu_top_006191a0(None), 0);
}
#[test]
fn dispatch_cases() {
    let mut s = DispatchState { enabled: true, flag: 9, recorded: vec![] };
    let mut log = vec![];
    dispatch_006192a0(Some(&mut s), false, &mut log, 3, 4);
    assert_eq!(s.recorded, vec![(3, 4)]); assert_eq!(s.flag, 0); assert!(log.is_empty());
    let mut s2 = DispatchState { enabled: true, flag: 9, recorded: vec![] };
    dispatch_006192a0(Some(&mut s2), true, &mut log, 3, 4);
    assert_eq!(log, vec![(0, 0x17), (1, 0x17)]); assert_eq!(s2.flag, 0); assert!(s2.recorded.is_empty());
}
#[test]
fn simple_gates() {
    assert!(nested_gate_00619310(Some(&ActiveState { active: true, enabled: true })));
    assert!(!nested_gate_00619310(Some(&ActiveState { active: true, enabled: false })));
    assert!(!nested_gate_00619310(None));
    let mut calls = vec![]; proxy_gate_00619510(Some(true), 42, &mut calls); assert_eq!(calls, vec![(42, 0)]);
    proxy_gate_00619510(Some(false), 42, &mut calls); assert_eq!(calls.len(), 1);
    let mut c = CtxFlag { flag_21c: true, calls: 0 }; ctx_gate_006190f0(Some(&mut c)); assert_eq!(c.calls, 1);
    assert_eq!(flags_gate_0061dde0(Some(0)), 1);
    assert_eq!(flags_gate_0061dde0(Some(1)), 0);
    assert_eq!(flags_gate_0061dde0(None), 0);
}
#[test]
fn list_remove_cases() {
    // root=0, a=1, b=2, c=3 の鎖を作る。
    let mk = || ListRoot { root: 0, nodes: vec![
        Some(ListNode { key: 0, previous: Some(3), next: Some(1) }),
        Some(ListNode { key: 10, previous: Some(0), next: Some(2) }),
        Some(ListNode { key: 20, previous: Some(1), next: Some(3) }),
        Some(ListNode { key: 30, previous: Some(2), next: None }),
    ], freed: vec![] };
    let mut l = mk(); remove_by_key_0061e4a0(&mut l, 20);
    assert_eq!(l.freed, vec![2]);
    assert_eq!(l.nodes[1].as_ref().unwrap().next, Some(3));
    assert_eq!(l.nodes[3].as_ref().unwrap().previous, Some(1));
    let mut l2 = mk(); remove_by_key_0061e4a0(&mut l2, 30);
    assert_eq!(l2.freed, vec![3]);
    assert_eq!(l2.nodes[0].as_ref().unwrap().previous, Some(2));
    let mut l3 = mk(); remove_by_key_0061e4a0(&mut l3, 99); assert!(l3.freed.is_empty());
}
