//! Trace expectations written from the canon bodies BEFORE the implementations.
//! 006fcb20 / 006fc210 / 006ff2a0.
use fo3_gamebryo_core::reatk_b1_6e0000d4::m01::*;
use fo3_gamebryo_core::reatk_b1_6e0000d4::m02::*;
use fo3_gamebryo_core::reatk_b1_6e0000d4::m03::*;

#[test]
fn fcb20_no_obj_returns_ff() {
    let inp = IdleGroupIn { obj: false, fallback_obj: false, flags: 0, has_process: false,
        proc_busy: false, proc_state: false, ref_level: None, get_mode: true,
        f7110: false, unk0f8: false, is_player: false, player_field: false };
    assert_eq!(idle_group(&inp, 0, 0, false, &[], |_, _, _, _| 7, |id, _| id), 0xff);
}

#[test]
fn fcb20_mode_priority_and_level() {
    // flags 0x800 wins over 0x2000/0x400 -> mode 2; ref present + target!=0 -> force, level from table.
    let inp = IdleGroupIn { obj: true, fallback_obj: false, flags: 0x800 | 0x2000 | 0x400,
        has_process: true, proc_busy: false, proc_state: true, ref_level: Some(3), get_mode: true,
        f7110: false, unk0f8: false, is_player: false, player_field: false };
    let mut seen = (0, 0, 0, false);
    let out = idle_group(&inp, 0x10, 5, false, &[0, 0, 0, 9], |m, l, k, s| { seen = (m, l, k, s); 42 }, |id, _| id + 1);
    assert_eq!(seen, (2, 9, 0x10, true)); // level = table[3] supplied as 9 via level_table closure path
    assert_eq!(out, 43);
}

#[test]
fn fcb20_direct_forces_level1() {
    let inp = IdleGroupIn { obj: true, fallback_obj: false, flags: 0x400, has_process: false,
        proc_busy: false, proc_state: false, ref_level: None, get_mode: true,
        f7110: false, unk0f8: false, is_player: false, player_field: false };
    let mut seen = (0, 0, 0, false);
    let out = idle_group(&inp, 1, -1, true, &[], |m, l, k, s| { seen = (m, l, k, s); 3 }, |id, _| id);
    assert_eq!(seen, (1, 1, 1, false));
    assert_eq!(out, 3);
}

#[test]
fn fcb20_target_minus1_no_ref_no_force() {
    let inp = IdleGroupIn { obj: true, fallback_obj: false, flags: 0, has_process: true,
        proc_busy: false, proc_state: false, ref_level: Some(2), get_mode: true,
        f7110: false, unk0f8: false, is_player: false, player_field: false };
    let mut seen = (0, -99, 0, false);
    idle_group(&inp, 2, -1, false, &[], |m, l, k, s| { seen = (m, l, k, s); 0 }, |id, _| id);
    assert_eq!(seen.1, 0); // no force/direct: level stays 0
}

fn sobj(name: &str, v0: u32) -> SoundObj { SoundObj { name: Some(name.to_string()), settings_v0: v0 } }

#[test]
fn fc210_material_path_plays_in_range_only() {
    // range = ((v0>>8) as u8)*100 ; v0 = 1<<8 -> range 100. dist from ref = 50 -> plays; second range 0 -> no.
    let ev = Event { first: Some(sobj("a", 1 << 8)), second: Some(sobj("b", 0)) };
    let grp = Group { events: vec![(7, ev)] };
    let inp = SoundIn { p60_flag: false, pos: [50.0, 0.0, 0.0], actor_is_player: false,
        player_pos: [0.0; 3], ref_pos: [0.0; 3], event_id: 7,
        material: Some(grp.clone()), actor: None, global_fallback: None };
    let plays = play_sounds(&inp);
    assert_eq!(plays.len(), 1);
    assert_eq!(plays[0].name, "a");
    assert_eq!(plays[0].pos, [50.0, 0.0, 0.0]);
}

#[test]
fn fc210_no_material_no_actor_returns() {
    let inp = SoundIn { p60_flag: false, pos: [0.0; 3], actor_is_player: false,
        player_pos: [0.0; 3], ref_pos: [0.0; 3], event_id: 7,
        material: None, actor: None, global_fallback: None };
    assert!(play_sounds(&inp).is_empty());
}

#[test]
fn fc210_player_pos_and_flag_extra_event() {
    let ev = Event { first: Some(sobj("a", 2 << 8)), second: None };
    let grp = Group { events: vec![(7, ev.clone()), (4, ev)] };
    let inp = SoundIn { p60_flag: true, pos: [9.0; 3], actor_is_player: true,
        player_pos: [1.0, 2.0, 3.0], ref_pos: [0.0; 3], event_id: 7,
        material: Some(grp), actor: None, global_fallback: None };
    let plays = play_sounds(&inp);
    // dist = 0 (player branch), both event 7 first and flag event 4 first play at player pos.
    assert_eq!(plays.len(), 2);
    assert!(plays.iter().all(|p| p.pos == [1.0, 2.0, 3.0]));
}

#[test]
fn ff2a0_sequence_tracking_and_resets() {
    let mut anim = Anim { seq: [Some(10), Some(11), Some(12), Some(13), None, None, None, Some(17)],
        groups: [5, 0, 0x50, 0, 0, 0, 0, 0] };
    let mut log: Vec<String> = Vec::new();
    let seq = process_anim(&mut anim, Some(11), 5, |g| g as i32, &mut log);
    assert!(seq); // animation == seq[1]
    // group0 == idle(5): no reset0; reset1 always; type(0x50)=80 < 0xab so reset2; reset3; reset7.
    assert_eq!(log, vec!["reset1", "reset2", "reset3", "reset7"]);
}

#[test]
fn ff2a0_type_in_ad_range_skips_reset2_and_idle_fill() {
    let mut anim = Anim { seq: [None, None, None, None, None, None, None, None],
        groups: [9, 0, 0xac, 0, 0, 0, 0, 0] };
    let mut log: Vec<String> = Vec::new();
    let seq = process_anim(&mut anim, None, 9, |g| g as i32, &mut log);
    assert!(!seq);
    // group0 (9) == idle (9): no reset0. Type 0xac is inside 0xab..=0xad: no reset2.
    assert_eq!(log, vec!["reset1", "reset3", "reset7", "set_idle0"]);
}
