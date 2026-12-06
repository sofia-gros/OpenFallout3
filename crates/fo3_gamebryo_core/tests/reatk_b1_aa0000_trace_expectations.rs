//! トレース先行の期待値テスト（波B1-6 第一群62行）。
//! 期待値は各本体の計算トレースだけから書いた（実装より先に作成）。
use fo3_gamebryo_core::reatk_b1_aa0000::m01::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m02::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m03::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m04::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m05::*;
use fo3_gamebryo_core::reatk_b1_aa0000::m06::*;
use std::cell::RefCell;
use std::rc::Rc;

fn log() -> Rc<RefCell<Vec<&'static str>>> { Rc::new(RefCell::new(Vec::new())) }
fn log_pairs() -> Rc<RefCell<Vec<(f32, i32)>>> { Rc::new(RefCell::new(Vec::new())) }

// ---- m01 ----
#[test]
fn t_apply_other_order() {
    // 0x00aa0b30: base呼び出し → handle設定 → positionコピーの順
    let lg = log(); let l2 = lg.clone();
    let owner = AttachOwner { handle: 77, position: [1, 2, 3] };
    let mut other = AttachTarget::default();
    owner.apply(&mut other, 5, &mut move |_a| l2.borrow_mut().push("base"));
    assert_eq!(*lg.borrow(), vec!["base"]);
    assert_eq!(other.received_handle, Some(77));
    assert_eq!(other.position, [1, 2, 3]);
}
#[test]
fn t_cleanup_assign_then_base() {
    // 0x00ab5d80: table代入後に基底処理
    let mut s = TableState { table: 0 };
    let seen = Rc::new(RefCell::new(0u32)); let sv = seen.clone();
    // base seam は呼び出し時点の table を観測できないため、代入後の最終値と呼出回数で固定
    let mut calls = 0;
    s.cleanup(0xAAAA, &mut || { calls += 1; *sv.borrow_mut() = 0xAAAA; });
    assert_eq!(s.table, 0xAAAA); assert_eq!(calls, 1); assert_eq!(*seen.borrow(), 0xAAAA);
}
#[test]
fn t_queued_insert() {
    // 0x00aa56b0: index取得→スロット確保→代入→index返却
    let mut q = QueuedSlots { slots: Vec::new() };
    let idx = q.insert(42, &mut || 1);
    assert_eq!(idx, 1); assert_eq!(q.slots, vec![0, 42]);
    let idx0 = q.insert(7, &mut || 0);
    assert_eq!(idx0, 0); assert_eq!(q.slots, vec![7, 42]);
}
#[test]
fn t_named_construct_sets_global_name() {
    // 0x00aa5fa0: 構築時に大域名値で名前設定seamを1回呼ぶ
    let mut got = Vec::new();
    let _ = construct_named_a(0x1111, &mut |v| got.push(v));
    assert_eq!(got, vec![0x1111]);
}
#[test]
fn t_guarded_extra() {
    // 0x00aa60f0: obj無し→None（seam未呼出）/ extra無し→None / タグ不一致→None / 一致→Some
    let mut calls = 0;
    let r = guarded_extra(false, 9, &mut || { calls += 1; Some((5u32, 9u32)) });
    assert_eq!(r, None); assert_eq!(calls, 0);
    let r = guarded_extra(true, 9, &mut || { calls += 1; None });
    assert_eq!(r, None); assert_eq!(calls, 1);
    let r = guarded_extra(true, 9, &mut || Some((5u32, 8u32)));
    assert_eq!(r, None);
    let r = guarded_extra(true, 9, &mut || Some((5u32, 9u32)));
    assert_eq!(r, Some(5));
}
#[test]
fn t_member_init_zero_then_seam() {
    // 0x00aa67b0: member=0 の後に初期化seam
    let mut got = Vec::new();
    let o = MemberInit::new(33, &mut |p| got.push(p));
    assert_eq!(o.member, 0); assert_eq!(got, vec![33]);
}
#[test]
fn t_append_kind4_growth() {
    // 0x00aa8700: count+1>=capacity のとき capacity+10,true で成長。kind=4 を末尾へ
    let mut l = GrowList { capacity: 2, kinds: vec![9], dirty: true };
    let mut grows = Vec::new();
    l.append_kind4(&mut |c, b| grows.push((c, b)));
    assert_eq!(grows, vec![(12, true)]); // count=1 -> 1+1>=2
    assert_eq!(l.kinds, vec![9, 4]); assert!(l.dirty); // dirty不変
    let mut l2 = GrowList { capacity: 5, kinds: vec![9], dirty: false };
    l2.append_kind4(&mut |c, b| grows.push((c, b)));
    assert_eq!(l2.kinds, vec![9, 4]);
}
#[test]
fn t_append_kind6_clears_dirty() {
    // 0x00aa8780: 成長判定の後 dirty=0、kind=6
    let mut l = GrowList { capacity: 5, kinds: vec![], dirty: true };
    l.append_kind6(&mut |_c, _b| panic!("no grow expected"));
    assert!(!l.dirty); assert_eq!(l.kinds, vec![6]);
}
#[test]
fn t_create_object_returns_seam_id() {
    // 0x00aad720: 生成seamの結果をそのまま返す
    assert_eq!(create_object_a(&mut || 55), 55);
}
#[test]
fn t_clone_modifier_order_and_value() {
    // 0x00ab9250: 生成→コピーseam→value代入の順。valueは元からコピー
    let lg = log(); let (a, b) = (lg.clone(), lg.clone());
    let src = Modifier { value: 2.5 };
    let out = src.clone_modifier(&mut move || { a.borrow_mut().push("new"); 8 },
                                 &mut move |id| { b.borrow_mut().push("copy"); assert_eq!(id, 8); });
    assert_eq!(*lg.borrow(), vec!["new", "copy"]); assert_eq!(out.value, 2.5);
}

// ---- m02 ----
#[test]
fn t_int_named_construct() {
    // 0x00aa6010: 値を保持し、大域名で名前設定
    let mut got = Vec::new();
    let o = construct_int_named(17, 0x2222, &mut |v| got.push(v));
    assert_eq!(o.value, 17); assert_eq!(got, vec![0x2222]);
}
#[test]
fn t_query_gate() {
    // 0x00aaa4e0: kind 3/1 は即 true（seam未呼出）。input無しも true。
    // query成功→state=2, false返却。query失敗→true
    let mut builds = 0; let mut queries = 0;
    let mut recv = ReceiverState { state: 0 };
    let r = query_gate(3, true, &mut recv, &mut || { builds += 1; }, &mut || { queries += 1; true });
    assert!(r); assert_eq!(builds, 0); assert_eq!(queries, 0);
    let r = query_gate(2, false, &mut recv, &mut || { builds += 1; }, &mut || { queries += 1; true });
    assert!(r); assert_eq!(builds, 0);
    let r = query_gate(2, true, &mut recv, &mut || { builds += 1; }, &mut || { queries += 1; true });
    assert!(!r); assert_eq!(recv.state, 2); assert_eq!(builds, 1); assert_eq!(queries, 1);
    let mut recv2 = ReceiverState { state: 7 };
    let r = query_gate(0, true, &mut recv2, &mut || {}, &mut || false);
    assert!(r); assert_eq!(recv2.state, 7);
}
#[test]
fn t_named_construct_b() {
    let mut got = Vec::new();
    let _ = construct_named_b(0x3333, &mut |v| got.push(v));
    assert_eq!(got, vec![0x3333]);
}
#[test]
fn t_static_forward() {
    // 0x00aaa030: 静的インスタンスtokenと引数をそのまま転送
    let mut got = Vec::new();
    static_forward(9, &mut |tok, p| got.push((tok, p)));
    assert_eq!(got, vec![(0, 9)]);
}
#[test]
fn t_attach_check() {
    // 0x00aaef70: parent==first→何もしない。違う→first取得し直してattach(data,1)、config適用
    let mut first_calls = 0; let mut attaches: Vec<(u32, u32, i32)> = Vec::new(); let mut configs = 0;
    attach_check(10, 77, &mut || { first_calls += 1; 10 }, &mut |_t, _d, _f| {}, &mut || configs += 1);
    assert_eq!(first_calls, 1); assert!(attaches.is_empty()); assert_eq!(configs, 0);
    attach_check(10, 77, &mut || { first_calls += 1; 20 }, &mut |t, d, f| attaches.push((t, d, f)), &mut || configs += 1);
    assert_eq!(first_calls, 3); // 条件で1回+attach対象取得で1回
    assert_eq!(attaches, vec![(20, 77, 1)]); assert_eq!(configs, 1);
}
#[test]
fn t_dispatch_assign_then_base() {
    let mut s = TableState { table: 0 };
    let mut calls = 0;
    s.dispatch_assign(0xBBBB, &mut || calls += 1);
    assert_eq!(s.table, 0xBBBB); assert_eq!(calls, 1);
}
#[test]
fn t_value_then_base() {
    // 0x00aa9810: input.value を先に渡し、次に (input, other)
    let lg = log(); let (a, b) = (lg.clone(), lg.clone());
    value_then_base(1.5, 3, 4, &mut move |v| { a.borrow_mut().push(if v == 1.5 { "v" } else { "?" }); },
                    &mut move |i, o| { b.borrow_mut().push(if (i, o) == (3, 4) { "b" } else { "?" }); });
    assert_eq!(*lg.borrow(), vec!["v", "b"]);
}
#[test]
fn t_make_array_defaults() {
    // 0x00ab0440: n要素、各要素 field0c=0, field0e=0xff
    let v = make_array(3);
    assert_eq!(v.len(), 3);
    assert!(v.iter().all(|e| e.field0c == 0 && e.field0e == 0xff && e.words == [0; 3]));
    assert_eq!(make_array(0).len(), 0);
}
#[test]
fn t_mark_children_dirty() {
    // 0x00ab6f00: 先頭count個だけ走査し、Someのものだけ dirty化
    let mut kids = vec![Some(ChildFlag { dirty: false }), None, Some(ChildFlag { dirty: false }), Some(ChildFlag { dirty: false })];
    mark_children_dirty(&mut kids, 3);
    assert!(kids[0].as_ref().unwrap().dirty);
    assert!(kids[2].as_ref().unwrap().dirty);
    assert!(!kids[3].as_ref().unwrap().dirty);
}
#[test]
fn t_forward_last_two() {
    // 0x00ab8af0: (a,b,c) → seam(b,c)
    let mut got = Vec::new();
    forward_last_two(1, 2, 3, &mut |x, y| got.push((x, y)));
    assert_eq!(got, vec![(2, 3)]);
}

// ---- m03 ----
#[test]
fn t_global_assign_new() {
    // 0x00aa5d10: 大域スロットへ生成結果を代入（enabled=false の新規オブジェクト相当）
    let mut slot: Option<u32> = None;
    global_assign_new(&mut slot, &mut || 64);
    assert_eq!(slot, Some(64));
}
#[test]
fn t_pre_then_slot_returns_zero() {
    // 0x00aa6460: 先行seam→slot seam の順で呼び、0を返す
    let lg = log(); let (a, b) = (lg.clone(), lg.clone());
    let r = pre_then_slot(&mut move || a.borrow_mut().push("pre"), &mut move || b.borrow_mut().push("slot"));
    assert_eq!(r, 0); assert_eq!(*lg.borrow(), vec!["pre", "slot"]);
}
#[test]
fn t_create_named_fixed_a() {
    let mut got = Vec::new();
    let id = create_named_fixed_a(0x4444, &mut || 21, &mut |v| got.push(v));
    assert_eq!(id, 21); assert_eq!(got, vec![0x4444]);
}
#[test]
fn t_negate_seam() {
    // 0x00ab0ca0
    assert!(negate_seam(5, &mut |_| false));
    assert!(!negate_seam(5, &mut |_| true));
}
#[test]
fn t_chain_init_then_table() {
    // 0x00ab5d60: init(0) → table代入 → 自分を返す
    let mut got = Vec::new();
    let mut s = ChainState { table: 0 };
    let r = s.chain_init(0xCCCC, &mut |v| got.push(v));
    assert_eq!(got, vec![0]); assert_eq!(s.table, 0xCCCC); assert_eq!(r, 0xCCCC);
}
#[test]
fn t_small_input_extra() {
    // 0x00ab7440: 処理seamは常時。size<16 のときだけ追加seam
    let mut extra = 0; let mut proc = 0;
    process_input(15, &mut || proc += 1, &mut || extra += 1);
    assert_eq!((proc, extra), (1, 1));
    process_input(16, &mut || proc += 1, &mut || extra += 1);
    assert_eq!((proc, extra), (2, 1));
}
#[test]
fn t_value_then_pass() {
    let lg = log(); let (a, b) = (lg.clone(), lg.clone());
    value_then_pass(2.5, 8, &mut move |v| a.borrow_mut().push(if v == 2.5 { "v" } else { "?" }),
                    &mut move |p, s| b.borrow_mut().push(if (p, s) == (2.5, 8) { "p" } else { "?" }));
    assert_eq!(*lg.borrow(), vec!["v", "p"]);
}
#[test]
fn t_value_then_base_input() {
    let order = log_pairs();
    let (a, b) = (order.clone(), order.clone());
    value_then_base_input(3.5, 1, &mut move |v| a.borrow_mut().push((v, 0)), &mut move |v, f| b.borrow_mut().push((v, f)));
    assert_eq!(*order.borrow(), vec![(3.5, 0), (3.5, 1)]);
}
#[test]
fn t_extra_construct_array_base() {
    // 0x00ab07b0: 配列基底 (max=0, grow=1, size=0, eff=0) ＋ 名前設定seam
    let mut got = Vec::new();
    let e = construct_extra(0x5555, &mut |v| got.push(v));
    assert_eq!((e.max_size, e.grow_by, e.size, e.effective_size), (0, 1, 0, 0));
    assert_eq!(got, vec![0x5555]);
}
#[test]
fn t_guarded_member_call() {
    // 0x00ab4100: Some のときだけ member seam を呼ぶ
    let mut calls = 0;
    guarded_member_call(None, &mut |_| calls += 1);
    guarded_member_call(Some(12), &mut |v| { calls += 1; assert_eq!(v, 12); });
    assert_eq!(calls, 1);
}

