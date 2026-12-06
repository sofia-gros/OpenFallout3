//! B017 残件下書きのテスト。期待値はトレース由来の独立リテラル。
use super::b017r_agents::*;
use super::b017r_rest::*;
use super::b017r_shapes::*;
use super::b017r_solver::*;
use std::cell::Cell;

#[test]
fn indexed_slot_valid_and_invalid() {
    let mut calls = Vec::new();
    let mut fin = 0;
    {
        let mut invoke = |idx: u16, arg: i32| calls.push((idx, arg));
        let mut finish = |v: i32| fin = v;
        let mut o = IndexedSlotOwner { slot_index: 3, invoke: &mut invoke, finish: &mut finish };
        dispatch_indexed_slot(&mut o, 7);
    }
    assert_eq!(calls, vec![(3, 7)]);
    assert_eq!(fin, 1);
    let mut calls2 = Vec::new();
    {
        let mut invoke = |idx: u16, arg: i32| calls2.push((idx, arg));
        let mut finish = |_: i32| {};
        let mut o = IndexedSlotOwner { slot_index: 0xFFFF, invoke: &mut invoke, finish: &mut finish };
        dispatch_indexed_slot(&mut o, 7);
    }
    assert!(calls2.is_empty());
}

#[test]
fn cpu_call_data_swaps() {
    let mut seen = (0u32, 0u32);
    forward_with_cpu_call_data(1u32, 2u32, 3, 4, 9u8, 8u8, &mut |b, a, t, d| {
        seen = (b, a);
        assert_eq!(t, 3);
        assert_eq!(d.value, 4);
        assert_eq!(d.bound, 9);
    });
    assert_eq!(seen, (2, 1));
}

#[test]
fn sphere_capsule_threshold() {
    let closest = |_: [f32; 3], a: [f32; 3], _: [f32; 3]| a;
    let mut added = 0;
    let input = SphereCapsuleInput { sphere_center: [0.0, 0.0, 0.0], capsule_ends: [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0]], sphere_radius: 1.0, capsule_radius: 1.0 };
    sphere_capsule_collide(&input, &closest, &mut || added += 1);
    assert_eq!(added, 1);
    let far = SphereCapsuleInput { capsule_ends: [[5.0, 0.0, 0.0], [7.0, 0.0, 0.0]], ..input };
    sphere_capsule_collide(&far, &closest, &mut || added += 1);
    assert_eq!(added, 1);
}

#[test]
fn list_accessors() {
    assert_eq!(list_shape_at(&[[10, 20], [30, 40]], 1), 30);
    assert_eq!(list_element_at(&[[0, 5, 0, 0], [0, 6, 0, 0]], 1), 6);
    let mut rec = [[0u64, 0], [0, 0]];
    set_child_shape(&mut rec, 0, 99);
    assert_eq!(rec[0][1], 99);
}

#[test]
fn list_raycast_records_last_hit() {
    let enabled = |_: usize| true;
    let filter = |_: usize| true;
    let ray = |i: usize| i == 2;
    let input = ListRayInput { has_filter: false, is_child_enabled: &enabled, filter_enabled: &filter, raycast_child: &ray };
    let mut out = ListRayOutput { shape_keys: vec![0], shape_key_index: 0 };
    assert!(list_shape_raycast(3, &input, &mut out));
    assert_eq!(out.shape_keys[0], 2);
    assert_eq!(out.shape_key_index, 0);
}

#[test]
fn offset_ray_negates_when_positive() {
    let input = OffsetRayInput { base: RayData { y: 10.0, end_y: 20.0 }, offset: 3.0, second: 1.5, threshold: 0.5 };
    let mut got = None;
    forward_offset_ray(&input, &mut |r, s| got = Some((r, s)));
    assert_eq!(got, Some((RayData { y: 7.0, end_y: 17.0 }, 1.5)));
}

#[test]
fn min_value_updates_only_when_smaller() {
    let mut t = MinValueTracker { current_min: 5.0, slot: MinValueSlot { vector: [0.0; 4], value: 5.0, extra: 0 }, slots: vec![9], slot_index: 0, updated: 0 };
    update_min_value(&mut t, &MinValueSlot { vector: [1.0, 2.0, 3.0, 4.0], value: 2.0, extra: 7 });
    assert_eq!(t.current_min, 2.0);
    assert_eq!(t.slot.extra, 7);
    assert_eq!(t.slots[0], -1);
    assert_eq!(t.updated, 1);
    update_min_value(&mut t, &MinValueSlot { vector: [9.0; 4], value: 9.0, extra: 1 });
    assert_eq!(t.current_min, 2.0);
}

#[test]
fn channel_value_mode() {
    let src = [ChannelSource { modes: 1, channels: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]] }];
    let mut dst = [ChannelDest::default()];
    copy_channel_value(0, 0, &src, &mut dst);
    assert_eq!(dst[0].values[0], 10.0);
    let src2 = [ChannelSource { modes: 0, channels: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]] }];
    copy_channel_value(0, 0, &src2, &mut dst);
    assert_eq!(dst[0].values[0], 20.0);
}

#[test]
fn jacobian_and_solver_literals() {
    assert_eq!(jacobian_schema_size(5), 21);
    assert_eq!(jacobian_element_offset(1), 0x20 + 144);
    assert_eq!(jacobian_base_offset(), 0x20);
    let mut table = [0i32; 256];
    table[255] = -42;
    assert_eq!(solver_table_lookup(&table, -1), -42);
    assert_eq!(subtract_scalar([5.0, 2.0, 3.0, 4.0], [1.0, 9.0, 9.0, 9.0]), [4.0, 2.0, 3.0, 4.0]);
    assert_eq!(add_scalar([5.0, 2.0, 3.0, 4.0], [1.0, 9.0, 9.0, 9.0]), [6.0, 2.0, 3.0, 4.0]);
    let mut b = 0u8;
    copy_one_byte(&mut b, 77);
    assert_eq!(b, 77);
}

#[test]
fn ragdoll_validity_and_flag() {
    assert_eq!(ragdoll_set_flag_byte(true), 16);
    assert_eq!(ragdoll_set_flag_byte(false), 0);
    let ok = RagdollValidityInput { rotation_a_orthonormal: true, rotation_b_orthonormal: true, cone_min: 1.0, cone_min_expected: 1.0, cone_max: 0.5, cone_max_limit: 1.0, plane_min: 0.0, plane_max: 1.0, twist_min: 0.0, twist_max: 1.0 };
    assert!(ragdoll_is_valid(&ok));
    assert!(!ragdoll_is_valid(&RagdollValidityInput { cone_max: 2.0, ..ok }));
}

#[test]
fn counters_flags_cleanup_dispatch() {
    let mut c = ConstraintCounter::default();
    update_constraint(&mut c, 5);
    assert_eq!(c, ConstraintCounter { count: 1, value: 5 });
    decrement_constraint(&mut c, 3);
    assert_eq!(c, ConstraintCounter { count: 0, value: 3 });
    let mut own = 0u32;
    set_island_flags(None, &mut own, 4);
    assert_eq!(own, 4);
    let mut target = 1u8;
    set_island_flags(Some(&mut target), &mut own, 2);
    assert_eq!(target, 3);
    let mut v = vec![1, 0, 2, 0];
    cleanup_null_entries(&mut v);
    assert_eq!(v, vec![1, 2]);
    let mode = Cell::new(0);
    dispatch_by_mode(2, &mut |_, _, _| mode.set(1), &mut || mode.set(2));
    assert_eq!(mode.get(), 2);
}

#[test]
fn finish_subparts_swaps_bases() {
    let mut parts = [FinishSubpart::default()];
    let storages = [StorageBegins { vertices: 10, indices16: 20, indices32: 30, material_indices8: 40, material_indices16: 50, materials: 60 }];
    finish_storage_subparts(true, &mut parts, &storages, &[1], &[1]);
    assert_eq!(parts[0], FinishSubpart { material_index_base: 10, material_data_base: 20, vertex_base: 40, index_base: 60 });
    let mut parts2 = [FinishSubpart::default()];
    finish_storage_subparts(false, &mut parts2, &storages, &[1], &[1]);
    assert_eq!(parts2[0], FinishSubpart::default());
}

#[test]
fn partition_sort_orders() {
    let mut v = vec![3, 1, 2];
    partition_sort(&mut v, 0, 2, &|a, b| a < b);
    assert_eq!(v, vec![1, 2, 3]);
}

#[test]
fn mopp_kind_boundaries() {
    assert_eq!(mopp_write_kind(0x1f), MoppWriteKind::SingleByte(0x4f));
    assert_eq!(mopp_write_kind(0x20), MoppWriteKind::Pair50);
    assert_eq!(mopp_write_kind(0x100), MoppWriteKind::Op51);
    assert_eq!(mopp_write_kind(0x10000), MoppWriteKind::Op52);
    assert_eq!(mopp_write_kind(0x1000000), MoppWriteKind::Op53);
}

#[test]
fn copy_int_array_grows() {
    let mut data = Vec::new();
    let mut state = 0u32;
    copy_int_array(&mut data, &mut state, &[4, 5, 6], &mut |bytes| vec![0; bytes / 4]);
    assert_eq!(data, vec![4, 5, 6]);
    assert_eq!(state, 3);
}
