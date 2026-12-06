//! トレースだけから書いた期待値 (実装より先に作成)。
//! 各テストは原典本体の条件評価・分岐・定数をそのまま期待値にしたもの。

use fo3_gamebryo_core::reatk_b1_e0000::dispatch::*;
use fo3_gamebryo_core::reatk_b1_e0000::flags::*;
use fo3_gamebryo_core::reatk_b1_e0000::list_ops::*;
use fo3_gamebryo_core::reatk_b1_e0000::math::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---- flags / predicates ----

#[test]
fn range_3a_to_40_only() {
    // 0x004e68c0: switch cases 0x3a..=0x40 -> true, else false
    for v in [0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40] {
        assert!(is_in_3a_40_range(v));
    }
    for v in [0, 0x39, 0x41, -1] {
        assert!(!is_in_3a_40_range(v));
    }
}

#[test]
fn flag_8000_set_clear() {
    // 0x004e6af0
    assert_eq!(apply_flag_8000(0x1234, true), 0x9234);
    assert_eq!(apply_flag_8000(0x9234, false), 0x1234);
}

#[test]
fn flag_40000_set_clear() {
    // 0x004e6a90
    assert_eq!(apply_flag_40000(0, true), 0x40000);
    assert_eq!(apply_flag_40000(0x40000, false), 0);
}

#[test]
fn type1c_and_flag40() {
    // 0x004e91a0
    assert!(pred_type1c_flag(0x1c, 0x40, 0x40));
    assert!(!pred_type1c_flag(0x1c, 0, 0x40));
    assert!(!pred_type1c_flag(0x1d, 0x40, 0x40));
}

#[test]
fn type1c_and_flag100() {
    // 0x004e9180
    assert!(pred_type1c_flag(0x1c, 0x100, 0x100));
    assert!(!pred_type1c_flag(0x1c, 0x40, 0x100));
}

#[test]
fn flag100_skipped_for_type1c() {
    // 0x004e69f0: typeID != 0x1c のときだけ 0x100 を set/clear
    assert_eq!(apply_flag100_unless_type1c(0x1c, 0, true), 0);
    assert_eq!(apply_flag100_unless_type1c(0x10, 0, true), 0x100);
    assert_eq!(apply_flag100_unless_type1c(0x10, 0x100, false), 0);
}

#[test]
fn rec_byte1e_bit9() {
    // 0x004e6940: rec.byte04 != 0x1e -> 0, else (field08 >> 9) & 1
    assert_eq!(rec_bit9(0x1d, 0x200), 0);
    assert_eq!(rec_bit9(0x1e, 0x200), 1);
    assert_eq!(rec_bit9(0x1e, 0x1ff), 0);
}

#[test]
fn node_byte22_bit9() {
    // 0x004e6960: node.byte04 != 0x22 -> false, else ((field08 >> 9) & 1) != 0
    assert!(!node_bit9(0x21, 0x200));
    assert!(node_bit9(0x22, 0x200));
    assert!(!node_bit9(0x22, 0x400));
}

#[test]
fn availability_predicate() {
    // 0x004e8fe0: flags & 0x820 -> false; type==0x1c かつ (flags>>23)&1 -> false; 他は true
    assert!(!is_available(0x800, 0x10));
    assert!(!is_available(0x020, 0x10));
    assert!(!is_available(0x80_0000, 0x1c));
    assert!(is_available(0x80_0000, 0x10));
    assert!(is_available(0, 0x1c));
}

#[test]
fn furniture_condition_branches() {
    // 0x004ec110: type==0x27 || !flag のときだけ seam を呼び != -1 を返す
    let calls = Rc::new(RefCell::new(0u32));
    let c = calls.clone();
    let seam = move |_flag: bool| {
        *c.borrow_mut() += 1;
        5 // -1 でない戻り (seam の戻り値そのものは未同定)
    };
    assert!(furniture_ok(0x27, true, &seam));
    assert_eq!(*calls.borrow(), 1);
    assert!(furniture_ok(0x10, false, &seam));
    assert_eq!(*calls.borrow(), 2);
    assert!(!furniture_ok(0x10, true, &seam));
    assert_eq!(*calls.borrow(), 2); // 呼ばれない
}

// ---- math ----

#[test]
fn matrix3_copy_returns_dst() {
    // 0x004e7c90
    let src = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    let mut dst = [[0.0; 3]; 3];
    copy_matrix3(&mut dst, &src);
    assert_eq!(dst, src);
}

#[test]
fn packed_floor_pair() {
    // 0x004fc8d0: hx=floor(x), hy=floor(y), (hx << 16) | (hy & 0xffff)
    assert_eq!(pack_floor_pair(3.7, 2.2), (3 << 16) | 2);
    assert_eq!(pack_floor_pair(-1.2, -0.5), ((-2) << 16) | ((-1) & 0xffff));
    assert_eq!(pack_floor_pair(0.0, 0.0), 0);
}

#[test]
fn quat_normalize_and_zero() {
    // 0x004e5c20
    let mut q = [0.0f32, 3.0, 0.0, 4.0]; // x,y,z,w
    normalize_quat(&mut q);
    assert!((q[1] - 0.6).abs() < 1e-6 && (q[3] - 0.8).abs() < 1e-6);
    let mut z = [0.0f32; 4];
    normalize_quat(&mut z); // len==0 -> inv=0, そのまま 0
    assert_eq!(z, [0.0; 4]);
}

#[test]
fn scaled_triple_uses_default_without_field() {
    // 0x004e9330: 定数 6.999040126800537 を各成分へ
    let out = scaled_triple(None, [1.0, 2.0, 3.0]);
    let k = 6.999040126800537f64;
    assert_eq!(out[0], (1.0f64 * k) as f32);
    assert_eq!(out[2], (3.0f64 * k) as f32);
    let out2 = scaled_triple(Some([0.5, 0.0, 0.0]), [9.0, 9.0, 9.0]);
    assert_eq!(out2[0], (0.5f64 * k) as f32);
}

// ---- dispatch ----

#[test]
fn forward_or_zero() {
    // 0x004e8ab0 / 0x004f5730 / 0x004e7b60 の共通形: 無ければ 0
    assert_eq!(forward2(None::<&dyn Fn(i32, i32) -> i32>, 3, 4), 0);
    assert_eq!(forward2(Some(&|a: i32, b: i32| a + b), 3, 4), 7);
    assert_eq!(call_or_zero(None::<&dyn Fn() -> i32>), 0);
    assert_eq!(call_or_zero(Some(&|| 42)), 42);
    assert_eq!(entry_value(None), 0);
    assert_eq!(entry_value(Some(7)), 7);
}

#[test]
fn chain_lookup_apply() {
    // 0x004e8650: lookup が None なら None、あれば apply 結果
    let none: Option<i32> = chain_apply(None::<&dyn Fn() -> Option<i32>>, &|v: i32| v + 1, 10);
    assert_eq!(none, None);
    let some = chain_apply(Some(&|| Some(5)), &|v: i32| v + 1, 10);
    assert_eq!(some, Some(6));
}

#[test]
fn base_slot_word_cases() {
    // 0x004ec0f0: base が None なら 0、あれば +0xc のワード
    assert_eq!(base_slot_word(None), 0);
    assert_eq!(base_slot_word(Some(0xdead)), 0xdead);
}

#[test]
fn id_match_subcall() {
    // 0x004e7760: field が2つの大域値のどちらかと一致すれば subcall、他は 0
    assert_eq!(id_match_call(5, 5, 9, &|| 77), 77);
    assert_eq!(id_match_call(9, 5, 9, &|| 77), 77);
    assert_eq!(id_match_call(7, 5, 9, &|| 77), 0);
}

#[test]
fn text_length_rule() {
    // 0x004e9260: 無ければ 0、length==0xffff なら strlen、他は length
    assert_eq!(text_length(None), 0);
    assert_eq!(text_length(Some((0xffff, 12))), 12);
    assert_eq!(text_length(Some((3, 12))), 3);
}

#[test]
fn search_active_cases() {
    // 0x004e8d80: data があり active なら true
    assert!(!search_active(None));
    assert!(!search_active(Some(false)));
    assert!(search_active(Some(true)));
}

// ---- list ops ----

#[test]
fn register_four_forms() {
    // 0x004ff470: tag = 0x44414900 + index, 非null のみ登録、順序は index 順
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |tag: u32, id: u32| l.borrow_mut().push((tag, id));
    register_forms([Some(10), None, Some(30), Some(40)], &seam);
    assert_eq!(
        *log.borrow(),
        vec![(0x44414900, 10), (0x44414902, 30), (0x44414903, 40)]
    );
}

#[test]
fn release_counter_releases_both_slots_at_zero() {
    // 0x004fca10: --counter != 0 なら何もしない。0 で slot1→slot2 の順に解放し null 化
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |v: u32| l.borrow_mut().push(v);
    let mut st = ReleaseState { counter: 2, slot1: Some(11), slot2: Some(22) };
    release_tick(&mut st, &seam);
    assert!(log.borrow().is_empty());
    release_tick(&mut st, &seam);
    assert_eq!(*log.borrow(), vec![11, 22]);
    assert_eq!(st.slot1, None);
    assert_eq!(st.slot2, None);
}

#[test]
fn registry_walk_breaks_on_empty_item() {
    // 0x004ffce0: item が空のノードで break、その後に cleanup を1回呼ぶ
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let reg = move |v: u32| l.borrow_mut().push(v);
    let cleanups = Rc::new(RefCell::new(0u32));
    let c = cleanups.clone();
    let clean = move || *c.borrow_mut() += 1;
    registry_walk([Some(1), Some(2), None, Some(4)], &reg, &clean);
    assert_eq!(*log.borrow(), vec![1, 2]);
    assert_eq!(*cleanups.borrow(), 1);
}

#[test]
fn replace_item_releases_old_first() {
    // 0x004e2f80: old があれば release→registry の順、その後差し替え
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str, v: u32| l.borrow_mut().push((ev.to_string(), v));
    let mut cur = Some(5u32);
    replace_item(&mut cur, Some(9), &seam);
    assert_eq!(
        *log.borrow(),
        vec![("release".to_string(), 5), ("registry".to_string(), 5)]
    );
    assert_eq!(cur, Some(9));
    let mut empty: Option<u32> = None;
    replace_item(&mut empty, Some(1), &seam);
    assert_eq!(log.borrow().len(), 2); // old 無しでは何も起きない
}

#[test]
fn child_byte_nonzero_cases() {
    // 0x004e6250: self/child が無ければ false、byte != 0 で true
    assert!(!child_byte_nonzero(None));
    assert!(!child_byte_nonzero(Some(0)));
    assert!(child_byte_nonzero(Some(7)));
}

#[test]
fn copy_four_modifiers_only_when_cast_ok() {
    // 0x004ffd20: cast 成功時のみ4スロットをコピー
    let mut dst = [0u32; 4];
    copy_modifiers(&mut dst, None);
    assert_eq!(dst, [0; 4]);
    copy_modifiers(&mut dst, Some([1, 2, 3, 4]));
    assert_eq!(dst, [1, 2, 3, 4]);
}

#[test]
fn flagged_dispatch_order() {
    // 0x004fe5e0: 先に prepare、flag があれば apply(field, 0)
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str, a: u32, b: i32| l.borrow_mut().push((ev.to_string(), a, b));
    flagged_dispatch(true, 0x80, &seam);
    assert_eq!(
        *log.borrow(),
        vec![("prepare".to_string(), 0, 0), ("apply".to_string(), 0x80, 0)]
    );
    log.borrow_mut().clear();
    flagged_dispatch(false, 0x80, &seam);
    assert_eq!(*log.borrow(), vec![("prepare".to_string(), 0, 0)]);
}

#[test]
fn bit3_gate_dispatch() {
    // 0x004ffcb0: (flags >> 3) & 1 == 0 のときだけ component→set(1)
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str| l.borrow_mut().push(ev.to_string());
    bit3_gate(0, &seam);
    assert_eq!(*log.borrow(), vec!["component".to_string(), "set".to_string()]);
    log.borrow_mut().clear();
    bit3_gate(0x8, &seam);
    assert!(log.borrow().is_empty());
}
