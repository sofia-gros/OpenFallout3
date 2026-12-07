//! Trace expectations for the wv_b36 drafts. Every expected value is
//! computed from the canon trace alone: a single-bit extraction
//! (byte >> n) & 1, or the null-checked dereference with fallback 0.

use fo3_gamebryo_core::wv_b36::{
    flag_bit1_at_30, flag_bit2_at_30, flag_bit3_at_30, flag_bit4_at_30, flag_bit5_at_30,
    linked_value_or_zero, pointed_value_or_zero, LinkedValue,
};

#[test]
fn bit1_getter() {
    assert_eq!(flag_bit1_at_30(0x00), 0);
    assert_eq!(flag_bit1_at_30(0x02), 1);
    assert_eq!(flag_bit1_at_30(0x01), 0);
    assert_eq!(flag_bit1_at_30(0xff), 1);
    assert_eq!(flag_bit1_at_30(0xfd), 0);
}

#[test]
fn bit4_getter() {
    assert_eq!(flag_bit4_at_30(0x00), 0);
    assert_eq!(flag_bit4_at_30(0x10), 1);
    assert_eq!(flag_bit4_at_30(0x08), 0);
    assert_eq!(flag_bit4_at_30(0xff), 1);
}

#[test]
fn bit2_getter_unsigned() {
    assert_eq!(flag_bit2_at_30(0x00), 0u32);
    assert_eq!(flag_bit2_at_30(0x04), 1u32);
    assert_eq!(flag_bit2_at_30(0x02), 0u32);
    assert_eq!(flag_bit2_at_30(0xff), 1u32);
}

#[test]
fn bit3_getter() {
    assert_eq!(flag_bit3_at_30(0x00), 0);
    assert_eq!(flag_bit3_at_30(0x08), 1);
    assert_eq!(flag_bit3_at_30(0x04), 0);
    assert_eq!(flag_bit3_at_30(0xff), 1);
}

#[test]
fn bit5_getter() {
    assert_eq!(flag_bit5_at_30(0x00), 0);
    assert_eq!(flag_bit5_at_30(0x20), 1);
    assert_eq!(flag_bit5_at_30(0x10), 0);
    assert_eq!(flag_bit5_at_30(0xff), 1);
}

#[test]
fn linked_value_null_and_present() {
    assert_eq!(linked_value_or_zero(None), 0);
    let inner = LinkedValue { value: -7 };
    assert_eq!(linked_value_or_zero(Some(&inner)), -7);
    let inner = LinkedValue { value: 12345 };
    assert_eq!(linked_value_or_zero(Some(&inner)), 12345);
}

#[test]
fn pointed_value_null_and_present() {
    assert_eq!(pointed_value_or_zero(None), 0);
    let mut buf = [0i32; 12];
    for (i, v) in buf.iter_mut().enumerate() {
        *v = 100 + i as i32;
    }
    // Only element 11 (byte offset 0x2c) is read.
    assert_eq!(pointed_value_or_zero(Some(&buf)), 111);
    buf[11] = -3;
    assert_eq!(pointed_value_or_zero(Some(&buf)), -3);
}
