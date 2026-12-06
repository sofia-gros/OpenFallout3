use fo3_gamebryo_core::reatk_b1_e0000d::m07::*;

#[test]
fn f5b60_no_response() {
    let mut s = DialogueState::default();
    let mut log = Vec::new();
    let h = play_dialogue(&mut s, false, false, false, &mut log);
    assert_eq!(h, 0);
    assert_eq!(log, vec!["get_response", "list_add_topic", "slot48"]);
}

#[test]
fn f5b60_voice_path_a5_not_a4_no_node() {
    let mut s = DialogueState {
        response_present: true,
        info_present: true,
        info2_present: true,
        voice_path: Some("a.wav".into()),
        audio_result: 9,
        ..Default::default()
    };
    let mut log = Vec::new();
    let h = play_dialogue(&mut s, false, true, false, &mut log);
    assert_eq!(h, 9);
    // a4=false but slot node absent -> flags|0x101 for a5
    assert!(log.contains(&"play:257".to_string()));
    assert!(log.contains(&"handle_call:0".to_string()));
    assert!(log.contains(&"handle_regcb".to_string()));
}

#[test]
fn f5b60_positional_when_node_and_not_a4() {
    let mut s = DialogueState {
        response_present: true,
        info_present: true,
        info2_present: true,
        voice_path: Some("a.wav".into()),
        audio_result: 3,
        slot_node_present: true,
        ..Default::default()
    };
    let mut log = Vec::new();
    play_dialogue(&mut s, false, false, false, &mut log);
    // node present and !a4 -> 0x106 branch
    assert!(log.contains(&"play:262".to_string()));
    assert!(log.contains(&"set_pos".to_string()));
}

#[test]
fn f5b60_talking_activator_flag() {
    let mut s = DialogueState {
        response_present: true,
        info_present: true,
        info2_present: true,
        voice_path: Some("a.wav".into()),
        audio_result: 1,
        form_present: true,
        form_is_type16: true,
        talking_pred: false,
        ..Default::default()
    };
    let mut log = Vec::new();
    play_dialogue(&mut s, true, false, false, &mut log);
    // flags=0x80000, a4=true -> 0x105 branch: 0x80000|0x105 = 524549
    assert!(log.contains(&"play:524549".to_string()));
}

#[test]
fn f5b60_no_voice_with_info_calls_direct() {
    let mut s = DialogueState { response_present: true, info_present: true, info2_present: true, voice_path: None, ..Default::default() };
    let mut log = Vec::new();
    play_dialogue(&mut s, false, false, false, &mut log);
    assert!(log.contains(&"callback_direct".to_string()));
}

#[test]
fn f73e0_actor_paths() {
    let mut s = ChangeState { is_actor: true, is_creature: true, ..Default::default() };
    let mut log = Vec::new();
    apply_change_flags(&mut s, 0x20, &mut log);
    assert_eq!(log, vec!["base_call:32", "extra_178f0", "call_ed800", "call_f2ef0:0"]);
}

#[test]
fn f73e0_nonactor_flag_calls() {
    let mut s = ChangeState::default();
    let mut log = Vec::new();
    apply_change_flags(&mut s, 0x200000 | 0x10000000, &mut log);
    assert_eq!(log, vec!["base_call:270532608", "call_454050:0", "call_e9c50"]);
}

#[test]
fn f73e0_extra_toggle_and_5f() {
    let mut s = ChangeState {
        base_pred: true,
        base_present: true,
        base_type: 0x1c,
        form_flags: 1 << 23,
        extra_has8: false,
        global_ac: 0,
        global_48: 0,
        is_dead: false,
        ..Default::default()
    };
    let mut log = Vec::new();
    apply_change_flags(&mut s, 0x400000, &mut log);
    assert!(log.contains(&"extra_add8".to_string()));
    assert!(log.contains(&"call_44dc70:false".to_string()));
    // type 0x1c with bit23 -> take 5f
    assert!(log.contains(&"call_f5f00:0".to_string()));
}

#[test]
fn f73e0_type15_bit5_takes_5f_but_not_without_bits() {
    let mut s = ChangeState { global_48: 0, base_present: true, base_type: 0x15, form_flags: 1 << 5, ..Default::default() };
    let mut log = Vec::new();
    apply_change_flags(&mut s, 0, &mut log);
    assert!(log.contains(&"call_f5f00:0".to_string()));
    let mut s2 = ChangeState { global_48: 0, base_present: true, base_type: 0x15, form_flags: 0, ..Default::default() };
    let mut log2 = Vec::new();
    apply_change_flags(&mut s2, 0, &mut log2);
    assert!(!log2.contains(&"call_f5f00:0".to_string()));
}
