//! B135: テスト期待値（実装を書く前に台帳トレースだけから導出した期待値）。
//! 本モジュールはテスト専用であり、期待値の根拠は各行のトレースである。
#![cfg(test)]

use crate::b135_core::*;
use crate::b135_entry::*;
use crate::b135_forms::*;

#[test]
fn t_flag_map() {
    // 00541960: 0x10 優先、次に 0x200、次に 0x400、それ以外 0
    assert_eq!(map_flags_540(0), 0);
    assert_eq!(map_flags_540(0x10), 0x10);
    assert_eq!(map_flags_540(0x10 | 0x200), 0x10);
    assert_eq!(map_flags_540(0x200), 0x2000000);
    assert_eq!(map_flags_540(0x400), 0x4000000);
    assert_eq!(map_flags_540(0x200 | 0x400), 0x2000000);
}

#[test]
fn t_pack_54b730() {
    // 0054b730: (((a + d*8) << 4) + b) * 256 + c
    assert_eq!(pack_54b730(1, 2, 3, 4), (((1 + 4 * 8) << 4) + 2) * 256 + 3);
    assert_eq!(pack_54b730(0, 0, 0, 0), 0);
}

#[test]
fn t_range_54b820() {
    // 0054b820: 下位16bitが0xffなら false。それ以外は下位8bitが 0x11..=0x16
    assert!(!is_in_range_54b820(0xff));
    assert!(!is_in_range_54b820(0x1ff));
    assert!(is_in_range_54b820(0x11));
    assert!(is_in_range_54b820(0x16));
    assert!(!is_in_range_54b820(0x10));
    assert!(!is_in_range_54b820(0x17));
}

#[test]
fn t_type_ranges() {
    // 0054b850: type-0x8e (wrapping) が 10 以下なら true
    assert!(type_in_54b850(0x8e));
    assert!(type_in_54b850(0x98));
    assert!(!type_in_54b850(0x99));
    assert!(!type_in_54b850(0));
    // 0054b840: 0x5c..=0x60 のみ true
    assert!(type_in_54b840(0x5c));
    assert!(type_in_54b840(0x60));
    assert!(!type_in_54b840(0x5b));
    // 0054bd70: 0,1,0x8b のみ true
    assert!(type_in_54bd70(0));
    assert!(type_in_54bd70(1));
    assert!(type_in_54bd70(0x8b));
    assert!(!type_in_54bd70(2));
    // 0054bdf0: 0xaa、または 0xb2 < t <= 0xb6
    assert!(type_in_54bdf0(0xaa));
    assert!(type_in_54bdf0(0xb3));
    assert!(type_in_54bdf0(0xb6));
    assert!(!type_in_54bdf0(0xb2));
    assert!(!type_in_54bdf0(0xb7));
}

#[test]
fn t_compare_546be0() {
    // 00546be0: b 降順、次に a 昇順（戻りは -1/0相当/1、最後は a>rhs.a の bool を int 化）
    let a = Prke546 { a: 1, b: 5 };
    let b = Prke546 { a: 2, b: 3 };
    assert_eq!(compare_prke(a, b), -1); // lhs.b > rhs.b
    assert_eq!(compare_prke(b, a), 1); // lhs.b < rhs.b
    let c = Prke546 { a: 1, b: 5 };
    let d = Prke546 { a: 3, b: 5 };
    assert_eq!(compare_prke(c, d), -1); // a <
    assert_eq!(compare_prke(d, c), 1); // a > -> true = 1
    assert_eq!(compare_prke(c, c), 0); // a > a は false = 0
}

#[test]
fn t_clamp_5550e0() {
    // 005550e0: 負なら 0、それ以外はそのまま
    assert_eq!(clamp_nonneg(-3), 0);
    assert_eq!(clamp_nonneg(7), 7);
    assert_eq!(clamp_nonneg(0), 0);
}

#[test]
fn t_entry_check() {
    // 005435e0: kind!=expected→false / 件数表不一致→false / 空要素→false / 状態不一致→false
    let table: &[u8] = &[0, 2, 1];
    let e1: usize = 0x1000;
    let e2: usize = 0x2000;
    let entries = [e1, e2];
    assert!(entry_check(table, 1, 1, 1, 2, &entries, 0, None));
    assert!(!entry_check(table, 1, 1, 2, 2, &entries, 0, None)); // kind!=expected
    assert!(!entry_check(table, 1, 1, 1, 3, &entries, 0, None)); // count mismatch
    let with_null = [e1, 0usize];
    assert!(!entry_check(table, 1, 1, 1, 2, &with_null, 0, None));
    // object がある場合は状態照合（2回呼ばれる想定のシームは呼び出し側で検証）
    assert!(entry_check(table, 1, 7, 1, 2, &entries, 0, Some(7u8)));
    assert!(!entry_check(table, 1, 7, 1, 2, &entries, 0, Some(8u8)));
}

#[test]
fn t_forms_init() {
    // 00551230 Eyes: type=0x0b, eyeFlags=0
    let e = eyes_init();
    assert_eq!(e.form_type, 0x0b);
    assert_eq!(e.eye_flags, 0);
    // 00552630 TESHair: type=10, unk48=0
    let h = hair_init();
    assert_eq!(h.form_type, 10);
    assert_eq!(h.unk48, 0);
    // 005476b0 Perk: type=0x56 trait=0 minLevel=0 ranks=1 playable=1 hidden=0
    let p = perk_init();
    assert_eq!(p.form_type, 0x56);
    assert_eq!(p.ranks, 1);
    assert_eq!(p.playable, 1);
    // 00547be0: values 先頭 0.9,0.8,0.4,0.2,0.1,0.3,0,50,50,25,25,50,50 / unk34=10000 unk38=30000
    let v = values_547be0_init();
    assert_eq!(v.values[0], 0.9);
    assert_eq!(v.values[6], 0.0);
    assert_eq!(v.values[12], 50.0);
    assert_eq!(v.unk34, 10000);
    assert_eq!(v.unk38, 30000);
    // 00544cb0: typeID=0x30
    assert_eq!(form_544cb0_init().type_id, 0x30);
    // 0054a210: state=false, type=0x5d
    let s = form_54a210_init();
    assert!(!s.state);
    assert_eq!(s.form_type, 0x5d);
}

#[test]
fn t_bits_5524f0() {
    // 005524f0: (value048>>1) の否定の下位1bit / 00552500: >>2 版
    assert_eq!(bit_not_shift1(0), 1);
    assert_eq!(bit_not_shift1(2), 0);
    assert_eq!(bit_not_shift1(1), 1);
    assert_eq!(bit_not_shift2(0), 1);
    assert_eq!(bit_not_shift2(4), 0);
}

#[test]
fn t_float_default() {
    // 0055f070: value>0 なら value、そうでなければシーム既定値
    assert_eq!(positive_or_default(2.5, 9.0), 2.5);
    assert_eq!(positive_or_default(0.0, 9.0), 9.0);
    assert_eq!(positive_or_default(-1.0, 9.0), 9.0);
    // 0055f0a0: unkA4>0 なら unkA4、そうでなければシーム既定値
    assert_eq!(positive_or_default_a4(3.0, 8.0), 3.0);
    assert_eq!(positive_or_default_a4(-2.0, 8.0), 8.0);
}

#[test]
fn t_flag_bit_54a990() {
    // 0054a990: set なら 0x80000 を立てる、外す場合は落とす
    assert_eq!(apply_flag_54a990(0, true), 0x80000);
    assert_eq!(apply_flag_54a990(0x80000, false), 0);
    assert_eq!(apply_flag_54a990(0x1, true), 0x80001);
}

#[test]
fn t_slot_grid() {
    // 0055f400: column<=7 なら Some、それ以外 None（行は無制限）
    assert!(slot_55f400(3, 7).is_some());
    assert!(slot_55f400(3, 8).is_none());
    // 0055f430: column<=2
    assert!(slot_55f430(0, 2).is_some());
    assert!(slot_55f430(0, 3).is_none());
}
