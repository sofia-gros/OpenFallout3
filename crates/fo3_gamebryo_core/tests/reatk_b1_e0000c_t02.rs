use fo3_gamebryo_core::reatk_b1_e0000c::m02::*;

// 0x004f2760
#[test]
fn f2760_primary_type8_bit1() {
    let it = FlagItem { type04: 8, flags34: 0b110, sub_value: 0 };
    assert_eq!(flag_from_item(Some(&it), None, None), 1);
    let it2 = FlagItem { type04: 8, flags34: 0b100, sub_value: 0 };
    assert_eq!(flag_from_item(Some(&it2), None, None), 0);
}

#[test]
fn f2760_primary_type2a_uses_sub() {
    let it = FlagItem { type04: 0x2a, flags34: 0, sub_value: 1 };
    assert_eq!(flag_from_item(Some(&it), None, None), 1);
}

#[test]
fn f2760_fallback_ignores_type8() {
    let slot = FlagItem { type04: 8, flags34: 0b10, sub_value: 0 };
    assert_eq!(flag_from_item(None, Some(&slot), None), 0);
    let slot2 = FlagItem { type04: 0x2a, flags34: 0, sub_value: 1 };
    assert_eq!(flag_from_item(None, Some(&slot2), None), 1);
    let member = FlagItem { type04: 0x2a, flags34: 0, sub_value: 1 };
    assert_eq!(flag_from_item(None, None, Some(&member)), 1);
}

// 0x004ff260
#[test]
fn ff260_constructor_defaults() {
    let (v, log) = construct_defaults();
    assert_eq!(v.base_byte4, 0x4e);
    assert!(v.floats.iter().all(|f| *f == 0.0));
    assert_eq!(v.sub.e4, 0.5);
    assert_eq!(v.sub.d8, 9);
    assert_eq!(v.sub.e8, 2.0);
    assert_eq!(v.sub.dc, 9);
    assert_eq!(v.sub.d0, 0);
    assert_eq!(v.sub.ec, 0.5);
    assert_eq!(v.sub.d4, 0);
    assert_eq!(v.sub.f0, 0.5);
    assert_eq!(v.sub.e0, 4);
    assert_eq!(v.sub.f4, 0);
    assert_eq!(v.other_byte08, 1);
    assert_eq!(v.byte190, 0);
    assert_eq!(v.tail, [0, 0, 0, 0]);
    assert_eq!(v.word80, 0);
    assert_eq!(log, vec!["base4", "init", "sub", "byte08", "tail"]);
}

// 0x004e6b20
#[test]
fn e6b20_set_flag_pushes_when_clear() {
    let mut st = FlagToggle { flags08: 0, res: Some(ResState { flag24: 0, check: 0 }) };
    let mut log = Vec::new();
    set_flag_400(&mut st, true, &mut log);
    assert_eq!(st.flags08, 0x400);
    assert_eq!(log, vec!["v48:1", "chain_push"]);
}

#[test]
fn e6b20_set_flag_early_returns() {
    let mut st = FlagToggle { flags08: 0, res: Some(ResState { flag24: 1, check: 0 }) };
    let mut log = Vec::new();
    set_flag_400(&mut st, true, &mut log);
    assert_eq!(log, vec!["v48:1"]);
    let mut st2 = FlagToggle { flags08: 0, res: None };
    let mut log2 = Vec::new();
    set_flag_400(&mut st2, true, &mut log2);
    assert_eq!(log2, vec!["v48:1"]);
    assert_eq!(st2.flags08, 0x400);
}

#[test]
fn e6b20_clear_flag_applies_when_check_set() {
    let mut st = FlagToggle { flags08: 0x400, res: Some(ResState { flag24: 0, check: 1 }) };
    let mut log = Vec::new();
    set_flag_400(&mut st, false, &mut log);
    assert_eq!(st.flags08, 0);
    assert_eq!(log, vec!["chain_apply", "vc8:1"]);
    let mut st2 = FlagToggle { flags08: 0x400, res: Some(ResState { flag24: 0, check: 0 }) };
    let mut log2 = Vec::new();
    set_flag_400(&mut st2, false, &mut log2);
    assert!(log2.is_empty());
}

// 0x004ed320
#[test]
fn ed320_check_paths() {
    // canon trace: result starts false and Check() is only negated into the
    // switch; a passing Check() therefore yields false.
    let f = DoorForm { type04: 0x1b, flags34: 0, flags94: 0b10, vf_f8: true, extra_check: true, sub_check: false };
    assert!(!door_flag(Some(&f)));
    let f2 = DoorForm { extra_check: false, sub_check: true, ..f };
    assert!(!door_flag(Some(&f2)));
}

#[test]
fn ed320_type_branches() {
    let f = DoorForm { type04: 0x1b, flags34: 0, flags94: 0b10, vf_f8: false, extra_check: false, sub_check: false };
    assert!(door_flag(Some(&f)));
    let f2 = DoorForm { flags94: 0, ..f };
    assert!(!door_flag(Some(&f2)));
    let g = DoorForm { type04: 0x2a, flags34: 0b1000, flags94: 0, vf_f8: false, extra_check: false, sub_check: false };
    assert!(door_flag(Some(&g)));
    let g2 = DoorForm { type04: 0x2b, flags34: 0, ..g };
    assert!(!door_flag(Some(&g2)));
    let h = DoorForm { type04: 0x10, ..g };
    assert!(!door_flag(Some(&h)));
}

// 0x004e7720
#[test]
fn e7720_npc_only() {
    let mut log = Vec::new();
    apply_flag_to_extra(Some(&NpcBase { type04: 0x25, slot_result: true }), &mut log);
    assert_eq!(log, vec!["apply:true"]);
    let mut log2 = Vec::new();
    apply_flag_to_extra(Some(&NpcBase { type04: 0x10, slot_result: true }), &mut log2);
    assert!(log2.is_empty());
}

// 0x004efdb0
#[test]
fn efdb0_increment_to_one_scans() {
    let mut st = ToggleState {
        state: Some(CounterState { counter: 0, head: Some(9) }),
        extra: Some(Some(77)),
        items: vec![Some(ListItem { token: 5, flag30: false }), Some(ListItem { token: 6, flag30: true })],
        has_container: true,
        is_player: false,
        base_type: 0x10,
    };
    let mut log = Vec::new();
    toggle_counter(&mut st, true, &mut log);
    let c = st.state.unwrap();
    assert_eq!(c.counter, 1);
    assert_eq!(c.head, Some(6));
    assert_eq!(log, vec!["set_flag:1"]);
}

#[test]
fn efdb0_decrement_to_zero_uses_extra() {
    let mut st = ToggleState {
        state: Some(CounterState { counter: 1, head: None }),
        extra: Some(Some(77)),
        items: vec![],
        has_container: false,
        is_player: false,
        base_type: 0x1c,
    };
    let mut log = Vec::new();
    toggle_counter(&mut st, false, &mut log);
    let c = st.state.unwrap();
    assert_eq!(c.counter, 0);
    assert_eq!(c.head, Some(77));
    assert!(log.is_empty()); // type 0x1c returns before set_flag
}

#[test]
fn efdb0_clamps_below_zero() {
    let mut st = ToggleState {
        state: Some(CounterState { counter: 0, head: None }),
        extra: None,
        items: vec![],
        has_container: false,
        is_player: true,
        base_type: 0x10,
    };
    let mut log = Vec::new();
    toggle_counter(&mut st, false, &mut log);
    assert_eq!(st.state.unwrap().counter, 0);
    assert_eq!(st.state.unwrap().head, None);
    assert!(log.is_empty()); // player returns before set_flag
}

#[test]
fn efdb0_no_state_noop() {
    let mut st = ToggleState {
        state: None, extra: None, items: vec![], has_container: false,
        is_player: false, base_type: 0,
    };
    let mut log = Vec::new();
    toggle_counter(&mut st, true, &mut log);
    assert!(log.is_empty());
}

#[test]
fn efdb0_counter_two_no_switch() {
    let mut st = ToggleState {
        state: Some(CounterState { counter: 1, head: Some(3) }),
        extra: None, items: vec![], has_container: false,
        is_player: false, base_type: 0,
    };
    let mut log = Vec::new();
    toggle_counter(&mut st, true, &mut log);
    assert_eq!(st.state.unwrap().counter, 2);
    assert_eq!(st.state.unwrap().head, None); // head zeroed before switch
    assert!(log.is_empty());
}
