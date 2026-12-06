//! Expectations derived from the ledger traces alone, written before the
//! m01 implementations.
use fo3_gamebryo_core::b109_m01::*;
use fo3_gamebryo_core::b109_prelude::Mem;

// Ledger line 401: timer body stores 0 into its elapsed-time field.
#[test]
fn timer_reset_stores_zero() {
    let mut t = Mem::new(0x10);
    t.set_u32(0, 12345);
    timer_reset_elapsed(&mut t);
    assert_eq!(t.u32_at(0), 0);
}

// Ledger line 440: init-self-pointer stores the self handle and returns 1.
#[test]
fn init_self_pointer_returns_one() {
    let mut o = Mem::new(0x10);
    let r = init_self_pointer(&mut o, 0xdead);
    assert_eq!(r, 1);
    assert_eq!(o.ptr_at(0), 0xdead);
}

// Ledger line 436: trailing-suffix scan. "abc123": the digit run at the end
// is non-empty, so found=true and the parsed value is 123. "abc": the scan
// stops immediately and the pointer lands on the terminating zero, so
// found=false.
#[test]
fn trailing_suffix_cases() {
    let len = |s: &[u8]| s.len();
    let atoi = |s: &[u8]| {
        let mut v: i32 = 0;
        for &c in s {
            if c.is_ascii_digit() {
                v = v * 10 + (c - b'0') as i32;
            } else {
                break;
            }
        }
        v
    };
    let mut o = Mem::new(0x100);
    assert!(has_trailing_suffix(&mut o, b"abc123", &len, &atoi));
    assert_eq!(o.i32_at(0xb0), 123);
    let mut o2 = Mem::new(0x100);
    assert!(!has_trailing_suffix(&mut o2, b"abc", &len, &atoi));
    // "ab#" -> '#' counts as a suffix char but parses to 0 via atoi seam.
    let mut o3 = Mem::new(0x100);
    assert!(has_trailing_suffix(&mut o3, b"ab#", &len, &atoi));
    assert_eq!(o3.i32_at(0xb0), 0);
}

// Ledger line 441: name copy. No colon in the path -> "MAIN"; a colon ->
// the text after the first colon; null dest -> nothing happens.
#[test]
fn copy_main_name_from_path_cases() {
    let mut holder = Mem::new(0x10);
    // path pointer field at +8 holds an index into a string table seam:
    // here we pass the path directly through the seam parameter instead.
    let mut dest = [0u8; 0x40];
    copy_main_name_from_path(Some(&holder), Some(b"C:FOO"), Some(&mut dest));
    assert_eq!(&dest[..4], b"FOO\0");
    let mut dest2 = [0u8; 0x40];
    copy_main_name_from_path(Some(&holder), Some(b"PLAIN"), Some(&mut dest2));
    assert_eq!(&dest2[..5], b"MAIN\0");
    let mut dest3 = [0u8; 0x40];
    copy_main_name_from_path(Some(&holder), None, Some(&mut dest3));
    assert_eq!(&dest3[..5], b"MAIN\0");
    copy_main_name_from_path(Some(&holder), Some(b"C:FOO"), None);
}

// Ledger line 442: copy the part before the first colon (or the whole
// string when there is none), always NUL-terminating at the length.
#[test]
fn copy_string_before_colon_cases() {
    let mut dest = [0u8; 0x40];
    copy_string_before_colon(Some(b"ab:cd"), Some(&mut dest));
    assert_eq!(&dest[..3], b"ab\0");
    let mut dest2 = [0u8; 0x40];
    copy_string_before_colon(Some(b"xyz"), Some(&mut dest2));
    assert_eq!(&dest2[..4], b"xyz\0");
    let mut dest3 = [0xAAu8; 0x40];
    copy_string_before_colon(None, Some(&mut dest3));
    assert_eq!(dest3[0], 0);
    copy_string_before_colon(Some(b"ab:cd"), None);
}

// Ledger line 466/470/469: global flag word accessors (m02 covers 466+;
// the m01 range ends at 459, so these live in m02 tests instead.)
