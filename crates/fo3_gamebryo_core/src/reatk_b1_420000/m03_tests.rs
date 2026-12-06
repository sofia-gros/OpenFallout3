//! m03 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m03::*;
use crate::reatk_b1_420000::chain::Chain;
use crate::reatk_b1_420000::m01b::ValueEntry;

#[test]
fn copy_unique_list_traces() {
    let mut head = Chain::from_items(vec![9]);
    let source = Chain::from_items(vec![5, 3, 5, 7]);
    let mut clears = 0;
    copy_list_unique_a(&mut head, Some(&source), &mut |c| {
        clears += 1;
        *c = Chain::new();
    });
    assert_eq!(clears, 1);
    assert_eq!(head.items, vec![7, 3, 5]);
    // 変換できない相手ならクリアも走らない
    let mut head2 = Chain::from_items(vec![9]);
    copy_list_unique_b(&mut head2, None, &mut |_| panic!("clear must not run"));
    assert_eq!(head2.items, vec![9]);
}

#[test]
fn copy_entries_traces() {
    let mut entries = vec![ValueEntry { key: 1, value: 10 }, ValueEntry { key: 2, value: 20 }];
    let source = Chain::from_items(vec![1, 2]);
    let mut head = Chain::from_items(vec![9]);
    let mut clears = 0;
    copy_entries_a(&mut head, &mut entries, Some(&source), &mut |c| {
        clears += 1;
        *c = Chain::new();
    });
    assert_eq!(clears, 1);
    // 複写は新規エントリとして追加され、Add の反転で [e2', e1'] になる
    assert_eq!(entries.len(), 4);
    let order: Vec<ValueEntry> = head.items.iter().map(|&id| entries[(id - 1) as usize]).collect();
    assert_eq!(order, vec![ValueEntry { key: 2, value: 20 }, ValueEntry { key: 1, value: 10 }]);
    // 相手が無ければ何もしない
    let mut head2 = Chain::from_items(vec![9]);
    copy_entries_b(&mut head2, &mut entries, None, &mut |_| panic!("clear must not run"));
    assert_eq!(head2.items, vec![9]);
}

#[test]
fn register_child_mask_dedup() {
    let mut owner = WatchOwner::default();
    owner.mask = 1 << 3;
    let before = owner.children.len();
    register_watch_child(&mut owner, &mut Vec::new(), 42, 3, false, 999, &mut |_| true, &mut |_| true, &mut |a| a + 500, &mut |_, _, _| {}, &mut |_, _| false, &mut |_| {});
    assert_eq!(owner.children.len(), before);
}

#[test]
fn register_child_flag_sets_done() {
    let mut owner = WatchOwner::default();
    let mut arena: Vec<WatchChild> = Vec::new();
    register_watch_child(&mut owner, &mut arena, 42, 1, true, 999, &mut |_| panic!("no actor check"), &mut |_| true, &mut |a| a, &mut |_, _, _| panic!("no watcher"), &mut |_, _| false, &mut |_| {});
    assert_eq!(owner.mask, 1 << 1);
    assert_eq!(arena.len(), 1);
    assert!(arena[0].done);
    assert!(arena[0].flag01);
    assert_eq!(arena[0].kind, 1);
}

#[test]
fn register_child_matches_previous_undone() {
    let mut owner = WatchOwner::default();
    let mut arena: Vec<WatchChild> = Vec::new();
    // 既存の未完了の子（配列データあり）
    let prev = WatchChild {
        kind: 0,
        flag01: false,
        done: false,
        array: ChildArray { data: Some(55), capacity: 4, size: 2 },
    };
    arena.push(prev);
    owner.children.push(1);
    let mut freed: Vec<u32> = Vec::new();
    register_watch_child(
        &mut owner,
        &mut arena,
        42,
        2,
        false,
        999,
        &mut |_| true,
        &mut |_| true,
        &mut |a| a + 500,
        &mut |_actor, _handle, array| {
            array.data = Some(77);
            array.capacity = 8;
            array.size = 3;
        },
        &mut |_a, _b| true,
        &mut |data| freed.push(data),
    );
    let child = &arena[1];
    assert!(child.done);
    // 一致したので自分の配列は解放され空に戻る
    assert_eq!(child.array.data, None);
    assert_eq!(child.array.capacity, 0);
    assert_eq!(child.array.size, 0);
    assert_eq!(freed, vec![77]);
}

#[test]
fn register_child_skips_done_previous() {
    let mut owner = WatchOwner::default();
    let mut arena: Vec<WatchChild> = Vec::new();
    arena.push(WatchChild { kind: 0, flag01: false, done: true, array: ChildArray::default() });
    owner.children.push(1);
    register_watch_child(
        &mut owner,
        &mut arena,
        42,
        2,
        false,
        999,
        &mut |_| true,
        &mut |_| true,
        &mut |a| a,
        &mut |_actor, _handle, array| {
            array.data = Some(88);
        },
        &mut |_, _| panic!("done child must be skipped"),
        &mut |_| panic!("no free"),
    );
    assert!(!arena[1].done);
    assert_eq!(arena[1].array.data, Some(88));
}

#[test]
fn write_record_fields_order() {
    let rec = FieldRecord { field_0c: 0x1234, name: "abc".to_string(), field_0e: 0x5678 };
    let events: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
    write_record_fields(
        &rec,
        &mut |tag, value| events.borrow_mut().push(format!("u16:{tag:08x}:{value:04x}")),
        &mut |tag, text, len| events.borrow_mut().push(format!("str:{tag:08x}:{text}:{len}")),
    );
    assert_eq!(
        events.borrow().as_slice(),
        &[
            "u16:4d414e46:1234".to_string(),
            "str:4c4c5546:abc:4".to_string(),
            "u16:4d414e54:5678".to_string(),
        ][..]
    );
}

#[test]
fn load_words_traces() {
    let mut owner = Words3 { words: [1, 2, 3] };
    // ストリームなし
    assert!(!load_words_from_stream(&mut owner, None));
    assert_eq!(owner.words, [1, 2, 3]);
    // タグ不一致
    let view = StreamView { fourcc: 0x11111111, swap_bytes: false, bytes: [0; 12] };
    assert!(!load_words_from_stream(&mut owner, Some(&view)));
    assert_eq!(owner.words, [1, 2, 3]);
    // 一致・スワップなし: 12 バイトがそのまま 3 ワードになる
    let mut bytes = [0u8; 12];
    bytes[0..4].copy_from_slice(&0xAABBCCDDu32.to_ne_bytes());
    bytes[4..8].copy_from_slice(&0x11223344u32.to_ne_bytes());
    bytes[8..12].copy_from_slice(&0x55667788u32.to_ne_bytes());
    let view = StreamView { fourcc: 0x4F424D58, swap_bytes: false, bytes };
    assert!(load_words_from_stream(&mut owner, Some(&view)));
    assert_eq!(owner.words, [0xAABBCCDD, 0x11223344, 0x55667788]);
    // スワップあり: 各ワードがバイト反転する
    let view = StreamView { fourcc: 0x4F424D58, swap_bytes: true, bytes };
    let mut owner2 = Words3 { words: [0; 3] };
    assert!(load_words_from_stream(&mut owner2, Some(&view)));
    assert_eq!(owner2.words, [0xDDCCBBAA, 0x44332211, 0x88776655]);
}

#[test]
fn make_holder_branches() {
    // 原点近傍は位置のみのノード
    let src = TransformSource { x: 0.001, y: -0.005, z: 0.0, pos: [1.0, 2.0, 3.0], rot: [9.0, 9.0, 9.0], value: 7 };
    let h = make_transform_holder(Some(&src)).unwrap();
    match h.node {
        TransformNode::PositionOnly { pos, value } => {
            assert_eq!(pos, [1.0, 2.0, 3.0]);
            assert_eq!(value, 7);
        }
        _ => panic!("expected position-only node"),
    }
    // それ以外は回転＋位置のノード
    let src2 = TransformSource { x: 0.5, y: 0.0, z: 0.0, pos: [4.0, 5.0, 6.0], rot: [7.0, 8.0, 9.0], value: 3 };
    let h2 = make_transform_holder(Some(&src2)).unwrap();
    match h2.node {
        TransformNode::Rotated { rot, pos, value } => {
            assert_eq!(rot, [7.0, 8.0, 9.0]);
            assert_eq!(pos, [4.0, 5.0, 6.0]);
            assert_eq!(value, 3);
        }
        _ => panic!("expected rotated node"),
    }
    // 入力なしは空
    assert!(make_transform_holder(None).is_none());
}
