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
        LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.8, hit_chance: 0.5, queued_count: 0 },
        LimbChance { kind: 2, limb_index: 0, has_tile: true, meter: 0.3, hit_chance: 0.7, queued_count: 0 },
        LimbChance { kind: 3, limb_index: 1, has_tile: true, meter: 0.9, hit_chance: 0.1, queued_count: 0 },
    ];
    let opts = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 0, state_flag4: false, bonus_per_count: 0 };
    let texts = limb_percent_texts(&mut items, &opts, &mut |_| {});
    assert_eq!(items[0].meter, 0.3);
    assert_eq!(items[0].hit_chance, 0.7);
    // double 計算では 0.7 (float) * 100 = 69.99… を切り捨てて 69
    // (float 計算形の 70 は誤仕様側の値)
    assert_eq!(texts[0], "69%");
    assert_eq!(texts[2], "10%");
}
#[test]
fn f0d0_melee_zeroes_and_clamps95() {
    let mut items = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 1.4, queued_count: 0 }];
    let opts = PercentOpts { no_weapon_or_melee: true, actor_flag: true, queued_count_base: 0, state_flag4: false, bonus_per_count: 0 };
    let texts = limb_percent_texts(&mut items, &opts, &mut |_| {});
    assert_eq!(texts[0], "0%");
    assert_eq!(items[0].hit_chance, 0.0);
    let mut items2 = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 1.4, queued_count: 0 }];
    let opts2 = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 0, state_flag4: false, bonus_per_count: 0 };
    assert_eq!(limb_percent_texts(&mut items2, &opts2, &mut |_| {})[0], "95%");
}
#[test]
fn f0d0_queued_bonus_only_with_flag4() {
    // VV-91: count は項目ごとの入力 (この項目は 2)
    let mut items = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 0.5, queued_count: 2 }];
    let opts = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 1, state_flag4: true, bonus_per_count: 10 };
    assert_eq!(limb_percent_texts(&mut items, &opts, &mut |_| {})[0], "70%");
    let mut items2 = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 0.5, queued_count: 0 }];
    let opts2 = PercentOpts { state_flag4: false, ..opts };
    assert_eq!(limb_percent_texts(&mut items2, &opts2, &mut |_| {})[0], "50%");
}

#[test]
fn f0d0_percent_double_precision() {
    // 判別値: hit_chance=0.29 (float) は double 計算で 28、float 計算では 29。
    let mut items = vec![LimbChance { kind: 1, limb_index: 0, has_tile: true, meter: 0.5, hit_chance: 0.29, queued_count: 0 }];
    let opts = PercentOpts { no_weapon_or_melee: false, actor_flag: false, queued_count_base: 0, state_flag4: false, bonus_per_count: 0 };
    assert_eq!(limb_percent_texts(&mut items, &opts, &mut |_| {})[0], "28%");
}

// ---- 0068f570: 命中率計算 ----
#[test]
fn f570_bound_ge1_still_processes() {
    // 判別: bound_x >= 1.0 でも早期リターンは無く、後段処理が全て走る。
    let inp = HitChanceIn { target_present: true, base_result: 0.8, bound_x: 5.0, bound_fallback: 123.0, close_weapon_or_none: false, los_minimum: None, los_default: 0.0, distance: 1.0, effects_value: 2.0, target_chance: 0.0, limb_byte: 3, maximum_after_call: None };
    let out = compute_hit_chance(&inp);
    assert_eq!(out.bound_x, 5.0); // 差し替えは < 1.0 のときだけ
    assert_eq!(out.result, 0.8);
    assert!(out.state_flag4);
    assert_eq!(out.target_chance, 0.8);
    assert_eq!(out.limb, 3);
}
#[test]
fn f570_null_target_zero() {
    let inp = HitChanceIn { target_present: false, base_result: 0.9, bound_x: 5.0, bound_fallback: 1.0, close_weapon_or_none: false, los_minimum: None, los_default: 0.0, distance: 1.0, effects_value: 1.0, target_chance: 0.0, limb_byte: -1, maximum_after_call: None };
    assert_eq!(compute_hit_chance(&inp).result, 0.0);
}
#[test]
fn f570_bound_fallback_and_invalid_zeroes() {
    let mut inp = HitChanceIn { target_present: true, base_result: 0.8, bound_x: 0.5, bound_fallback: 123.0, close_weapon_or_none: true, los_minimum: Some(10.0), los_default: 0.0, distance: 2.0, effects_value: 0.0, target_chance: 0.0, limb_byte: 3, maximum_after_call: None };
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
    let inp = HitChanceIn { target_present: true, base_result: 0.4, bound_x: 5.0, bound_fallback: 1.0, close_weapon_or_none: true, los_minimum: None, los_default: 7.0, distance: 1.0, effects_value: 0.0, target_chance: 0.3, limb_byte: -1, maximum_after_call: None };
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

// ---- 006931c0 本体: 状態遷移と完了ブロックのゲート ----
fn main_target(complete: bool) -> VatsMainTarget {
    VatsMainTarget { complete, pos_is_marker: false, start_ok: true, header_value: 100.0, header_present: false, is_previous: false, prior_present: false, first_limb: 0, limb: 5, target_type: 0, actor_v40: true }
}
#[test]
fn x931c0_state1_e770_every_call_enable_only_when_unlit() {
    let mut s = VatsMainState { state: 1, lit: true, enabled: true, state_since: 0, flag44c: false, target_done: false };
    let t = main_target(false);
    let mut limbs: Vec<LimbState> = vec![];
    let mut logs = Vec::new();
    assert!(vats_main_update(&mut s, Some(&t), false, false, 0, &mut limbs, false, false, true, false, 0, &mut |e| logs.push(e)));
    assert_eq!(logs, vec!["call_e770"]); // lit 済みでは点灯処理を繰り返さない
}
#[test]
fn x931c0_state3_handled_at_end_not_entry() {
    // 判別: 状態3で対象が未完了なら、即戻りせず状態3ブロック
    // (2000ms 超過で補完) を含む未完了処理が走る。
    let mut s = VatsMainState { state: 3, lit: false, enabled: false, state_since: 0, flag44c: false, target_done: false };
    let t = main_target(false);
    let mut limbs = vec![
        LimbState { done: true, started: true, failed: false, chance: 0.6, active: true, limb: 0 },
        LimbState { done: false, started: false, failed: false, chance: 0.0, active: true, limb: 1 },
    ];
    let mut logs = Vec::new();
    assert!(vats_main_update(&mut s, Some(&t), false, false, 3000, &mut limbs, false, false, true, false, 0, &mut |e| logs.push(e)));
    assert!(logs.contains(&"fill_chances"));
    // 判別: タイムアウト補完の前に準備呼び出し (target_prepare_c) がある
    let pos = |name: &str| logs.iter().position(|e| *e == name).unwrap();
    assert!(pos("target_prepare_c") < pos("fill_chances"));
    assert!(limbs[1].done); // 補完で完了扱い
    assert_eq!(s.state_since, 3000);
    // 完了済み対象 + 状態3 では末尾で状態2へ戻る
    let mut s2 = VatsMainState { state: 3, lit: false, enabled: false, state_since: 0, flag44c: false, target_done: false };
    let t2 = main_target(true);
    let mut logs = Vec::new();
    assert!(vats_main_update(&mut s2, Some(&t2), false, false, 0, &mut [], false, false, true, false, 0, &mut |e| logs.push(e)));
    assert_eq!(s2.state, 2);
}
#[test]
fn x931c0_lit_clear_emits_two_calls_in_order() {
    // 判別: lit 解除分岐は呼び出し2件を正典順に emit し、その後
    // enabled を落として末尾呼び出しへ進み false を返す。
    let mut s = VatsMainState { state: 0, lit: true, enabled: true, state_since: 0, flag44c: false, target_done: false };
    let t = main_target(false);
    let mut logs = Vec::new();
    assert!(!vats_main_update(&mut s, Some(&t), false, false, 0, &mut [], false, false, true, false, 0, &mut |e| logs.push(e)));
    assert_eq!(logs, vec!["unlight", "highlight_clear_a", "highlight_clear_b", "call_ed00_1"]);
    assert!(!s.lit);
    assert!(!s.enabled);
}
#[test]
fn x931c0_entry_gate_and_completion_block_gating() {
    // 入口ゲート: 対象なし/閉鎖中は false
    let mut s = VatsMainState::default();
    assert!(!vats_main_update(&mut s, None, false, false, 0, &mut [], false, false, true, false, 0, &mut |_| {}));
    let t = main_target(false);
    assert!(!vats_main_update(&mut s, Some(&t), true, false, 0, &mut [], false, false, true, false, 0, &mut |_| {}));
    // 完了ブロックは全肢完了かつ次候補なしのときだけ走る
    let mut s = VatsMainState { state: 0, lit: false, enabled: false, state_since: 0, flag44c: true, target_done: false };
    let mut limbs = vec![LimbState { done: true, started: true, failed: false, chance: 0.5, active: true, limb: 0 }];
    let mut logs = Vec::new();
    assert!(vats_main_update(&mut s, Some(&t), false, false, 0, &mut limbs, false, false, true, false, 0, &mut |e| logs.push(e)));
    assert!(s.target_done);
    assert!(!s.flag44c);
    assert_eq!(s.state, 2);
    // 未完了・未開始のアクティブ肢 (次候補) があれば冒頭の完了ブロックは
    // 走らない (次候補が開始されても、失敗した肢が残れば末尾完了も無い)
    let mut s = VatsMainState { state: 0, lit: false, enabled: false, state_since: 0, flag44c: true, target_done: false };
    let mut limbs = vec![
        LimbState { done: false, started: false, failed: false, chance: 0.5, active: true, limb: 0 },
        LimbState { done: false, started: true, failed: true, chance: 0.5, active: true, limb: 1 },
    ];
    assert!(vats_main_update(&mut s, Some(&t), false, false, 0, &mut limbs, false, false, true, false, 0, &mut |_| {}));
    assert!(!s.target_done);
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
    let base = StatsCreateIn { old_menu_present: true, menu_id: 0x3eb, has_all_slots: true, tile_float: 6006.0, stage_present: false, days: 5, misc_count: 26, level: 1, level_threshold: 2, level_tile_values: (0.0, 0.0, 0.0) };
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
    let ev = queue_cancel(&mut st, 25.0, 5, false, 0, true);
    assert_eq!(st.current_ap, 50.0); // 30+25 -> max 50 にクランプ
    assert_eq!(st.selected, 0);
    assert_eq!(st.queue_count, 0); // 末尾文字列一致の先行除去 + 末尾除去
    assert!(ev.iter().any(|e| *e == "sound:UIMenuCancel"));
    assert_eq!(ap_tile_value(st.queue_count), 0);
}
#[test]
fn x94f20_add_subtracts_ap_and_counts() {
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let text_in = QueueAddText { limb_selected: false, target_v100: false, has_weapon: false, is_melee: false, limb_info_present: false, limb_name: None, limb_name_default: String::new(), target_kind: 2, combat_target_name: String::new(), combat_target_present: false, weapon_type: 0 };
    let (texts, _) = queue_add(&mut st, 10.0, true, true, "Target: Head".to_string(), "placeholder".to_string(), &text_in);
    assert_eq!(st.current_ap, 40.0);
    assert_eq!(st.counter, 2); // typed で +1、add_entry でさらに +1
    assert_eq!(texts, vec!["Target: Head".to_string(), "placeholder".to_string()]);
    let (texts2, _) = queue_add(&mut st, 5.0, false, false, "X".to_string(), "placeholder".to_string(), &text_in);
    assert_eq!(st.counter, 3);
    assert_eq!(texts2.len(), 1);
}

#[test]
fn x94f20_cancel_type9_does_not_double_pop() {
    // 判別: キャンセル種別 9 では先行除去は起きず、末尾除去のみ。
    let mut st = QueueState { current_ap: 0.0, max_ap: 50.0, counter: 0, queue_count: 2, selected: 0 };
    let ev = queue_cancel(&mut st, 0.0, 9, false, 0, true);
    assert_eq!(st.queue_count, 1);
    assert!(!ev.iter().any(|e| *e == "pop_last_match"));
    assert!(ev.iter().any(|e| *e == "pop_last"));
}
#[test]
fn x94f20_add_counter_before_limb_early_return() {
    // 判別: 部位情報が引けない即時リターンでもカウンタは増えている。
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let text_in = QueueAddText { limb_selected: true, target_v100: true, has_weapon: true, is_melee: false, limb_info_present: false, limb_name: None, limb_name_default: String::new(), target_kind: 0, combat_target_name: "C".to_string(), combat_target_present: true, weapon_type: 1 };
    let (texts, _) = queue_add(&mut st, 10.0, true, true, "T".to_string(), "p".to_string(), &text_in);
    assert!(texts.is_empty());
    assert_eq!(st.counter, 1);
}
#[test]
fn x94f20_add_combat_name_subgate() {
    // 判別: 戦闘名はサブゲート成立時のみ連結される。
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let base = QueueAddText { limb_selected: false, target_v100: false, has_weapon: true, is_melee: false, limb_info_present: false, limb_name: None, limb_name_default: String::new(), target_kind: 0, combat_target_name: "C".to_string(), combat_target_present: true, weapon_type: 1 };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &base);
    assert_eq!(texts, vec!["TC".to_string()]);
    let no_gate = QueueAddText { weapon_type: 10, ..base.clone() };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &no_gate);
    assert_eq!(texts, vec!["T".to_string()]);
}
#[test]
fn x94f20_limb_path_gated_on_weapon_type() {
    // 判別: 部位名経路のゲートは武器種別。武器種別 10 では部位名経路に
    // 入らず、戦闘名側へ落ちる (部位名は連結されない)。
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let base = QueueAddText { limb_selected: true, target_v100: true, has_weapon: true, is_melee: false, limb_info_present: true, limb_name: Some("Limb".to_string()), limb_name_default: "Def".to_string(), target_kind: 0, combat_target_name: "C".to_string(), combat_target_present: true, weapon_type: 10 };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &base);
    assert_eq!(texts, vec!["T".to_string()]); // 戦闘名サブゲートも武器種別10で不成立
    let ranged = QueueAddText { weapon_type: 1, ..base.clone() };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &ranged);
    assert_eq!(texts, vec!["TLimb".to_string()]);
}
#[test]
fn x94f20_limb_name_three_states() {
    // 判別: 部位あり・名前なし→既定文字列、部位あり・名前あり→その名前、
    // 部位情報なし→即時リターン (既存テストでカウンタ側も確認済み)。
    let mut st = QueueState { current_ap: 50.0, max_ap: 50.0, counter: 0, queue_count: 0, selected: 0 };
    let base = QueueAddText { limb_selected: true, target_v100: true, has_weapon: true, is_melee: false, limb_info_present: true, limb_name: None, limb_name_default: "Def".to_string(), target_kind: 0, combat_target_name: "C".to_string(), combat_target_present: true, weapon_type: 1 };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &base);
    assert_eq!(texts, vec!["TDef".to_string()]);
    let named = QueueAddText { limb_name: Some("Arm".to_string()), ..base.clone() };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &named);
    assert_eq!(texts, vec!["TArm".to_string()]);
    let missing = QueueAddText { limb_info_present: false, ..base.clone() };
    let (texts, _) = queue_add(&mut st, 0.0, true, false, "T".to_string(), "p".to_string(), &missing);
    assert!(texts.is_empty());
}
#[test]
fn x880d0_status_list_init_before_add_head_and_6863b0_call() {
    let base = StatsCreateIn { old_menu_present: false, menu_id: 0x3eb, has_all_slots: true, tile_float: 6006.0, stage_present: false, days: 5, misc_count: 26, level: 1, level_threshold: 2, level_tile_values: (0.0, 0.0, 0.0) };
    let out = stats_menu_create(&base);
    let pos = |name: &str| out.events.iter().position(|e| e == name).unwrap();
    assert!(pos("status_list") < pos("add_head:12"));
    assert!(pos("perk_list") < pos("call_6863b0"));
    assert!(pos("call_6863b0") < out.events.iter().position(|e| e == "misc:0").unwrap());
}
#[test]
fn x86ee0_pending_gate_inverted_and_never_cleared() {
    // 判別: 保留中は即戻りし、処理した回も保留は立ったまま。
    let (ev, h, after) = status_effects_build(true, false, &[], 10.0);
    assert!(ev.is_empty() && h == 0.0 && after);
    let effects = vec![StatusEffectIn { accepted_args: (true, false, false, false, true, 1.0, 0, false), radiation_match: false, av_name: "Rad".to_string(), magnitude: 5.0, is_potion: false, display_name: "RadEffect".to_string(), named_texts: vec!["Poison".to_string()], data_entries: vec![("Rads".to_string(), 5.0), ("Zero".to_string(), 0.0)] }];
    let (ev, h, after) = status_effects_build(false, false, &effects, 10.0);
    assert!(after);
    assert_eq!(h, 10.0); // min(8, 採用1件) * 10
    assert!(ev.iter().any(|e| e == "streffects:Poison, Rads 5"));
    assert!(ev.iter().any(|e| e == "tile32_visible:false")); // 放射線コンテナ無し
}
#[test]
fn x86ee0_radiation_tiles_only_from_container() {
    // 判別: タイルは放射線コンテナのエントリからのみ作られ、
    // 件数は全効果数ではない。高さは採用件数基準。
    let mk = |accepted: bool, rad: bool, name: &str| StatusEffectIn { accepted_args: (true, false, false, false, true, if accepted { 1.0 } else { 0.0 }, 0, false), radiation_match: rad, av_name: name.to_string(), magnitude: 3.0, is_potion: false, display_name: name.to_string(), named_texts: vec![], data_entries: vec![] };
    let effects = vec![mk(true, true, "RadA"), mk(false, false, "Other"), mk(false, false, "Third")];
    let (ev, h, _) = status_effects_build(false, true, &effects, 10.0);
    assert!(ev.iter().any(|e| e == "tile:0:name:RadA"));
    assert!(!ev.iter().any(|e| e.starts_with("tile:1:")));
    assert!(ev.iter().any(|e| e == "tile32_visible:true"));
    assert_eq!(h, 10.0); // 採用は RadA の1件だけ
}

// ---- 0068db00: VATS 終了シーケンス ----
#[test]
fn x8db00_guards() {
    let inp = VatsExitIn { menu_present: false, menu_state: 1, unkf3: true, tile_present: true, ready: false, roll: 0.0, threshold: 0.0, entry_allowed: false, is_bit1: false, cam_mode: false, timer_dirty: true, controller_present: true };
    assert!(vats_exit(&inp).is_empty());
    let inp2 = VatsExitIn { menu_present: true, menu_state: 2, ..inp };
    assert!(vats_exit(&inp2).is_empty());
}
#[test]
fn x8db00_tile_missing_path() {
    let inp = VatsExitIn { menu_present: true, menu_state: 1, unkf3: false, tile_present: false, ready: false, roll: 0.0, threshold: 0.0, entry_allowed: false, is_bit1: false, cam_mode: false, timer_dirty: true, controller_present: true };
    assert_eq!(vats_exit(&inp), vec!["msg:0x3002", "set_unkf3", "queue_state:0", "flag_clear"]);
}
#[test]
fn x8db00_ready_path_with_entry() {
    let inp = VatsExitIn { menu_present: true, menu_state: 1, unkf3: true, tile_present: true, ready: true, roll: 0.5, threshold: 0.9, entry_allowed: true, is_bit1: false, cam_mode: false, timer_dirty: true, controller_present: true };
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
    // VV-91: 正典は中心から外側へ寄せる向き
    assert_eq!(marker_offset(5, 100.0, 100.0, 500, 400), (0, 50));
    assert_eq!(marker_offset(5, 900.0, 700.0, 500, 400), (1000, 750));
    assert_eq!(marker_offset(1, 300.0, 100.0, 500, 400), (300, 0));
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
    let inp = IfacePassIn { ready: false, has_node: true, menu_mode: false, is_current: false, has_target: true, shadow_flag: false, holder1_present: true, node2_present: true, im_flag7c: false, frustum_right: 1024.0, frustum_top: 768.0, renderer_mode200_zero: true };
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
    assert_eq!(char_setup_events(false, false), vec!["reset_state", "flag_off"]);
    let ev = char_setup_events(true, true);
    assert!(ev.len() > 10);
    assert!(ev.iter().any(|e| *e == "root_pos:0,-5,0"));
    assert!(ev.iter().any(|e| *e == "angle:0.5235987901687622"));
}

// ---- VV-96: 006954a0 本体要素 ----
fn update_in() -> VatsUpdateIn {
    VatsUpdateIn { gate: Gate::Proceed, limb_tile_zero: false, pre_latch: true, pre_blocked: false, gamepad: true, right_axis: (0, 0), release_first: false, release_second: false, health_detected: (false, false), key10_edge: false, key10_held: false, key10_low_ok: false, confirm_trigger: false, confirm_inner: false, cycle_ok: true, cost: 10.0, cost_override_zero: false, ap_branch: false, cancel_trigger: false, can_attack: false, is_melee: false, limb_count: 0, random_roll: 0.0, second_roll: false, success: false, insufficient_ap: false, no_ammo: false }
}
#[test]
fn x954a0_pre_stick_block_and_stick_flags() {
    // 前段: タイル無し→構築、ラッチ無し→ed00(1)、可視更新
    let mut s = VatsUpdateState::default();
    let mut inp = update_in();
    inp.limb_tile_zero = true;
    inp.pre_latch = false;
    inp.gamepad = false;
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 100, &mut |e| logs.push(e));
    let pos = |n: &str| logs.iter().position(|e| e == n).unwrap();
    assert!(pos("build_limb_tiles") < pos("call_ed00_1"));
    assert!(pos("call_ed00_1") < pos("visibility_update"));
    // スティック: 右軸のみ。大きく倒すとフラグ+時刻、左軸相当 (gamepad でない) では何も起きない
    let mut s = VatsUpdateState::default();
    let mut inp = update_in();
    inp.right_axis = (9000, 0);
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 777, &mut |e| logs.push(e));
    assert!(s.stick_flag6 && s.stick_tick == 777);
    // 中央へ戻すと解放チェーン (flag6) で選択処理し flag9 が立つ
    let mut inp = update_in();
    inp.right_axis = (0, 0);
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 800, &mut |e| logs.push(e));
    assert!(logs.contains(&"handle_selection:3".to_string()));
    assert!(s.stick_flag9);
    // ゲームパッドでなければスティック処理自体が無い
    let mut s = VatsUpdateState::default();
    let mut inp = update_in();
    inp.gamepad = false;
    inp.right_axis = (9000, 0);
    vats_update(&mut s, &inp, 777, &mut |_| {});
    assert!(!s.stick_flag6);
}
#[test]
fn x954a0_key10_machine_confirm_and_post_block() {
    // 0x10 状態機械: エッジで 1、離して 2
    let mut s = VatsUpdateState::default();
    let mut inp = update_in();
    inp.gamepad = false;
    inp.key10_edge = true;
    vats_update(&mut s, &inp, 0, &mut |_| {});
    assert_eq!(s.queue_flags, 1);
    assert!(!s.state_flag2);
    let mut inp = update_in();
    inp.gamepad = false;
    vats_update(&mut s, &inp, 0, &mut |_| {});
    assert_eq!(s.queue_flags, 2);
    assert!(s.state_flag2);
    // 確定: 状態2 + first フラグでのみキュー確定が出る
    s.first_flag = true;
    let mut inp = update_in();
    inp.gamepad = false;
    inp.confirm_trigger = true;
    inp.confirm_inner = true;
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 0, &mut |e| logs.push(e));
    assert!(logs.contains(&"queue_confirm".to_string()));
    assert!(logs.contains(&"recompute_chance".to_string()));
    // サイクル後ブロック (状態 != 4) とコスト上書き 0
    assert!(logs.contains(&"call_ed00_0".to_string()));
    let mut inp = update_in();
    inp.gamepad = false;
    inp.cost_override_zero = true;
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 0, &mut |e| logs.push(e));
    assert!(logs.contains(&"cost:0".to_string()));
    assert!(logs.contains(&"tile12_fa3:0".to_string()));
    // キャンセル分岐で戻る (攻撃構築へ進まない)
    let mut inp = update_in();
    inp.gamepad = false;
    inp.cancel_trigger = true;
    inp.can_attack = true;
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 0, &mut |e| logs.push(e));
    assert!(logs.contains(&"cancel_exit".to_string()));
    assert!(!logs.iter().any(|e| e.starts_with("queue_add")));
}
#[test]
fn x954a0_insufficient_ap_writes_fa3_one() {
    // 判別: AP 不足では tile12 の 0xfa3 へ 1 を書く (0 ではない)
    let mut s = VatsUpdateState::default();
    let mut inp = update_in();
    inp.gamepad = false;
    inp.insufficient_ap = true;
    let mut logs = Vec::new();
    vats_update(&mut s, &inp, 0, &mut |e| logs.push(e));
    assert!(logs.contains(&"tile12_fa3:1".to_string()));
    assert!(!logs.contains(&"tile_fa3_zero".to_string()));
}

// ---- VV-96: 0069ecb0 利用可否ゲート ----
#[test]
fn x9ecb0_body_respects_available() {
    // 判別: 利用不可では本体は空 (mode 14/15 と同じ入口ゲート)
    assert!(controller_body(false, 0, &[ChildKind::Normal], &[], &[false; 15]).is_empty());
    assert!(!controller_body(true, 0, &[ChildKind::Normal], &[], &[false; 15]).is_empty());
}

// ---- VV-96: 0069c6f0 / 0069d980 イベント要素 ----
#[test]
fn x9c6f0_missing_events_and_unconditional_scale() {
    let inp = PreviewIn { now: 0, rand_mod: 1, rand_val: 0, model_loaded: false, register_ok: true, geometry_is_node: false };
    let ev = race_preview_setup(&inp);
    // キャッシュ済みモデルでもスケールは適用される
    assert!(ev.contains(&"apply_scale_abs"));
    assert!(!ev.contains(&"load_model"));
    assert!(ev.contains(&"get_screen_object"));
    assert!(ev.contains(&"clear_flags_94_fc_104"));
    assert!(ev.contains(&"clear_150_154_a4"));
    assert!(ev.contains(&"set_model_translate"));
    assert!(ev.contains(&"model_update"));
    assert!(ev.contains(&"geometry_deactivate"));
    let pos = |n: &str| ev.iter().position(|e| *e == n).unwrap();
    assert!(pos("get_screen_object") < pos("call_699c10_0"));
    assert!(pos("geometry_deactivate") < pos("attach_zbuffer"));
    // フォールバックは attach/加算/更新/登録/末尾呼び出しを含む
    let inp2 = PreviewIn { register_ok: false, ..inp };
    let ev = race_preview_setup(&inp2);
    assert!(ev.contains(&"attach_light_child"));
    assert!(ev.contains(&"light_counter_add3"));
    assert!(ev.contains(&"light_update"));
    assert!(ev.contains(&"call_69b6e0"));
}
#[test]
fn x9d980_call_699c10_unconditional_and_button_shape() {
    let inp = PreviewIn { now: 0, rand_mod: 1, rand_val: 0, model_loaded: true, register_ok: true, geometry_is_node: false };
    let ev = power_menu_setup(&inp, true);
    // 登録成功でも 699c10 呼び出しは出る
    assert!(ev.contains(&"call_699c10_0"));
    assert!(!ev.contains(&"fallback_69d5b0"));
    assert!(ev.contains(&"resolve_button_shape"));
    let inp2 = PreviewIn { register_ok: false, ..inp };
    let ev = power_menu_setup(&inp2, true);
    let pos = |n: &str| ev.iter().position(|e| *e == n).unwrap();
    assert!(pos("fallback_69d5b0") < pos("call_699c10_0"));
}
