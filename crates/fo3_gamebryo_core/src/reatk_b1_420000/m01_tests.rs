//! m01 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m01::*;
use crate::reatk_b1_420000::chain::Chain;

// ---- 0x004204c0: 親参照リストの複写 ----
#[test]
fn copy_parent_refs_reverses_order_and_copies_flags() {
    // 相手リストのデータ列 d1,d2,d3（走査順）。AddHead の head-swap により
    // 自分のリストは逆順 d3',d2',d1' になり、各複写は値が等しい新規データ。
    let mut arena = vec![
        ActivateData { refr: 10, delay: 1.5 },
        ActivateData { refr: 20, delay: 2.5 },
        ActivateData { refr: 30, delay: 3.5 },
    ];
    let other = ActivateExtra { refs: Chain::from_items(vec![1, 2, 3]), flags: 0x5A };
    let mut own = ActivateExtra { refs: Chain::from_items(vec![9]), flags: 0 };
    let mut clears = 0u32;
    copy_parent_refs(&mut own, Some(&other), &mut arena, &mut |c| {
        clears += 1;
        *c = Chain::new();
    });
    assert_eq!(clears, 1);
    assert_eq!(own.flags, 0x5A);
    // 複写は元データの後ろに新規追加される（添字+1 が id）
    assert_eq!(own.refs.items.len(), 3);
    let copied: Vec<ActivateData> = own.refs.items.iter().map(|&id| arena[(id - 1) as usize]).collect();
    assert_eq!(
        copied,
        vec![
            ActivateData { refr: 30, delay: 3.5 },
            ActivateData { refr: 20, delay: 2.5 },
            ActivateData { refr: 10, delay: 1.5 },
        ]
    );
    // 元の自分の item(9) はクリアで消えている
    assert!(!own.refs.items.contains(&9));
}

#[test]
fn copy_parent_refs_null_other_does_nothing() {
    let mut arena: Vec<ActivateData> = Vec::new();
    let mut own = ActivateExtra { refs: Chain::from_items(vec![7]), flags: 3 };
    copy_parent_refs(&mut own, None, &mut arena, &mut |_| panic!("clear must not run"));
    assert_eq!(own.refs.items, vec![7]);
    assert_eq!(own.flags, 3);
}

// ---- 0x00420590: セーブ時 ID 再割当と未解決要素の除去 ----
fn save_world() -> (Vec<SaveNode>, Vec<SaveItem>) {
    // ノード列（先頭埋め込み）: item 1,2,3 を持つ 3 ノード
    let nodes = vec![
        SaveNode { item: 1, next: 2 },
        SaveNode { item: 2, next: 3 },
        SaveNode { item: 3, next: 0 },
    ];
    let items = vec![
        SaveItem { form: 100 },
        SaveItem { form: 200 },
        SaveItem { form: 300 },
    ];
    (nodes, items)
}

#[test]
fn purge_unresolved_middle_item() {
    let (mut nodes, mut items) = save_world();
    let mut freed: Vec<u32> = Vec::new();
    // 再割当: id は +1 される。解決: 101 と 301 は解決、201 は未解決。
    purge_unresolved_on_save(
        &mut nodes,
        &mut items,
        1,
        &mut |_arg| -7,
        &mut |id, _ctx| *id += 1,
        &mut |id| if id == 201 { 0 } else { id + 1000 },
        &mut |_| {},
        &mut |item| freed.push(item),
    );
    assert_eq!(items[0].form, 1101);
    assert_eq!(items[2].form, 1301);
    assert_eq!(freed, vec![2]); // 未解決 item 2 が解放される
    // ノード列は item 1,3 の 2 ノードになる
    assert_eq!(nodes[0].item, 1);
    assert_eq!(nodes[0].next, 3);
    assert_eq!(nodes[2].item, 3);
    assert_eq!(nodes[2].next, 0);
}

#[test]
fn purge_unresolved_head_item_uses_remove_head() {
    let (mut nodes, mut items) = save_world();
    let mut freed: Vec<u32> = Vec::new();
    purge_unresolved_on_save(
        &mut nodes,
        &mut items,
        1,
        &mut |_arg| 0,
        &mut |_id, _ctx| {},
        &mut |id| if id == 100 { 0 } else { id },
        &mut |_| {},
        &mut |item| freed.push(item),
    );
    assert_eq!(freed, vec![1]);
    // 先頭ノードは 2 番目のノードの内容を引き継ぐ
    assert_eq!(nodes[0].item, 2);
    assert_eq!(nodes[0].next, 3);
    assert_eq!(items[1].form, 200);
    assert_eq!(items[2].form, 300);
}

// ---- 0x00420690: 条件を満たす参照だけを残す再構築 ----
#[test]
fn rebuild_keeps_only_checked_refs_in_order() {
    // 参照 11,12,13,14: 12 と 14 が検査を通る。tmp への Prepend と
    // 本リストへの Prepend の二重反転で元の順序 12,14 が保たれる。
    let mut list = Chain::from_items(vec![11, 12, 13, 14]);
    let mut saved: Vec<u32> = Vec::new();
    rebuild_checked_refs(
        &mut list,
        99,
        &mut |_id, _ctx| {},
        &mut |id| if id == 13 { 0 } else { id * 10 },
        &mut |refr| refr == 120 || refr == 140,
        &mut |refr, _arg, flag| {
            assert!(flag);
            saved.push(refr);
        },
    );
    assert_eq!(saved, vec![120, 140]);
    assert_eq!(list.items, vec![120, 140]);
}

// ---- 0x00420820 / 0x00420ac0: 比較 ----
#[test]
fn decal_compare_equal_lists_return_false() {
    let entries = vec![
        DecalEntry { key: 1, words: [1, 2, 3, 4, 5, 6] },
        DecalEntry { key: 2, words: [7, 8, 9, 10, 11, 12] },
    ];
    let own = Chain::from_items(vec![1, 2]);
    let other = Chain::from_items(vec![1, 2, 0]); // 末尾空ノード付き
    assert!(!decal_refs_differ(&own, &entries, Some((&other, &entries[..]))));
}

#[test]
fn decal_compare_detects_differences() {
    let entries = vec![
        DecalEntry { key: 1, words: [1, 2, 3, 4, 5, 6] },
        DecalEntry { key: 2, words: [7, 8, 9, 10, 11, 12] },
    ];
    let own = Chain::from_items(vec![1, 2]);
    // 型が違う相手（None）は差異あり
    assert!(decal_refs_differ(&own, &entries, None));
    // 個数が違う
    let short = Chain::from_items(vec![1]);
    assert!(decal_refs_differ(&own, &entries, Some((&short, &entries[..]))));
    // 中身が違う
    let mut alt = entries.clone();
    alt[1].words[3] = 999;
    let other = Chain::from_items(vec![1, 2]);
    assert!(decal_refs_differ(&own, &entries, Some((&other, &alt[..]))));
    // キーが引けない
    let missing = Chain::from_items(vec![2]);
    let other2 = Chain::from_items(vec![1, 2]);
    assert!(decal_refs_differ(&missing, &entries, Some((&other2, &entries[..]))));
}

#[test]
fn reflector_compare_traces() {
    let entries = vec![ReflectorEntry { key: 5, value: 50 }, ReflectorEntry { key: 6, value: 60 }];
    let own = Chain::from_items(vec![1, 2]);
    let other = Chain::from_items(vec![1, 2]);
    assert!(!reflected_refs_differ(&own, &entries, Some((&other, &entries[..]))));
    assert!(reflected_refs_differ(&own, &entries, None));
    let short = Chain::from_items(vec![1]);
    assert!(reflected_refs_differ(&own, &entries, Some((&short, &entries[..]))));
}

// ---- 0x00420960: キューの排出 ----
#[test]
fn drain_pair_queue_event_order() {
    // ノード1(f00=値2, f04=ノード2), ノード2(f00=値3, f04=0)
    let mut nodes = vec![
        PairNode { value_at_00: 20, next_at_04: 2 },
        PairNode { value_at_00: 30, next_at_04: 0 },
    ];
    let mut obj = PairQueue { value_at_0c: 10, node_at_10: 1 };
    let mut events: Vec<(&str, u32)> = Vec::new();
    drain_pair_queue(&mut obj, &mut nodes, &mut |kind, id| events.push((kind, id)));
    assert_eq!(
        events,
        vec![
            ("destroy", 1),
            ("free", 1),
            ("free", 10),
            ("destroy", 2),
            ("free", 2),
            ("free", 20),
            ("free", 30),
        ]
    );
    assert_eq!(obj.node_at_10, 0);
    assert_eq!(obj.value_at_0c, 0);
    assert_eq!(nodes[0].next_at_04, 0);
}

// ---- 0x004209c0: エントリへのベクトル対の設定 ----
#[test]
fn set_entry_vectors_creates_then_updates() {
    let mut entries: Vec<VecEntry> = Vec::new();
    let mut list = Chain::new();
    set_entry_vectors(&mut list, &mut entries, 42, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].key, 42);
    assert_eq!(entries[0].vec_at_04, [1.0, 2.0, 3.0]);
    assert_eq!(entries[0].vec_at_10, [4.0, 5.0, 6.0]);
    assert_eq!(list.items, vec![1]);
    // 既存キーは挿入なしで上書き
    set_entry_vectors(&mut list, &mut entries, 42, [9.0, 8.0, 7.0], [6.0, 5.0, 4.0]);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].vec_at_04, [9.0, 8.0, 7.0]);
    assert_eq!(list.items, vec![1]);
}

// ---- 0x00420c00: エントリへの値の設定 ----
#[test]
fn set_entry_value_creates_then_updates() {
    let mut entries: Vec<ValueEntry> = Vec::new();
    let mut list = Chain::new();
    set_entry_value(&mut list, &mut entries, 7, 70);
    assert_eq!(entries, vec![ValueEntry { key: 7, value: 70 }]);
    assert_eq!(list.items, vec![1]);
    set_entry_value(&mut list, &mut entries, 7, 71);
    assert_eq!(entries, vec![ValueEntry { key: 7, value: 71 }]);
    assert_eq!(list.items, vec![1]);
    // null 値は挿入シーム側で無視される原典仕様の確認用に別キーも追加
    set_entry_value(&mut list, &mut entries, 8, 80);
    assert_eq!(list.items, vec![2, 1]);
}
