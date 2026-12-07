// 期待値は台帳トレースだけから先に書いた (実装より前)
use fo3_ui::b116_b::*;
use std::cell::RefCell;

#[test]
fn t_key_action() {
    // 006890b0: 'W'(87)/'w'(119) → set(6,0),true; 'S'(83)/'s'(115) → set(5,0),true; それ以外 false で呼ばない
    let calls = RefCell::new(Vec::new());
    let mut o = KeyO;
    assert!(key_action(&mut o, 87, |_, a, b| calls.borrow_mut().push((a, b))));
    assert!(key_action(&mut o, 115, |_, a, b| calls.borrow_mut().push((a, b))));
    assert!(!key_action(&mut o, 65, |_, a, b| calls.borrow_mut().push((a, b))));
    assert_eq!(*calls.borrow(), vec![(6, 0), (5, 0)]);
}

#[test]
fn t_head_index() {
    // 006849a0: 6 本のリストを順に探し、含む最初の番号。無ければ 6
    let h: Vec<&[usize]> = vec![&[1], &[2], &[3, 9], &[], &[5], &[6]];
    assert_eq!(find_head_index(&h, 9), 2);
    assert_eq!(find_head_index(&h, 1), 0);
    assert_eq!(find_head_index(&h, 42), 6);
}

#[test]
fn t_find_by_key() {
    // 00684e80: 先頭から走査し key 一致の最初の要素。空要素で打ち切り
    let list = [Some(ItemK { key: 1 }), Some(ItemK { key: 7 }), Some(ItemK { key: 7 })];
    assert_eq!(find_item_by_key(&list, 7), Some(1));
    assert_eq!(find_item_by_key(&list, 3), None);
    let list2 = [Some(ItemK { key: 1 }), None, Some(ItemK { key: 7 })];
    assert_eq!(find_item_by_key(&list2, 7), None);
    // 00684e40: key.n 一致版
    let list3 = [Some(ValueV { n: 4 }), Some(ValueV { n: 8 })];
    assert_eq!(find_value_by_n(&list3, 8), Some(1));
    assert_eq!(find_value_by_n(&list3, 1), None);
}

#[test]
fn t_select_value() {
    // 0069e770: 既存ならその位置を選択。無くて count<32 なら selected=count で追加シームを呼ぶ
    let mut appended = Vec::new();
    let mut s = Sel { count: 3, selected: -1, entries: vec![10, 20, 30] };
    select_value(&mut s, 20, |v| appended.push(v));
    assert_eq!(s.selected, 1);
    assert!(appended.is_empty());
    select_value(&mut s, 99, |v| appended.push(v));
    assert_eq!(s.selected, 3);
    assert_eq!(appended, vec![99]);
    let mut full = Sel { count: 32, selected: -1, entries: vec![0; 32] };
    select_value(&mut full, 99, |v| appended.push(v));
    assert_eq!(full.selected, -1);
}

#[test]
fn t_equal_adjacent() {
    // 0068ded0: 隣接ペアが等しければ ++count、違えば count=0。次が無ければ終了
    assert_eq!(count_equal_adjacent(&[(1, 1), (1, 1), (1, 1)]), 2);
    assert_eq!(count_equal_adjacent(&[(1, 1), (2, 2), (2, 2)]), 1);
    assert_eq!(count_equal_adjacent(&[(5, 5)]), 0);
    assert_eq!(count_equal_adjacent(&[]), 0);
}

#[test]
fn t_clear_buffer() {
    // 006803b0: data があれば destroy(data, unk08) → release(data) の順で呼び、3 フィールドを 0/無しに
    let log = RefCell::new(Vec::new());
    let mut b = Buf { data: Some(77), unk08: 5, unk0c: 6 };
    clear_buffer(&mut b, |h, n| log.borrow_mut().push(("d", h, n)), |h| log.borrow_mut().push(("r", h, 0)));
    assert_eq!(*log.borrow(), vec![("d", 77, 5), ("r", 77, 0)]);
    assert!(b.data.is_none() && b.unk08 == 0 && b.unk0c == 0);
    let mut b2 = Buf { data: None, unk08: 5, unk0c: 6 };
    clear_buffer(&mut b2, |h, n| log.borrow_mut().push(("d", h, n)), |h| log.borrow_mut().push(("r", h, 0)));
    assert_eq!(b2.unk08, 5); // data 無しでは何もしない
}

#[test]
fn t_tile_from_table_and_shadow() {
    // 00684710: tile があれば (0x1005, table[index].value を float 化, true)
    let got = RefCell::new(Vec::new());
    let table = [InfoV { value: 3 }, InfoV { value: -2 }];
    set_tile_from_table(Some(&mut |id: u32, v: f32, n: bool| got.borrow_mut().push((id, v, n))), &table, 1);
    set_tile_from_table(None, &table, 0);
    assert_eq!(*got.borrow(), vec![(0x1005, -2.0, true)]);
    // 00699980: 2 フィールドをそのまま代入
    let mut s = Shadow { flag_1fc: false, res_1f8: 0 };
    set_shadow_state(&mut s, true, 42);
    assert!(s.flag_1fc && s.res_1f8 == 42);
}

#[test]
fn t_construct_owner() {
    // 00685480: owner だけ代入し、2 リストは head/tail とも 0
    let o = construct_with_owner(9);
    assert_eq!(o.owner, 9);
    assert_eq!(o.list_a, (0, 0));
    assert_eq!(o.list_b, (0, 0));
}

#[test]
fn t_assign_owned() {
    // 00697660: 旧値と違えば旧を減らし 0 で delete シーム、新値を増やす。同値なら何もしない
    let deleted = RefCell::new(Vec::new());
    let mut objs = vec![RefObj { refs: 1 }, RefObj { refs: 0 }];
    let mut slot = OwnSlot { object: Some(0) };
    assign_owned_ref(&mut slot, Some(1), &mut objs, |id| deleted.borrow_mut().push(id));
    assert_eq!(*deleted.borrow(), vec![0]);
    assert_eq!(objs[0].refs, 0);
    assert_eq!(objs[1].refs, 1);
    assert_eq!(slot.object, Some(1));
    assign_owned_ref(&mut slot, Some(1), &mut objs, |id| deleted.borrow_mut().push(id));
    assert_eq!(objs[1].refs, 1);
}

#[test]
fn t_init_target() {
    // 0068d5c0: value24/28/34=0.0, unk20=-1, state2c=0, state2d=0, state2e=1, state2f=1, unk30=0, state38=0
    let mut t = TargetD { value24: 9.0, value28: 9.0, value34: 9.0, unk20: 9, state2c: 9, state2d: 9, state2e: 9, state2f: 9, unk30: 9, state38: 9 };
    init_target(&mut t);
    assert_eq!(t.value24, 0.0);
    assert_eq!(t.unk20, -1);
    assert_eq!(t.state2c, 0);
    assert_eq!(t.state2d, 0);
    assert_eq!(t.state2e, 1);
    assert_eq!(t.state2f, 1);
    assert_eq!(t.unk30, 0);
    assert_eq!(t.state38, 0);
}

#[test]
fn t_nav_and_wheel() {
    // 0068cf70: previous へ (0xfaf, index>0, true), next へ (0xfaf, index+1<count, true)
    let got = RefCell::new(Vec::new());
    update_nav_tiles(&mut |id, v, n| got.borrow_mut().push(("p", id, v, n)), &mut |id, v, n| got.borrow_mut().push(("n", id, v, n)), 0, 3);
    assert_eq!(*got.borrow(), vec![("p", 0xfaf, 0.0, true), ("n", 0xfaf, 1.0, true)]);
    // 0068d660: delta = value / -120 (整数除算)。delta==1 なら notify(2,0)、それ以外 notify(3,0)
    let notes = RefCell::new(Vec::new());
    wheel_dispatch(-120, |a, b| notes.borrow_mut().push((a, b)));
    wheel_dispatch(-240, |a, b| notes.borrow_mut().push((a, b)));
    wheel_dispatch(0, |a, b| notes.borrow_mut().push((a, b)));
    assert_eq!(*notes.borrow(), vec![(2, 0), (3, 0), (3, 0)]);
}

#[test]
fn t_gated_calls() {
    // 006970f0: enabled の時だけ now を渡す
    let got = RefCell::new(Vec::new());
    update_if_enabled(&OwnerE { enabled: true }, 1.5, |v| got.borrow_mut().push(v));
    update_if_enabled(&OwnerE { enabled: false }, 2.5, |v| got.borrow_mut().push(v));
    assert_eq!(*got.borrow(), vec![1.5]);
    // 00696f50: c が 0x42/0x62 かつ global==2 かつ flag!=0 の時だけ呼んで true
    let calls = RefCell::new(0);
    let o = ClsF { flag: 1 };
    assert!(check_class_key(&o, 0x42, 2, |a, b| { assert_eq!((a, b), (0, 0)); *calls.borrow_mut() += 1; }));
    assert!(check_class_key(&o, 0x42, 1, |_, _| *calls.borrow_mut() += 1)); // 0x42 は内部条件に関わらず常時 true (呼び出しはしない)
    assert!(!check_class_key(&o, 0x41, 2, |_, _| *calls.borrow_mut() += 1));
    assert_eq!(*calls.borrow(), 1);
    // 006987f0: check が false なら即 false。true なら 2 つ呼んで true
    let log = RefCell::new(Vec::new());
    assert!(!gate_then_call(|| false, |_| log.borrow_mut().push("a"), || log.borrow_mut().push("b"), 1.0));
    assert!(gate_then_call(|| true, |v| { assert_eq!(v, 2.0); log.borrow_mut().push("a") }, || log.borrow_mut().push("b"), 2.0));
    assert_eq!(*log.borrow(), vec!["a", "b"]);
}

#[test]
fn t_compare_alloc_state() {
    // 0068e700: cmp が 0 でなければそのまま返す。0 なら fallback を呼んで 0
    let fb = RefCell::new(0);
    assert_eq!(compare_with_fallback(1, 2, |a, b| a as i32 - b as i32, || *fb.borrow_mut() += 1), -1);
    assert_eq!(compare_with_fallback(2, 2, |a, b| a as i32 - b as i32, || *fb.borrow_mut() += 1), 0);
    assert_eq!(*fb.borrow(), 1);
    // 0068e6d0: プールがあれば (a,b,0) で試し、成功で返す。失敗なら fallback を呼んで None。
    // プール自体が無ければ fallback も呼ばず None
    let fb2 = RefCell::new(0);
    assert_eq!(alloc_from_pool(Some(&mut |a: i32, b: i32, c: i32| { assert_eq!((a, b, c), (1, 2, 0)); Some(55) }), 1, 2, || *fb2.borrow_mut() += 1), Some(55));
    assert_eq!(alloc_from_pool(Some(&mut |_: i32, _: i32, _: i32| None), 1, 2, || *fb2.borrow_mut() += 1), None);
    assert_eq!(*fb2.borrow(), 1);
    assert_eq!(alloc_from_pool(None, 1, 2, || *fb2.borrow_mut() += 1), None);
    assert_eq!(*fb2.borrow(), 1);
    // 0068cdf0: query が true の時だけ off → refresh の順
    let log = RefCell::new(Vec::new());
    state_refresh(|| true, || log.borrow_mut().push("off"), || log.borrow_mut().push("ref"));
    state_refresh(|| false, || log.borrow_mut().push("off"), || log.borrow_mut().push("ref"));
    assert_eq!(*log.borrow(), vec!["off", "ref"]);
}

#[test]
fn t_optional_and_events() {
    // 00699c10: enabled かつ child がある時だけ node=child(3) を得て、value があれば value、無ければ fallback を適用
    let log = RefCell::new(Vec::new());
    optional_apply(true, Some(&mut |i: i32| { assert_eq!(i, 3); 77usize }), Some(5), 6, |n, v| log.borrow_mut().push((n, v)));
    optional_apply(true, Some(&mut |_: i32| 77usize), None, 6, |n, v| log.borrow_mut().push((n, v)));
    optional_apply(false, Some(&mut |_: i32| 77usize), Some(5), 6, |n, v| log.borrow_mut().push((n, v)));
    assert_eq!(*log.borrow(), vec![(77, 5), (77, 6)]);
    // 0068d510: event 1→index+1, 2→index-1, 3→reset、その他は何もしない
    let log2 = RefCell::new(Vec::new());
    let o = EvO { index: 10 };
    event_step(&o, 1, |v| log2.borrow_mut().push(("set", v)), || log2.borrow_mut().push(("rst", 0)));
    event_step(&o, 2, |v| log2.borrow_mut().push(("set", v)), || log2.borrow_mut().push(("rst", 0)));
    event_step(&o, 3, |v| log2.borrow_mut().push(("set", v)), || log2.borrow_mut().push(("rst", 0)));
    event_step(&o, 9, |v| log2.borrow_mut().push(("set", v)), || log2.borrow_mut().push(("rst", 0)));
    assert_eq!(*log2.borrow(), vec![("set", 11), ("set", 9), ("rst", 0)]);
    // 0068cf40: known(id()) かつ event==10 の時だけ reset して true
    let rst = RefCell::new(0);
    assert!(event_gate(|| 7, |id| id == 7, 10, || *rst.borrow_mut() += 1));
    assert!(!event_gate(|| 7, |id| id == 7, 9, || *rst.borrow_mut() += 1));
    assert!(!event_gate(|| 8, |id| id == 7, 10, || *rst.borrow_mut() += 1));
    assert_eq!(*rst.borrow(), 1);
}
