use fo3_gamebryo_core::reatk_b1_e0000c::m05::*;

// 0x004e9b30
#[test]
fn e9b30_full_path() {
    let mut st = RefreshState { flags08: 0x200000 | 4, ..Default::default() };
    st.base_container = true;
    st.record = Some(RecordSource::Process);
    st.is_actor = true;
    let mut log = Vec::new();
    refresh_owner(&mut st, 0x20, 9, &mut log);
    assert_eq!(log, vec!["inv_refresh", "set_pos", "set_rot", "record_call:1:0", "record_update:0", "extra_apply:32:9"]);
    assert_eq!(st.flags08, 4);
}

#[test]
fn e9b30_cached_record_and_no_actor() {
    let mut st = RefreshState::default();
    st.record = Some(RecordSource::Cached);
    let mut log = Vec::new();
    refresh_owner(&mut st, 0, 0, &mut log);
    assert_eq!(log, vec!["set_pos", "set_rot", "record_call:1:0", "record_update:0"]);
}

// 0x004e9a40
#[test]
fn e9a40_obj_paths() {
    let mut inp = ModeInput { flags: 0, base_container: false, obj: Some(ObjFlags { flags: 1 << 11 }), obj_check: true, vf100: false };
    let mut log = Vec::new();
    apply_mode(&inp, 0, 0, &mut log);
    // obj bit11 set, check true -> set !bit = false
    assert_eq!(log, vec!["set_flag:false", "vf0fc"]);
    let mut inp2 = ModeInput { obj_check: false, ..inp };
    inp2.flags = 1 << 5;
    let mut log2 = Vec::new();
    apply_mode(&inp2, 1, 0, &mut log2);
    assert_eq!(log2, vec!["set_flag:true", "vf1cc:0:1", "vf0fc"]);
}

#[test]
fn e9a40_container_and_extra() {
    let inp = ModeInput { flags: 0, base_container: true, obj: None, obj_check: false, vf100: true };
    let mut log = Vec::new();
    apply_mode(&inp, 0x20, 3, &mut log);
    assert_eq!(log, vec!["inv_call", "vf0fc", "extra_apply:32:3"]);
}

// 0x004e8ad0
#[test]
fn e8ad0_midpoint() {
    let out = midpoint((1.0, 2.0, 3.0), (3.0, 4.0, 5.0), (10.0, 20.0, 30.0));
    assert_eq!(out, (12.0, 23.0, 34.0));
}

// 0x004ec140
#[test]
fn ec140_marker_transform() {
    let data = MarkerDataSet { markers: vec![
        Marker { position: (1.0, 1.0, 1.0), heading: 90, flags: 0 },
    ]};
    let mut out = MarkerOut::default();
    let ok = furniture_marker(Some(0x27), true, Some(&data), 0, (5.0, 5.0, 5.0), 0.5, 100.0, &mut out, &mut Vec::new());
    assert!(ok);
    assert_eq!(out.position, (5.0, 5.0, 5.0));
    assert_eq!(out.applied_angle, 1.4); // 90/100 + 0.5
    let mut out2 = MarkerOut::default();
    assert!(!furniture_marker(Some(0x27), true, Some(&data), 1, (0.0, 0.0, 0.0), 0.0, 100.0, &mut out2, &mut Vec::new()));
    assert!(!furniture_marker(Some(0x10), true, Some(&data), 0, (0.0, 0.0, 0.0), 0.0, 100.0, &mut out2, &mut Vec::new()));
}

// 0x004ea9b0
fn ea_input() -> ArgInput {
    ArgInput {
        arg_flags: 0, is_player: false, mgr_check: false, bit8: false,
        has_unk3c: false, byte26: 0, mgr_flag1: true, unk08: 0, vf116: true,
    }
}

#[test]
fn ea9b0_mask_apply_only() {
    let mut inp = ea_input();
    inp.arg_flags = 0xa4021c40;
    let mut log = Vec::new();
    apply_arg(&inp, &mut log);
    assert_eq!(log, vec!["apply_arg", "extra_apply"]);
}

#[test]
fn ea9b0_bit23_set_and_clear() {
    let mut inp = ea_input();
    inp.arg_flags = 1 << 23;
    inp.mgr_check = true;
    inp.bit8 = false; // mgr true -> set = !bit8 = true
    let mut log = Vec::new();
    apply_arg(&inp, &mut log);
    assert_eq!(log, vec!["apply_arg", "set80c0:4", "notify", "r6670"]);
    let mut inp2 = ea_input();
    inp2.arg_flags = 1 << 23;
    inp2.mgr_check = true;
    inp2.bit8 = true; // set = !true = false
    let mut log2 = Vec::new();
    apply_arg(&inp2, &mut log2);
    assert_eq!(log2, vec!["apply_arg", "set8050:4", "notify", "r6560"]);
}

#[test]
fn ea9b0_tail_branches() {
    let mut inp = ea_input();
    inp.arg_flags = 1 << 26;
    inp.has_unk3c = true;
    inp.byte26 = 6;
    inp.mgr_flag1 = false;
    inp.vf116 = false;
    let mut log = Vec::new();
    apply_arg(&inp, &mut log);
    assert_eq!(log, vec!["apply_arg", "extra_apply", "unk3c_call", "g_get", "g_set"]);
    let mut inp2 = ea_input();
    inp2.mgr_flag1 = false;
    inp2.unk08 = 0x820;
    let mut log2 = Vec::new();
    apply_arg(&inp2, &mut log2);
    assert_eq!(log2, vec!["apply_arg", "vf115:0:0"]);
}

// 0x004f25d0
#[test]
fn f25d0_sequence_refresh() {
    let mut inp = SeqRefInput { base_type: 0x15, name: "Idle".into(), target_name: "idle".into(),
        cell: Some(CellInfo { world: true }), check: true };
    let mut log = Vec::new();
    refresh_sequence(&inp, &mut log);
    assert_eq!(log, vec!["call7ab0", "mgr_call", "mark:4"]);
    inp.check = false;
    let mut log2 = Vec::new();
    refresh_sequence(&inp, &mut log2);
    assert_eq!(log2, vec!["call7ab0", "call7b90", "mark:4"]);
    inp.base_type = 0x10;
    let mut log3 = Vec::new();
    refresh_sequence(&inp, &mut log3);
    assert!(log3.is_empty());
    inp.base_type = 0x1c;
    inp.name = "Other".into();
    let mut log4 = Vec::new();
    refresh_sequence(&inp, &mut log4);
    assert!(log4.is_empty());
}

// 0x004ee000 activation
fn act_input() -> ActInput {
    ActInput {
        base_kind: BaseKind::Other, linked_result: None,
        activator: None, self_is_actor: false, self_is_player: false,
        persistent_locked: false, base_type: 0x10, name_empty: false,
        extra_cb10: false, extra_cac0: true, extra_bit1: false,
        fun61: false, msg3_target: false, teleport: None,
        activate_result: false,
        disabled: false,
    }
}

#[test]
fn ee000_linked_shortcut() {
    let mut inp = act_input();
    inp.base_kind = BaseKind::Linked;
    inp.linked_result = Some(true);
    let mut gs = ActGlobals::default();
    let mut log = Vec::new();
    assert!(activate(&inp, &mut gs, 0, 1, &mut log));
    assert!(log.is_empty());
}

#[test]
fn ee000_player_gate_and_persistent() {
    let mut inp = act_input();
    inp.activator = Some(ActivatorInfo { is_actor: true, has_process: true, detection: false, knocked: 0, is_player: true, in_combat: false, sneak_check: false, u5a8: 0, u5aa: 0 });
    inp.fun61 = true;
    let mut gs = ActGlobals::default();
    let mut log = Vec::new();
    assert!(activate(&inp, &mut gs, 0, 1, &mut log));
    let mut inp2 = act_input();
    inp2.persistent_locked = true;
    let mut log2 = Vec::new();
    assert!(activate(&inp2, &mut gs, 0, 1, &mut log2));
}

#[test]
fn ee000_activation_side_effect_path() {
    let mut inp = act_input();
    inp.activator = Some(ActivatorInfo { is_actor: true, has_process: true, detection: false, knocked: 0, is_player: false, in_combat: false, sneak_check: false, u5a8: 0, u5aa: 0 });
    inp.msg3_target = true;
    let mut gs = ActGlobals::default();
    let mut log = Vec::new();
    let r = activate(&inp, &mut gs, 2, 1, &mut log);
    assert!(!r);
    assert_eq!(log, vec!["msg3", "extra_set2", "extra_set_act", "call6c50", "act_notify:true"]);
    assert_eq!(gs.counter, 0);
}

#[test]
fn ee000_default_activate_success() {
    let mut inp = act_input();
    inp.base_type = 0x30;
    let mut gs = ActGlobals::default();
    let mut log = Vec::new();
    assert!(activate(&inp, &mut gs, 0, 1, &mut log));
    assert_eq!(log, vec!["extra_d000", "extra_a3f0:124"]);
    inp.base_type = 0x10;
    inp.activate_result = true;
    inp.activator = Some(ActivatorInfo { is_actor: true, has_process: true, detection: false, knocked: 0, is_player: false, in_combat: false, sneak_check: false, u5a8: 0, u5aa: 0 });
    inp.extra_bit1 = true; // skip the step-10 block
    let mut log2 = Vec::new();
    assert!(activate(&inp, &mut gs, 0, 1, &mut log2));
    assert_eq!(log2, vec!["extra_d000", "extra_a3f0:124", "call_ed0d0", "act_notify:false", "player_notify"]);
    assert!(gs.flag758);
}

#[test]
fn ee000_door_teleport_fallthrough() {
    let mut inp = act_input();
    inp.base_type = 0x1c;
    inp.name_empty = false;
    inp.teleport = Some(TeleportInfo { cell: Some(CellInfo2 { interior: true }) });
    inp.activator = Some(ActivatorInfo { is_actor: true, has_process: true, detection: false, knocked: 0, is_player: true, in_combat: false, sneak_check: false, u5a8: 0, u5aa: 0 });
    inp.extra_bit1 = true;
    let mut gs = ActGlobals::default();
    let mut log = Vec::new();
    let r = activate(&inp, &mut gs, 0, 1, &mut log);
    assert!(!r);
    assert_eq!(log, vec!["extra_d000", "extra_a3f0:124", "cell_call", "call_ed0d0"]);
}

// 0x004ed390
#[test]
fn ed390_busy_checks() {
    let inp = BusyInput { flags: 0x8000, is_player: true, target: None };
    assert!(is_busy_like(&inp));
    let inp2 = BusyInput { flags: 0, is_player: false, target: Some(TargetInfo { is_set: false, v154: false, value: 701.0 }) };
    assert!(is_busy_like(&inp2));
    let inp3 = BusyInput { target: Some(TargetInfo { value: 100.0, ..inp2.target.unwrap() }), ..inp2 };
    assert!(!is_busy_like(&inp3));
    let inp4 = BusyInput { target: Some(TargetInfo { is_set: true, v154: false, value: 0.0 }), ..inp2 };
    assert!(is_busy_like(&inp4));
}

// 0x004e8350
#[test]
fn e8350_add_item_paths() {
    let mut inp = AddItemInput { base_type: Some(0x1b), is_actor: false, flag800: false,
        parent_cell: true, item_script: Some(true), check: false };
    let mut log = Vec::new();
    add_item(&inp, 2, 3, &mut log);
    assert_eq!(log, vec!["notify", "update:2:true", "handle:2:3"]);
    inp.item_script = None;
    let mut log2 = Vec::new();
    add_item(&inp, 1, 0, &mut log2);
    assert_eq!(log2, vec!["update:1:true", "handle:1:0"]);
    inp.base_type = Some(0x10);
    let mut log3 = Vec::new();
    add_item(&inp, 1, 0, &mut log3);
    assert!(log3.is_empty());
}

// 0x004eef90
#[test]
fn eef90_apply_params() {
    let mut inp = ParamInput { item: Some(ItemInfo { has_unk2c: true }), self_token: 1, global_token: 2, target: Some(false) };
    let mut log = Vec::new();
    apply_params(&mut inp, true, &mut log);
    assert_eq!(log, vec!["apply:0.2", "target_set:false"]);
    assert_eq!(inp.target, Some(false)); // SetFlag(!b) with b=true clears the flag
    let mut inp2 = ParamInput { item: None, ..inp };
    let mut log2 = Vec::new();
    apply_params(&mut inp2, true, &mut log2);
    assert!(log2.is_empty());
}
