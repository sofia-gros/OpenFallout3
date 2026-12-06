//! トレースだけから書いた期待値 (実装前作成)。
use fo3_gamebryo_core::reatk_b1_e0000b::m05::*;
use fo3_gamebryo_core::reatk_b1_e0000b::m05b::*;
use fo3_gamebryo_core::reatk_b1_e0000b::Log;

#[test]
fn ed160_clear() {
    let entries = vec![Some((7, 5)), None, Some((9, 6))];
    let mut log = Log::new();
    let (cleared, after) = clear_matching(Some(&entries), 9, &mut log);
    assert_eq!(cleared, 1);
    assert_eq!(after, [(7, 5)]);
    assert_eq!(log, ["remove_at"]);
    let mut log = Log::new();
    assert_eq!(clear_matching(None, 9, &mut log).0, 0);
}
#[test]
fn ed2c0_link() {
    let mut log = Log::new();
    link_child(true, true, false, false, false, &mut log);
    assert_eq!(log, ["parent_add", "child_set", "set_flags"]);
    let mut log = Log::new();
    link_child(true, true, true, false, false, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    link_child(true, false, false, false, false, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    link_child(false, true, false, false, false, &mut log);
    assert!(log.is_empty());
}
#[test]
fn ed620_6e0_bounds() {
    let b = Some(((5.0, 3.0, 1.0), (2.0, 3.0, 4.0)));
    let (r, stored) = bound_diff(b, (9.0, 9.0, 9.0));
    assert_eq!(r, (3.0, 0.0, -3.0));
    assert!(stored);
    let (r, stored) = bound_diff(None, (9.0, 9.0, 9.0));
    assert_eq!(r, (9.0, 9.0, 9.0));
    assert!(!stored);
    let (r, _) = bound_sum(b, (9.0, 9.0, 9.0));
    assert_eq!(r, (7.0, 6.0, 5.0));
}
#[test]
fn edbf0_dist() {
    let p = PInfo { flags: 0, a: Some((1, 0, 10)), p_call: 10, v125: 3 };
    // A present, B none: x = A.call=10, y = p.call=10, equal nonzero -> compute
    assert_eq!(pair_value(Some(&p), false, false, None, 99, 42.0, -7.0), 42.0);
    // flag bit11 and !a2 -> default
    let p2 = PInfo { flags: 1 << 11, ..p };
    assert_eq!(pair_value(Some(&p2), false, false, None, 99, 42.0, -7.0), -7.0);
    // flag bit5 -> default
    let p3 = PInfo { flags: 1 << 5, ..p };
    assert_eq!(pair_value(Some(&p3), true, false, None, 99, 42.0, -7.0), -7.0);
    // a3 -> straight to compute
    assert_eq!(pair_value(Some(&p), false, true, None, 99, 42.0, -7.0), 42.0);
    // A none: x = global 99, B none: y = p.call 10 -> differ -> default
    let p4 = PInfo { a: None, ..p };
    assert_eq!(pair_value(Some(&p4), false, false, None, 99, 42.0, -7.0), -7.0);
    // A and B same id, one has unk24&1 -> compute
    let p5 = PInfo { a: Some((7, 1, 10)), ..p };
    assert_eq!(pair_value(Some(&p5), false, false, Some((7, 0, 10)), 99, 42.0, -7.0), 42.0);
    // A and B different ids, unk24 set -> default
    assert_eq!(pair_value(Some(&p5), false, false, Some((8, 0, 10)), 99, 42.0, -7.0), -7.0);
    assert_eq!(pair_value(None, false, false, None, 99, 42.0, -7.0), -7.0);
}
#[test]
fn edca0_holder() {
    let mut log = Log::new();
    let out = set_holder_ref(true, Some(11), &mut log);
    assert_eq!(out, HolderOut::Set { incremented: true, value: 1.0 });
    assert_eq!(log, ["alloc", "assign", "inc", "add"]);
    let mut log = Log::new();
    assert_eq!(set_holder_ref(false, Some(11), &mut log), HolderOut::AllocFailed);
    let mut log = Log::new();
    let out = set_holder_ref(true, None, &mut log);
    assert_eq!(out, HolderOut::Set { incremented: false, value: 1.0 });
}
#[test]
fn edd10_sound() {
    let mut log = Log::new();
    play_sound(Snd { flag5: true, flag11: false, alt: false, sound: Some(3), extra: ExtraCd::None, base_type: 0x1e, base_flag: false }, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    play_sound(Snd { flag5: false, flag11: false, alt: false, sound: Some(3), extra: ExtraCd::None, base_type: 0x1e, base_flag: false }, &mut log);
    assert_eq!(log, ["play_flag_false"]);
    let mut log = Log::new();
    play_sound(Snd { flag5: false, flag11: false, alt: true, sound: Some(3), extra: ExtraCd::Some(false), base_type: 0x10, base_flag: false }, &mut log);
    assert!(log.is_empty());
    let mut log = Log::new();
    play_sound(Snd { flag5: false, flag11: false, alt: true, sound: Some(3), extra: ExtraCd::Some(true), base_type: 0x10, base_flag: false }, &mut log);
    assert_eq!(log, ["play_flag_true"]);
}
#[test]
fn eea80_pair() {
    let r = pos_and_cell((1.0, 2.0, 3.0), Some(8));
    assert_eq!(r.pos, (1.0, 2.0, 3.0));
    assert_eq!(r.cell, Some(8));
}
#[test]
fn eeae0_setpos() {
    let mut log = Log::new();
    set_position_guarded(true, true, true, &mut log);
    assert_eq!(log, ["cell_leave", "set_pos", "cell_enter", "slot2"]);
    let mut log = Log::new();
    set_position_guarded(true, false, true, &mut log);
    assert_eq!(log, ["set_pos", "slot2"]);
    let mut log = Log::new();
    set_position_guarded(false, false, false, &mut log);
    assert_eq!(log, ["set_pos", "slot2"]);
}
#[test]
fn ef0a0_walk() {
    // node: rtti chain contains target, entry bit set -> clear bit0, register, bl=true; flag30 bit0 now 0 so children visited
    let child = NodeF0 { chain: vec![false], flag30: 0, entry: None, children: vec![] };
    let mut root = NodeF0 { chain: vec![true], flag30: 1, entry: Some((3, 55)), children: vec![Some(child)] };
    let mut log = Log::new();
    let bl = walk_f0(&mut root, &mut log);
    assert!(bl);
    assert_eq!(root.flag30 & 1, 0);
    // flag30 bit0 set and no target -> children not visited
    let child = NodeF0 { chain: vec![true], flag30: 0, entry: Some((1, 1)), children: vec![] };
    let mut root = NodeF0 { chain: vec![false], flag30: 1, entry: None, children: vec![Some(child)] };
    let mut log = Log::new();
    assert!(!walk_f0(&mut root, &mut log));
}
#[test]
fn ef150_walk() {
    let child = NodeF1 { kind: false, flag30: 0, entry: None, children: vec![] };
    let mut root = NodeF1 { kind: true, flag30: 0, entry: Some(1), children: vec![Some(child)] };
    let mut log = Log::new();
    assert!(walk_f1(&mut root, &mut log));
    assert_eq!(root.flag30 & 1, 1);
    // children always visited even when root not kind
    let child = NodeF1 { kind: true, flag30: 0, entry: Some(1), children: vec![] };
    let mut root = NodeF1 { kind: false, flag30: 0, entry: None, children: vec![Some(child)] };
    let mut log = Log::new();
    assert!(walk_f1(&mut root, &mut log));
}
#[test]
fn ef1f0_walk() {
    let child = NodeF2 { flag17: true, children: vec![] };
    let root = NodeF2 { flag17: false, children: vec![Some(child), None] };
    let mut log = Log::new();
    // root itself not flag17 -> false, but child call still happens (result discarded)
    assert!(!walk_f2(&root, &mut log));
    assert_eq!(log, ["child_call", "global_call"]);
    let root = NodeF2 { flag17: true, children: vec![] };
    let mut log = Log::new();
    assert!(walk_f2(&root, &mut log));
    assert_eq!(log, ["global_call"]);
}
#[test]
fn ef350_search() {
    // chain hits target, flag false -> break, children searched; child target flag true -> 1
    let leaf = ObjF3 { flag: true, chain: vec![7], children: vec![] };
    let root = ObjF3 { flag: false, chain: vec![7], children: vec![Some(Box::new(leaf))] };
    assert_eq!(search_f3(&root, 7), 1);
    // chain hits, flag true -> 1 immediately
    let root = ObjF3 { flag: true, chain: vec![1, 7], children: vec![] };
    assert_eq!(search_f3(&root, 7), 1);
    // no hit anywhere -> 0
    let root = ObjF3 { flag: true, chain: vec![1], children: vec![] };
    assert_eq!(search_f3(&root, 7), 0);
}
#[test]
fn ef470_actions() {
    let base = A470 { is_actor: true, flag23: false, name_len: 0, call9260: false, add30: false, add40: false,
        vfn22c: false, actor_is_global: false, actor_unkfc: 0, actor_unk19c: 0, player_fun: false,
        player_mgr: false, call6f: false, sub_v18: false, activator_flag1: false };
    assert_eq!(action_for(0x23, &base), 0xe);
    assert_eq!(action_for(0x19, &base), 6);
    assert_eq!(action_for(0x1c, &A470 { name_len: 3, ..base }), 8);
    assert_eq!(action_for(0x1c, &base), 0);
    assert_eq!(action_for(0x15, &A470 { call9260: true, ..base }), 4);
    assert_eq!(action_for(0x27, &A470 { add30: true, ..base }), 3);
    assert_eq!(action_for(0x27, &A470 { add40: true, ..base }), 5);
    assert_eq!(action_for(0x16, &A470 { actor_is_global: true, ..base }), 0);
    assert_eq!(action_for(0x16, &A470 { vfn22c: true, actor_unkfc: 3, ..base }), 2);
    assert_eq!(action_for(0x2a, &A470 { player_mgr: true, ..base }), 1);
    assert_eq!(action_for(0x16, &A470 { player_mgr: true, ..base }), 7);
    assert_eq!(action_for(0x1b, &base), 2);
    assert_eq!(action_for(0x2b, &A470 { sub_v18: true, ..base }), 7);
    assert_eq!(action_for(0x1e, &A470 { activator_flag1: false, ..base }), 4);
    assert_eq!(action_for(0x1e, &A470 { activator_flag1: true, ..base }), 1);
    assert_eq!(action_for(0x17, &base), 4);
    assert_eq!(action_for(0x99, &base), 0);
    // not actor + flag23 -> 0 regardless
    assert_eq!(action_for(0x23, &A470 { is_actor: false, flag23: true, ..base }), 0);
}
#[test]
fn ef8f0_result() {
    let mut log = Log::new();
    assert_eq!(compute_result(true, Some(true), true, Some(5), &mut log), Some(5));
    assert_eq!(log, ["call_ec800"]);
    let mut log = Log::new();
    assert_eq!(compute_result(true, Some(false), true, Some(5), &mut log), None);
    assert!(log.is_empty());
    let mut log = Log::new();
    assert_eq!(compute_result(false, None, false, None, &mut log), None);
}
