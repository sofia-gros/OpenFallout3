//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m04::*;
use fo3_gamebryo_core::reatk_b1_e0000b::m04b::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn ea0a0_write() {
    let seqs = vec![Some(Seq { name: "ab".into(), has_data: true }), None, Some(Seq { name: "c".into(), has_data: false })];
    let mut log = Log::new();
    let (count, used) = write_sequences(Some((true, &seqs)), -1.0, 3.25, &mut log);
    assert_eq!(count, 1);
    assert_eq!(used, 3.25);
    assert_eq!(log, ["reserve_count", "write_len2", "write_name", "seq_call", "store_count1"]);
    let mut log = Log::new();
    let (count, _) = write_sequences(Some((false, &seqs)), 1.0, 3.25, &mut log);
    assert_eq!(count, 0);
    let mut log = Log::new();
    let (count, _) = write_sequences(None, 1.0, 3.25, &mut log);
    assert_eq!(count, 0);
}
#[test]
fn ea7f0_root_write() {
    let mut log = Log::new();
    let out = write_root_record(None, (1, 2, 3), true, true, [9; 9], &mut log);
    assert!(out.is_none());
    assert!(log.is_empty());
    let mut log = Log::new();
    let out = write_root_record(Some((0, 0, 0)), (1, 2, 3), true, true, [9; 9], &mut log).unwrap();
    assert_eq!((out.f58, out.f5c, out.f60), (1, 2, 3));
    assert_eq!(log, ["apply_self", "write_fields", "write_blk", "update_rec", "call_rec"]);
    // slot false -> no apply
    let mut log = Log::new();
    write_root_record(Some((0, 0, 0)), (1, 2, 3), false, true, [9; 9], &mut log);
    assert_eq!(log, ["write_fields", "write_blk", "update_rec", "call_rec"]);
}
#[test]
fn ea8c0_save() {
    let mut log = Log::new();
    save_linked(LinkedIn { linked_flags: Some(0), linked_extra: true, is_actor_v: true, stream_flags: 0xa4061840 | 0x8000020, base_bit6: true, self_bit11: true, world: true }, &mut log);
    assert_eq!(log, ["base_save", "set_flag_true", "extra_stream", "inv_stream", "world_call", "world_call2"]);
    // linked bit11 set, no extra -> set_flag(!bit)=false
    let mut log = Log::new();
    save_linked(LinkedIn { linked_flags: Some(1 << 11), linked_extra: false, is_actor_v: false, stream_flags: 0, base_bit6: false, self_bit11: false, world: false }, &mut log);
    assert_eq!(log, ["base_save", "set_flag_true"]);
}
#[test]
fn eae00_active_seq() {
    assert!(any_active_sequence(true, true, true, &[]));
    let seqs = vec![SeqState { state: 1, name: "idle".into() }];
    assert!(any_active_sequence(false, true, true, &seqs));
    let seqs = vec![SeqState { state: 1, name: "Open".into() }, SeqState { state: 0, name: "x".into() }];
    assert!(!any_active_sequence(false, true, true, &seqs));
    assert!(!any_active_sequence(false, false, true, &seqs));
    assert!(!any_active_sequence(false, true, false, &seqs));
}
#[test]
fn eb2e0_owner_write() {
    let seqs = vec![Some(OSeq { name: "a".into(), active: true }), Some(OSeq { name: "b".into(), active: false })];
    let mut log = Log::new();
    let n = write_owner_sequences(Some((true, &seqs)), -1.0, 7.5, 100, &mut log);
    assert_eq!(n, 1);
    assert_eq!(log, ["begin", "write_name", "seq_write", "end_count"]);
    let mut log = Log::new();
    assert_eq!(write_owner_sequences(None, 1.0, 7.5, 100, &mut log), 0);
    assert_eq!(log, ["begin", "end_count"]);
}
#[test]
fn eb390_load_pkgs() {
    // one matching pkg, state 0, start 0, time 1.0, root present and check ok -> 20 updates
    let pkgs = vec![Pkg { name: "a".into(), state: 0, start: 0.0 }];
    let mut log = Log::new();
    let (found, updates) = load_packages(Some(&pkgs), &["a".to_string(), "zzz".to_string()], true, true, -1.0, 1.0, &mut log);
    assert_eq!(found, 1);
    assert_eq!(updates, 20);
    assert!(log.contains(&"activate_pkg"));
    assert!(log.contains(&"tmp_load"));
    assert_eq!(*log.last().unwrap(), "root_update2");
    // no mgr -> all tmp
    let mut log = Log::new();
    let (found, _) = load_packages(None, &["a".to_string()], false, false, 1.0, 1.0, &mut log);
    assert_eq!(found, 0);
    assert_eq!(log, ["tmp_load"]);
}
#[test]
fn eb7f0_pred() {
    let base = ObjB7 { unk0c: 4, unk04: 0, unk34: 0, a_zero: false, b_call: false, extra: false };
    assert!(type_predicate(Some(&base)));
    assert!(type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 35, ..base })));
    assert!(!type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 22, a_zero: true, ..base })));
    assert!(type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 22, a_zero: false, ..base })));
    // case 42: bit9 of unk34 == 0 -> true
    assert!(type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 42, unk34: 0, ..base })));
    assert!(!type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 42, unk34: 1 << 9, ..base })));
    // case 28 via extra
    assert!(type_predicate(Some(&ObjB7 { unk0c: 0, unk04: 28, extra: true, ..base })));
    assert!(!type_predicate(None));
}
#[test]
fn eb9f0_script() {
    let mut log = Log::new();
    let s = attach_script(true, false, FormKind::Scriptable(Some(9)), false, &mut log);
    assert_eq!(s, None);
    assert!(log.is_empty());
    let mut log = Log::new();
    let s = attach_script(false, true, FormKind::Scriptable(Some(9)), false, &mut log);
    assert_eq!(s, None);
    assert_eq!(log, ["guard"]);
    let mut log = Log::new();
    let s = attach_script(false, false, FormKind::Scriptable(Some(9)), true, &mut log);
    assert_eq!(s, Some(9));
    assert_eq!(log, ["guard", "set_script", "inv_refresh"]);
    let mut log = Log::new();
    let s = attach_script(false, false, FormKind::Plain, false, &mut log);
    assert_eq!(s, None);
    assert_eq!(log, ["guard", "set_script_none"]);
}
#[test]
fn ebd80_lookup() {
    assert_eq!(lookup_chain(Some(5), None, None, None), Some(5));
    assert_eq!(lookup_chain(None, Some(Some(7)), None, None), Some(7));
    assert_eq!(lookup_chain(None, Some(None), None, Some(3)), Some(3));
    assert_eq!(lookup_chain(None, None, None, None), None);
    assert_eq!(lookup_chain(None, Some(Some(0)), Some(0), None), None);
}
#[test]
fn ebde0_push() {
    let mut log = Log::new();
    let r = push_and_forward(Some(Some(42)), &mut log);
    assert_eq!(r, Some(42));
    assert_eq!(log, ["push", "mark40", "inner_push0"]);
    // falls off the end in the original: undefined return, modelled as None
    let mut log = Log::new();
    assert_eq!(push_and_forward(None, &mut log), None);
    assert_eq!(log, ["push", "mark40"]);
}
#[test]
fn ebe50_forward() {
    let mut log = Log::new();
    forward_to_holder(Some(true), 7, &mut log);
    assert_eq!(log, ["push_arg", "fwd40", "push0", "fwd40_2"]);
    let mut log = Log::new();
    forward_to_holder(None, 7, &mut log);
    assert_eq!(log, ["push_arg", "fwd40"]);
    let mut log = Log::new();
    forward_to_holder(Some(false), 7, &mut log);
    assert_eq!(log, ["push_arg", "fwd40"]);
}
#[test]
fn ec600_660() {
    let mut log = Log::new();
    set_target_flag(true, ExtraSrc::Direct, &mut log);
    assert_eq!(log, ["set_true", "self_call"]);
    let mut log = Log::new();
    set_target_flag(false, ExtraSrc::ViaHolder, &mut log);
    assert_eq!(log, ["set_false", "self_call"]);
    let mut log = Log::new();
    set_target_flag(true, ExtraSrc::Missing, &mut log);
    assert!(log.is_empty());
}
#[test]
fn ec9d0_vec() {
    // y matches global, sub result present, ent present, equal -> ent, with assign
    let mut log = Log::new();
    let out = pick_vec(10, 10, 20, Some(3), Some((3, true)), &mut log);
    assert_eq!(out, VecOut::Ent(3));
    assert_eq!(log, ["sub_get", "assign"]);
    // ent absent, result present -> result
    let mut log = Log::new();
    assert_eq!(pick_vec(10, 10, 20, Some(3), None, &mut log), VecOut::Result(3));
    // ent absent, no result -> default global
    let mut log = Log::new();
    assert_eq!(pick_vec(99, 10, 20, None, None, &mut log), VecOut::Default);
}
