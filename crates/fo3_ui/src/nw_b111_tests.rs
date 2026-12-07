//! B111 テスト: 期待値は TEST-EXPECTATIONS.md のとおり実装前にトレースから作成。
use crate::nw_b111_cmp::*;
use crate::nw_b111_core::*;

#[test]
fn grid_permute_640000() {
    let src = vec![vec![b'a', b'b'], vec![b'c', b'd']];
    let order = vec![1u8, 0u8];
    let mut init = |n: u8| vec![vec![0u8; n as usize]; n as usize];
    let dest = b111_00640000_grid_permute(&src, &order, 2, &mut init);
    assert_eq!(dest, vec![vec![b'd', b'c'], vec![b'b', b'a']]);
}
#[test]
fn angle_644100() {
    let mut id = |a: f32| a as f64;
    assert!((b111_00644100_angle_degrees((0.0, 0.0), (0.0, 5.0), &mut id)).abs() < 1e-4);
    let mut id2 = |a: f32| a as f64;
    assert!((b111_00644100_angle_degrees((0.0, 0.0), (-5.0, 0.0), &mut id2) - 180.0).abs() < 0.01);
}
#[test]
fn angle_644100_factor_precision_f32() {
    // VV-71 回帰: 正典の因子は 180.0f / 3.14159265f を f32 で割ってから widen する。
    // atanf(1) のとき正典値は f64 で割る旧計算と約 2.5e-6 違い、判別可能（数値検証済み）。
    let mut id = |a: f32| a as f64;
    let got = b111_00644100_angle_degrees((0.0, 0.0), (1.0, 1.0), &mut id);
    let canon = (1.0f32.atan() as f64) * ((180.0f32 / 3.14159265f32) as f64);
    let old_f64 = (1.0f32.atan() as f64) * (180.0f64 / 3.14159265f64);
    assert!(canon != old_f64);
    assert_eq!(got, canon);
}
#[test]
fn angle_644100_pi_addend_is_float_pi_widened() {
    // VV-73 回帰: 正典の π 加算リテラルは末尾 f の float リテラルであり、
    // 加算される double 値は (double)(float)π = 3.1415927410125732421875。
    // f64 リテラル 3.14159265358979323846 を加える旧形とは、この witness で
    // atanf の結果が 1 ulp 違い、最終値も判別可能に異なる（RA-80 実測:
    // 正典モデル 134.9999929292826 vs 旧形 134.999979268905）。
    let dx: f32 = 1.0000002384185791015625;
    let dy: f32 = -1.0;
    let atan = (dx / dy).atan();
    let factor = (180.0f32 / 3.14159265f32) as f64;
    let canon_angle = (atan as f64 + (3.14159265358979323846f32 as f64)) as f32;
    let canon = canon_angle as f64 * factor;
    let old_angle = (atan as f64 + 3.14159265358979323846f64) as f32;
    let old = old_angle as f64 * factor;
    // 判別可能性を数値で示す: 正典形と旧形は異なる結果を返す。
    assert_ne!(canon_angle, old_angle);
    assert_ne!(canon, old);
    assert!((canon - 134.9999929292826).abs() < 1e-9, "canon={canon}");
    assert!((old - 134.999979268905).abs() < 1e-9, "old={old}");
    let mut id = |a: f32| a as f64;
    let got = b111_00644100_angle_degrees((0.0, 0.0), (dx, dy), &mut id);
    assert_eq!(got, canon);
}
#[test]
fn compare_distance_645920_f32_rounding() {
    use crate::nw_b111_extra::*;
    // VV-71 回帰: f32 では 4096^2+1 の自己内積が 4096^2 へ丸まり同距離 (0) になる。
    // 全て f64 の旧計算では 16777216 < 16777217 で -1 / 1 になり、判別可能（数値検証済み）。
    assert_eq!(b111_00645920_compare_distance((0.0, 0.0, 0.0), (4096.0, 0.0, 0.0), (4096.0, 1.0, 0.0)), 0);
    assert_eq!(b111_00645920_compare_distance((0.0, 0.0, 0.0), (4096.0, 1.0, 0.0), (4096.0, 0.0, 0.0)), 0);
}
#[test]
fn small_predicates() {
    assert_eq!(b111_006440e0_contains_inverted(true), 0);
    assert_eq!(b111_006440e0_contains_inverted(false), 1);
    assert_eq!(b111_00645c20_node_is_empty(false, false), 1);
    assert_eq!(b111_00645c20_node_is_empty(true, false), 0);
    assert!(b111_00653050_outer_char_check(None));
    assert!(!b111_00653050_outer_char_check(Some('.')));
    assert!(b111_00653050_outer_char_check(Some('x')));
    assert_eq!(b111_00652de0_global_value_or_zero(None), 0);
    assert_eq!(b111_00652de0_global_value_or_zero(Some(7)), 7);
    assert_eq!(b111_0065a060_pick_28_or_20(true), 28);
    assert_eq!(b111_0065a060_pick_28_or_20(false), 20);
    assert_eq!(b111_0065d7d0_below_square(Some(3), 2), 1);
    assert_eq!(b111_0065d7d0_below_square(Some(4), 2), 0);
    assert_eq!(b111_0065d7d0_below_square(None, 2), 0);
    assert_eq!(b111_0065d800_tile_value_or_one(None), 1.0);
    assert_eq!(b111_0065d800_tile_value_or_one(Some(2.5)), 2.5);
    assert_eq!(b111_0065d380_current_differs(Some(3), 4), 1);
    assert_eq!(b111_0065d380_current_differs(Some(3), 3), 0);
    assert_eq!(b111_0065d380_current_differs(None, 3), 0);
    assert_eq!(b111_0065d560_blocked(false, false, false), 1);
    assert_eq!(b111_0065d560_blocked(true, false, false), 0);
    assert!(b111_006552f0_tile_enabled(true, true));
    assert!(!b111_006552f0_tile_enabled(false, true));
}
#[test]
fn indexed_store_649bf0() {
    let mut v = vec![0u32; 80];
    b111_00649bf0_indexed_store(&mut v, 1, 9);
    b111_00649bf0_indexed_store(&mut v, 74, 8);
    b111_00649bf0_indexed_store(&mut v, 75, 7);
    b111_00649bf0_indexed_store(&mut v, 0, 6);
    assert_eq!(v[1], 9);
    assert_eq!(v[74], 8);
    assert_eq!(v[75], 0);
    assert_eq!(v[0], 0);
}
#[test]
fn comparators() {
    assert_eq!(b111_0065d3b0_compare(128.0, 255.0, 0.0, 0.0), 1);
    assert_eq!(b111_0065d3b0_compare(255.0, 128.0, 0.0, 0.0), -1);
    assert_eq!(b111_0065d3b0_compare(1.0, 2.0, 3.0, 4.0), -1);
    assert_eq!(b111_0065d3b0_compare(1.0, 2.0, 5.0, 4.0), 1);
    assert_eq!(b111_0065d3b0_compare(1.0, 2.0, 4.0, 4.0), 0);
    let mut seam = || 42;
    assert_eq!(b111_006550f0_compare(1.0, 2.0, 0, 0, &mut seam), 1);
    assert_eq!(b111_006550f0_compare(2.0, 1.0, 0, 0, &mut seam), -1);
    assert_eq!(b111_006550f0_compare(1.0, 1.0, 1, 2, &mut seam), -1);
    assert_eq!(b111_006550f0_compare(1.0, 1.0, 2, 2, &mut seam), 42);
}
#[test]
fn counts() {
    assert_eq!(b111_count_minus_prop(&[true, false, true], 0.5), 2);
    assert_eq!(b111_count_minus_prop(&[true, false, true], 1.9), 1);
    assert_eq!(
        b111_006557c0_count_accepted(true, &[Some(true), Some(false), None, Some(true)]),
        1
    );
    assert_eq!(b111_006557c0_count_accepted(false, &[Some(true)]), 0);
}
#[test]
fn op_order_and_gates() {
    // 0065a1f0: 呼び出し順 2,3,0,1、短絡
    let mut seen: Vec<u32> = Vec::new();
    let r = {
        let mut chk = |s: u32, _c: u32| {
            seen.push(s);
            s == 3
        };
        b111_0065a1f0_any_control(&mut chk, 9)
    };
    assert!(r);
    assert_eq!(seen, vec![2, 3]);
    let mut ops: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d320_enable_layout(false, &mut ops);
    assert!(ops.is_empty());
    b111_0065d320_enable_layout(true, &mut ops);
    assert_eq!(ops, vec![(0xfa1, 348.0, true), (0xfa2, 170.0, true)]);
    let mut called = 0;
    b111_00641b50_refresh_if_due(10, 9, &mut || called += 1);
    b111_00641b50_refresh_if_due(9, 9, &mut || called += 1);
    assert_eq!(called, 1);
    let mut st = 0u32;
    b111_0065a170_set_state_seven(Some(&mut st));
    assert_eq!(st, 7);
}
#[test]
fn level_progress_and_allowed() {
    let mut bound = |lv: i32| if lv == 3 { 100.0 } else { 300.0 };
    assert_eq!(b111_00657c10_level_progress(3, 99, 200.0, &mut bound), 0.5);
    let mut bound2 = |_: i32| 0.0;
    assert_eq!(b111_00657c10_level_progress(99, 99, 200.0, &mut bound2), 0.0);
    assert!(b111_0065e9b0_menu_allowed(false, true, &[], 5));
    assert!(!b111_0065e9b0_menu_allowed(true, true, &[], 5));
    assert!(!b111_0065e9b0_menu_allowed(true, false, &[Some(1), Some(5)], 5));
    assert!(b111_0065e9b0_menu_allowed(true, false, &[Some(1), None, Some(5)], 5));
    assert_eq!(b111_00646610_scan_or_deactivate(true, &[false, true]), (true, true));
    assert_eq!(b111_00646610_scan_or_deactivate(true, &[false]), (false, false));
    assert_eq!(b111_00646610_scan_or_deactivate(false, &[true]), (false, false));
}

#[test]
fn extra_small_rows() {
    use crate::nw_b111_extra::*;
    use std::cell::RefCell;
    // 00641c90 order
    let log = RefCell::new(Vec::new());
    let mut df = || log.borrow_mut().push("first");
    let mut ds = || log.borrow_mut().push("second");
    b111_00641c90_destroy_pair(&mut df, &mut ds);
    assert_eq!(*log.borrow(), vec!["first", "second"]);
    // 00644790
    assert_eq!(b111_00644790_global_value(None), None);
    assert_eq!(b111_00644790_global_value(Some(7)), Some(7));
    // 00645840
    let mut sel = Some(3usize);
    assert!(!b111_00645840_clear_selected(true, &mut sel, 4));
    assert_eq!(sel, Some(3));
    assert!(b111_00645840_clear_selected(true, &mut sel, 3));
    assert_eq!(sel, None);
    let mut sel2 = Some(3usize);
    assert!(!b111_00645840_clear_selected(false, &mut sel2, 3));
    assert_eq!(sel2, Some(3));
    // 00645a70
    let mut act = true; let mut flag = 0u32;
    b111_00645a70_deactivate(Some(&mut act), &mut flag);
    assert!(!act && flag == 1);
    let mut flag2 = 0u32;
    b111_00645a70_deactivate(None, &mut flag2);
    assert_eq!(flag2, 1);
    // 006483d0
    let mut mode = false; let mut fl = 0u32;
    b111_006483d0_set_mode(true, Some((&mut mode, &mut fl, 2, true)), true);
    assert!(mode && fl == 0);
    b111_006483d0_set_mode(true, Some((&mut mode, &mut fl, 2, true)), false);
    assert!(!mode && fl == 1);
    let mut mode2 = true; let mut fl2 = 0u32;
    b111_006483d0_set_mode(true, Some((&mut mode2, &mut fl2, 0, true)), false);
    assert!(mode2 && fl2 == 0);
    // 00645920
    assert_eq!(b111_00645920_compare_distance((0.0,0.0,0.0),(3.0,0.0,0.0),(1.0,0.0,0.0)), 1);
    assert_eq!(b111_00645920_compare_distance((0.0,0.0,0.0),(1.0,0.0,0.0),(3.0,0.0,0.0)), -1);
    assert_eq!(b111_00645920_compare_distance((0.0,0.0,0.0),(1.0,0.0,0.0),(-1.0,0.0,0.0)), 0);
    // 006457b0
    let calls = RefCell::new(Vec::new());
    let mut st = |slot: usize, text: &str| calls.borrow_mut().push((slot, text.to_string()));
    b111_006457b0_set_pair_text(42, 1, 2, "CONST", &mut st);
    assert_eq!(*calls.borrow(), vec![(1usize, "42".to_string()), (2usize, "CONST".to_string())]);
    // 00653590
    let pushed = RefCell::new(Vec::new());
    let mut push = |v: i64| pushed.borrow_mut().push(v);
    let mut chk_t = |_a: i32| true;
    b111_00653590_collect_value(Some((99i64, &mut chk_t)), &mut push);
    let mut chk_f = |_a: i32| false;
    b111_00653590_collect_value(Some((5i64, &mut chk_f)), &mut push);
    b111_00653590_collect_value(None, &mut push);
    assert_eq!(*pushed.borrow(), vec![99]);
    // 006482c0
    let mut active = true;
    let removed = RefCell::new(Vec::new());
    let mut rm = |f: u64| removed.borrow_mut().push(f);
    b111_006482c0_remove_first(true, Some((77u64, 3, true)), &mut active, &mut rm);
    assert_eq!(*removed.borrow(), vec![77]);
    assert!(!active);
    let mut active2 = true;
    let mut rm2 = |_f: u64| panic!("must not remove");
    b111_006482c0_remove_first(true, Some((77u64, 0, true)), &mut active2, &mut rm2);
    assert!(active2);
    // 00644490 (no object)
    let mut slot = 0u32;
    let events = RefCell::new(Vec::new());
    let mut fetch = || 5u32;
    let mut tzv = || true;
    let mut tht = || true;
    let mut so = |_o: u64| events.borrow_mut().push("set");
    let mut sv = |_v: u32| events.borrow_mut().push("val");
    b111_00644490_apply_if_clear(&mut fetch, &mut slot, None, &mut tzv, &mut tht, &mut so, &mut sv);
    assert_eq!(slot, 5);
    assert!(events.borrow().is_empty());
    // 00644490 (all guards pass): fetch returns 1 then 2
    let cnt = RefCell::new(0u32);
    let mut fetch2 = || { let mut c = cnt.borrow_mut(); *c += 1; *c };
    let mut slot2 = 0u32;
    let vals = RefCell::new(Vec::new());
    let mut tzv2 = || true;
    let mut tht2 = || true;
    let mut so2 = |o: u64| vals.borrow_mut().push(o as u32);
    let mut sv2 = |v: u32| vals.borrow_mut().push(v);
    b111_00644490_apply_if_clear(&mut fetch2, &mut slot2, Some(9u64), &mut tzv2, &mut tht2, &mut so2, &mut sv2);
    assert_eq!(slot2, 1);
    assert_eq!(*vals.borrow(), vec![9, 2]);
    // 00645660
    let mut state = 7u32;
    let ev = RefCell::new(Vec::new());
    let mut chk = |_a: u32, _b: i32| false;
    let mut stx = |t: &str| ev.borrow_mut().push(format!("text:{}", t));
    let mut svl = |tag: u32, v: f32| ev.borrow_mut().push(format!("val:{}:{}", tag, v));
    b111_00645660_reset_state(&mut chk, "TXT", &mut stx, &mut svl, &mut state);
    assert_eq!(state, 0);
    assert_eq!(*ev.borrow(), vec!["text:TXT".to_string(), "val:4003:0".to_string()]);
    let mut state2 = 7u32;
    let ev2 = RefCell::new(Vec::new());
    let mut chk2 = |_a: u32, _b: i32| true;
    let mut stx2 = |t: &str| ev2.borrow_mut().push(format!("text:{}", t));
    let mut svl2 = |tag: u32, v: f32| ev2.borrow_mut().push(format!("val:{}:{}", tag, v));
    b111_00645660_reset_state(&mut chk2, "TXT", &mut stx2, &mut svl2, &mut state2);
    assert_eq!(*ev2.borrow(), vec!["val:4003:0".to_string()]);
}

// ---- VV-70: 特性 ID レジストリ機構 (0065d590 / 0065d860 / 0065d890 のキー源) ----
use crate::nw_b111_traits::*;

#[test]
fn trait_registry_counter_starts_at_10000_in_encounter_order() {
    let mut reg = TraitIdRegistry::new();
    assert_eq!(reg.register("_alpha"), 10000);
    assert_eq!(reg.register("_beta"), 10001);
    assert_eq!(reg.register("_gamma"), 10002);
}

#[test]
fn trait_registry_reregister_is_stable() {
    let mut reg = TraitIdRegistry::new();
    assert_eq!(reg.register("_alpha"), 10000);
    assert_eq!(reg.register("_beta"), 10001);
    // 同名の再登録は既存 ID を返し、カウンタを消費しない。
    assert_eq!(reg.register("_alpha"), 10000);
    assert_eq!(reg.register("_gamma"), 10002);
}

#[test]
fn trait_lookup_unregistered_returns_sentinel_without_registering() {
    let mut reg = TraitIdRegistry::new();
    assert_eq!(reg.lookup("_missing"), TRAIT_ID_UNREGISTERED);
    assert_eq!(TRAIT_ID_UNREGISTERED, 0x8000_0000);
    // 参照は登録を起こさない: その後の登録が最初の ID を受ける。
    assert_eq!(reg.register("_missing"), 10000);
    assert_eq!(reg.lookup("_missing"), 10000);
}

#[test]
fn trait_snapshot_before_registration_keeps_sentinel() {
    let mut reg = TraitIdRegistry::new();
    let snap = reg.snapshot_map_menu_keys();
    assert_eq!(snap.selected, TRAIT_ID_UNREGISTERED);
    assert_eq!(snap.magnification, TRAIT_ID_UNREGISTERED);
    // スナップショット後の登録は保持済みの値に遡らない。
    reg.register("_selected");
    reg.register("_Magnification");
    assert_eq!(snap.selected, TRAIT_ID_UNREGISTERED);
    assert_eq!(snap.magnification, TRAIT_ID_UNREGISTERED);
    // 新しいスナップショットは登録後の ID を拾う。
    let snap2 = reg.snapshot_map_menu_keys();
    assert_eq!(snap2.selected, 10000);
    assert_eq!(snap2.magnification, 10001);
}

#[test]
fn trait_rows_use_snapshot_keys_registered() {
    let mut reg = TraitIdRegistry::new();
    // 遭遇順: "_other" が先、次に 2 名前。
    assert_eq!(reg.register("_other"), 10000);
    assert_eq!(reg.register("_selected"), 10001);
    assert_eq!(reg.register("_Magnification"), 10002);
    let snap = reg.snapshot_map_menu_keys();

    let mut ops: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d590_tile_set_zero(snap.selected, &mut ops);
    assert_eq!(ops, vec![(10001, 0.0, true)]);

    let mut ops2: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d860_set_if_holder(true, snap.magnification, 2.5, &mut ops2);
    assert_eq!(ops2, vec![(10002, 2.5, true)]);

    // ホルダなしでは何も書かない (キー値に依らない)。
    let mut ops3: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d860_set_if_holder(false, snap.magnification, 2.5, &mut ops3);
    assert!(ops3.is_empty());
}

#[test]
fn trait_rows_use_snapshot_keys_sentinel() {
    // 何も登録せずに構築したスナップショット: 両行とも番兵値がキーになる。
    let reg = TraitIdRegistry::new();
    let snap = reg.snapshot_map_menu_keys();

    let mut ops: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d590_tile_set_zero(snap.selected, &mut ops);
    assert_eq!(ops, vec![(0x8000_0000, 0.0, true)]);

    let mut ops2: Vec<(u32, f32, bool)> = Vec::new();
    b111_0065d860_set_if_holder(true, snap.magnification, 1.0, &mut ops2);
    assert_eq!(ops2, vec![(0x8000_0000, 1.0, true)]);
}
