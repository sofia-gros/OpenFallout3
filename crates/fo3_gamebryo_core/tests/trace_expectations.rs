//! トレース先行テスト: 期待値は各正典本体の計算トレースから実装より先に確定した。
use fo3_gamebryo_core::reatk_b1_680000d::m01::*;
use fo3_gamebryo_core::reatk_b1_680000d::m02::*;
use fo3_gamebryo_core::reatk_b1_680000d::m03::*;
use fo3_gamebryo_core::reatk_b1_680000d::m04::*;
use fo3_gamebryo_core::reatk_b1_680000d::m05::*;

// ---- 0068f0d0: 同部位マージは meter=最小・hit=最大、表示は95上限 ----
#[test]
fn f0d0_merge_min_meter_max_hit() {
    let mut items = vec![
        LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.8, hit_chance: 0.5 },
        LimbChance { kind: 2, limb_index: 0, has_tile: true, meter: 0.3, hit_chance: 0.7 },
        LimbChance { kind: 3, limb_index: 1, has_tile: true, meter: 0.9, hit_chance: 0.1 },
    ];
    let opts = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 0, state_flag4: false, bonus_per_count: 0.0 };
    let texts = limb_percent_texts(&mut items, &opts);
    assert_eq!(items[0].meter, 0.3);
    assert_eq!(items[0].hit_chance, 0.7);
    assert_eq!(texts[0], "70%");
    assert_eq!(texts[2], "10%");
}
#[test]
fn f0d0_melee_zeroes_and_clamps95() {
    let mut items = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 1.4 }];
    let opts = PercentOpts { no_weapon_or_melee: true, actor_flag: true, queued_count_base: 0, state_flag4: false, bonus_per_count: 0.0 };
    let texts = limb_percent_texts(&mut items, &opts);
    assert_eq!(texts[0], "0%");
    assert_eq!(items[0].hit_chance, 0.0);
    let mut items2 = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 1.4 }];
    let opts2 = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 0, state_flag4: false, bonus_per_count: 0.0 };
    assert_eq!(limb_percent_texts(&mut items2, &opts2)[0], "95%");
}
#[test]
fn f0d0_queued_bonus_only_with_flag4() {
    let mut items = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 0.5 }];
    // count = base+1 = 2, bonus 10/count -> (50 + 20) = 70
    let opts = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 1, state_flag4: true, bonus_per_count: 10.0 };
    assert_eq!(limb_percent_texts(&mut items, &opts)[0], "70%");
    let mut items2 = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 0.5 }];
    let opts2 = PercentOpts { state_flag4: false, ..opts };
    assert_eq!(limb_percent_texts(&mut items2, &opts2)[0], "50%");
}

// ---- 0068f570: 命中率計算 ----
#[test]
fn f570_null_target_zero() {
    let inp = HitChanceIn { target_present: false, base_result: 0.9, bound_x: 5.0, bound_fallback: 1.0, close_weapon_or_none: false, los_minimum: None, los_default: 0.0, distance: 1.0, effects_value: 1.0, target_chance: 0.0, limb_byte: -1 };
    assert_eq!(compute_hit_chance(&inp).result, 0.0);
}
#[test]
fn f570_bound_fallback_and_invalid_zeroes() {
    let mut inp = HitChanceIn { target_present: true, base_result: 0.8, bound_x: 0.5, bound_fallback: 123.0, close_weapon_or_none: true, los_minimum: Some(10.0), los_default: 0.0, distance: 2.0, effects_value: 0.0, target_chance: 0.0, limb_byte: 3 };
    let out = compute_hit_chance(&inp);
    assert_eq!(out.bound_x, 123.0);
    assert_eq!(out.result, 0.8); // invalid のとき maximum=0 だが result は base のまま (max 比較は最大化のみ)
    assert!(!out.state_flag4);
    assert_eq!(out.target_chance, 0.8); // chance 0 かつ result>0 で書き戻し
    inp.effects_value = 2.0;
    assert!(compute_hit_chance(&inp).state_flag4);
}
#[test]
fn f570_los_failure_uses_default() {
    let inp = HitChanceIn { target_present: true, base_result: 0.4, bound_x: 5.0, bound_fallback: 1.0, close_weapon_or_none: true, los_minimum: None, los_default: 7.0, distance: 1.0, effects_value: 0.0, target_chance: 0.3, limb_byte: -1 };
    let out = compute_hit_chance(&inp);
    assert_eq!(out.target_chance, 0.3); // 既存 chance は上書きしない
}

// ---- 006931c0: 未完了部位への平均補完 ----
#[test]
fn x931c0_fill_average() {
    let mut limbs = vec![
        LimbState { done: true, started: true, failed: false, chance: 0.6, active: true, limb: 0 },
        LimbState { done: true, started: true, failed: false, chance: 0.2, active: true, limb: 1 },
        LimbState { done: false, started: false, failed: true, chance: 0.0, active: true, limb: 2 },
        LimbState { done: false, started: false, failed: false, chance: 0.9, active: true, limb: 3 },
    ];
    fill_missing_chances(&mut limbs);
    assert_eq!(limbs[2].chance, 0.4); // (0.6+0.2)/2
    assert!(limbs[2].done && limbs[2].started && !limbs[2].failed);
    assert_eq!(limbs[3].chance, 0.9); // chance>0 は補完しない
    assert!(limbs[3].done);
}
#[test]
fn x931c0_all_done_check() {
    let limbs = vec![LimbState { done: true, started: true, failed: false, chance: 0.1, active: true, limb: 0 }];
    assert!(all_limbs_done(&limbs, false));
    assert!(!all_limbs_done(&limbs, true));
    let limbs2 = vec![LimbState { done: false, started: false, failed: false, chance: 0.1, active: true, limb: 0 }];
    assert!(!all_limbs_done(&limbs2, false));
    let limbs3 = vec![LimbState { done: false, started: false, failed: false, chance: 0.1, active: false, limb: 0 }];
    assert!(all_limbs_done(&limbs3, false)); // 非アクティブは未完でも all を崩さない
}

// ---- 00686ee0: ステータス効果の採用判定とリスト高さ ----
#[test]
fn x86ee0_accept_matrix() {
    // 外側ゲート不成立
    assert_eq!(status_effect_accepted(false, false, false, false, true, 1.0, 0, false), 0);
    assert_eq!(status_effect_accepted(true, true, false, false, true, 1.0, 0, false), 0);
    assert_eq!(status_effect_accepted(true, false, true, false, true, 1.0, 0, false), 0);
    // 内側条件: duration 非0
    assert_eq!(status_effect_accepted(true, false, false, false, true, 1.0, 0, false), 1);
    // spell type 6 は duration 0 でも可
    assert_eq!(status_effect_accepted(true, false, false, false, true, 0.0, 6, false), 1);
    // type 4 は追加フラグが必要
    assert_eq!(status_effect_accepted(true, false, false, false, true, 0.0, 4, false), 0);
    assert_eq!(status_effect_accepted(true, false, false, false, true, 0.0, 4, true), 1);
    // flag13 単独でも採用 (else-if)
    assert_eq!(status_effect_accepted(true, false, true, true, false, 0.0, 0, false), 1);
}
#[test]
fn x86ee0_list_height_min8() {
    assert_eq!(status_list_height(3, 10.0), 30.0);
    assert_eq!(status_list_height(20, 10.0), 80.0);
}

// ---- 006880d0: 統計メニュー生成 ----
#[test]
fn x880d0_av_filter() {
    assert_eq!(accepted_av_indices(&[5, 0x1f, 7, 9], &[false, false, true, false]), vec![5, 9]);
}
#[test]
fn x880d0_create_branches() {
    let base = StatsCreateIn { old_menu_present: true, menu_id: 0x3eb, has_all_slots: true, tile_float: 6006.0, stage_present: false, days: 5, misc_count: 26 };
    let out = stats_menu_create(&base);
    assert!(out.created);
    assert_eq!(out.events[0], "delete_old");
    assert!(out.events.iter().any(|e| e == "set_depth"));
    assert!(out.events.iter().any(|e| e == "days:1000")); // stage 無しは 1000
    assert_eq!(out.events.iter().filter(|e| e.starts_with("misc:")).count(), 26);
    let bad = StatsCreateIn { menu_id: 0x100, ..base };
    assert!(!stats_menu_create(&bad).created);
    let noslot = StatsCreateIn { has_all_slots: false, ..base };
    assert!(!stats_menu_create(&noslot).created);
    assert_eq!(HEALING_OPTIONS, [(0, 10, true), (2, 31, false), (3, 11, true)]);
    assert_eq!(FIELD_BITS.len(), 17);
    assert_eq!(FIELD_BITS[0], (0, 1, 2));
    assert_eq!(FIELD_BITS[16], (5, 2, 4));
}

// ---- 00694f20: キュー更新 ----
#[test]
fn x94f20_cancel_refunds_and_clamps() {
    let mut st = QueueState { current_ap: 30.0, max_ap: 50.0, counter: 0, queue_count: 2, selected: 5 };
    let ev = queue_cancel(&mut st, 25.0, 5, false, 0);
    assert_eq!(st.current_ap, 50.0); // 30+25 -> max 50 にクランプ
    assert_eq!(st.selected, 0);
    assert_eq!(st.queue_count, 0); // type!=9 の先行除去 + 末尾除去
    assert!(ev.iter().any(|e| *e == "sound:UIMenuCancel"));
    assert_eq!(ap_tile_value(st.queue_count), 0);
}
#[test]
fn x94f20_add_subtracts_ap_and_counts() {
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let (texts, _) = queue_add(&mut st, 10.0, true, true, "Target: Head".to_string(), "placeholder".to_string());
    assert_eq!(st.current_ap, 40.0);
    assert_eq!(st.counter, 2); // typed で +1、add_entry でさらに +1
    assert_eq!(texts, vec!["Target: Head".to_string(), "placeholder".to_string()]);
    let (texts2, _) = queue_add(&mut st, 5.0, false, false, "X".to_string(), "placeholder".to_string());
    assert_eq!(st.counter, 3);
    assert_eq!(texts2.len(), 1);
}

// ---- 0068db00: VATS 終了シーケンス ----
#[test]
fn x8db00_guards() {
    let inp = VatsExitIn { menu_present: false, menu_state: 1, unkf3: true, tile_present: true, ready: false, roll: 0.0, threshold: 0.0, entry_allowed: false };
    assert!(vats_exit(&inp).is_empty());
    let inp2 = VatsExitIn { menu_present: true, menu_state: 2, ..inp };
    assert!(vats_exit(&inp2).is_empty());
}
#[test]
fn x8db00_tile_missing_path() {
    let inp = VatsExitIn { menu_present: true, menu_state: 1, unkf3: false, tile_present: false, ready: false, roll: 0.0, threshold: 0.0, entry_allowed: false };
    assert_eq!(vats_exit(&inp), vec!["msg:0x3002", "set_unkf3", "queue_state:0", "flag_clear"]);
}
#[test]
fn x8db00_ready_path_with_entry() {
    let inp = VatsExitIn { menu_present: true, menu_state: 1, unkf3: true, tile_present: true, ready: true, roll: 0.5, threshold: 0.9, entry_allowed: true };
    let ev = vats_exit(&inp);
    assert!(ev.iter().any(|e| *e == "sound:UIVATSReady"));
    assert!(ev.iter().any(|e| *e == "add_entry:0x19"));
    assert_eq!(ev[ev.len() - 4], "queue_state:4");
    assert_eq!(ev[ev.len() - 1], "flag3_clear");
}

// ---- 006954a0: 割合計算とゲート ----
#[test]
fn x954a0_ratios() {
    assert_eq!(health_ratio(0.0, 5.0), 0.0);
    assert_eq!(health_ratio(200.0, 50.0), 0.25);
    assert_eq!(ap_ratio(0, 10), 0.0);
    assert_eq!(ap_ratio(100, 25), 0.25);
    assert_eq!(ap_ratio(-5, 10), 0.0); // MaxInt(0, perm) が 0
}
#[test]
fn x954a0_gate_order() {
    assert_eq!(vats_update_gate(true, false, true, true), Gate::Return);
    assert_eq!(vats_update_gate(false, true, true, true), Gate::Return);
    assert_eq!(vats_update_gate(false, false, false, true), Gate::ExitVats);
    assert_eq!(vats_update_gate(false, false, true, false), Gate::HideTiles);
    assert_eq!(vats_update_gate(false, false, true, true), Gate::Proceed);
}

// ---- 0068f9a0: マーカー ----
#[test]
fn x8f9a0_offset_and_clamp() {
    assert_eq!(marker_offset(5, 100.0, 100.0, 500, 400), (200, 150));
    assert_eq!(marker_offset(5, 900.0, 700.0, 500, 400), (800, 650));
    assert_eq!(marker_offset(1, 300.0, 100.0, 500, 400), (300, 200));
    assert_eq!(marker_offset(0, 300.0, 100.0, 500, 400), (300, 100));
    assert_eq!(clamp_i(50, 100, 900), 100);
    assert_eq!(clamp_i(950, 100, 900), 900);
    assert_eq!(clamp_i(500, 100, 900), 500);
}
#[test]
fn x8f9a0_visibility() {
    let mut m = Marker { kind: 0, x: -5.0, y: 100.0, visible: true, unk2d: true, unk2e: true };
    assert!(!marker_visibility(&mut m, 1000.0, 800.0));
    assert!(!m.unk2d && !m.unk2e);
    let mut m2 = Marker { kind: 0, x: 5.0, y: 100.0, visible: false, unk2d: false, unk2e: false };
    assert!(marker_visibility(&mut m2, 1000.0, 800.0));
}
#[test]
fn x8f9a0_separation_moves_apart() {
    let mut pts = vec![(500.0f32, 400.0f32), (510.0, 405.0)];
    let passes = separate_markers(&mut pts, 100, 900, 100, 700);
    assert!(passes >= 1);
    let dx = (pts[0].0 - pts[1].0).abs();
    let dy = (pts[0].1 - pts[1].1).abs();
    assert!(dx >= 149.0 || dy >= 99.0 || passes > 30);
}

// ---- 0069ff10: シャドウパス ----
#[test]
fn x9ff10_blocked_and_mode2() {
    let blocked = PassIn { blocked: true, has_rt_state: true, enabled: true, mode: 2, unk000: true, flush: true, pass_present: true };
    assert!(shadow_render_pass(&blocked).is_empty());
    let inp = PassIn { blocked: false, ..blocked };
    let ev = shadow_render_pass(&inp);
    assert_eq!(ev[0], "save_bg");
    assert!(ev.iter().any(|e| *e == "create_pass_a"));
    assert!(ev.iter().any(|e| *e == "done_flag"));
    assert_eq!(ev[ev.len() - 1], "restore_bg");
    let mode1 = PassIn { mode: 1, ..inp };
    let ev1 = shadow_render_pass(&mode1);
    assert!(ev1.iter().any(|e| *e == "create_pass_b"));
    assert!(!ev1.iter().any(|e| *e == "done_flag")); // mode1 では done を書かない
}

// ---- 0069a8a0: インターフェースパス ----
#[test]
fn x9a8a0_guard_and_frustum() {
    let inp = IfacePassIn { ready: false, has_node: true, menu_mode: false, is_current: false, has_target: true, shadow_flag: false, holder1_present: true, node2_present: true, im_flag7c: false, frustum_right: 1024.0, frustum_top: 768.0 };
    assert!(interface_render_pass(&inp).events.is_empty());
    let inp2 = IfacePassIn { ready: true, ..inp };
    let out = interface_render_pass(&inp2);
    assert_eq!(out.frustum, (0.0, 1024.0, 768.0, 0.0, 0.0, 10000.0, true));
    assert!(out.events.iter().any(|e| *e == "use_target"));
    assert!(!out.events.iter().any(|e| *e == "add_texture"));
    let inp3 = IfacePassIn { has_target: false, ..inp2 };
    assert!(interface_render_pass(&inp3).events.iter().any(|e| *e == "add_texture"));
}

// ---- 0069ecb0: パーツ有効化 ----
#[test]
fn x9ecb0_gate_and_enables() {
    assert!(!controller_gate(true, 14));
    assert!(!controller_gate(false, 0));
    assert!(controller_gate(true, 3));
    let ev = part_enables(3, &[5]);
    // part3: (3,true),(3000,true); part5: 基本 false の後に selected で true が追加
    assert!(ev.contains(&(3, true)));
    assert!(ev.contains(&(3000, true)));
    assert!(ev.contains(&(5, false)));
    assert!(ev.contains(&(5, true)));
    assert!(ev.contains(&(0, false)));
}
#[test]
fn x9ecb0_hidden_nodes() {
    assert_eq!(hidden_body_nodes(3), vec!["node074", "node0D4", "node0E4", "node0F4", "node104", "node0C4", "node114", "node124", "node134", "node044", "node034"]);
    assert!(hidden_body_nodes(0).contains(&"node064"));
    assert!(!hidden_body_nodes(1).contains(&"node0D4"));
}

// ---- プレビュー系 frustum ----
#[test]
fn preview_frustum_math() {
    // 0069d980: trig は seam 値。aspect=2, trig=0.5 -> left -0.375, bottom -0.75
    let f = frustum_from_trig(0.5, 2.0, 1000.0, 10.0);
    assert_eq!(f.left, -0.375);
    assert_eq!(f.right, 0.375);
    assert_eq!(f.bottom, -0.75);
    assert_eq!(f.top, 0.75);
    assert_eq!(f.ratio, 100.0);
    assert!(!f.ortho);
    // 0069bde0: 0.75 倍なし・aspect なし
    let g = char_frustum_from_trig(0.5, 1000.0, 10.0);
    assert_eq!((g.left, g.right, g.bottom, g.top), (-0.5, 0.5, -0.5, 0.5));
}
#[test]
fn preview_scale_x() {
    assert_eq!(scaled_translate_x(100.0, false, false), 75.0);
    assert_eq!(scaled_translate_x(100.0, true, false), 100.0);
    assert_eq!(scaled_translate_x(100.0, false, true), 100.0);
}
#[test]
fn x9bde0_setup_gate() {
    assert_eq!(char_setup_events(false), vec!["reset_state", "flag_off"]);
    let ev = char_setup_events(true);
    assert!(ev.len() > 10);
    assert!(ev.iter().any(|e| *e == "root_pos:0,-5,0"));
    assert!(ev.iter().any(|e| *e == "angle:0.5235987901687622"));
}
