//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから作成した。
use fo3_gamebryo_core::reatk_b1_6a0000::m01::*;
use fo3_gamebryo_core::reatk_b1_6a0000::m02::*;
use fo3_gamebryo_core::reatk_b1_6a0000::m03::*;
use fo3_gamebryo_core::reatk_b1_6a0000::m04::*;
use fo3_gamebryo_core::reatk_b1_6a0000::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000::m06::*;
use std::cell::RefCell;

// 0x006a3750: テーブル3種を activation/entity/collision の順に差し替え、flags&1 で解放。
#[test]
fn t3750_order_and_flag() {
    let log = RefCell::new(Vec::new());
    let r = reset_listener_tables(7, 1, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, 7);
    assert_eq!(*log.borrow(), vec!["table:activation".to_string(), "table:entity".to_string(), "table:collision".to_string(), "free".to_string()]);
    let log2 = RefCell::new(Vec::new());
    reset_listener_tables(7, 0, |e| log2.borrow_mut().push(e.to_string()));
    assert_eq!(log2.borrow().len(), 3);
}
// 0x006be820: フィールド位置を添えて callee の戻り値をそのまま返す。
#[test]
fn tbe820_forward() {
    assert_eq!(forward_with_field(3, 4, |_f, a, b| a * 10 + b), 34);
}
// 0x006a1080: 指定フィールドだけを原典の代入順でコピーする（順序は結果に影響しないが全項目を検証）。
#[test]
fn t1080_copy() {
    let src = CopySource { value04: 1.5, value08: 2, value0c: 3, value10: 4, value11: 5, value12: 6, value13: 7, value14: 8, value1c: 9.5, value20: 10.5, value24: 11, value28: 12, value2c: 13, value3c: 14, value18: 15, value44: 16 };
    let out = copy_fields(&src);
    assert_eq!(out, src);
}
// 0x006a8da0: (u16)(base+8)、version<100 で +4、さらに +8、kind==2 で +4。
#[test]
fn t8da0_size() {
    assert_eq!(record_size(|_| 10, 50, 2), 10 + 8 + 4 + 8 + 4);
    assert_eq!(record_size(|_| 10, 100, 1), 10 + 8 + 8);
    assert_eq!(record_size(|_| 65530, 100, 1), (65530u32 + 8) as u16 as u32 + 8);
}
// 0x006b3a00: u16 で base+12、version>=0x48 で +4、>=0x64 で +4。
#[test]
fn t3a00_size() {
    assert_eq!(form_size(|_| 10, 0x47), 22);
    assert_eq!(form_size(|_| 10, 0x48), 26);
    assert_eq!(form_size(|_| 10, 0x64), 30);
}
// 0x006b25f0: base + strlen + 5（u16 ラップ）。
#[test]
fn t25f0_size() {
    assert_eq!(string_record_size(100, "abcd"), 109);
    assert_eq!(string_record_size(65535, "ab"), 65535u16.wrapping_add(2).wrapping_add(5));
}
// 0x006bd5c0: None は false、両成分0は false、それ以外は値を書き出して true。
#[test]
fn tbd5c0_copy() {
    assert_eq!(copy_record_pair(None), None);
    assert_eq!(copy_record_pair(Some((0, 0))), None);
    assert_eq!(copy_record_pair(Some((3, 4))), Some((3, 4)));
}
// 0x006bc830: handle/actor が無ければ 0、blocked なら 0、それ以外 1。
#[test]
fn tc830_gate() {
    assert_eq!(actor_ready(false, None), 0);
    assert_eq!(actor_ready(true, None), 0);
    assert_eq!(actor_ready(true, Some(true)), 0);
    assert_eq!(actor_ready(true, Some(false)), 1);
}
// 0x006a6600: 両スロットが false のときだけ true。
#[test]
fn t6600_usable() {
    assert_eq!(usable_actor(false, None), false);
    assert_eq!(usable_actor(true, None), false);
    assert_eq!(usable_actor(true, Some((true, false))), false);
    assert_eq!(usable_actor(true, Some((false, true))), false);
    assert_eq!(usable_actor(true, Some((false, false))), true);
}
// 0x006a5670: first/second/active の短絡を経て確率チェックが true のときだけ true。
#[test]
fn t5670_gate() {
    assert_eq!(gate_check(false, None, 1.0, |_, _| true), false);
    assert_eq!(gate_check(true, Some(GateActor { first: true, second: false, active: true, id: 9 }), 1.0, |_, _| true), false);
    assert_eq!(gate_check(true, Some(GateActor { first: false, second: false, active: false, id: 9 }), 1.0, |_, _| true), false);
    assert_eq!(gate_check(true, Some(GateActor { first: false, second: false, active: true, id: 9 }), 2.5, |id, amt| id == 9 && amt == 2.5), true);
    assert_eq!(gate_check(true, Some(GateActor { first: false, second: false, active: true, id: 9 }), 2.5, |_, _| false), false);
}
// 0x006bc4a0: 全ゲート通過かつ変換結果が無く kind==4 のときだけ true。
#[test]
fn tc4a0_gate() {
    let base = GateChain { has_holder: true, has_actor: true, blocked: false, unavailable: false, check_ok: true, cast_found: false, kind: 4 };
    assert_eq!(gate_chain(base, 1.0, |_, _| true), true);
    assert_eq!(gate_chain(GateChain { kind: 3, ..base }, 1.0, |_, _| true), false);
    assert_eq!(gate_chain(GateChain { cast_found: true, ..base }, 1.0, |_, _| true), false);
    assert_eq!(gate_chain(GateChain { blocked: true, ..base }, 1.0, |_, _| true), false);
    assert_eq!(gate_chain(GateChain { check_ok: false, ..base }, 1.0, |_, _| false), false);
}
// 0x006a62c0: 両方解決できたときだけ分岐し、スロット真なら通知、偽なら適用。
#[test]
fn t62c0_dispatch() {
    let log = RefCell::new(Vec::new());
    dispatch_pair(Some(1), Some(2), Some((true, false)), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["notify0".to_string()]);
    let log = RefCell::new(Vec::new());
    dispatch_pair(Some(1), Some(2), Some((false, false)), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["apply".to_string()]);
    let log = RefCell::new(Vec::new());
    dispatch_pair(Some(1), None, None, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
}
// 0x006a6280: 両方解決できたときだけ呼び出す。
#[test]
fn t6280_pair() {
    let log = RefCell::new(Vec::new());
    call_pair(Some(1), Some(2), |a, b| log.borrow_mut().push((a, b)));
    assert_eq!(*log.borrow(), vec![(1, 2)]);
    let log = RefCell::new(Vec::new());
    call_pair(None, Some(2), |a, b| log.borrow_mut().push((a, b)));
    assert!(log.borrow().is_empty());
}
// 0x006a6340: sub の set(0)、apply(-100.0)、action(1,-100,0) の順。
#[test]
fn t6340_action() {
    let log = RefCell::new(Vec::new());
    actor_action(true, true, true, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["subset0".to_string(), "apply-100".to_string(), "action".to_string()]);
    let log = RefCell::new(Vec::new());
    actor_action(true, false, true, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
}
// 0x006a6210: reset 時のみ object リセット、その後 apply と adjust は常時。
#[test]
fn t6210_penalty() {
    let log = RefCell::new(Vec::new());
    apply_penalty(true, true, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["resetobj".to_string(), "apply-100".to_string(), "adjust".to_string()]);
    let log = RefCell::new(Vec::new());
    apply_penalty(false, true, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["apply-100".to_string(), "adjust".to_string()]);
    let log = RefCell::new(Vec::new());
    apply_penalty(true, false, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["apply-100".to_string(), "adjust".to_string()]);
}
// 0x006a3920: 対象が見つかるたび index を 0 に戻し、走査し直す。
#[test]
fn t3920_remove_loop() {
    // data=[10,20,30], 20 だけ対象。走査: idx0(10)外れ, idx1(20)当たり→index=0, 再走査 idx0,idx1 当たり→0 ... 無限ループ回避のため
    // 対象関数は「通知で要素が消える」前提。ここでは通知のたび先頭が消えるモデルで検証する。
    let items = RefCell::new(vec![10, 20, 30]);
    let notified = RefCell::new(Vec::new());
    remove_matching(
        true,
        || items.borrow().clone(),
        |item| if item == 20 { Some(item) } else { None },
        |t| {
            notified.borrow_mut().push(t);
            items.borrow_mut().retain(|x| *x != t);
        },
    );
    assert_eq!(*notified.borrow(), vec![20]);
    assert_eq!(*items.borrow(), vec![10, 30]);
    // input が無い場合は原典では null 参照（未定義動作）なので呼び出し側で除外する契約。
}
// 0x006b6ed0: キー一致エントリの value 合計。空ノードで打ち切り。
#[test]
fn t6ed0_sum() {
    let nodes = vec![
        SumNode { empty: false, entry: Some((5, 1.5)) },
        SumNode { empty: false, entry: Some((7, 2.0)) },
        SumNode { empty: false, entry: Some((5, 0.5)) },
    ];
    assert_eq!(sum_matching(true, Some(5), true, nodes.clone()), 2.0);
    assert_eq!(sum_matching(true, None, true, nodes.clone()), 0.0);
    assert_eq!(sum_matching(true, Some(5), false, nodes), 0.0);
    assert_eq!(sum_matching(false, Some(5), true, vec![]), 0.0);
}
// 0x006a7bb0: state==0 かつ metric <= global*value の他者にだけ通知。自分は除外。
#[test]
fn t7bb0_filter() {
    let log = RefCell::new(Vec::new());
    let nodes = vec![
        FilterNode { item: Some(FilterItem { is_self: false, state: 0, metric: 3.0 }), last_empty: false },
        FilterNode { item: Some(FilterItem { is_self: true, state: 0, metric: 1.0 }), last_empty: false },
        FilterNode { item: Some(FilterItem { is_self: false, state: 1, metric: 1.0 }), last_empty: false },
        FilterNode { item: Some(FilterItem { is_self: false, state: 0, metric: 9.0 }), last_empty: false },
    ];
    filter_notify(nodes, false, Some(99), 2.0, 2.0, |e| log.borrow_mut().push(e.to_string()));
    // 閾値 = 2.0*2.0 = 4.0。1件目のみ通知。
    assert_eq!(log.borrow().len(), 1);
}
// 0x006a21c0: sentinel で打ち切り、各 item に attach、最後に owner の actor を更新。
#[test]
fn t21c0_attach() {
    let log = RefCell::new(Vec::new());
    attach_list(
        vec![AttachNode { item: Some(1), last_empty: false }, AttachNode { item: None, last_empty: true }],
        true, true, |e| log.borrow_mut().push(e.to_string()),
    );
    assert_eq!(*log.borrow(), vec!["attach1".to_string(), "update".to_string()]);
}
// 0x006a1f00: version>=42 のときだけ復元走査。bit10 があれば追加処理。
#[test]
fn t1f00_restore() {
    let log = RefCell::new(Vec::new());
    restore_effects(42, vec![1, 2], 1 << 10, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["restore1".to_string(), "register1".to_string(), "restore2".to_string(), "register2".to_string(), "extra".to_string()]);
    let log = RefCell::new(Vec::new());
    restore_effects(41, vec![1], 0, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
}
// 0x006a25b0: 3フィールドを順に解放し、全ノードの item を更新（sentinel 打ち切りなし）。
#[test]
fn t25b0_cleanup() {
    let log = RefCell::new(Vec::new());
    let out = cleanup_fields(Some(1), Some(2), Some(3), vec![Some(7), None, Some(8)], 5, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(out, (None, None, None));
    assert_eq!(*log.borrow(), vec!["relA".to_string(), "relB".to_string(), "relC".to_string(), "upd7".to_string(), "upd8".to_string()]);
}
// 0x006bae00: 開始条件と後段適用、失敗時は終了通知。
#[test]
fn tbae00_action() {
    let mut st = ActionState { has_source: true, actor: Some(42), active: false, receiver: Some(7), blocked: false, value: 5.0, threshold: 3.0, is_player: true };
    let log = RefCell::new(Vec::new());
    run_action(&mut st, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["start".to_string(), "player".to_string(), "apply".to_string()]);
    assert!(st.active);
    let mut st2 = ActionState { has_source: false, actor: None, active: false, receiver: None, blocked: false, value: 0.0, threshold: 0.0, is_player: false };
    let log = RefCell::new(Vec::new());
    run_action(&mut st2, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["end0".to_string()]);
}
// 0x006b9760: level<50 は初期化一式、>=50 は check 偽のときだけ設定。link があれば penalty。
#[test]
fn t9760_update() {
    let log = RefCell::new(Vec::new());
    update_actor(true, true, 10, true, false, true, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["clear0".to_string(), "nodeset1".to_string(), "setval".to_string(), "penalty".to_string()]);
    let log = RefCell::new(Vec::new());
    update_actor(true, true, 60, false, true, false, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
    let log = RefCell::new(Vec::new());
    update_actor(false, true, 10, false, false, false, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
}
// 0x006a0e60: 前処理→条件付き適用→後処理2件の順。
#[test]
fn t0e60_apply() {
    let log = RefCell::new(Vec::new());
    apply_amount(0, 1.5, 2.0, Some(9), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["pre".to_string(), "second".to_string(), "third".to_string()]);
    let log = RefCell::new(Vec::new());
    apply_amount(2, 1.5, 0.0, Some(9), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["pre".to_string(), "apply".to_string(), "second".to_string(), "third".to_string()]);
}
// 0x006a6b10: value = clamp(1 - get(key)/div, 0, 1) を適用。handle が無ければ適用なし。
#[test]
fn t6b10_clamp() {
    let log = RefCell::new(Vec::new());
    clamp_apply(true, Some(0.5), 4, 2.0, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 2); // pre + apply(0.75)
    let log = RefCell::new(Vec::new());
    clamp_apply(true, None, 4, 2.0, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 1); // pre のみ
    let log = RefCell::new(Vec::new());
    clamp_apply(true, Some(3.0), 4, 2.0, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(log.borrow().len(), 2); // 1-1.5<0 → 0 にクランプして適用
}
// 0x006ba8b0: base 保存→id 書込→flag 書込→ref 無しなら残り3件。
#[test]
fn tba8b0_save() {
    let log = RefCell::new(Vec::new());
    save_with_ref(Some(77), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["base".to_string(), "writeId".to_string(), "writeFlag".to_string()]);
    let log = RefCell::new(Vec::new());
    save_with_ref(None, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["base".to_string(), "writeId".to_string(), "writeFlag".to_string(), "writeScalar".to_string(), "writeFirst".to_string(), "writeSecond".to_string()]);
}
// 0x006b4760: base→value 書込、version>=55 で state と id を追加。
#[test]
fn t4760_save() {
    let log = RefCell::new(Vec::new());
    save_hit(54, Some(9), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["base".to_string(), "writeValue".to_string()]);
    let log = RefCell::new(Vec::new());
    save_hit(55, None, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["base".to_string(), "writeValue".to_string(), "writeState".to_string(), "writeId0".to_string()]);
}
// 0x006a7820: version>=55 かつ id!=-1 で生成し、旧 object を破棄+解放。
#[test]
fn t7820_load() {
    let log = RefCell::new(Vec::new());
    let out = load_owned(55, -1, None, Some(3), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(out, Some(3));
    assert_eq!(*log.borrow(), vec!["base".to_string()]);
    let log = RefCell::new(Vec::new());
    let out = load_owned(55, 8, Some(20), Some(3), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(out, Some(20));
    assert_eq!(*log.borrow(), vec!["base".to_string(), "destroy".to_string(), "free".to_string()]);
}
// 0x006b4980: bind53 は常時、valid のときだけ bind54 と apply55。
#[test]
fn t4980_load() {
    let log = RefCell::new(Vec::new());
    let v = load_hit(true, Some(6), true, |e| log.borrow_mut().push(e.to_string()));
    assert!(v);
    assert_eq!(*log.borrow(), vec!["bind53".to_string(), "bind54".to_string(), "apply55".to_string()]);
    let log = RefCell::new(Vec::new());
    let v = load_hit(true, Some(5), true, |e| log.borrow_mut().push(e.to_string()));
    assert!(!v);
    assert_eq!(*log.borrow(), vec!["bind53".to_string()]);
    let log = RefCell::new(Vec::new());
    let v = load_hit(true, Some(6), false, |e| log.borrow_mut().push(e.to_string()));
    assert!(!v);
    assert_eq!(*log.borrow(), vec!["bind53".to_string()]);
}
// 0x006a37f0: source があれば変換先に 2 を設定。commit と保存3件と finish(1) は常時。
#[test]
fn t37f0_save() {
    let log = RefCell::new(Vec::new());
    save_item(true, Some(4), Some(11), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["set2".to_string(), "writeField".to_string(), "commit".to_string(), "saveObj".to_string(), "saveFirst".to_string(), "saveSecond".to_string(), "finish1".to_string()]);
    let log = RefCell::new(Vec::new());
    save_item(false, None, None, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["commit".to_string(), "saveObj".to_string(), "saveFirst".to_string(), "saveSecond".to_string(), "finish1".to_string()]);
}
// 0x006b1c00: ファイル処理の後、savedId!=0 なら解決、結果を保持して返す。
#[test]
fn t1c00_resolve() {
    let log = RefCell::new(Vec::new());
    let r = resolve_reference(0, |_id| Some(5), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    assert_eq!(*log.borrow(), vec!["load".to_string()]);
    let r = resolve_reference(9, |id| Some((id as i32) * 2), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(18));
}
// 0x006bc590: selected!=-1 は2回、それ以外は -1 と 25..32 の計8回。
#[test]
fn tc590_fanout() {
    let log = RefCell::new(Vec::new());
    fanout(3, 10.0, 0.5, 2.0, |v, s| log.borrow_mut().push((v, s)));
    assert_eq!(*log.borrow(), vec![(10.0, 3), (5.0, -1)]);
    let log = RefCell::new(Vec::new());
    fanout(-1, 10.0, 0.5, 2.0, |v, s| log.borrow_mut().push((v, s)));
    let l = log.borrow();
    assert_eq!(l.len(), 8);
    assert_eq!(l[0], (10.0, -1));
    assert_eq!(l[1], (20.0, 25));
    assert_eq!(l[7], (20.0, 31));
}
// 0x006bf300: 同一 id の再入は早期 return。flags&2 の分岐で処理が変わる。
#[test]
fn tbf300_trigger() {
    let mut st = MusicState { flag_a: 0, flag_b: 0, flags: 0, last_id: 0, other_id: 0, saved_rate: 0.0, fade: 9.0, next_time: 0, last_time: 0 };
    let log = RefCell::new(Vec::new());
    music_trigger(&mut st, 5, 100, 30, 1.25, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.last_time, 100);
    assert_eq!(st.next_time, 100 + 15);
    assert_eq!(st.saved_rate, 1.25);
    assert_eq!(st.fade, 0.0);
    assert_eq!(st.flags, 0x10);
    assert_eq!(*log.borrow(), vec!["play".to_string(), "refresh".to_string()]);
    // 同一 id 再入: 何も起きない
    let log = RefCell::new(Vec::new());
    music_trigger(&mut st, 5, 200, 30, 1.25, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
    assert_eq!(st.last_time, 100);
    // flags&2 あり・別 id: flags|=8 のみ
    st.flags = 2;
    let log = RefCell::new(Vec::new());
    music_trigger(&mut st, 6, 300, 30, 1.25, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(st.flags, 2 | 8);
    assert!(log.borrow().is_empty());
}
// 0x006bd6f0: 条件成立時のみ停止処理し、current を消して manager へ通知。
#[test]
fn tbd6f0_stop() {
    let mut st = StopState { disabled: false, current: Some(3), rate: 2.0 };
    let log = RefCell::new(Vec::new());
    stop_sound(&mut st, None, true, 0.5, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["sndA".to_string(), "sndB".to_string(), "mgr0".to_string()]);
    assert_eq!(st.current, None);
    let mut st = StopState { disabled: true, current: Some(3), rate: 2.0 };
    let log = RefCell::new(Vec::new());
    stop_sound(&mut st, None, true, 0.5, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
    let mut st = StopState { disabled: false, current: Some(3), rate: 2.0 };
    let log = RefCell::new(Vec::new());
    stop_sound(&mut st, Some(9), false, 0.5, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
    // check 偽: sndC に (rate*mult) の u32 化が渡る
    let mut st = StopState { disabled: false, current: Some(3), rate: 2.0 };
    let log = RefCell::new(Vec::new());
    stop_sound(&mut st, Some(3), false, 0.5, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["sndC1".to_string(), "mgr0".to_string()]);
}
// 0x006beb00: flags&1 のときだけ、stop→release 群を原典順に実行し flags を落とす。
#[test]
fn tbeb00_shutdown() {
    let mut st = ShutdownState { flags: 3, a: Some(1), b: Some(2), c: Some(3), d: Some(4), res: Some(5), e: Some(6), f: Some(7) };
    let log = RefCell::new(Vec::new());
    shutdown(&mut st, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(*log.borrow(), vec!["stopB".to_string(), "relB".to_string(), "relC".to_string(), "relD".to_string(), "relRes".to_string(), "relE".to_string(), "relA".to_string(), "relF".to_string()]);
    assert_eq!(st.flags, 0);
    let mut st = ShutdownState { flags: 0, a: None, b: None, c: None, d: None, res: None, e: None, f: None };
    let log = RefCell::new(Vec::new());
    shutdown(&mut st, |e| log.borrow_mut().push(e.to_string()));
    assert!(log.borrow().is_empty());
}
// 0x006be970: flags&1 かつ clock があり Time>=0 のとき (time*1000) を u32 化。
#[test]
fn tbe970_time() {
    assert_eq!(playback_ms(1, Some(1.5), 0), 1500);
    assert_eq!(playback_ms(0, Some(1.5), 0), 0);
    assert_eq!(playback_ms(1, None, 0), 0);
    assert_eq!(playback_ms(1, Some(1.5), -1), 0);
}
// 0x006b9f60: manager があれば除去、data があれば後片付けして消す。
#[test]
fn t9f60_cleanup() {
    let log = RefCell::new(Vec::new());
    let out = cleanup_owned(true, Some(8), |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(out, None);
    assert_eq!(*log.borrow(), vec!["remove".to_string(), "clean".to_string(), "free".to_string()]);
    let log = RefCell::new(Vec::new());
    let out = cleanup_owned(false, None, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(out, None);
    assert!(log.borrow().is_empty());
}
// 0x006bab90 / 0x006bbd90: 確保できたときだけ構築する（サイズ 0x74 / 0x60）。
#[test]
fn talloc_construct() {
    let log = RefCell::new(Vec::new());
    let r = alloc_construct(0x74, true, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(0x74));
    let r = alloc_construct(0x60, false, |e| log.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
}
// 0x006bd640: 最後の区切り以降を保持し、区切り位置に置換文字列(7文字)を差し込む。
#[test]
fn tbd640_path() {
    let out = replace_last_segment("a\\b\\file.txt", "MUSIC_X");
    assert_eq!(out, "a\\bMUSIC_X\\file.txt");
    // 区切りが無い場合は原典では null 参照となり未定義動作のため、テスト対象外（STATUS に記録）。
}
