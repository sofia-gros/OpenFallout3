//! トレース先行テスト: 期待値は各正典本体の計算トレースから実装より先に確定した。
use fo3_gamebryo_core::reatk_b1_680000d2::m01::*;
use fo3_gamebryo_core::reatk_b1_680000d2::m02::*;

// ---- 00693aa0: 画面内判定は 0<x<1, 0<y<1 の厳密不等号（境界は不可視） ----
#[test]
fn aa0_screen_bounds_strict() {
    assert!(screen_visible(0.5, 0.5));
    assert!(!screen_visible(0.0, 0.5));
    assert!(!screen_visible(1.0, 0.5));
    assert!(!screen_visible(0.5, 0.0));
    assert!(!screen_visible(0.5, 1.0));
    assert!(!screen_visible(-0.1, 0.5));
}
#[test]
fn aa0_distance_gate() {
    assert!(!distance_accepted(1.99, 100.0));
    assert!(distance_accepted(2.0, 100.0));
    assert!(distance_accepted(100.0, 100.0));
    assert!(!distance_accepted(100.01, 100.0));
}
#[test]
fn aa0_first_pass_reject_and_los_skip() {
    let cfg = CollectCfg { max_distance: 100.0, mode: true, far_limit: 50.0, far_mult: 2.0, padding: 10.0 };
    let cands = vec![
        Candidate { rejected: true, distance: 10.0, los_ok: true, screen: (0.5, 0.5), bone_screens: vec![], has_node: true, bone_present: vec![], weapon_part: false, parts_empty: false },
        Candidate { rejected: false, distance: 10.0, los_ok: false, screen: (0.5, 0.5), bone_screens: vec![], has_node: true, bone_present: vec![], weapon_part: false, parts_empty: false },
        Candidate { rejected: false, distance: 30.0, los_ok: true, screen: (0.5, 0.5), bone_screens: vec![], has_node: true, bone_present: vec![true, false, true], weapon_part: true, parts_empty: false },
    ];
    let out = collect_first_pass(&cands, &cfg);
    assert_eq!(out.kinds, vec![1]);
    assert_eq!(out.furthest, 40.0); // 30 + padding 10
    assert!(out.found);
    assert_eq!(out.bone_part_counts, vec![2]);
    assert_eq!(out.weapon_parts, vec![true]);
}
#[test]
fn aa0_bone_scan_sets_found_and_empty_parts_kind2() {
    let cfg = CollectCfg { max_distance: 100.0, mode: true, far_limit: 500.0, far_mult: 2.0, padding: 0.0 };
    let cands = vec![Candidate { rejected: false, distance: 10.0, los_ok: true, screen: (2.0, 0.5), bone_screens: vec![None, Some((0.5, 0.5))], has_node: true, bone_present: vec![true], weapon_part: false, parts_empty: true }];
    let out = collect_first_pass(&cands, &cfg);
    assert!(out.found);
    assert_eq!(out.kinds, vec![2]); // parts 空なら kind=2 + part(-1)
    assert_eq!(out.extra_body_parts, vec![true]);
}
#[test]
fn aa0_far_invisible_skipped_but_visible_kept() {
    let cfg = CollectCfg { max_distance: 1000.0, mode: true, far_limit: 50.0, far_mult: 2.0, padding: 0.0 };
    let mk = |screen| Candidate { rejected: false, distance: 80.0, los_ok: true, screen, bone_screens: vec![], has_node: true, bone_present: vec![], weapon_part: false, parts_empty: false };
    let out = collect_first_pass(&[mk((2.0, 0.5)), mk((0.5, 0.5))], &cfg);
    assert_eq!(out.kinds, vec![1]); // 遠方不可視は落ち、可視だけ残る
    // 非 mode では limit*mult が効く: 80 <= 50*2 なので不可視でも残る
    let cfg2 = CollectCfg { mode: false, ..cfg };
    let out2 = collect_first_pass(&[mk((2.0, 0.5))], &cfg2);
    assert_eq!(out2.kinds, vec![1]);
}
#[test]
fn aa0_furthest_zero_no_padding_and_filter() {
    let cfg = CollectCfg { max_distance: 100.0, mode: true, far_limit: 50.0, far_mult: 2.0, padding: 10.0 };
    let out = collect_first_pass(&[], &cfg);
    assert_eq!(out.furthest, 0.0);
    assert_eq!(query_filter(0x1234), (0x1234 << 16) | 0x25);
    assert_eq!(part_flag_bytes(), [0, 0, 0, 1]);
    assert_eq!(scaled_coord(2.0, 3.0), 6.0f32);
}
#[test]
fn aa0_second_pass_gates() {
    let base = RefEntry { form_or_v220: false, flag23: false, flag11: false, flag5: false, distance: 10.0, can_target: true, projectile_self_owned: false };
    assert!(second_pass_accepted(&base, 0.0, true, 50.0, 2.0));
    let mut e = base.clone(); e.form_or_v220 = true;
    assert!(!second_pass_accepted(&e, 0.0, true, 50.0, 2.0));
    let mut e = base.clone(); e.flag11 = true;
    assert!(!second_pass_accepted(&e, 0.0, true, 50.0, 2.0));
    // furthest>0 かつ distance>furthest で落ちる。furthest=0 では落ちない
    assert!(!second_pass_accepted(&base, 5.0, true, 50.0, 2.0));
    let mut e = base.clone(); e.distance = 3.0;
    assert!(second_pass_accepted(&e, 5.0, true, 50.0, 2.0));
    // mode 距離上限: mode は limit そのもの、非 mode は limit*mult
    let mut e = base.clone(); e.distance = 60.0;
    assert!(!second_pass_accepted(&e, 0.0, true, 50.0, 2.0));
    assert!(second_pass_accepted(&e, 0.0, false, 50.0, 2.0));
    let mut e = base.clone(); e.can_target = false;
    assert!(!second_pass_accepted(&e, 0.0, true, 50.0, 2.0));
    let mut e = base.clone(); e.projectile_self_owned = true;
    assert!(!second_pass_accepted(&e, 0.0, true, 50.0, 2.0));
}
#[test]
fn aa0_ray_found_any_match() {
    assert!(!ray_found(&[false, false]));
    assert!(ray_found(&[false, true]));
    assert!(!ray_found(&[]));
}

// ---- 00691390: スコア = C1/max(vertical,fallback) + (C2 - wrapped)/C2 ----
#[test]
fn x1390_score_formula() {
    // angle 30, vertical 10: score = 100/10 + (180-30)/180
    let (score, horiz, vert) = target_score(30.0, 10.0, 100.0, 180.0, 360.0, 1.0);
    assert!((score - (10.0 + 150.0 / 180.0)).abs() < 1e-5);
    assert_eq!(horiz, 30.0);
    assert_eq!(vert, 10.0);
}
#[test]
fn x1390_score_wrap_over_180() {
    // angle 270 -> wrapped = 360-270 = 90
    let (score, horiz, _) = target_score(270.0, 10.0, 100.0, 180.0, 360.0, 1.0);
    assert!((score - (10.0 + 90.0 / 180.0)).abs() < 1e-5);
    assert_eq!(horiz, 90.0);
}
#[test]
fn x1390_score_vertical_fallback() {
    // vertical<=0 では fallback で割る
    let (score, _, _) = target_score(0.0, 0.0, 100.0, 180.0, 360.0, 4.0);
    assert!((score - (25.0 + 1.0)).abs() < 1e-5);
    let (score2, _, _) = target_score(0.0, -3.0, 100.0, 180.0, 360.0, 4.0);
    assert!((score2 - 26.0).abs() < 1e-5);
}
#[test]
fn x1390_best_selection_score_then_proximity() {
    let entries = vec![
        ScoredEntry { score: 1.0, horizontal: 100.0, vertical: 50.0, visible: false, parts: vec![0], kind: 2 },
        ScoredEntry { score: 2.0, horizontal: 100.0, vertical: 60.0, visible: false, parts: vec![0], kind: 2 },
        // score は低いが horizontal<閾値・可視・vertical が best より小さいので差し替わる
        ScoredEntry { score: 0.5, horizontal: 10.0, vertical: 40.0, visible: true, parts: vec![3, 1], kind: 1 },
    ];
    let sel = select_best(&entries, 20.0);
    assert_eq!(sel.best, Some(2));
    assert!(sel.found);
    assert_eq!(sel.selected_part, Some(1)); // kind==1 の対象では kind==1 の part を選ぶ
}
#[test]
fn x1390_best_no_candidate() {
    let entries = vec![ScoredEntry { score: 0.0, horizontal: 100.0, vertical: 50.0, visible: false, parts: vec![0], kind: 2 }];
    let sel = select_best(&entries, 20.0);
    assert_eq!(sel.best, None); // score 0 は bestScore 0 を超えない
    assert!(!sel.found);
}
#[test]
fn x1390_panel_offsets() {
    assert_eq!(panel_offset(500.0, 100.0, 2.0), 402.0f32);
    assert_eq!(usable_panel_height(800.0, 50.0), 750.0f32);
    assert_eq!(center_panel_x(1000, 200.0, 0.5), 400.0f32); // 500 - 200*0.5
    assert_eq!(bottom_panel_y(900, 20, 88), 900 - (40 + 88));
}
#[test]
fn x1390_ap_points_and_ratio() {
    let (max, cur) = ap_points(50.0, 80.0);
    assert_eq!((max, cur), (80.0, 80.0)); // max は maximum と current の大きい方、0 で下限
    let (max2, cur2) = ap_points(-5.0, -1.0);
    assert_eq!((max2, cur2), (0.0, 0.0));
    assert_eq!(ap_ratio(80.0, 80.0), 1.0);
}
#[test]
fn x1390_weapon_and_mode_rules() {
    assert!(weapon_hides_tile(false, 5));
    assert!(weapon_hides_tile(true, 2));
    assert!(weapon_hides_tile(true, 10));
    assert!(!weapon_hides_tile(true, 5));
    assert_eq!(mode_index(true), 27);
    assert_eq!(mode_index(false), 21);
    assert!(cost_dimmed(10.0, 20.0));
    assert!(!cost_dimmed(20.0, 20.0));
    assert!(depth_restore_applies(6006.0, 6006.0, 1.0));
    assert!(!depth_restore_applies(2.0, 6006.0, 1.0));
}
#[test]
fn x1390_tile_loops_counts() {
    let c = tile_loop_counts(7);
    assert_eq!(c, TileCounts { unk80: 7, unk7c: 11, unk78: 10 }); // 7 / 10+1 / 10
}
#[test]
fn x1390_open_gate() {
    // 既存メニューあり or 0x3f4 チェック成立で即 false
    assert_eq!(open_gate(true, false, 1, false), OpenGate::ReturnFalse);
    assert_eq!(open_gate(false, true, 1, false), OpenGate::ReturnFalse);
    // リスト空: flag19 があればイベント後に false、無ければそのまま false
    assert_eq!(open_gate(false, false, 0, true), OpenGate::EmptyWithEvent);
    assert_eq!(open_gate(false, false, 0, false), OpenGate::ReturnFalse);
    assert_eq!(open_gate(false, false, 2, false), OpenGate::Proceed);
    // 無効対象の掃除: isActor かつ invalid のものだけ除去対象
    assert!(cleanup_removes(true, true));
    assert!(!cleanup_removes(true, false));
    assert!(!cleanup_removes(false, true));
}

// ---- VV-96: 00693aa0 部位リストとフォールバック ----
#[test]
fn aa0_created_target_has_full_parts_list() {
    // 判別: 対象1件に骨全部の部位リストが載り、武器部位が末尾に付く。
    // 部位リストが空の対象だけが種別2。
    let cfg = CollectCfg { max_distance: 100.0, mode: true, far_limit: 50.0, far_mult: 2.0, padding: 0.0 };
    let cands = vec![
        Candidate { rejected: false, distance: 30.0, los_ok: true, screen: (0.5, 0.5), bone_screens: vec![], has_node: true, bone_present: vec![true, false, true], weapon_part: true, parts_empty: false },
        Candidate { rejected: false, distance: 30.0, los_ok: true, screen: (0.5, 0.5), bone_screens: vec![], has_node: true, bone_present: vec![false, false], weapon_part: false, parts_empty: true },
    ];
    let inp = CollectFullIn { ready_a: false, ready_b: false, second_pass_accepted_count: 0, ray_block_1: vec![], ray_block_2: vec![] };
    let (found, created) = collect_targets_full(&cands, &cfg, &inp, &mut |_| {});
    assert!(found);
    assert_eq!(created[0], CreatedTarget { kind: 1, parts: vec![0, 2, 14] });
    assert_eq!(created[1], CreatedTarget { kind: 2, parts: vec![-1] });
}
#[test]
fn aa0_fallback_does_not_set_found() {
    // 判別: フォールバック呼び出しがあっても戻り値 found は false のまま。
    let cfg = CollectCfg { max_distance: 100.0, mode: true, far_limit: 50.0, far_mult: 2.0, padding: 0.0 };
    let inp = CollectFullIn { ready_a: false, ready_b: false, second_pass_accepted_count: 0, ray_block_1: vec![false], ray_block_2: vec![false] };
    let mut logs = Vec::new();
    let (found, _) = collect_targets_full(&[], &cfg, &inp, &mut |e| logs.push(e));
    assert!(!found);
    assert!(logs.contains(&"fallback_search"));
}

// ---- VV-96: 00691390 テクスチャ無条件・最終ブロック深度 ----
#[test]
fn x1390_texture_unconditional_and_depth_gate() {
    let base = VatsInitIn { menu_present: true, menu_id_ok: true, menu_has_tile: false, effect_enabled: false, fail_step: None, target_count: 0, root_fa7: 6006.0, depth: 3.0, output_ok: true, string_gate: false };
    let mut logs = Vec::new();
    assert!(vats_menu_init(&base, &mut |e| logs.push(e)));
    assert!(logs.contains(&"create_texture".to_string()));
    assert!(logs.contains(&"image_active".to_string()));
    assert!(logs.contains(&"set_depth".to_string()));
    assert!(logs.contains(&"clear_flag743e".to_string()));
    // trait が対象値でなければ深度書き込みは無い
    let other = VatsInitIn { root_fa7: 55.0, ..base.clone() };
    let mut logs = Vec::new();
    assert!(vats_menu_init(&other, &mut |e| logs.push(e)));
    assert!(!logs.contains(&"set_depth".to_string()));
    // 102.0 でも書く
    let v102 = VatsInitIn { root_fa7: 102.0, ..base.clone() };
    let mut logs = Vec::new();
    assert!(vats_menu_init(&v102, &mut |e| logs.push(e)));
    assert!(logs.contains(&"set_depth".to_string()));
}
