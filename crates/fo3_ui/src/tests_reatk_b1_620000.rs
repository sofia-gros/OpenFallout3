use crate::g1a::*;
use crate::g1b::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1e::*;
use crate::g1f::*;
use crate::g1g::*;
use crate::g1h::*;

#[test]
fn pred21140_paths() {
    let base = Pred21140 { has_link: true, early: false, late: false, set_flag: 1, has_tile: true, tile_field: 5, link_field: 5 };
    assert!(!pred_00621140(&base));
    let s2 = Pred21140 { set_flag: 0, ..base };
    assert!(pred_00621140(&s2));
    let s3 = Pred21140 { early: true, late: true, ..base };
    assert!(pred_00621140(&s3));
    let s4 = Pred21140 { has_link: false, ..base };
    assert!(!pred_00621140(&s4));
}

#[test]
fn bnd_pred21140_flag_zero_and_negative() {
    let neg = Pred21140 { has_link: true, early: false, late: false, set_flag: -1, has_tile: true, tile_field: 5, link_field: 5 };
    assert!(pred_00621140(&neg));
    let zero_field = Pred21140 { tile_field: 0, ..neg };
    assert!(!pred_00621140(&zero_field));
}

#[test]
fn pages_cases() {
    let out = pages_0063dce0(100.0, 40.0, 10.0, true, true, |x| x.ceil());
    assert_eq!(out.pages, 7);
    assert_eq!(out.step_write, Some(10.0));
    assert_eq!(out.highlighted_write, Some(7));
    let out2 = pages_0063dce0(40.0, 40.0, 10.0, true, true, |x| x.ceil());
    assert_eq!(out2.pages, 1);
    assert_eq!(out2.step_write, None);
    let out3 = pages_0063dce0(0.0, 40.0, 10.0, true, false, |x| x.ceil());
    assert_eq!(out3.pages, 1);
}

#[test]
fn bnd_pages_floor_two() {
    // total just above height, ceil yields 0 -> pages floor 2, step = total-height
    let out = pages_0063dce0(41.0, 40.0, 0.0, true, false, |x| x.ceil());
    assert_eq!(out.pages, 2);
    assert_eq!(out.step_write, Some(1.0));
}

#[test]
fn timed_pair() {
    let mut nows = vec![10.0f64, 10.0].into_iter();
    let mut now = move || nows.next().unwrap();
    assert_eq!(timed_00634e60(0xc, &mut now, 0.5, 2.0, 3.5), Some(0.5));
    let mut nows2 = vec![10.0f64, 10.0].into_iter();
    let mut now2 = move || nows2.next().unwrap();
    assert_eq!(timed_00634e60(0xb, &mut now2, 0.5, 2.0, 3.5), None);
    let mut nows3 = vec![10.0f64, 10.0].into_iter();
    let mut now3 = move || nows3.next().unwrap();
    let out = timed_00634eb0(12, &mut now3, 0.5, 2.0, 0.0, 3.0, 2.0, 7.0);
    assert_eq!(out.writes.len(), 3);
    assert_eq!(out.writes[0], (0x1009, 7.0));
    assert_eq!(out.writes[2], (0x1009, 0.0));
    let mut nows4 = vec![10.0f64, 10.0].into_iter();
    let mut now4 = move || nows4.next().unwrap();
    assert!(timed_00634eb0(11, &mut now4, 0.5, 2.0, 0.0, 3.0, 2.0, 7.0).writes.is_empty());
}

#[test]
fn ref322_cases() {
    let ok = Ref322 { has_base: true, has_component: false, component_ok: false, v94: false, host_pred: false, has_name: true, name_ok: true, type_id: 0x10, flag100: 0, flag_a0: 0 };
    assert!(!pred_006322c0(&ok));
    let t28 = Ref322 { type_id: 0x28, flag100: 0x80, ..ok };
    assert!(pred_006322c0(&t28));
    let t28b = Ref322 { type_id: 0x28, flag100: 0x7f, ..ok };
    assert!(!pred_006322c0(&t28b));
    let t29 = Ref322 { type_id: 0x29, flag_a0: 0x02, ..ok };
    assert!(pred_006322c0(&t29));
    let t2e = Ref322 { type_id: 0x2e, ..ok };
    assert!(pred_006322c0(&t2e));
    let nobase = Ref322 { has_base: false, ..ok };
    assert!(pred_006322c0(&nobase));
}

#[test]
fn f670_scan() {
    let mut entries: [EntryF670; 46] = [EntryF670 { has_value: false, trait_check: false, trait_fac: 0.0, trait_1004: 0.0 }; 46];
    entries[45] = EntryF670 { has_value: true, trait_check: true, trait_fac: 3.0, trait_1004: 4.0 };
    assert_eq!(find_0063f670(&entries, 3.0, 4.0), Some(45));
    assert_eq!(find_0063f670(&entries, 9.0, 4.0), None);
    entries[0] = EntryF670 { has_value: true, trait_check: true, trait_fac: 3.0, trait_1004: 4.0 };
    assert_eq!(find_0063f670(&entries, 3.0, 4.0), Some(0));
}

#[test]
fn tile35be0_cases() {
    let out = tile_00635be0(true, true, Some([1, 2, 3, 4]), 3, 10, 11);
    assert!(out.clears.is_empty());
    assert!(!out.counter_incremented);
    assert!(out.refreshed);
    let out2 = tile_00635be0(true, true, Some([1, 2, 3, 4]), 9, 10, 11);
    assert_eq!(out2.clears, vec![10, 11]);
    let out3 = tile_00635be0(false, false, None, 9, 10, 11);
    assert!(out3.clears.is_empty());
    assert!(out3.refreshed);
}

#[test]
fn bnd_blink_strict_greater() {
    let mut st = BlinkState { next: 100, has_blink: true, blink_field: 1.0, adopted: false };
    assert_eq!(blink_00636bd0(&mut st, 100, 50.0), None);
    assert_eq!(blink_00636bd0(&mut st, 101, 50.0), Some(0.0));
    assert_eq!(st.next, 151);
    let mut st2 = BlinkState9a0 { next: 0, has_blink: true, blink_field: 0.0, adopted: false };
    assert_eq!(blink_0063f9a0(&mut st2, 4, true, 10, 5.0), None);
    assert_eq!(blink_0063f9a0(&mut st2, 4, false, 10, 5.0), Some(1.0));
    let mut st3 = BlinkState { next: 0, has_blink: false, blink_field: 0.0, adopted: false };
    assert_eq!(blink_00636bd0(&mut st3, 10, 5.0), None);
    assert!(st3.adopted);
}

#[test]
fn filter_af0_cases() {
    let items = vec![
        ItemAf0 { data: 1, is_selected_tile: true, tile_index_trait: 0.0 },
        ItemAf0 { data: 2, is_selected_tile: false, tile_index_trait: 1.0 },
        ItemAf0 { data: 3, is_selected_tile: false, tile_index_trait: 2.0 },
    ];
    let pred = |d: i32| d == 1;
    let out = filter_00633af0(&items, Some(&pred), Some(0), &|_| None, 2);
    assert_eq!(out.hidden_count, 1);
    assert_eq!(out.count, 2);
    assert_eq!(out.writes[0], (0, -1.0));
    assert_eq!(out.writes[1], (1, 0.0));
    assert_eq!(out.selected, Some(1));
}

#[test]
fn bnd_filter_no_hidden_selected() {
    let items = vec![ItemAf0 { data: 1, is_selected_tile: false, tile_index_trait: 0.0 }];
    let out = filter_00633af0(&items, None, None, &|_| None, 1);
    assert_eq!(out.count, 1);
    assert_eq!(out.hidden_count, 0);
    assert_eq!(out.selected, None);
}

#[test]
fn scroll_f020_cases() {
    let s = ScrollF020 { content_y: -5.0, content_h: 100.0, content_index: -1.0, viewport_h: 50.0, control_value: 3.0, stuck: false };
    let out = scroll_0062f020(&s, true);
    assert!(out.steps.is_empty());
    assert!(out.notified);
    let s2 = ScrollF020 { content_index: 0.0, stuck: true, ..s };
    let out2 = scroll_0062f020(&s2, true);
    assert_eq!(out2.steps, vec![2.0]);
    let s3 = ScrollF020 { viewport_h: 0.0, ..s };
    assert!(!scroll_0062f020(&s3, true).notified);
}

#[test]
fn nav_cases() {
    assert_eq!(nav_delta(2, None, |x| x), 1);
    assert_eq!(nav_delta(1, None, |x| x), -1);
    assert_eq!(nav_delta(15, None, |x| x), 0);
    assert_eq!(nav_delta(15, Some((100.0, 10.0)), |x| x.round()), -10);
    assert_eq!(nav_delta(16, Some((100.0, 10.0)), |x| x.round()), 10);
    let items = vec![
        NavItem { index_trait: 0.0, enabled: true },
        NavItem { index_trait: 1.0, enabled: false },
        NavItem { index_trait: 2.0, enabled: true },
    ];
    let get = |i: i32| if (0..3).contains(&i) { Some(i as usize) } else { None };
    let found = nav_0062f2f0(2, None, true, 3, Some(0), &items, &get, |x| x);
    assert_eq!(found, Some(2));
    let none = nav_0062f2f0(0, None, true, 3, Some(0), &items, &get, |x| x);
    assert_eq!(none, None);
}

#[test]
fn bnd_nav_clamp_max() {
    let items = vec![
        NavItem { index_trait: 0.0, enabled: true },
        NavItem { index_trait: 1.0, enabled: true },
    ];
    let get = |i: i32| if (0..2).contains(&i) { Some(i as usize) } else { None };
    let found = nav_0062f2f0(2, None, true, 2, Some(1), &items, &get, |x| x);
    assert_eq!(found, None);
}

#[test]
fn fill35220_cases() {
    let out = fill_00635220(0, true);
    assert_eq!(out.writes[0], (0x1004, 1.0));
    assert_eq!(out.writes[1], (0x1007, 1.0));
    let out2 = fill_00635220(1 | 2, true);
    assert_eq!(out2.writes[0], (0x1004, 0.0));
    assert_eq!(out2.writes[1], (0x1007, 0.0));
    assert_eq!(out2.writes[3], (0x100a, 0.0));
}

#[test]
fn entry38dc0_cases() {
    let out = entry_00638dc0(true, Some((true, 4, "n")), "p:", "g").unwrap();
    assert_eq!(out.state, 2);
    assert!(out.seen_cleared);
    assert_eq!(out.text, "p:n");
    let out2 = entry_00638dc0(true, None, "p:", "g").unwrap();
    assert_eq!(out2.text, "p:g");
    assert_eq!(out2.state, 1);
    let out3 = entry_00638dc0(true, Some((false, 4, "n")), "p:", "g").unwrap();
    assert!(!out3.show);
    assert!(entry_00638dc0(false, None, "p:", "g").is_none());
}

#[test]
fn add_item_cases() {
    let cfg = cfg_006380f0();
    let inp = AddIn { guard_ok: true, faa_is_zero: true, has_extra: false, index: 0, flags: 1, count: 0, list_len_after: 1, visible_trait: 1.0 };
    let out = add_item(&cfg, &inp);
    assert!(out.created);
    assert_eq!(out.writes[0], (0xfaa, -1.0));
    assert_eq!(out.writes[1], (0xfac, 0.0));
    assert_eq!(out.new_count, 1);
    assert!(out.clip_seq);
    assert_eq!(out.after_b, Some(AfterB::LayoutScroll));
    let inp2 = AddIn { index: 3, list_len_after: 2, ..inp };
    let out2 = add_item(&cfg, &inp2);
    assert!(out2.inserted_at);
    assert!(!out2.clip_seq);
    assert_eq!(out2.new_count, 0);
    let inp3 = AddIn { guard_ok: false, ..inp };
    assert!(!add_item(&cfg, &inp3).created);
}

#[test]
fn bnd_add_item_visible_zero() {
    let cfg = cfg_00636250(9.0);
    let inp = AddIn { guard_ok: true, faa_is_zero: true, has_extra: true, index: 0, flags: 0, count: 5, list_len_after: 1, visible_trait: 0.0 };
    let out = add_item(&cfg, &inp);
    assert!(!out.clip_seq);
    assert_eq!(out.writes[0], (0xfaa, 9.0));
    assert_eq!(out.new_count, 6);
}

#[test]
fn walk_a4e0_cases() {
    let get = |i: i32| if i < 2 { Some(i * 10) } else { None };
    let out = walk_0062a4e0(true, true, true, 1, true, &get, None, false, &|_| 1, true);
    assert!(out.entered);
    assert_eq!(out.calls.len(), 2);
    assert!(out.cleanup);
    assert_eq!(out.flags & 1, 1);
    let out2 = walk_0062a4e0(false, true, true, 0, false, &get, None, false, &|_| 1, false);
    assert!(!out2.entered);
}

#[test]
fn cursor_cases() {
    let inp = CursorIn { sw: 800.0, sh: 600.0, default_w: 1280.0, default_h: 720.0, node_pos: [0.0; 3], nx: 0.5, ny: 0.5, prev_static: [0.0; 3], screen: [0.0; 3], tile_fad: 2.0, const_480: 0.0, const_e8: 0.5, host_mode: true, flag7d: false, mode: 0, seam_sw2: 800.0, seam_mh2: 600.0 };
    let out = cursor_00620590(&inp);
    assert!((out.world[0] - 0.0).abs() < 0.01);
    let inp2 = CursorIn { mode: 2, host_mode: false, ..inp };
    let out2 = cursor_00620590(&inp2);
    assert!(out2.showed || out2.flag_ed);
}

#[test]
fn menu_size_helpers() {
    assert_eq!(menu_width(800.0, 600.0, 1280.0), (800.0f32 / 600.0 * 960.0));
    assert_eq!(menu_width(600.0, 800.0, 1280.0), 1280.0);
    assert_eq!(menu_height(600.0, 800.0, 720.0), (800.0f32 / 600.0 * 1280.0));
    assert_eq!(menu_height(800.0, 600.0, 720.0), 720.0);
}

#[test]
fn dual_cases() {
    let out = dual_00633290(0, false, None, false, false);
    assert_eq!(out.selected, Some(false));
    let out2 = dual_00633290(18, false, Some(true), false, true);
    assert!(out2.global_set);
    let out3 = dual_0063ab60(15, true, 4, Some(true), true);
    assert!(out3.events.iter().any(|e| e == "tile9_1004:2"));
    let out4 = dual_0063ab60(14, true, 4, None, false);
    assert!(out4.events.is_empty());
}

#[test]
fn page_cases() {
    let inp = PageIn { rate_in: 0, has_cursor: false, source_text_len: 0, tile_e_fbc: 10.0, tile_d_fb0: 100.0, line_height: 20.0, layout_count: 3, text_len: 10 };
    let out = page_00638b80(&inp);
    assert_eq!(out.rate, 1000);
    assert_eq!(out.rows, 6);
    assert_eq!(out.advance, 3);
    assert!(!out.cursor_cleared);
    let inp2 = PageIn { rate_in: 3, layout_count: 10, ..inp };
    let out2 = page_00638b80(&inp2);
    assert_eq!(out2.rate, 333);
    assert!(out2.cursor_cleared);
}

#[test]
fn build_cases() {
    let out = build_006365c0(false, 10, &[1, 2], &|av| av * 10);
    assert_eq!(out.points, 3);
    assert_eq!(out.total, 28);
    let out2 = build_006365c0(true, 10, &[1], &|av| av);
    assert_eq!(out2.points, 10);
    assert_eq!(out2.total, 0);
    let sk = build_00636720(false, true, &[5, 6], &|av| av == 6, &|av| av * 2, [5, 0, 0, 0], 3.0);
    assert_eq!(sk.items.len(), 1);
    assert_eq!(sk.items[0].1, 7.0);
    assert_eq!(sk.count, 1);
}

#[test]
fn bnd_open_guards() {
    assert!(!open_006368f0(0, 0, true, true, true, 0.0, true, false).opened);
    assert!(!open_006368f0(2, 5, false, true, true, 0.0, true, false).opened);
    assert!(open_006368f0(1, 1, false, true, true, 6006.0, true, false).opened);
    assert!(!open_006354e0(true, false, None, false, 0.0, false).opened);
    let b = open_006354e0(true, true, Some((0x402, 0)), true, 102.0, true);
    assert!(b.opened);
    assert_eq!(b.sound, Some(0x18));
}

#[test]
fn factory_cases() {
    assert_eq!(factory_0062cd50(0x3ff, false, false, false, false, false, false), Some("create_a_finish"));
    assert_eq!(factory_0062cd50(0x3f5, true, true, false, false, false, false), None);
    assert_eq!(factory_0062cd50(0x3f5, true, true, false, true, false, false), Some("refind"));
    assert_eq!(factory_0062cd50(0x3f0, false, false, false, false, false, false), None);
    assert_eq!(factory_0062cd50(0x402, false, false, false, false, false, true), Some("open_book"));
    assert_eq!(factory_0062cd50(0x123, false, false, false, false, false, false), None);
}

#[test]
fn pickpocket_cases() {
    let ok = PickIn { state: 2, current_is_field84: true, who_is_player: true, sneak_flags_a: 0x400, sneak_flags_b: 0x400, target_alive: true, target_restrained: false, target_in_combat: false, form_type: 0x28, mode_ok: true, target_check_fails: false, process_busy: false, has_process: true, form_quest_check: true, form_has_ref: true, ref_flags: 0x20000 };
    assert!(pickpocket_0063a010(&ok));
    let bad = PickIn { sneak_flags_b: 0x400 | 0x800, ..ok };
    assert!(!pickpocket_0063a010(&bad));
    let bad2 = PickIn { ref_flags: 0x30000, ..ok };
    assert!(!pickpocket_0063a010(&bad2));
    let bad3 = PickIn { process_busy: true, ..ok };
    assert!(!pickpocket_0063a010(&bad3));
}

#[test]
fn bnd_queue_stages() {
    let mut st = QueueState { flag_c0: false, manager_blocked: false, field24: 0, timer_field08: 0, field_b0: 0, flag_c1: false, field_a0: 0, deadline: 0 };
    let out = queue_00639680(&mut st, 100);
    assert!(out.events.iter().any(|e| e == "arm"));
    assert_eq!(st.deadline, 2100);
    let out2 = queue_00639680(&mut st, 2100);
    assert!(!out2.events.iter().any(|e| e == "show_message"));
    let out3 = queue_00639680(&mut st, 2101);
    assert!(out3.events.iter().any(|e| e == "show_message"));
    let mut st2 = QueueState { flag_c0: true, manager_blocked: false, ..QueueState { flag_c0: true, manager_blocked: false, field24: 0, timer_field08: 0, field_b0: 0, flag_c1: false, field_a0: 0, deadline: 0 } };
    assert!(queue_00639680(&mut st2, 0).events.is_empty());
}

#[test]
fn ctor_table_cases() {
    let mut table = [0xffffu32; 31];
    let v = ctor_006218a0(&mut table, 800.0, 600.0, 1280.0, 0.5, |a| a.sin(), |a| a.cos());
    assert_eq!(table[0] & 3, 0);
    assert_eq!(table[29], 29);
    assert_eq!(table[30], 0);
    assert!(v.is_finite());
    assert_eq!(ctor_defaults_006218a0()[0], ("m_4d0", 1.0));
}

#[test]
fn fade_cases() {
    let menus = [1001, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let items = vec![FadeItem { has_item: true, has_tile: true, closing: false, amount: 1.0, state: 2, tile_trait_1772: false }];
    let (busy, ev) = fade_006237e0(&items, &menus, 0, false, true, false);
    assert!(!busy);
    assert!(ev.iter().any(|e| e == "state:4"));
    let items2 = vec![FadeItem { amount: 0.5, ..FadeItem { has_item: true, has_tile: true, closing: false, amount: 0.5, state: 8, tile_trait_1772: false } }];
    let (busy2, _) = fade_006237e0(&items2, &menus, 0, false, true, false);
    assert!(busy2);
    assert_eq!(active_menu(&[0; 10]), 0);
    assert_eq!(active_menu(&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0]), 5);
    assert_eq!(active_menu(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), 10);
}

#[test]
fn bnd_aspect_exact() {
    assert_eq!(aspect_00629620(1.600000023841858, 1.0), Some(0x50));
    assert_eq!(aspect_00629620(1000.0, 1000.0), None);
    assert_eq!(background_alpha(0.5), 127.5);
    assert_eq!(cursor_init_00625d30().len(), 10);
}

#[test]
fn line_and_rank() {
    assert_eq!(line_x_006388b0(200.0, 4, 0.5), (200.0 - 68.0) * 0.5);
    let table: Vec<Option<&str>> = vec![Some("a"), None];
    assert_eq!(rank_line_006388b0(0, &table), Some("a"));
    assert_eq!(rank_line_006388b0(10, &table), None);
    assert_eq!(rank_line_006388b0(9, &table), None);
}

#[test]
fn dialog_and_note() {
    let out = dialog_006390e0(true, 4, Some((0x421, 0)), true, 6006.0, true);
    assert!(out.opened);
    assert!(out.color_call);
    assert_eq!(out.branch, Some("show_message"));
    let out2 = dialog_006390e0(false, 0, Some((0x421, 0)), false, 0.0, false);
    assert!(!out2.opened);
    assert_eq!(note_time_006392e0(100, 2), 2100);
    assert_eq!(note_branch_006392e0(13, 2, 0), "item");
    assert_eq!(note_branch_006392e0(13, 1, 0), "show_message");
    assert_eq!(note_branch_006392e0(2, 0, 1), "show_all");
}

#[test]
fn bnd_credits_ratio() {
    let out = credits_0063ce90(Some((0x417, 0)), true, 1, Some(true), 3.0, 4.0);
    assert!(out.opened);
    assert!(!out.shift);
    assert_eq!(out.show, Some(true));
    let out2 = credits_0063ce90(Some((0x417, 0)), true, 1, Some(false), 1.0, 4.0);
    assert!(out2.shift);
    assert_eq!(out2.show, Some(false));
}

#[test]
fn waiver_cases() {
    let mut st = WaiverState { state: 1, depth: 0, has_callback: false };
    let inp = WaiverIn { menu_container: false, menu_dialog: false, anim_group: 7, has_anim: true, has_screen: false, anim_slot: 0, has_sequence: false, weapon_ready: false, idle_ready: false, seam_bool: false, seam_ge0: false, sit_sleep: 0, player_busy: false };
    let mut ev = Vec::new();
    waiver_00622520(&mut st, &inp, &mut ev);
    assert_eq!(st.state, 2);
    assert_eq!(st.depth, 1);
    assert!(ev.iter().any(|e| e == "anim_play:178"));
    let mut st2 = WaiverState { state: 4, depth: 2, has_callback: true };
    let inp2 = WaiverIn { seam_ge0: true, sit_sleep: 4, ..inp };
    let mut ev2 = Vec::new();
    waiver_00622520(&mut st2, &inp2, &mut ev2);
    assert_eq!(st2.state, 5);
    assert_eq!(st2.depth, 0);
    assert_eq!(ev2.iter().filter(|e| *e == "sound_pop").count(), 2);
    let mut st3 = WaiverState { state: 1, depth: 0, has_callback: false };
    let inp3 = WaiverIn { anim_group: 13, ..inp };
    let mut ev3 = Vec::new();
    waiver_00622520(&mut st3, &inp3, &mut ev3);
    assert_eq!(st3.state, 1);
}

#[test]
fn router_tables() {
    assert_eq!(directional_trait(1), 0xfd7);
    assert_eq!(directional_trait(3), 0xfda);
    assert_eq!(directional_trait(9), 0);
    assert_eq!(action_trait(5), 0xfe7);
    assert_eq!(action_trait(14), 0xfe2);
    assert_eq!(action_trait(13), 0xfe1);
    assert_eq!(pick_wrap(0, 1, 5), 1);
    assert_eq!(pick_wrap(-1, 2, 5), 4);
    assert_eq!(pick_wrap(4, 1, 5), -1);
    assert_eq!(pick_wrap(-1, 2, 0), -1);
}

#[test]
fn successor_cases() {
    let next = |i: usize| if i < 3 { Some(i + 1) } else { None };
    let fa3 = |i: usize| i == 3;
    let faf = |_: usize| true;
    assert_eq!(successor_walk(0, Some(1), &next, &fa3, &faf), Some(3));
    let cyc = |i: usize| Some(if i == 2 { 1 } else { i + 1 });
    let no = |_: usize| false;
    assert_eq!(successor_walk(0, Some(1), &cyc, &no, &faf), None);
}

#[test]
fn frame_dispatch() {
    assert_eq!(mode1_dispatch(true, false, 0, false, false, false, 0), Some(7));
    assert_eq!(mode1_dispatch(false, false, 0x17, false, false, false, 0), None);
    assert_eq!(mode1_dispatch(false, false, 0, false, false, false, 4), Some(8));
    assert_eq!(mode1_dispatch(false, false, 0, false, false, false, 0), Some(2));
    assert_eq!(mode5_dispatch(0x3f0), 9);
    assert_eq!(mode5_dispatch(0x424), 0x12);
    assert_eq!(mode5_dispatch(0x999), 4);
    assert_eq!(held_accum(1.0, true, 0.5), 1.5);
    assert_eq!(held_accum(1.0, false, 0.5), 0.0);
    assert_eq!(wheel_wrap(0, true, 5), 1);
    assert_eq!(wheel_wrap(4, true, 5), -1);
}

#[test]
fn console_edit_cases() {
    let (text, cursor, length) = console_prepare(b"abc|");
    assert_eq!(length, 4);
    assert_eq!(cursor, 3);
    assert_eq!(&text[..3], b"abc");
    let (text2, cursor2, length2) = console_prepare(b"a|c");
    assert_eq!(cursor2, 1);
    assert_eq!(length2, 3);
    let _ = text2;
    let mut t = b"ab|".to_vec();
    let mut len = 3usize;
    let mut cur = 2usize;
    let hist: Vec<String> = vec![];
    let mut hi = 0i32;
    assert!(console_edit(&mut t, &mut len, &mut cur, KEY_BACKSPACE, &hist, &mut hi));
    assert_eq!(len, 2);
    assert_eq!(&t[..2], b"a|");
    let mut t2 = b"|ab".to_vec();
    let mut len2 = 3usize;
    let mut cur2 = 0usize;
    assert!(console_edit(&mut t2, &mut len2, &mut cur2, b'x' as i32, &hist, &mut hi));
    assert_eq!(&t2[..3], b"x|a");
    assert!(!console_gate(0, 0, false, false, 65));
    assert!(console_gate(1, 0, false, false, 65));
    assert!(!console_gate(1, 0, false, false, 0));
}

#[test]
fn bnd_console_history_clamp() {
    let hist = vec!["one".to_string(), "two".to_string()];
    let mut t = b"|".to_vec();
    let mut len = 1usize;
    let mut cur = 0usize;
    let mut hi = 0i32;
    console_edit(&mut t, &mut len, &mut cur, KEY_HIST_UP, &hist, &mut hi);
    assert_eq!(hi, 1);
    console_edit(&mut t, &mut len, &mut cur, KEY_HIST_UP, &hist, &mut hi);
    assert_eq!(hi, 1);
    assert_eq!(t, b"two".to_vec());
}

#[test]
fn reset_text_cases() {
    let mut ev = Vec::new();
    let text = reset_006370b0(8, None, "def".to_string(), &mut ev);
    assert_eq!(text, "def");
    assert!(ev.iter().any(|e| e == "third_fa3:0"));
    let mut ev2 = Vec::new();
    let text2 = reset_006370b0(0, Some("src".to_string()), "def".to_string(), &mut ev2);
    assert_eq!(text2, "src");
    assert!(!ev2.iter().any(|e| e == "third_fa3:0"));
}

#[test]
fn refresh_cases() {
    let out = refresh_00621760(&[Some(true), None, Some(false), Some(true)], 3);
    assert_eq!(out, vec![true, true]);
}

#[test]
fn wheel34f90_cases() {
    let out = wheel_00634f90(false, 3.0, 3.0, 240, 0.0, 0.0, 0.0);
    assert_eq!(out.writes, vec![(0x100d, -2), (0x100d, 0)]);
    assert!(!out.v5_called);
    let out2 = wheel_00634f90(false, 3.0, 4.0, -120, 0.0, 0.0, 0.0);
    assert_eq!(out2.writes[0], (0x100d, 1));
    assert!(out2.v5_called);
    let out3 = wheel_00634f90(true, 0.0, 0.0, 1, 5.0, 6.0, 7.0);
    assert_eq!(out3.writes, vec![(0x100a, -2), (0x100a, 0)]);
    assert_eq!(out3.seam_arg, Some(7));
    // boundary: wheel == 0 takes the +2 branch; wheel == 120 gives exactly -1
    let out4 = wheel_00634f90(true, 0.0, 0.0, 0, 5.0, 5.0, 7.0);
    assert_eq!(out4.writes[0], (0x100a, 2));
    assert_eq!(out4.seam_arg, None);
    let out5 = wheel_00634f90(false, 0.0, 0.0, 120, 0.0, 0.0, 0.0);
    assert_eq!(out5.writes[0], (0x100d, -1));
}
