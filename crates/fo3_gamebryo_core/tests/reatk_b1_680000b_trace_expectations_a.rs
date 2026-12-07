//! トレース期待値 A（m01–m03、正典本体トレースから先に確定）。
use fo3_gamebryo_core::reatk_b1_680000b::m01::*;
use fo3_gamebryo_core::reatk_b1_680000b::m02::*;
use fo3_gamebryo_core::reatk_b1_680000b::m03::*;
use fo3_gamebryo_core::reatk_b1_680000b::Log;

#[test]
fn exit_writes_both_settings_then_restart_msg() {
    let mut log: Log = Vec::new();
    let f = settings_exit(Some(0x400000), &mut log);
    assert_eq!(f, Some(0));
    assert_eq!(log, ["write_renderer", "write_ini", "os_call", "restart_msg"]);
    let mut log2: Log = Vec::new();
    assert_eq!(settings_exit(Some(0), &mut log2), Some(0));
    assert_eq!(log2.len(), 3);
    let mut log3: Log = Vec::new();
    assert_eq!(settings_exit(None, &mut log3), None);
    assert_eq!(log3.len(), 3);
}

#[test]
fn iface_register_branch_by_bit0() {
    let mut log: Log = Vec::new();
    iface_register(false, 0, &mut log);
    assert!(log.is_empty());
    iface_register(true, 1, &mut log);
    assert_eq!(log, ["reg_fc4", "call_2000_3"]);
    let mut log2: Log = Vec::new();
    iface_register(true, 0, &mut log2);
    assert_eq!(log2, ["reg_fc4", "call_1000_1"]);
}

#[test]
fn menu_handler_flag14_sets_8000_clears_4000() {
    let mut inp = Menu811b0In::default();
    inp.m178_check = true;
    inp.flags_mask = 1 << 14;
    inp.m1a0 = 0x4000;
    let (r, st) = menu_handler_811b0(&inp, &mut Vec::new());
    assert!(r);
    assert_eq!(st.m1a0, 0x8000);
}

#[test]
fn menu_handler_requires_m178_check() {
    let mut inp = Menu811b0In::default();
    inp.flags_mask = 1 << 14;
    let (r, _) = menu_handler_811b0(&inp, &mut Vec::new());
    assert!(!r);
}

#[test]
fn menu_handler_flag15_paths() {
    let mut inp = Menu811b0In::default();
    inp.m178_check = true;
    inp.flags_mask = 1 << 15;
    inp.m1ac_present = true;
    inp.m1ac_check = true;
    inp.m1a0 = 0x8000;
    let mut log: Log = Vec::new();
    let (r, st) = menu_handler_811b0(&inp, &mut log);
    assert!(r);
    assert_eq!(st.m1a0, 0);
    assert_eq!(log, ["call_67c5a0_1"]);
    inp.m1ac_check = false;
    inp.global_check = false;
    let mut log2: Log = Vec::new();
    menu_handler_811b0(&inp, &mut log2);
    assert_eq!(log2, ["call_6809b0"]);
}

#[test]
fn menu_handler_flag20_failure_clears() {
    let mut inp = Menu811b0In::default();
    inp.m178_check = true;
    inp.flags_mask = 1 << 20;
    inp.tile_alpha_check = false;
    inp.m1a0 = 0x100000;
    let mut log: Log = Vec::new();
    let (r, st) = menu_handler_811b0(&inp, &mut log);
    assert!(r);
    assert_eq!(st.m1a0, 0);
    assert_eq!(log, ["call_67eea0", "call_67e0f0"]);
}

#[test]
fn menu_handler_slider_and_counter() {
    let mut inp = Menu811b0In::default();
    inp.m178_check = true;
    inp.list_ready = true;
    inp.slider_value = 10.0;
    inp.m1a4 = 4.0;
    inp.list_start = 100.0;
    inp.gate = true;
    inp.counter = 0x1f4;
    inp.d710 = true;
    inp.m54_value = 100.0;
    let mut log: Log = Vec::new();
    let (r, st) = menu_handler_811b0(&inp, &mut log);
    assert!(r);
    assert_eq!(st.m1a4, 10.0);
    assert_eq!(st.slider_call, Some((104, 110)));
    assert_eq!(st.counter, (0, 0));
    assert_eq!(log, ["fade_m54"]);
}

#[test]
fn drain_list_loops_until_done() {
    let mut log: Log = Vec::new();
    let mut seq = [false, false, true].into_iter();
    let mut flags = 0x40000u32;
    drain_list(true, false, &mut flags, &mut || seq.next().unwrap(), &mut log);
    assert_eq!(log, ["call_6809b0", "call_67d800", "call_6809b0"]);
    assert_eq!(flags, 0);
    let mut log2: Log = Vec::new();
    drain_list(false, false, &mut 0, &mut || false, &mut log2);
    assert!(log2.is_empty());
}

#[test]
fn t_gamepad_tile_update() {
    let mut log: Log = Vec::new();
    let b = gamepad_tile_update(true, 1, true, true, &mut log);
    assert_eq!(b, Some(1));
    assert_eq!(log, ["set_1009", "call_6809b0"]);
    let mut log2: Log = Vec::new();
    assert_eq!(gamepad_tile_update(false, 1, true, true, &mut log2), None);
    assert!(log2.is_empty());
}

// ---- m02 ----

#[test]
fn menu_setup_flags_main_mode() {
    let mut inp = Menu81540In::default();
    inp.main = true;
    inp.mode = true;
    let out = menu_setup_81540(&inp, &mut Vec::new());
    assert_eq!(out.flags & 1, 1);
    assert_eq!(out.flags & 4, 4);
    assert_eq!(out.flags & 0x10, 0x10);
    assert_eq!(out.flags & 0x80, 0);
}

#[test]
fn menu_setup_flags_sub() {
    let mut inp = Menu81540In::default();
    inp.has_global = true;
    let out = menu_setup_81540(&inp, &mut Vec::new());
    assert_eq!(out.flags & 1, 0);
    assert_eq!(out.flags & 0x80000, 0x80000);
    assert_eq!(out.flags & 0x80, 0x80);
}

#[test]
fn menu_setup_option_disabled_rules() {
    let mut inp = Menu81540In::default();
    inp.main = true;
    inp.mode = false;
    inp.found = false;
    inp.save_mgr_present = false;
    inp.count_first = 2;
    inp.count_second = 1;
    inp.options = vec![
        Opt81540 { callback: CB_6808D0, value: 0b10 },
        Opt81540 { callback: CB_67F8A0, value: 0b10 },
        Opt81540 { callback: 0x1234, value: 0b100 },
    ];
    let mut log: Log = Vec::new();
    let out = menu_setup_81540(&inp, &mut log);
    // 1件目: (main&&mode)=false, (!main&&!found)=false → not disabled, main&&bit1 → first
    // 2件目: !found → disabled, bit1 → first, disabled なので channel 0
    // 3件目: bit2 → second
    assert_eq!(out.tiles.len(), 3);
    assert_eq!(out.tiles[0], Some((List81540::First, false)));
    assert_eq!(out.tiles[1], Some((List81540::First, true)));
    assert_eq!(out.tiles[2], Some((List81540::Second, false)));
    assert_eq!(out.unk1c0, Some(0));
    assert_eq!(out.unk1bc, Some(1));
    assert_eq!((out.count_first, out.count_second), (2, 1));
}

#[test]
fn anim_update_683550_high_flag_early_return() {
    let mut st = Anim683550 { flags: 0x20000, ..Default::default() };
    let mut inp = Anim683550In::default();
    inp.root_value = 999.0;
    anim_update_683550(&mut st, &inp, &mut Vec::new());
    assert_eq!(st.flags & 0x20000, 0);
}

#[test]
fn anim_update_683550_mode_msg() {
    let mut st = Anim683550::default();
    let mut inp = Anim683550In::default();
    inp.mode = 1;
    inp.active = 1;
    inp.first_present = true;
    let mut log: Log = Vec::new();
    anim_update_683550(&mut st, &inp, &mut log);
    assert_eq!(st.flags & 0x400, 0x400);
    assert!(log.contains(&"msg_619700"));
    assert!(log.contains(&"set_first"));
}

#[test]
fn t_action_select_6842a0() {
    let mut log: Log = Vec::new();
    assert!(action_select_6842a0(true, 10, true, &mut log));
    assert_eq!(log, ["select_9", "sound_ok"]);
    assert!(!action_select_6842a0(true, 9, true, &mut Vec::new()));
    assert!(!action_select_6842a0(false, 10, true, &mut Vec::new()));
}

#[test]
fn t_slider_sync_6847f0() {
    let mut cur = 5u32;
    let mut log: Log = Vec::new();
    slider_sync_6847f0(9, &mut cur, &mut log);
    assert_eq!(cur, 9);
    assert_eq!(log, ["effect_pos"]);
    slider_sync_6847f0(3, &mut cur, &mut log);
    assert_eq!(cur, 3);
    assert_eq!(log, ["effect_pos", "effect_neg"]);
    slider_sync_6847f0(3, &mut cur, &mut log);
    assert_eq!(log.len(), 2);
}

#[test]
fn item_title_6849e0_math() {
    let mut log: Log = Vec::new();
    let fin = item_title_6849e0(2.0, 5.0, 3.0, &mut |r| r * 10.0, &mut log);
    // VV-91: 正典の書込値は結果 + 1.0
    assert_eq!(fin, 11.0);
    assert_eq!(log[0], "title_fa3");
    assert_eq!(log[log.len() - 1], "second_one");
}

// ---- m03 ----

#[test]
fn quest_stats_logs() {
    let mut log: Log = Vec::new();
    quest_stats_684ff0(Some((true, Some(42.9))), None, &mut log);
    assert_eq!(log, ["stat_10", "list_fill"]);
    let mut log2: Log = Vec::new();
    quest_stats_684ff0(None, Some((true, Some(7.0))), &mut log2);
    assert_eq!(log2, ["stat_17", "list_fill"]);
}

#[test]
fn select_tile_case1() {
    let mut st = StatsMenuState::default();
    let mut inp = SelectTileIn::default();
    inp.mode = 1;
    inp.list_hit = true;
    inp.tile_value = 8;
    let mut log: Log = Vec::new();
    select_tile_6860c0(&mut st, &inp, &mut log);
    assert_eq!(st.cur[1], 8);
    assert_eq!(log, ["effect_pos", "show_item"]);
}

#[test]
fn select_tile_case0_switch() {
    let mut st = StatsMenuState::default();
    let mut inp = SelectTileIn::default();
    inp.mode = 0;
    inp.tile_fac = 3.0;
    inp.tile_value = 2;
    inp.unk30 = true;
    inp.next_cat = 4;
    let mut log: Log = Vec::new();
    select_tile_6860c0(&mut st, &inp, &mut log);
    assert_eq!(st.active, 4);
    assert_eq!(log, ["effect_pos", "deactivate", "activate", "sound", "call_685b10"]);
}

#[test]
fn refresh_6862b0_and_tick_6862f0() {
    let mut log: Log = Vec::new();
    maybe_refresh_6862b0(1, false, false, 3, &mut log);
    assert_eq!(log, ["call_685b10"]);
    let mut log2: Log = Vec::new();
    maybe_refresh_6862b0(1, false, false, 6, &mut log2);
    assert!(log2.is_empty());

    let mut st = TickOwner { pending: true, ready: true };
    let mut deadline = 100u32;
    let mut log3: Log = Vec::new();
    tick_owner_6862f0(&mut st, true, true, 150, &mut deadline, 0.5, false, &mut log3);
    assert!(!st.pending);
    assert_eq!(deadline, 650);
    assert_eq!(log3, ["call_6843b0", "call_685b10"]);
}

#[test]
fn t_set_mode_6867b0() {
    let mut log: Log = Vec::new();
    assert!(set_mode_6867b0(1, 0, true, &mut log));
    assert_eq!(log, ["call_685b10", "set_1004"]);
    assert!(!set_mode_6867b0(3, 0, false, &mut Vec::new()));
    assert!(!set_mode_6867b0(-1, 0, false, &mut Vec::new()));
    assert!(!set_mode_6867b0(0, 0, false, &mut Vec::new()));
}

#[test]
fn t_add_entry_686800() {
    let mut inp = AddEntryIn::default();
    inp.menu_present = true;
    inp.unk018_present = true;
    inp.tile_has_faa = true;
    inp.node_values = vec![false, true];
    let mut log: Log = Vec::new();
    let out = add_entry_686800(&mut inp, &mut log);
    assert!(out.placed);
    assert_eq!(out.fac_value, Some(0));
    assert!(!log.contains(&"set_faa"));
    let mut inp2 = AddEntryIn::default();
    let out2 = add_entry_686800(&mut inp2, &mut Vec::new());
    assert!(!out2.placed);
}

#[test]
fn stats_localize_english_early() {
    let mut log: Log = Vec::new();
    stats_localize_688e30("ENGLISH", &mut log);
    assert_eq!(log.len(), 4);
    let mut log2: Log = Vec::new();
    stats_localize_688e30("JAPANESE", &mut log2);
    // VV-91: 正典の件数は 5タブ + 2副タブ + root 2件 + 子 7件
    assert_eq!(log2.len(), 4 + 7 + 2 + 7);
}
