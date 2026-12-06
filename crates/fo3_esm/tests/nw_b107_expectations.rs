// 期待値は実装前に、正典トレース (ledger_traces.txt / traces.txt) だけから書いた。
// 数値・分岐はトレース側の定数と順序そのもの。
use fo3_esm::nw_b107_01_init::*;
use fo3_esm::nw_b107_02_value::*;
use fo3_esm::nw_b107_03_compare::*;
use fo3_esm::nw_b107_04_listwalk::*;
use fo3_esm::nw_b107_05_serial::*;
use fo3_esm::nw_b107_06_effect::*;
use fo3_esm::nw_b107_07_extra_core::*;
use fo3_esm::nw_b107_08_extra_get::*;
use fo3_esm::nw_b107_10_misc::*;

#[test]
fn conditional_value_flag_set_returns_value_as_float() {
    // 00401630: IF(flags & 1) RET (float)value; else RET seam(0)
    assert_eq!(r00401630_conditional_value(1, 42, &mut |_| 9.5), 42.0);
    assert_eq!(r00401630_conditional_value(0, 42, &mut |_| 9.5), 9.5);
    assert_eq!(r00401630_conditional_value(3, -7, &mut |_| 0.0), -7.0);
}

#[test]
fn effect_setting_ctor_defaults() {
    // 00404f20: baseCost 0, speed 1, actorValue/skill/resistance -1, formType 0x10
    let s = r00404f20_effect_setting_new(0.25, 0.5);
    assert_eq!(s.base_cost, 0.0);
    assert_eq!(s.speed, 1.0);
    assert_eq!(s.actor_value, -1);
    assert_eq!(s.skill, -1);
    assert_eq!(s.resistance, -1);
    assert_eq!(s.flags, 0);
    assert_eq!(s.form_type, 0x10);
    assert_eq!(s.enchantment_factor, 0.25);
    assert_eq!(s.barter_factor, 0.5);
}

#[test]
fn ingredient_ctor() {
    // 00405ef0: formType 0x1d, unk9c -1, unkA0 false
    let s = r00405ef0_ingredient_new();
    assert_eq!(s.form_type, 0x1d);
    assert_eq!(s.unk9c, -1);
    assert!(!s.unka0);
}

#[test]
fn magic_compare_alchemy() {
    // 00401500: not alchemy -> true; memcmp equal -> false; differ -> true
    assert!(r00401500_magic_differs(None, &[1, 2, 3]));
    assert!(!r00401500_magic_differs(Some(&[1, 2, 3]), &[1, 2, 3]));
    assert!(r00401500_magic_differs(Some(&[1, 2, 4]), &[1, 2, 3]));
}

#[test]
fn serial_owner_swap_roundtrip() {
    // 004018f0: ids from pointers (0 when null), swap only when big-endian flag, restore pointers
    let mut o = SerialOwner { first_id: 0, second_id: 0, first_ptr: Some(0x11223344), second_ptr: None, unk00: 0x01020304, unk0c: 0x05060708, tag: 0x4445444f };
    let mut out: Vec<(u32, [u32; 4])> = Vec::new();
    r004018f0_serial_save(&mut o, true, &mut |tag, words| out.push((tag, words)));
    assert_eq!(o.first_id, 0x11223344);
    assert_eq!(o.second_id, 0);
    // swapped during write, swapped back after
    assert_eq!(o.unk00, 0x01020304);
    assert_eq!(out[0].1[0], 0x04030201);
    assert_eq!(out[0].0, 0x4445444f);
}

#[test]
fn save_record_409130() {
    // 00409130: no form && scale==1 -> nothing; form type 42 with value -> value id; else (unsigned)value
    let mut writes: Vec<[u32; 3]> = Vec::new();
    r00409130_save_record(None, 0, 1.0, false, &mut |w| writes.push(w));
    assert!(writes.is_empty());
    r00409130_save_record(Some((7, 42)), 99, 2.0, false, &mut |w| writes.push(w));
    assert_eq!(writes[0][0], 7);
    assert_eq!(writes[0][1], 99);
    r00409130_save_record(Some((7, 10)), 0x11223344, 1.0, false, &mut |w| writes.push(w));
    assert_eq!(writes[1][1], 0x11223344);
}

#[test]
fn matrix_rotation_z_90() {
    // 00409b20: axis-angle matrix; z axis, 90deg -> [0,-1,0; 1,0,0; 0,0,1] (row-major per trace formula)
    let m = r00409b20_rotation(std::f32::consts::FRAC_PI_2, 0.0, 0.0, 1.0);
    let exp = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    for i in 0..9 { assert!((m[i] - exp[i]).abs() < 1e-6, "{i}: {} vs {}", m[i], exp[i]); }
    let id = r00409b20_rotation(0.0, 1.0, 2.0, 3.0);
    assert!((id[0] - 1.0).abs() < 1e-6 && (id[4] - 1.0).abs() < 1e-6 && (id[8] - 1.0).abs() < 1e-6);
}

#[test]
fn extra_count_compare() {
    // 0041d2a0: not same kind -> true; base differs -> true; else count != other.count
    assert!(r0041d2a0_count_differs(false, false, 3, 3));
    assert!(r0041d2a0_count_differs(true, true, 3, 3));
    assert!(!r0041d2a0_count_differs(true, false, 3, 3));
    assert!(r0041d2a0_count_differs(true, false, 3, 4));
}

#[test]
fn list_count_and_lock_release() {
    // 0040a2d0: count nodes head..; --hold==0 -> CAS seam called once
    let mut cas = 0;
    let n = r0040a2d0_count(&[10, 20, 30], 1, &mut || cas += 1);
    assert_eq!(n, 3);
    assert_eq!(cas, 1);
    let n2 = r0040a2d0_count(&[10], 2, &mut || cas += 1);
    assert_eq!(n2, 1);
    assert_eq!(cas, 1);
}

#[test]
fn get_extra_typed_accessors() {
    // 0040cae0: extra 0x53 -> value04 or 0.0; 0040ce30: extra 0x76 data[index] or 0; 0040cea0: 0x77
    assert_eq!(r0040cae0_get_float(Some(&[(5, 2.5)]), 5), 2.5);
    assert_eq!(r0040cae0_get_float(None, 5), 0.0);
    assert_eq!(r0040ce30_get_indexed(Some(&[10, 20, 30]), 1), 20);
    assert_eq!(r0040ce30_get_indexed(None, 1), 0);
    assert_eq!(r0040cea0_get_indexed(Some(&[7, 8]), 0), 7);
    assert_eq!(r0040cea0_get_indexed(None, 0), 0);
}

#[test]
fn value_or_global_41cd50() {
    // 0041cd50: seam writes value; value!=0 -> need 2 else 1; return unk0c >= need
    // トレース再確認: value==0 -> 必要数 1, value!=0 -> 必要数 2, 戻りは unk0c >= 必要数
    assert!(r0041cd50_has_count(2, &mut |v| *v = 0.0));
    assert!(r0041cd50_has_count(1, &mut |v| *v = 0.0));
    assert!(!r0041cd50_has_count(1, &mut |v| *v = 3.0));
    assert!(r0041cd50_has_count(2, &mut |v| *v = 3.0));
    assert!(!r0041cd50_has_count(0, &mut |v| *v = 3.0));
}

#[test]
fn pending_walk_403640() {
    // 00403640: walk nodes (field4=candidate, field8=next+4 bias modelled as next index);
    // stop when both fields zero; match key==seam key -> found, but one extra iteration check
    let nodes = vec![
        WalkNode { candidate: Some(0), next: Some(1) },
        WalkNode { candidate: Some(1), next: None },
    ];
    let keys = |c: usize| -> u32 { [10, 20][c] };
    assert_eq!(r00403640_find(&nodes, &keys, &mut || 20), Some(1));
    assert_eq!(r00403640_find(&nodes, &keys, &mut || 99), None);
    assert_eq!(r00403640_find(&[], &keys, &mut || 20), None);
}

#[test]
fn differs_chain_4032c0() {
    // 004032c0: count differs -> true; empty head -> false; any item differs -> true
    assert!(r004032c0_list_differs(&[1, 2], &[1], &mut |a, b| a != b));
    assert!(!r004032c0_list_differs(&[], &[], &mut |a, b| a != b));
    assert!(!r004032c0_list_differs(&[1, 2], &[1, 2], &mut |a, b| a != b));
    assert!(r004032c0_list_differs(&[1, 2], &[1, 3], &mut |a, b| a != b));
}

#[test]
fn code_switch_4073c0() {
    // 004073c0: 1->slot0, 3->slot1, 4->slot2, 2->slot3, 5->slot4, 6->slot5, default->none-slot
    let pick = |slot: u8| -> u32 { slot as u32 * 100 };
    assert_eq!(r004073c0_by_code(1, &pick), 0);
    assert_eq!(r004073c0_by_code(3, &pick), 100);
    assert_eq!(r004073c0_by_code(4, &pick), 200);
    assert_eq!(r004073c0_by_code(2, &pick), 300);
    assert_eq!(r004073c0_by_code(5, &pick), 400);
    assert_eq!(r004073c0_by_code(6, &pick), 500);
    assert_eq!(r004073c0_by_code(99, &pick), 600);
}

#[test]
fn check_object_41fb90() {
    // 0041fb90: other same id -> true (id kept); actor pass -> false; else id=0, true
    let mut id = 5u32;
    assert!(r0041fb90_check(&mut id, Some(5), None));
    assert_eq!(id, 5);
    let actor = CheckActor { blocked: false, flags: 0, special: false, state: 0, probe: false, enabled: false };
    assert!(!r0041fb90_check(&mut id, None, Some(&actor)));
    let actor2 = CheckActor { blocked: true, flags: 0, special: false, state: 0, probe: false, enabled: false };
    assert!(r0041fb90_check(&mut id, None, Some(&actor2)));
    assert_eq!(id, 0);
}

#[test]
fn init_record_401c40() {
    // 00401c40: unkc4=0.0, flag04=0x2f, unkb8=-1, unkbc=0, unkc0=0, unkc8=0, then base-init seam
    let mut called = false;
    let s = r00401c40_record_new(&mut || called = true);
    assert_eq!(s.unkc4, 0.0);
    assert_eq!(s.flag04, 0x2f);
    assert_eq!(s.unkb8, -1);
    assert_eq!(s.unkbc, 0);
    assert!(called);
}
