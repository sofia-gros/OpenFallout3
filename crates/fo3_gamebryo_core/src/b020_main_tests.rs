use crate::b020_shared::StringArrayModel;
use crate::b020_main::*;
use std::cell::Cell;

/// 調整コード 1 以外では新規項目の 0x40 が落とされる。
#[test]
fn update_flags_hide_clears_bit() {
    let node = SortAdjustNode { sort_adjust: 0, adjust_code: 2 };
    let mut list = SortItemList { items: vec![SortItem { object_flags: 0x40 }] };
    update_item_flags(&node, &mut list, &|l| {
        l.items.push(SortItem { object_flags: 0x41 });
    });
    assert_eq!(list.items[1].object_flags, 0x01);
}

/// 調整コード 1 では新規項目に 0x40 が立つ。開始前の項目は不変。
#[test]
fn update_flags_show_sets_bit() {
    let node = SortAdjustNode { sort_adjust: 0, adjust_code: 1 };
    let mut list = SortItemList { items: vec![SortItem { object_flags: 0 }] };
    update_item_flags(&node, &mut list, &|l| {
        l.items.push(SortItem { object_flags: 0 });
    });
    assert_eq!(list.items[0].object_flags, 0);
    assert_eq!(list.items[1].object_flags, 0x40);
}

/// モード 3 は 0 へ丸められ、旧版数では後処理シームが呼ばれる。
#[test]
fn load_sort_adjust_clamps_and_legacy() {
    let mut node = SortAdjustNode::default();
    let called = Cell::new(false);
    load_sort_adjust_node(&mut node, 0x0a000000, &|_| {}, &|| 3, &|| called.set(true));
    assert_eq!(node.sort_adjust, 0);
    assert!(called.get());
}

/// 空きスロット再利用: 2 件目で空きへ入り副カウンタが増える。
#[test]
fn char_ptr_add_reuses_empty_slot() {
    let mut a: CharPtrArray<u32> = CharPtrArray {
        slots: vec![Some(1), None, Some(3)],
        max_size: 3,
        grow_by: 2,
        reuse_counter: 0,
    };
    assert_eq!(char_ptr_array_add(&mut a, Some(9)), 1);
    assert_eq!(a.reuse_counter, 1);
    assert_eq!(char_ptr_array_add::<u32>(&mut a, None), -1);
}

/// 空きが無く容量一杯なら成長してから末尾へ追加する。
#[test]
fn char_ptr_add_grows_at_capacity() {
    let mut a: CharPtrArray<u32> = CharPtrArray {
        slots: vec![Some(1)],
        max_size: 1,
        grow_by: 4,
        reuse_counter: 0,
    };
    assert_eq!(char_ptr_array_add(&mut a, Some(2)), 1);
    assert_eq!(a.max_size, 5);
}

/// 登録関数は 1 件追加後の件数 1 を返し、その件数で第 2 件を作る。
#[test]
fn register_two_entries_counts_between() {
    let mut v: Vec<u32> = Vec::new();
    let n = register_two_named_entries(&mut v, &|_| 10, &|_, i| 20 + i);
    assert_eq!(n, 1);
    assert_eq!(v, vec![10, 21]);
}

/// ストリップ情報: 合計はストリップ数の 3 倍。
#[test]
fn strip_info_sum_is_three_times() {
    let d = TriShapeDynamicData { tri_list_token: 77, active_vertices: 5, strip_count: 4 };
    assert_eq!(get_strip_info(&d), (4, None, 77, 12));
}

/// 角度文字列: オフセット 0xa0 の値が最初に配置される。
#[test]
fn angle_strings_read_offsets() {
    let mut data = vec![0u8; 0xb8];
    data[0xa0..0xa4].copy_from_slice(&1.5f32.to_le_bytes());
    data[0x88..0x8c].copy_from_slice(&(-2.0f32).to_le_bytes());
    let mut out = StringArrayModel { size: 0, alloc: 0, grow_by: 8, entries: Vec::new() };
    append_angle_constraint_strings(&mut out, &|_| {}, Some(&data), &|name, v| {
        format!("{}={}", name, v)
    });
    assert_eq!(out.entries[0], "ConeMinAngle=1.5");
    assert_eq!(out.entries[3], "TwistMinAngle=-2");
    assert_eq!(out.size, 5);
}
