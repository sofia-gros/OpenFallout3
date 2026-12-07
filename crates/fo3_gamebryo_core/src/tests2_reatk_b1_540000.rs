//! Second half of the B1-24 test expectations (split for the 400-line module rule).
use crate::common::*;
use crate::g1g::*;
use crate::g1h::*;
use crate::g1i::*;
use crate::g1j::*;
use crate::g1k::*;

#[test]
fn equip_all_slots() {
    let mut inp = EquipIn::default();
    inp.a4 = false;
    inp.a6 = true;
    inp.process = true;
    inp.items = (0..20).map(|_| None).collect();
    inp.items[2] = Some(EquipItem { can_equip: false, extra: false, biped_covers2: false, res_covers: false });
    inp.items[3] = Some(EquipItem { can_equip: false, extra: true, biped_covers2: true, res_covers: false });
    let trace = equip_all(&inp);
    assert!(trace.iter().any(|t| t == "equip:2"));
    assert!(!trace.iter().any(|t| t == "equip:3")); // biped covers slot 2 -> val false
    assert_eq!(trace.iter().filter(|t| t.starts_with("delete-item")).count(), 2);
}

#[test]
fn vv74_equip_all_restores_prior_allowed_state() {
    // 00555db0: AllowChanges(false) returns the ACTUAL prior allowed state
    // and the closing call restores it. The pre-fix port hard-coded the
    // saved value to false whenever a6 == false.
    let mut inp = EquipIn::default();
    inp.a6 = false;
    inp.prior_allowed = true;
    let trace = equip_all(&inp);
    assert!(trace.iter().any(|t| t == "allow:off"));
    assert!(trace.iter().any(|t| t == "allow:restore:true"));
    let mut inp2 = EquipIn::default();
    inp2.a6 = false;
    inp2.prior_allowed = false;
    let trace2 = equip_all(&inp2);
    assert!(trace2.iter().any(|t| t == "allow:restore:false"));
    // a6 == true: no AllowChanges pair at all.
    let mut inp3 = EquipIn::default();
    inp3.a6 = true;
    inp3.prior_allowed = true;
    let trace3 = equip_all(&inp3);
    assert!(!trace3.iter().any(|t| t.starts_with("allow:")));
}

#[test]
fn bnd_anim_event_window() {
    let mut inp = AnimEvIn::default();
    inp.start = 1.0;
    inp.end = 2.0;
    inp.events = vec![
        AnimEvent { time: 1.0, sound: None, type_: 9, param: 0.0, text_value: 0.0, resolved: None, data_sound: false },
        AnimEvent { time: 2.0, sound: None, type_: 9, param: 0.0, text_value: 0.0, resolved: None, data_sound: false },
        AnimEvent { time: 1.5, sound: None, type_: 0, param: 0.0, text_value: 0.0, resolved: None, data_sound: false },
    ];
    let trace = anim_events(&inp);
    // time==start excluded, time==end included
    assert_eq!(trace.iter().filter(|t| t.starts_with("fx:9")).count(), 1);
    assert!(trace.iter().any(|t| t == "fx:0"));
    // wrap: start 2, end 1 -> time 0.5 and 2.5 in, 1.5 out
    let mut inp2 = AnimEvIn::default();
    inp2.start = 2.0;
    inp2.end = 1.0;
    inp2.events = vec![
        AnimEvent { time: 0.5, sound: None, type_: 10, param: 0.0, text_value: 0.0, resolved: None, data_sound: false },
        AnimEvent { time: 1.5, sound: None, type_: 10, param: 0.0, text_value: 0.0, resolved: None, data_sound: false },
    ];
    let trace2 = anim_events(&inp2);
    assert_eq!(trace2.iter().filter(|t| t.as_str() == "fx:10").count(), 1);
}

#[test]
fn anim_event_sound_flags() {
    let mut inp = AnimEvIn::default();
    inp.start = 0.0;
    inp.end = 1.0;
    inp.actor_is_player = true;
    inp.player_blocked = false;
    inp.events = vec![AnimEvent {
        time: 0.5,
        sound: Some(SoundIn { flags: 0x40, extra: 0x10, positional: true }),
        type_: 255, param: 3.0, text_value: 0.0, resolved: None, data_sound: false,
    }];
    let trace = anim_events(&inp);
    // flags = 0x200000 | 1 (looping bit6) | 0x40000 | 0x10 | 0x40000100
    let expect = 0x200000u32 | 1 | 0x40000 | 0x10 | 0x40000100;
    assert!(trace.iter().any(|t| t == &format!("play:{}", expect)));
    assert!(trace.iter().any(|t| t == "vol:1")); // type 255 / 255 = 1.0 -> model prints vol bits? see impl: uses "vol:1" for 1.0
}

#[test]
fn animgroup_finalise_kinds() {
    // kind 2: slot1 raised to slot0; slot2 <= slot1 -> slot2 = slot3
    let (warned, trace) = animgroup_finalise(2, [1.0, 0.5, 0.4, 2.0], 0, 0, 0);
    assert!(trace.iter().any(|t| t == "fix:1=1"));
    assert!(trace.iter().any(|t| t == "fix:2=2"));
    assert!(!warned);
    // end <= start warning: kind 0 -> last=1, times[1]=0.5 <= times[0]=1.0
    let (warned2, _) = animgroup_finalise(0, [1.0, 0.5, 0.0, 0.0], 0, 0, 0);
    assert!(warned2);
    // blend conflict
    let (warned3, _) = animgroup_finalise(0, [0.0, 1.0, 0.0, 0.0], 5, 1, 0);
    assert!(warned3);
}

#[test]
fn animgroup_directives() {
    let mut inp = AnimGroupIn::default();
    inp.root_name = "Root".into();
    inp.blocks = vec!["Root".into(), "Root NonAccum".into()];
    inp.keys = vec![KeyIn { text: Some("BlendIn: 5".into()), time: 0.5 }, KeyIn { text: Some("Blend:3".into()), time: 0.5 }];
    let (trace, warned) = animgroup(&inp);
    assert!(trace.iter().any(|t| t == "prio:0->1"));
    assert!(trace.iter().any(|t| t == "blendin:5"));
    assert!(trace.iter().any(|t| t == "blend:3"));
    assert!(!warned);
}

#[test]
fn activate_creature_gates() {
    let mut inp = ActIn::default();
    inp.target_cast = true;
    inp.activator_cast = true;
    inp.process = true;
    // teammate combat -> true with menu 4
    inp.in_combat = true;
    inp.activator_is_player = true;
    inp.teammate = true;
    let (ok, trace) = activate_creature(&inp);
    assert!(ok);
    assert!(trace.iter().any(|t| t == "menu:4:target:1"));
    // dying -> false
    let mut inp2 = ActIn::default();
    inp2.target_cast = true;
    inp2.activator_cast = true;
    inp2.dying = true;
    assert!(!activate_creature(&inp2).0);
    // knock 3, creature type 6 -> falls through to true (no message)
    let mut inp3 = ActIn::default();
    inp3.target_cast = true;
    inp3.activator_cast = true;
    inp3.process = true;
    inp3.knock = 3;
    inp3.creature_type = 6;
    let (ok3, trace3) = activate_creature(&inp3);
    assert!(ok3);
    assert!(!trace3.iter().any(|t| t.starts_with("msg:")));
    // knock 3, type 5 -> message + false
    let mut inp4 = inp3.clone();
    inp4.creature_type = 5;
    let (ok4, trace4) = activate_creature(&inp4);
    assert!(!ok4);
    assert!(trace4.iter().any(|t| t.starts_with("msg:")));
}

#[test]
fn activate_npc_resting_and_dead() {
    let mut inp = ActIn::default();
    inp.target_cast = true;
    inp.activator_cast = true;
    inp.process = true;
    inp.target_is_player = true;
    inp.player_resting = true;
    inp.npc_unk_c1 = true;
    inp.npc_fun6f6ff0 = true;
    inp.clock = 10.0;
    let (ok, trace) = activate_npc(&inp);
    assert!(!ok);
    assert!(trace.iter().any(|t| t == "last-processed:9"));
    // dead + knock 6 -> message false
    let mut inp2 = ActIn::default();
    inp2.target_cast = true;
    inp2.activator_cast = true;
    inp2.process = true;
    inp2.has_health = false;
    inp2.knock = 6;
    assert!(!activate_npc(&inp2).0);
    // plain healthy target, no dialogue item -> gate chain: dialogue branch needs fun3 or non-player activator
    let mut inp3 = ActIn::default();
    inp3.target_cast = true;
    inp3.activator_cast = true;
    inp3.process = true;
    inp3.has_health = true;
    inp3.activator_is_player = true;
    inp3.dialogue_item = true;
    let (ok3, _) = activate_npc(&inp3);
    assert!(ok3);
}

#[test]
fn facegen_load_change() {
    let mut inp = FaceGenIn::default();
    inp.dims = [(1, 2), (1, 1), (1, 1), (1, 1)];
    inp.stored = vec![0.0; 5];
    inp.reads = vec![0.0, 9.0, 0.0, 0.0, 0.0]; // one differing value
    inp.race = (5, Some(5), Some(5));
    inp.hair = (0, None, None);
    inp.eyes = (0, None, None);
    let (changed, _) = facegen_load(&inp);
    assert!(changed);
    let mut inp2 = FaceGenIn::default();
    inp2.dims = [(0, 0); 4];
    inp2.race = (0, None, None);
    inp2.hair = (0, None, None);
    inp2.eyes = (0, None, None);
    assert!(!facegen_load(&inp2).0);
}

#[test]
fn vv74_facegen_sex_byte_integer_compare() {
    // 0055b750: flag bit set (1) vs stream byte 2 -> canon integer compare
    // reports a change; the pre-fix bool-normalised compare did not.
    let mut inp = FaceGenIn::default();
    inp.dims = [(0, 0); 4];
    inp.race = (0, None, None);
    inp.hair = (0, None, None);
    inp.eyes = (0, None, None);
    inp.flags_bit1 = true;
    inp.sex_byte = 2;
    assert!(facegen_load(&inp).0);
    // bit set vs byte 1 -> equal, no change from this element.
    let mut inp2 = FaceGenIn::default();
    inp2.dims = [(0, 0); 4];
    inp2.race = (0, None, None);
    inp2.hair = (0, None, None);
    inp2.eyes = (0, None, None);
    inp2.flags_bit1 = true;
    inp2.sex_byte = 1;
    assert!(!facegen_load(&inp2).0);
}

#[test]
fn vv74_npc_load_hair_colour_float_compare() {
    // 0055b110: colour words 0x01000001 vs 0x01000000 differ as u32 but are
    // the same f32 (16777216.0), so canon reports no change. The pre-fix
    // u32 compare set the change bit 8.
    let mut inp = NpcLoadIn2::default();
    inp.change_flags = 1 << 11;
    inp.hair_col_old = 0x0100_0001;
    inp.hair_col_new = 0x0100_0000;
    let (changed, _) = npc_load2(&inp);
    assert_eq!(changed & 8, 0);
    // A difference visible in f32 still registers.
    let mut inp2 = NpcLoadIn2::default();
    inp2.change_flags = 1 << 11;
    inp2.hair_col_old = 0x0100_0002;
    inp2.hair_col_new = 0x0100_0000;
    let (changed2, _) = npc_load2(&inp2);
    assert_eq!(changed2 & 8, 8);
}

#[test]
fn bnd_eye_swap_shade_kinds() {
    let mut inp = EyeSwapIn::default();
    inp.face_node = true;
    inp.children = vec![("FaceGenEyeLeft".into(), true), ("FaceGenEyeRight".into(), true)];
    inp.texture_loaded = true;
    inp.states = (true, true);
    inp.shade_kinds = (Some(7), Some(11));
    let (trace, outcome) = eye_swap(&inp);
    assert_eq!(outcome, EyeOutcome::FastPath);
    assert!(trace.iter().any(|t| t == "set-tex:both"));
    let mut inp2 = inp.clone();
    inp2.shade_kinds = (Some(6), Some(11));
    let (_, outcome2) = eye_swap(&inp2);
    assert_eq!(outcome2, EyeOutcome::NewProperty);
    // only left eye found -> no texture work, but hide-by-name still runs
    let mut inp3 = inp.clone();
    inp3.children = vec![("FaceGenEyeLeft".into(), true)];
    inp3.by_name = (true, false);
    let (trace3, outcome3) = eye_swap(&inp3);
    assert_eq!(outcome3, EyeOutcome::NoPair);
    assert!(trace3.iter().any(|t| t == "hide:left"));
}

#[test]
fn vv74_eye_swap_new_property_falls_through_to_hide() {
    // 00559110 (1): after the new-texturing-property path canon falls
    // through to the hide-by-name section; the pre-fix port returned
    // NewProperty without hiding.
    let mut inp = EyeSwapIn::default();
    inp.face_node = true;
    inp.children = vec![("FaceGenEyeLeft".into(), true), ("FaceGenEyeRight".into(), true)];
    inp.texture_loaded = true;
    inp.states = (false, false); // no lighting fast path
    inp.by_name = (true, true);
    let (trace, outcome) = eye_swap(&inp);
    assert_eq!(outcome, EyeOutcome::NewProperty);
    assert!(trace.iter().any(|t| t == "property:new"));
    assert!(trace.iter().any(|t| t == "hide:left"));
    assert!(trace.iter().any(|t| t == "hide:right"));
}

#[test]
fn vv74_eye_swap_last_name_match_wins() {
    // 00559110 (2): a later same-named non-geometry child clears the eye
    // pointer in canon; the pre-fix port only ever set the flags.
    let mut inp = EyeSwapIn::default();
    inp.face_node = true;
    inp.children = vec![
        ("FaceGenEyeLeft".into(), true),
        ("FaceGenEyeRight".into(), true),
        ("FaceGenEyeLeft".into(), false),
    ];
    inp.texture_loaded = true;
    inp.by_name = (true, false);
    let (trace, outcome) = eye_swap(&inp);
    assert_eq!(outcome, EyeOutcome::NoPair);
    assert!(!trace.iter().any(|t| t.starts_with("texture:")));
    assert!(trace.iter().any(|t| t == "hide:left"));
}

#[test]
fn head_attach_clone_gate() {
    let mut inp = HeadAttachIn::default();
    inp.gate = true;
    inp.input_present = true;
    inp.global_present = true;
    inp.source_root = true;
    inp.skeleton = true;
    inp.model_a = Some(ModelIn { refcount: 1, children: vec![] });
    let (trace, _) = head_attach(&inp);
    assert!(trace.iter().any(|t| t == "attach:first"));
    let mut inp2 = inp.clone();
    inp2.model_a = Some(ModelIn { refcount: 2, children: vec![] });
    let (trace2, _) = head_attach(&inp2);
    assert!(trace2.iter().any(|t| t == "clone:first"));
}

#[test]
fn head_packet_scan() {
    let mut inp = HeadPacketIn::default();
    inp.object_present = true;
    inp.global_present = true;
    inp.node_found = true;
    inp.current_present = true;
    inp.current_ready = false;
    inp.children = vec![
        ChildScan { has_node: true, key_name: Some("ABCDxxxx".into()), attach_ok: false },
        ChildScan { has_node: true, key_name: Some("abcdyyyy".into()), attach_ok: true },
    ];
    inp.pattern = "ABCD".into();
    let (_, ready) = head_packet(&inp);
    assert!(ready); // second child matches case-insensitively and attaches
}

