//! Trace expectations for wv_b38_d.

use fo3_gamebryo_core::wv_b38_d::*;

#[test]
fn split_bounds_cases() {
    // Extents: x largest. Entries on axis 0 with midpoints 5, 15 ->
    // mean 10; entry0 min 0 <= 10 left, max 10 >= 10 right;
    // entry1 min 10 <= 10 left, max 20 >= 10 right.
    // leftCount = 2, rightCount = 2, count = 2 -> early return 1.
    let e0 = BndEntry { minimum: [0, 0, 0], maximum: [10, 4, 4] };
    let e1 = BndEntry { minimum: [10, 0, 0], maximum: [20, 4, 4] };
    let bounds = BndEntry { minimum: [0, 0, 0], maximum: [20, 4, 4] };
    let src = [e0, e1];
    let mut dst = [BndEntry::default(); 2];
    let mut split = BndSplit::default();
    let mut swapped = SwappedBuffers::default();
    let r = split_bounds(&src, &mut dst, 11, 22, 0, 2, &mut split, &mut swapped, &bounds);
    assert_eq!(r, 1);
    // Partition case: midpoints 2 and 18 -> mean 10; entry0: min 0<=10
    // left, max 4 <10 not right; entry1: min 16>10? no: min<=mean is
    // false -> not left; max 20>=10 right. left=1, right=1, count=2,
    // left<right false -> else branch (count-right=1): entry0 max<mean
    // -> left slot 0; entry1 max>=mean -> right slot 1.
    let f0 = BndEntry { minimum: [0, 0, 0], maximum: [4, 4, 4] };
    let f1 = BndEntry { minimum: [16, 0, 0], maximum: [20, 4, 4] };
    let src2 = [f0, f1];
    let mut dst2 = [BndEntry::default(); 2];
    let r2 = split_bounds(&src2, &mut dst2, 11, 22, 0, 2, &mut split, &mut swapped, &bounds);
    assert_eq!(r2, 0);
    assert_eq!(dst2[0], f0);
    assert_eq!(dst2[1], f1);
    assert_eq!(split.middle, 1);
    assert_eq!(split.axis, 0);
    assert_eq!(split.left_maximum, 4);
    assert_eq!(split.right_minimum, 16);
    assert_eq!(swapped, SwappedBuffers { destination: 11, source: 22 });
}

#[test]
fn nearest() {
    let es = [
        DistanceEntry { distance: 5.0 },
        DistanceEntry { distance: 3.0 },
        DistanceEntry { distance: 4.0 },
        DistanceEntry { distance: 3.0 },
    ];
    // Strictly-less updates: index 1 wins; the equal 3.0 at index 3
    // does not replace it.
    assert_eq!(nearest_entry(&es), 1);
    assert_eq!(nearest_entry(&es[..1]), 0);
}

#[test]
fn registry_add() {
    let mut pairs: Vec<RegistryPair> = Vec::new();
    registry_add_unique(&mut pairs, 100, 7);
    registry_add_unique(&mut pairs, 200, 8);
    registry_add_unique(&mut pairs, 300, 7);
    assert_eq!(
        pairs,
        vec![
            RegistryPair { value: 100, key: 7 },
            RegistryPair { value: 200, key: 8 },
        ]
    );
}

#[test]
fn copy_and_advance_cases() {
    let mut src = [0i32; 32];
    for (i, v) in src.iter_mut().enumerate() {
        *v = i as i32;
    }
    let mut dst = [0i32; 32];
    let mut st = AdvanceState { kind: 0, unk20: 10, unk24: 0, unk28: 25, unk30: 5 };
    assert_eq!(copy_and_advance(&src, &mut dst, &mut st), 1);
    assert_eq!(dst[10], 10);
    assert_eq!(dst[3], 3);
    assert_eq!(st.unk28, 15);
    assert_eq!(st.unk24, 800);
    // kind 0 with unk28 <= unk20: returns 0, no state change.
    let mut st2 = AdvanceState { kind: 0, unk20: 10, unk24: 0, unk28: 10, unk30: 0 };
    assert_eq!(copy_and_advance(&src, &mut dst, &mut st2), 0);
    assert_eq!(st2.unk28, 10);
    // kind 1: *64 and unk30 zeroed.
    let mut st3 = AdvanceState { kind: 1, unk20: 2, unk24: 0, unk28: 9, unk30: 7 };
    assert_eq!(copy_and_advance(&src, &mut dst, &mut st3), 1);
    assert_eq!(st3.unk24, 128);
    assert_eq!(st3.unk30, 0);
    // other kinds: copy still happens, return 0.
    let mut st4 = AdvanceState { kind: 7, ..Default::default() };
    let mut dst4 = [0i32; 32];
    assert_eq!(copy_and_advance(&src, &mut dst4, &mut st4), 0);
    assert_eq!(dst4[31], 31);
}

#[test]
fn copy_fields() {
    let mut src = [0i32; 17];
    for (i, v) in src.iter_mut().enumerate() {
        *v = 100 + i as i32;
    }
    let mut dst = [0i32; 17];
    copy_fields_12(&src, &mut dst);
    for idx in [5, 7, 4, 8, 9, 14, 10, 11, 12, 15, 13, 16] {
        assert_eq!(dst[idx], 100 + idx as i32);
    }
    for idx in [0, 1, 2, 3, 6] {
        assert_eq!(dst[idx], 0);
    }
}

#[test]
fn write_float_vec() {
    let mut out = [0.0f32; 3];
    // t = 0.5: a = (0.5 + 2.0) * (6.0 - 2.0) = 10.0 in all three.
    write_float_to_vector(2.0, 6.0, &|| 0.5, &mut out);
    assert_eq!(out, [10.0, 10.0, 10.0]);
    write_float_to_vector_twin(0.0, 4.0, &|| 0.25, &mut out);
    assert_eq!(out, [1.0, 1.0, 1.0]);
}
