use crate::b020_particle_c::*;
use crate::b020_shared::RefCountedModel;
use std::cell::Cell;

/// 既定構築: 周波数 1.0、フラグは (0 & 0xff6c) | 0x4c = 0x4c。
#[test]
fn time_controller_defaults() {
    let s = time_controller_default();
    assert_eq!(s.frequency, 1.0);
    assert_eq!(s.object_flags, 0x4c);
    assert_eq!(s.lo_key_time, f32::MAX);
    assert_eq!(s.hi_key_time, f32::MIN);
    assert_eq!(s.phase, 0.0);
}

/// 生成済み更新: 一致項目があり閾値を超えれば現在位置が進む。
#[test]
fn spawned_update_advances_position() {
    let mut s = SpawnedControllerState {
        flags: 0xffff,
        last_time: 9.0,
        aux_field: 9.0,
        current_position: 1.0,
        has_owner: true,
        owner_argument: 42,
    };
    let items = [SpawnListItem { matches_kind: true, item_flags: 0, target_threshold: 0.5 }];
    let owner_called = Cell::new(0u32);
    update_spawned_controller(&mut s, 3.0, 8.0, &items, &|_| false, &|a| {
        owner_called.set(a)
    });
    assert_eq!(s.flags, 0xfffd | 4);
    assert_eq!(s.current_position, 3.0);
    assert_eq!(s.last_time, 0.0);
    assert_eq!(s.aux_field, 0.0);
    assert_eq!(owner_called.get(), 42);
}

/// 基底更新が処理済みなら所有者は呼ばれない。
#[test]
fn spawned_update_handled_skips_owner() {
    let mut s = SpawnedControllerState {
        flags: 0,
        last_time: 0.0,
        aux_field: 0.0,
        current_position: f32::MIN,
        has_owner: true,
        owner_argument: 42,
    };
    let owner_called = Cell::new(false);
    update_spawned_controller(&mut s, 3.0, 8.0, &[], &|_| true, &|_| {
        owner_called.set(true)
    });
    assert!(!owner_called.get());
}

/// プール取り出しはスワップ除去: [10,20,30] 残数 3 から取り出すと
/// 10 が返り、先頭は 30 になる。
#[test]
fn pop_task_swap_removes() {
    let mut pool = vec![10u32, 20, 30];
    let mut count = 3u32;
    let mut capacity = 4u32;
    let task = pop_task(&mut pool, &mut count, &mut capacity, &|| {}, &|| {}, &|_| {});
    assert_eq!(task, 10);
    assert_eq!(count, 2);
    assert_eq!(pool[0], 30);
    assert_eq!(capacity, 4);
}

/// 残数 0 では記録追加が呼ばれ容量値が 2 倍になる。
#[test]
fn pop_task_refills_when_empty() {
    let mut pool = vec![10u32];
    let mut count = 0u32;
    let mut capacity = 4u32;
    let appended = Cell::new(0u32);
    let task = pop_task(&mut pool, &mut count, &mut capacity, &|| {}, &|| {}, &|c| {
        appended.set(c)
    });
    assert_eq!(task, 10);
    assert_eq!(appended.get(), 4);
    assert_eq!(capacity, 8);
}

/// マネージャ破棄で個数 0、現在値は既定値へ戻る。
#[test]
fn destroy_manager_resets() {
    let mut g = ManagerGlobals { instance: Some(5u32), count: 3, current: 9, default_value: 1 };
    destroy_manager(&mut g, &|_| {});
    assert_eq!(g.count, 0);
    assert_eq!(g.current, 1);
    assert_eq!(g.instance, None);
}

/// 参照と値の代入: 値はいつも書かれ、参照は差し替わる。
#[test]
fn assign_ref_and_value_writes() {
    let mut slot = Some(RefCountedModel::new(1));
    let mut value = 0.0;
    assign_ref_and_value(&mut slot, Some(RefCountedModel::new(2)), &mut value, 4.5);
    assert_eq!(value, 4.5);
    assert_eq!(slot.as_ref().unwrap().id, 2);
}
