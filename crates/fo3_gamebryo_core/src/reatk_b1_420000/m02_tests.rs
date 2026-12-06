//! m02 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m02::*;
use crate::reatk_b1_420000::chain::Chain;
use crate::reatk_b1_420000::m01::SaveNode;
use std::collections::HashMap;
use std::cell::RefCell;

#[test]
fn reflector_compare_00420d70() {
    let entries = vec![ReflectorEntry { key: 5, value: 50 }, ReflectorEntry { key: 6, value: 60 }];
    let own = Chain::from_items(vec![1, 2]);
    let other = Chain::from_items(vec![1, 2]);
    assert!(!reflector_refs_differ(&own, &entries, Some((&other, &entries[..]))));
    assert!(reflector_refs_differ(&own, &entries, None));
}

#[test]
fn mark_flag_existing_key() {
    let mut entries = vec![FlagEntry { key: 3, flag: 0 }, FlagEntry { key: 4, flag: 0 }];
    let mut list = Some(Chain::from_items(vec![1, 2]));
    mark_flag_entry(&mut list, &mut entries, 4);
    assert_eq!(entries[1].flag, -1);
    assert_eq!(entries[0].flag, 0);
    assert_eq!(list.unwrap().items, vec![1, 2]);
}

#[test]
fn mark_flag_new_key_on_empty_list() {
    let mut entries: Vec<FlagEntry> = Vec::new();
    let mut list: Option<Chain> = None;
    mark_flag_entry(&mut list, &mut entries, 9);
    assert_eq!(entries, vec![FlagEntry { key: 9, flag: -1 }]);
    assert_eq!(list.unwrap().items, vec![1]);
}

#[test]
fn mark_flag_new_key_prepends() {
    let mut entries = vec![FlagEntry { key: 3, flag: 0 }];
    let mut list = Some(Chain::from_items(vec![1]));
    mark_flag_entry(&mut list, &mut entries, 8);
    assert_eq!(entries.len(), 2);
    assert_eq!(list.unwrap().items, vec![2, 1]);
}

#[test]
fn set_flag_by_key_existing_and_new() {
    let mut elems = vec![FlagElem { key: 1, flag: 0 }, FlagElem { key: 2, flag: 0 }];
    let mut nodes = vec![LinkNode { elem: 1, next: 2 }, LinkNode { elem: 2, next: 0 }];
    set_flag_by_key(&mut nodes, &mut elems, 1, 2, 0xAB);
    assert_eq!(elems[1].flag, 0xAB);
    // 新規キーは先頭ノードへ head-swap 挿入される
    set_flag_by_key(&mut nodes, &mut elems, 1, 7, 0xCD);
    assert_eq!(elems.len(), 3);
    assert_eq!(elems[2], FlagElem { key: 7, flag: 0xCD });
    assert_eq!(nodes[0].elem, 3);
    assert_eq!(nodes[0].next, 3);
    assert_eq!(nodes[2].elem, 1);
    assert_eq!(nodes[2].next, 2);
}

#[test]
fn merge_marked_items_copies_unseen() {
    let mut items = vec![
        MarkItem { key: 1, state: 0 },
        MarkItem { key: 2, state: 0 },
        MarkItem { key: 2, state: 0 },
        MarkItem { key: 3, state: 0 },
        MarkItem { key: 4, state: 0 },
    ];
    // 自分のリスト: ノード1(item1) -> ノード2(item2)。相手: ノード3(item3) -> 4(item4) -> 5(item5)
    let mut nodes = vec![
        MarkNode { item: 1, next: 2 },
        MarkNode { item: 2, next: 0 },
        MarkNode { item: 3, next: 4 },
        MarkNode { item: 4, next: 5 },
        MarkNode { item: 5, next: 0 },
    ];
    let seen: RefCell<HashMap<i32, bool>> = RefCell::new(HashMap::new());
    seen.borrow_mut().insert(4, false);
    merge_marked_items(
        &mut nodes,
        &mut items,
        1,
        Some(3),
        &mut |k, v| {
            seen.borrow_mut().insert(k, v);
        },
        &mut |k| seen.borrow().get(&k).copied(),
    );
    // 自分の item は全て state=0xff、seen には true で登録
    assert_eq!(items[0].state, 0xff);
    assert_eq!(items[1].state, 0xff);
    assert_eq!(seen.borrow().get(&1), Some(&true));
    assert_eq!(seen.borrow().get(&2), Some(&true));
    // key2 は seen のため複写なし。key3（未登録）と key4（false）は複写され先頭へ。
    // 複写は走査順 key3 -> key4 の順に head-swap されるので最終順序は key4,key3,1,2。
    let order: Vec<i32> = {
        let mut v = Vec::new();
        let mut cur = 1u32;
        loop {
            let n = &nodes[(cur - 1) as usize];
            if n.item != 0 {
                v.push(items[(n.item - 1) as usize].key);
            }
            if n.next == 0 {
                break;
            }
            cur = n.next;
        }
        v
    };
    assert_eq!(order, vec![4, 3, 1, 2]);
    // 複写 item の state は 0xff
    assert!(items.iter().skip(5).all(|i| i.state == 0xff));
}

#[test]
fn record_transition_traces() {
    let mut owner = TransitionOwner { kind: 0, a: 1, b: 2, c: 3, d: 4 };
    let records: RefCell<Vec<TransitionRecord>> = RefCell::new(Vec::new());
    let mut add = |r: TransitionRecord| records.borrow_mut().push(r);
    // kind が 0 の間は記録されないが a..d と kind は更新される
    assert!(!record_transition(&mut owner, 5, 10, 20, 30, 40, &mut add));
    assert_eq!((owner.a, owner.b, owner.c, owner.d, owner.kind), (10, 20, 30, 40, 5));
    // 同じ kind は記録されない
    assert!(!record_transition(&mut owner, 5, 11, 21, 31, 41, &mut add));
    assert_eq!(records.borrow().len(), 0);
    // kind が変わると旧 a..d と引数 e..h で記録され、special は next==2
    assert!(record_transition(&mut owner, 2, 1, 1, 1, 1, &mut add));
    assert_eq!(
        records.borrow().as_slice(),
        &[TransitionRecord { a: 11, b: 21, c: 31, d: 41, e: 1, f: 1, g: 1, h: 1, special: true }]
    );
    assert_eq!((owner.a, owner.kind), (1, 2));
    // next が 0 なら何も起きない
    assert!(!record_transition(&mut owner, 0, 9, 9, 9, 9, &mut add));
    assert_eq!(owner.a, 1);
}

#[test]
fn dismembered_extra_defaults() {
    let x = DismemberedExtra::new();
    assert_eq!(x.base_type, 0x5f);
    assert_eq!(x.field_0c, 0);
    assert_eq!(x.field_10, -1);
    assert_eq!(x.field_14, 0);
    assert_eq!(x.field_18, -1);
    assert_eq!(x.field_1c, 0);
    assert_eq!(x.array_size, 0);
    assert_eq!(x.array_capacity, 0);
    assert!(x.array_data.is_none());
}

#[test]
fn purge_with_extra_saves_traces() {
    let mut nodes = vec![
        SaveNode { item: 1, next: 2 },
        SaveNode { item: 2, next: 3 },
        SaveNode { item: 3, next: 4 },
        SaveNode { item: 4, next: 0 },
    ];
    let mut items = vec![
        FlaggedSaveItem { form: 100, flags04: 1 },
        FlaggedSaveItem { form: 200, flags04: 2 },
        FlaggedSaveItem { form: 300, flags04: 3 },
        FlaggedSaveItem { form: 400, flags04: 0 },
    ];
    let mut saved_a: Vec<u32> = Vec::new();
    let mut saved_b: Vec<u32> = Vec::new();
    let mut freed: Vec<u32> = Vec::new();
    purge_with_extra_saves(
        &mut nodes,
        &mut items,
        1,
        77,
        &mut |_arg| 0,
        &mut |_id, _ctx| {},
        &mut |id| if id == 300 { 0 } else { id + 1000 },
        &mut |refr| refr != 1400, // 400->1400 は検査を通らない
        &mut |refr, _arg, flag| {
            assert!(flag);
            saved_a.push(refr);
        },
        &mut |refr, _arg, flag| {
            assert!(flag);
            saved_b.push(refr);
        },
        &mut |_| {},
        &mut |item| freed.push(item),
    );
    assert_eq!(saved_a, vec![1100]);
    assert_eq!(saved_b, vec![1200]);
    assert_eq!(items[0].form, 1100);
    assert_eq!(items[1].form, 1200);
    assert_eq!(freed, vec![3, 4]);
    // 残るノードは item1, item2
    assert_eq!(nodes[0].item, 1);
    assert_eq!(nodes[0].next, 2);
    assert_eq!(nodes[1].item, 2);
    assert_eq!(nodes[1].next, 0);
}

#[test]
fn remove_by_key_traces() {
    let mut nodes = vec![
        SaveNode { item: 1, next: 2 },
        SaveNode { item: 2, next: 3 },
        SaveNode { item: 3, next: 0 },
    ];
    let items = vec![KeyedItem { key: 10 }, KeyedItem { key: 20 }, KeyedItem { key: 30 }];
    let mut freed: Vec<u32> = Vec::new();
    let mut self_removed: Vec<u32> = Vec::new();
    remove_by_key(
        &mut nodes,
        &items,
        1,
        20,
        &mut |nodes, node| {
            self_removed.push(node);
            // テスト用シーム: 先頭詰め相当
            let h = (node - 1) as usize;
            let n = nodes[h].next;
            if n != 0 {
                nodes[h].item = nodes[(n - 1) as usize].item;
                nodes[h].next = nodes[(n - 1) as usize].next;
            } else {
                nodes[h].item = 0;
            }
        },
        &mut |item| freed.push(item),
    );
    assert_eq!(freed, vec![2]);
    assert_eq!(nodes[0].next, 3);
    // 先頭キーの除去は self シーム経由
    remove_by_key(
        &mut nodes,
        &items,
        1,
        10,
        &mut |nodes, node| {
            self_removed.push(node);
            let h = (node - 1) as usize;
            let n = nodes[h].next;
            if n != 0 {
                nodes[h].item = nodes[(n - 1) as usize].item;
                nodes[h].next = nodes[(n - 1) as usize].next;
            } else {
                nodes[h].item = 0;
            }
        },
        &mut |item| freed.push(item),
    );
    assert_eq!(self_removed, vec![1]);
    assert_eq!(freed, vec![2, 1]);
    assert_eq!(nodes[0].item, 3);
    // 無いキーは何もしない
    remove_by_key(&mut nodes, &items, 1, 999, &mut |_, _| panic!("must not run"), &mut |_| panic!("must not run"));
}
