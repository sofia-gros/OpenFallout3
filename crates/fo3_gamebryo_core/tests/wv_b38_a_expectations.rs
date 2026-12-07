//! Trace expectations for wv_b38_a: every expected value comes from
//! the ledger trace alone (field stores in trace order, constructor
//! stores in trace order).

use fo3_gamebryo_core::wv_b38_a::*;

#[test]
fn store_value_variants() {
    let mut t = FloatAt04 { word00: 9, value04: 0.0 };
    store_value_at_04(&mut t, 2.5);
    assert_eq!(t, FloatAt04 { word00: 9, value04: 2.5 });
    store_value_at_04_twin(&mut t, -1.25);
    assert_eq!(t.value04, -1.25);
}

#[test]
fn store_pair_variants() {
    let mut p = FloatPair::default();
    store_pair_at_00_04(&mut p, 1.5, -2.5);
    assert_eq!(p, FloatPair { first: 1.5, second: -2.5 });
    store_pair_at_00_04_twin(&mut p, 3.0, 4.0);
    assert_eq!(p, FloatPair { first: 3.0, second: 4.0 });
}

#[test]
fn set_vec4_variants() {
    let mut v = Vec4Words::default();
    set_vec4_words(1.0, 2.0, 3.0, 4.0, &mut v);
    assert_eq!(
        v,
        Vec4Words { word00: 1.0, word04: 2.0, word08: 3.0, word0c: 4.0 }
    );
    set_vec4_words_twin(-1.0, -2.0, -3.0, -4.0, &mut v);
    assert_eq!(v.word08, -3.0);
}

#[test]
fn pointer_and_word_stores() {
    let mut x = 0;
    store_through_pointer(&mut x, 42);
    assert_eq!(x, 42);
    let mut o = IntAt00::default();
    store_word00(&mut o, -7);
    assert_eq!(o.word00, -7);
    store_word00_self(&mut o, 8);
    assert_eq!(o.word00, 8);
}

#[test]
fn indexed_copies() {
    let mut dst = [0i32; 4];
    copy_pair_at_index(&mut dst, 2, &-9);
    assert_eq!(dst, [0, 0, -9, 0]);
    copy_pair_to_index(&mut dst, 0, &5);
    assert_eq!(dst, [5, 0, -9, 0]);
    let mut vd = [[0.0f32; 4]; 3];
    copy_vec4_at_index(&mut vd, 1, &[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(vd[1], [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(vd[0], [0.0; 4]);
}

#[test]
fn getters_and_copies() {
    assert_eq!(assemble_quad(&[5.0, 6.0, 7.0, 8.0]), [5.0, 6.0, 7.0, 8.0]);
    let mut out = [0i32; 6];
    copy_stats_to(&[10, 20, 30, 40], &mut out);
    assert_eq!(&out[..4], &[10, 20, 30, 40]);
    assert_eq!(out[4], 0);
    let mut uout = [0u32; 4];
    copy_vec4_words_to(&[1, 2, 3, 4], &mut uout);
    assert_eq!(uout, [1, 2, 3, 4]);
    assert_eq!(stored_vec4(&[9.0, 8.0, 7.0, 6.0]), [9.0, 8.0, 7.0, 6.0]);
    assert_eq!(vec4_at_70(&[1.0, 1.0, 1.0, 1.0]), [1.0; 4]);
    assert_eq!(stored_float(-0.5), -0.5);
}

#[test]
fn constructors() {
    assert_eq!(
        new_vec_pair60_70(),
        VecPair60_70 { vec60: [0.0; 4], vec70: [0.0; 4] }
    );
    assert_eq!(new_extra_vec(), ExtraVec { extra: [0.0; 4] });
    assert_eq!(
        new_count_vec_state(),
        CountVecState {
            value_a: 0.0,
            item_count: 0,
            value_b: 0.0,
            vec_a: [0.0; 4],
            vec_b: [0.0; 4],
        }
    );
    assert_eq!(new_array_length_state().array_length, 0);
    let s = new_spawned_state(77);
    assert_eq!(
        s,
        SpawnedState {
            base_value: 77,
            field_160: 0,
            field_164: 0,
            field_168: 0x8000_0000u32 as i32,
        }
    );
}

#[test]
fn reset_record_cases() {
    let mut r = ResetRecord {
        word_00: 5,
        word_10: 6,
        half_20: 7,
        half_22: 8,
        word_24: 9,
        word_28: 10,
    };
    reset_record(Some(&mut r), 0);
    assert_eq!(r.word_00, 5);
    reset_record(Some(&mut r), 1);
    assert_eq!(
        r,
        ResetRecord {
            word_00: 1,
            word_10: 0,
            half_20: 0,
            half_22: 0,
            word_24: 0,
            word_28: 0,
        }
    );
    reset_record(None, 1);
}

#[test]
fn positive_flag() {
    let mut out = 9u8;
    write_positive_flag(3, &mut out);
    assert_eq!(out, 1);
    write_positive_flag(0, &mut out);
    assert_eq!(out, 0);
    write_positive_flag(-2, &mut out);
    assert_eq!(out, 0);
}
