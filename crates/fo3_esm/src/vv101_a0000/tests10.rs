use crate::vv101_a0000::m10::*;

#[test]
fn t_save_a8a10() {
    let mut log = vec![];
    let item = SaveItem { text00: Some("ab".into()), text08: None, byte74: 7, linked6c: Some(1), linked70: None };
    save_record_a8a10(Some(5), None, 42, &[item], &mut log);
    assert!(log.contains(&"save_tag(0x4d414e53,5)".to_string()));
    assert!(log.contains(&"save_tag_data(0x4d414e44,42,4)".to_string()));
    assert!(log.contains(&"save_tag_text(0x54585449,ab,3)".to_string()));
    assert!(log.contains(&"save_tag_empty(0x4d414e52)".to_string()));
    assert!(log.contains(&"save_tag_byte(0x4d414e41,7)".to_string()));
    assert!(log.contains(&"save_tag(0x4d414e49,1)".to_string()));
    assert_eq!(log.last().unwrap(), "save_finish");
    assert_eq!(log.len(), 15);
}

#[test]
fn t_save_bc900() {
    let mut tags = [None; 10];
    tags[0] = Some(11);
    tags[9] = Some(99);
    let mut log = vec![];
    save_record_bc900(4, 3, Some(22), tags, true, 208, &mut log);
    assert!(log.contains(&"sub1a4_save(0x33444f4d,0x54334f4d)".to_string()));
    assert!(log.contains(&"save_tag(0x44534645,22)".to_string()));
    assert!(log.contains(&"save_tag_text(0x4d414e4e,name,4)".to_string()));
    assert!(log.contains(&"save_tag(0x4d414e49,11)".to_string()));
    assert!(log.contains(&"save_tag(0x384d414e,99)".to_string()));
    assert_eq!(log.iter().filter(|l| *l == "dataf4_swap").count(), 2);
    assert_eq!(log.iter().filter(|l| *l == "data17c_swap").count(), 2);
    assert_eq!(log.last().unwrap(), "save_finish");
    // without flag bit 2: no MOD3 block
    let mut log = vec![];
    save_record_bc900(0, 0, None, [None; 10], false, 0, &mut log);
    assert!(!log.iter().any(|l| l.contains("33444f4d")));
    assert!(!log.iter().any(|l| l.contains("4d414e4e")));
}

#[test]
fn t_graphics_defaults() {
    let d = reset_graphics_defaults([1.5, 2.5, 3.5]);
    assert!(!d.enabled);
    assert_eq!(d.ints[0], 5);
    assert_eq!(d.ints[3], 6);
    assert_eq!(d.colors, [0xffffff; 4]);
    assert_eq!(d.global_d8, 1.5);
    assert_eq!(d.global_fc, 2.5);
    assert_eq!(d.global_100, 3.5);
    assert_eq!(d.floats[5], 1.0);
}

#[test]
fn t_forward_model_path() {
    let mut counters = (5i32, 5i32);
    let mut log = vec![];
    forward_model_path(false, Some("a.nif".into()), None, None, Some(2.0), false, &mut counters, 0x2a, &mut log);
    assert_eq!(counters, (4, 5)); // scaled load failed -> first counter decremented
    assert!(log.contains(&"call_00555c10".to_string()));
    let mut counters = (5i32, 5i32);
    let mut log = vec![];
    forward_model_path(false, Some("a.nif".into()), None, None, Some(2.0), true, &mut counters, 0, &mut log);
    assert_eq!(counters, (5, 4));
    // magic global nulls the ref path; helper path used; scale 1.0 registers directly
    let mut counters = (5i32, 5i32);
    let mut log = vec![];
    forward_model_path(true, Some("a.nif".into()), Some("b.nif".into()), None, Some(1.0), false, &mut counters, 0, &mut log);
    assert!(log.contains(&"register_name(b.nif,true,true)".to_string()));
    assert_eq!(counters, (5, 5));
    // empty path: nothing registered
    let mut log = vec![];
    forward_model_path(false, Some(String::new()), None, None, None, false, &mut counters, 0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn t_create_model() {
    let mut log = vec![];
    assert_eq!(create_model(true, None, None, 1, 55, &mut log), 55);
    let mut log = vec![];
    assert_eq!(create_model(false, Some(2.0), Some(66), 77, 0, &mut log), 66);
    assert!(log.contains(&"global_counter+=1".to_string()));
    let mut log = vec![];
    assert_eq!(create_model(false, Some(2.0), None, 77, 0, &mut log), 77);
    assert!(log.contains(&"manager_load(model,kind,1,0,0,0)".to_string()));
    let mut log = vec![];
    assert_eq!(create_model(false, None, None, 77, 0, &mut log), 77);
}

#[test]
fn t_attach_node_controller() {
    let mut log = vec![];
    assert_eq!(attach_node_controller(None, None, false, 0, false, false, false, &mut log), None);
    assert_eq!(log, ["call_004b2380(request)"]);
    let mut log = vec![];
    assert_eq!(attach_node_controller(Some(9), Some(3), false, 2, false, false, false, &mut log), Some(9));
    assert!(log.contains(&"play_resource_sound(0x121)".to_string()));
    assert!(log.contains(&"alloc_controller".to_string()));
    assert!(log.contains(&"extra_flags|=1".to_string()));
    // flag bit clear with existing controller -> detach
    let mut log = vec![];
    attach_node_controller(Some(9), None, false, 0, false, true, false, &mut log);
    assert!(log.contains(&"node_detach_controller".to_string()));
    // blocked sound: no play
    let mut log = vec![];
    attach_node_controller(Some(9), Some(3), true, 0, false, false, false, &mut log);
    assert!(!log.iter().any(|l| l.contains("play_resource_sound")));
}

#[test]
fn t_update_controller() {
    let state = ControllerState { f44: 2.0, f48: 3.0, f4c: 0.0, f50: 0.0, f110: 0.0, f114: 10.0, f118: 100.0, f11c: 200.0 };
    let mut log = vec![];
    update_controller(&state, None, 1.0, 0.0, 5.0, 0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, &mut log);
    assert!(log.is_empty());
    let mut obj = AnimObject { v0c: [0.0; 4], v1c: [0.0; 4], v2c: [0.0; 4], v3c: [0.0; 4], f4c: 1.0, f50: 1.0, unk70: 0 };
    obj.v2c[3] = 0.5;
    obj.v3c[3] = 0.25;
    update_controller(&state, Some(&mut obj), 2.0, 0.0, 5.0, 0, 0.5, 1.0, 0.25, 2.0, 0.0, 1.0, &mut log);
    // channel A: seam_a=0.5 stored, then w = 1.0*0.5+0.5 = 1.0
    assert_eq!(obj.v0c[3], 1.0);
    // channel B: w = 2.0*0.25+0.25 = 0.75
    assert_eq!(obj.v1c[3], 0.75);
    assert_eq!(obj.f4c, 2.0 * 2.0 + 1.0);
    assert_eq!(obj.f50, 3.0 * 2.0 + 1.0);
    // interpolation: 100 + (200-100) * (5/10) = 150
    assert_eq!(obj.unk70, 150);
}

#[test]
fn t_load_terminal() {
    let mut state = TerminalLoadState { has_menu: false, entries: 0, password: 0, sound: 0, data: 0, script: 0 };
    let mut log = vec![];
    // ANAM with no menu entry: no-op; ITXT creates the entry; ANAM then acts
    let tags = [0x4d414e41, 0x54585449, 0x4d414e41, 0x4d414e50];
    let more = [true, true, true, false];
    assert!(load_terminal(&tags, &more, &[42], &[], &mut state, &mut log));
    assert!(state.has_menu);
    assert_eq!(state.entries, 1);
    assert_eq!(state.password, 42);
    assert_eq!(log.iter().filter(|l| *l == "read_menu_flags(1)").count(), 1);
    // loop stops when more[] is false
    let mut state = TerminalLoadState { has_menu: false, entries: 0, password: 0, sound: 0, data: 0, script: 0 };
    let mut log = vec![];
    load_terminal(&[0x4d414e50, 0x4d414e53], &[false, true], &[1, 2], &[], &mut state, &mut log);
    assert_eq!(state.password, 1);
    assert_eq!(state.sound, 0);
}

#[test]
fn t_load_creature() {
    let mut state = CreatureLoadState { script: 0, sound_a: 0, sound_s: 0, sound_b: 0, flags84: 0, field88: 0 };
    let mut log = vec![];
    assert!(!load_creature(0x1b, &[], &[], &[], &[], 0, &mut state, &mut log));
    let tags = [0x4d414e41, 0x4d414e46, 0x4d414e54];
    let more = [true, true, false];
    assert!(load_creature(0x1c, &tags, &more, &[10, 20], &[500], 0xab, &mut state, &mut log));
    assert_eq!(state.sound_a, 500);
    assert_eq!(state.flags84, 0xab);
    assert_eq!(state.field88, 20);
}

#[test]
fn t_load_message() {
    let (mut pickup, mut putdown) = (0u32, 0u32);
    let mut log = vec![];
    let tags = [0x4d414e59, 0x4d414e5a, 0x41544144];
    let more = [true, true, false];
    assert!(load_message(&tags, &more, &[31, 32], &mut pickup, &mut putdown, &mut log));
    assert_eq!(pickup, 31);
    assert_eq!(putdown, 32);
    assert!(log.contains(&"read_data_null(0,0)".to_string()));
}
