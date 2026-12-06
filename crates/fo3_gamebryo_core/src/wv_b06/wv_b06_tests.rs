use super::*;
use std::ffi::c_void;
use std::ptr;

#[test]
fn byte_lowest_flag_set_and_clear() {
    let mut holder = ByteFlagHolder { flags: 0b1010 };
    holder.set_lowest_flag(true);
    assert_eq!(holder.flags, 0b1011);
    holder.set_lowest_flag(false);
    assert_eq!(holder.flags, 0b1010);
}

#[test]
fn second_bit_reads_only_bit_one() {
    assert_eq!(SecondBitOwner { flags_byte: 0b110 }.second_bit(), 1);
    assert_eq!(SecondBitOwner { flags_byte: 0b101 }.second_bit(), 0);
}

#[test]
fn byte_second_flag_set_and_clear() {
    let mut holder = ByteSecondFlagHolder { flags: 0b0101 };
    holder.set_second_flag(true);
    assert_eq!(holder.flags, 0b0111);
    holder.set_second_flag(false);
    assert_eq!(holder.flags, 0b0101);
}

#[test]
fn third_bit_reads_only_bit_two() {
    assert_eq!(ThirdBitStub { flags_byte: 0b100 }.third_bit(), 1);
    assert_eq!(ThirdBitStub { flags_byte: 0b011 }.third_bit(), 0);
}

#[test]
fn short_lowest_flag_set_and_clear() {
    let mut owner = ShortFlagOwner { flags: 0xff00 };
    owner.set_lowest_flag(true);
    assert_eq!(owner.flags, 0xff01);
    owner.set_lowest_flag(false);
    assert_eq!(owner.flags, 0xff00);
}

#[test]
fn short_high_flag_set_and_clear() {
    let mut holder = ShortHighFlagHolder { flags: 0x0100 };
    holder.set_high_flag(true);
    assert_eq!(holder.flags, 0x0300);
    holder.set_high_flag(false);
    assert_eq!(holder.flags, 0x0100);
}

#[test]
fn value_or_zero_follows_presence() {
    let record = ValueRecord { value: 42 };
    assert_eq!(ValueOwner { data: Some(&record) }.value_or_zero(), 42);
    assert_eq!(ValueOwner { data: None }.value_or_zero(), 0);
}

#[test]
fn word_lowest_flag_set_and_clear() {
    let mut holder = WordFlagHolder { flags: 0x8000_0000 };
    holder.set_lowest_flag(true);
    assert_eq!(holder.flags, 0x8000_0001);
    holder.set_lowest_flag(false);
    assert_eq!(holder.flags, 0x8000_0000);
}

#[test]
fn global_value_or_zero_follows_presence() {
    let record = GlobalValueRecord { value: 7 };
    assert_eq!(global_value_or_zero(Some(&record)), 7);
    assert_eq!(global_value_or_zero(None), 0);
}

#[test]
fn first_entry_returns_first_pointer() {
    let mut a = 1u8;
    let mut b = 2u8;
    let pair = TexturePair {
        first: &mut a as *mut u8 as *mut c_void,
        second: &mut b as *mut u8 as *mut c_void,
    };
    assert_eq!(pair.first_entry(), pair.first);
    assert_ne!(pair.first_entry(), ptr::null_mut());
}
