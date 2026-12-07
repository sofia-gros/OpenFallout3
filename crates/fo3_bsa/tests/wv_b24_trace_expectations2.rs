//! Trace expectations for m05 (containers), m06 (records), m07
//! (tree constructor) and m08 (file globals), derived from the
//! original traces before implementation.

use fo3_bsa::wv_b24_m05_containers::*;
use fo3_bsa::wv_b24_m06_records::*;
use fo3_bsa::wv_b24_m07_tree::*;
use fo3_bsa::wv_b24_m08_globals::*;
use fo3_bsa::{Events, Point3};

// ---------- m05 ----------

#[test]
fn free_range_guard_and_count() {
    // 0x00babba0: last 2, end 5 -> construct with count 3 and flag 0;
    // last past end -> only the range-fail event.
    let storage = VectorStorage {
        first: 0,
        last: 2,
        end: 5,
    };
    let mut e: Events = Vec::new();
    construct_free_range(&storage, &mut e);
    assert_eq!(e, vec!["construct_range:2,5,3,0"]);
    let bad = VectorStorage {
        first: 0,
        last: 6,
        end: 5,
    };
    let mut e2: Events = Vec::new();
    construct_free_range(&bad, &mut e2);
    assert_eq!(e2, vec!["range_fail"]);
}

#[test]
fn weighted_ctor_defaults() {
    // 0x00babd50: indices -1, weight 0, short field 0.
    let mut e: Events = Vec::new();
    let obj = construct_weighted(9, &mut e);
    assert_eq!(obj.owner, 9);
    assert_eq!(obj.weight, 0.0);
    assert_eq!(obj.index_1c, -1);
    assert_eq!(obj.index_24, -1);
    assert_eq!(obj.field_20, 0);
    assert!(obj.first.is_empty() && obj.second.is_empty());
}

#[test]
fn clear_nested_lists_order() {
    // 0x00bb1100: items deleted in index order, inner clears in
    // order, outer clear last.
    let mut lists: Vec<Vec<Option<u32>>> = vec![vec![Some(1), None, Some(2)], vec![], vec![Some(3)]];
    let mut e: Events = Vec::new();
    clear_nested_lists(&mut lists, &mut e);
    assert_eq!(
        e,
        vec!["delete:1", "delete:2", "clear_inner:0", "clear_inner:1", "delete:3", "clear_inner:2", "clear_outer"]
    );
    assert!(lists.is_empty());
}

#[test]
fn apply_to_last_and_push_back() {
    // 0x00bb71d0: count 3 -> element 2 applied; count 0 -> the index
    // underflows and the checked access fails.
    let mut e: Events = Vec::new();
    apply_to_last(3, 1, 2, 3, [0; 9], 0.5, 4, &mut e);
    assert_eq!(e[0], "size");
    assert_eq!(e[1], "at:2");
    assert!(e[2].starts_with("apply:2,1,2,3,0.5,4"));
    let mut e2: Events = Vec::new();
    apply_to_last(0, 0, 0, 0, [0; 9], 0.0, 0, &mut e2);
    assert_eq!(e2.last().unwrap(), "range_fail");
    // 0x00bb6ab0: spare capacity constructs in place; full storage
    // goes through the insert seam.
    let mut v = PushVec {
        size: 1,
        capacity: 4,
        first_after_last: false,
    };
    let mut e3: Events = Vec::new();
    push_back(&mut v, 8, &mut e3);
    assert_eq!(v.size, 2);
    assert_eq!(e3, vec!["construct_at_end:8"]);
    let mut v2 = PushVec {
        size: 4,
        capacity: 4,
        first_after_last: false,
    };
    let mut e4: Events = Vec::new();
    push_back(&mut v2, 9, &mut e4);
    assert_eq!(v2.size, 5);
    assert_eq!(e4, vec!["insert_at_end:9"]);
}

// ---------- m06 ----------

#[test]
fn state_and_object_reset() {
    // 0x00ba11c0: value -1, inactive, index -1, flags 0, fields 0.
    let mut rec = StateRecord::default();
    reset_state(&mut rec);
    assert_eq!(rec.value, -1.0);
    assert!(!rec.active);
    assert_eq!(rec.index, -1);
    assert_eq!(rec.flags, 0);
    assert!(rec.fields_10_38.iter().all(|f| *f == 0));
    // 0x00bb2ba0: reset call, then the two fields zero, returns id.
    let mut obj = ResetObject {
        id: 55,
        byte_3c: 7,
        field_40: 8,
    };
    let mut e: Events = Vec::new();
    let out = reset_object(&mut obj, &mut e);
    assert_eq!(out, 55);
    assert_eq!(obj.byte_3c, 0);
    assert_eq!(obj.field_40, 0);
    assert_eq!(e, vec!["reset_state_call"]);
}

#[test]
fn teardown_buffer_order() {
    // 0x00bb2bc0: deletes run 10,14,18,24,28,2c,30,1c,20,34,38, then
    // 40, then the base reset.
    let mut owner = BufferOwner {
        buffer_10: Some(110),
        buffer_40: Some(140),
        ..Default::default()
    };
    let mut e: Events = Vec::new();
    teardown_buffers(&mut owner, &mut e);
    let names: Vec<&str> = e.iter().map(|s| s.as_str()).collect();
    assert_eq!(names[0], "delete_array:10:110");
    assert_eq!(names[7], "delete_array:1c:0");
    assert_eq!(names[11], "delete_array:40:140");
    assert_eq!(names[12], "base_reset");
    assert!(owner.buffer_10.is_none() && owner.buffer_40.is_none());
}

#[test]
fn build_from_source_copies() {
    // 0x00bb3d00: scalars, count, both point arrays in element order,
    // float array of 2 * 3 * 32 = 192, then the build call.
    let src = SourceRecord {
        field_38: 2,
        field_44: 44,
        field_48: 48,
        field_4c: 4,
        elements: vec![
            (Point3::new(1.0, 2.0, 3.0), Point3::new(4.0, 5.0, 6.0)),
            (Point3::new(7.0, 8.0, 9.0), Point3::new(10.0, 11.0, 12.0)),
            (Point3::new(13.0, 14.0, 15.0), Point3::new(16.0, 17.0, 18.0)),
        ],
    };
    let mut owner = BuiltOwner::default();
    let mut e: Events = Vec::new();
    build_from_source(&mut owner, &src, 20, 21, &mut e);
    assert_eq!(owner.field_08, 2);
    assert_eq!(owner.field_0c, 4);
    assert_eq!(owner.field_10, 44);
    assert_eq!(owner.field_14, 48);
    assert_eq!(owner.count_1c, 3);
    assert_eq!(owner.points_20[1], Point3::new(7.0, 8.0, 9.0));
    assert_eq!(owner.points_24[2], Point3::new(16.0, 17.0, 18.0));
    assert_eq!(owner.floats_18.len(), 192);
    assert_eq!(e, vec!["alloc_floats:192", "build:20,21"]);
}

#[test]
fn copy_ranges() {
    // 0x00bb50f0: a null output still advances and returns the count.
    let recs: Vec<[u32; 14]> = vec![[1; 14], [2; 14]];
    assert_eq!(copy_range(&recs, None), 2);
    let mut out: Vec<[u32; 14]> = Vec::new();
    assert_eq!(copy_range(&recs, Some(&mut out)), 2);
    assert_eq!(out, recs);
    // 0x00bb5f90: both pointers walk backwards together, so the
    // destination ends element-identical to the source; only the
    // copy order (last pair first) is observable, and the return is
    // the destination base.
    let src: Vec<Elem2c> = (0..3)
        .map(|i| Elem2c {
            words: [i; 7],
            floats: [i as f32; 4],
        })
        .collect();
    let mut dest = vec![Elem2c::default(); 3];
    let mut e: Events = Vec::new();
    let start = copy_reverse(&src, &mut dest, &mut e);
    assert_eq!(start, 0);
    assert_eq!(dest, src);
    assert_eq!(e, vec!["copy_elem:2->2", "copy_elem:1->1", "copy_elem:0->0"]);
}

// ---------- m07 / m08 ----------

#[test]
fn tree_ctor_bounds() {
    // 0x00bbeb20: seed overwritten by the argument, mode 6, bounds
    // from width 2 (lower/upper -90/+90) and height 3 (depth 6).
    let mut e: Events = Vec::new();
    let tree = construct_tree(1234, 2.0, 3.0, &mut e);
    assert_eq!(tree.seed, 1234);
    assert_eq!(tree.mode, 6);
    assert_eq!(tree.ratio, 0.5);
    assert_eq!(tree.dimensions.value, 0.25);
    assert_eq!(tree.dimensions.lower, -90.0);
    assert_eq!(tree.dimensions.upper, 90.0);
    assert_eq!(tree.dimensions.depth, 6.0);
    assert_eq!(e.last().unwrap(), "update_bounds");
}

#[test]
fn file_globals_start_zeroed() {
    // Data row S022:498: all seven globals start at zero/empty, with
    // the allocator present.
    let g = file_globals_initial();
    assert_eq!(g.instance_counter, 0);
    assert_eq!(g.registry, None);
    assert_eq!(g.assigned_handle, 0);
    assert!(g.allocator_present);
    assert!(g.pointer_list.is_empty());
    assert_eq!(g.stored_count, 0);
}
