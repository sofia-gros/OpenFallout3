//! Expectations derived from the ledger traces alone, written before the
//! m05 implementations.
use fo3_gamebryo_core::b109_m05::*;
use fo3_gamebryo_core::b109_prelude::Mem;

// Line 690: entry-at returns the stored int.
#[test]
fn get_entry_at_case() {
    assert_eq!(get_entry_at(&[4, 5, 6], 1), 5);
}

// Line 673 timed update: with a zero count and the ready seam false,
// the time value is untouched and the update seam never runs; with a
// positive count the update seam observes elapsed+time and the caller's
// value is restored afterwards.
#[test]
fn timed_update_cases() {
    let mut o = Mem::new(0x100);
    let mut t = 2.0f32;
    let called = std::cell::RefCell::new(false);
    update_timed_like(&mut o, &mut t, 7, &|| {}, &|| false, &|_: &mut f32, _: i32| {
        *called.borrow_mut() = true;
    });
    assert_eq!(t, 2.0);
    assert!(!*called.borrow());

    let mut o2 = Mem::new(0x100);
    o2.set_i32(0xb8, 1);
    o2.set_f32(0xdc, 10.0);
    let mut t2 = 2.0f32;
    let seen = std::cell::RefCell::new(0.0f32);
    update_timed_like(&mut o2, &mut t2, 7, &|| {}, &|| false, &|time: &mut f32, _: i32| {
        *seen.borrow_mut() = *time;
    });
    assert_eq!(*seen.borrow(), 12.0);
    assert_eq!(t2, 2.0);
    assert_eq!(o2.f32_at(0xdc), 12.0);
}

// Line 703 concat: prefix "ab" + suffix "cd" allocates 5 bytes and the
// seams assemble "abcd".
#[test]
fn concat_prefix_suffix_case() {
    let buf = concat_prefix_and_suffix(
        Some(b"ab"),
        b"cd",
        &|total| vec![0u8; total],
        &|buf, _total, prefix| {
            buf[..prefix.len()].copy_from_slice(prefix);
        },
        &|buf, _total, suffix| {
            let at = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            // prefix copy staged only the prefix bytes; append at its end
            let start = if at >= 2 { 2 } else { at };
            buf[start..start + suffix.len()].copy_from_slice(suffix);
        },
    );
    assert_eq!(&buf[..4], b"abcd");
}

// Line 680 register-with-entries: a failing register seam returns 0 and
// no entry is visited; success visits only the non-null entries and
// returns 1.
#[test]
fn register_entries_cases() {
    let mut o = Mem::new(0x100);
    o.set_u16(0xd6, 3);
    let visited = std::cell::RefCell::new(Vec::new());
    let r = register_streamables_with_entries(
        &o,
        &mut Mem::new(0x10),
        &[10, 0, 30],
        &|_, _| false,
        &|entry, _| visited.borrow_mut().push(entry),
    );
    assert_eq!(r, 0);
    assert!(visited.borrow().is_empty());
    let r2 = register_streamables_with_entries(
        &o,
        &mut Mem::new(0x10),
        &[10, 0, 30],
        &|_, _| true,
        &|entry, _| visited.borrow_mut().push(entry),
    );
    assert_eq!(r2, 1);
    assert_eq!(visited.borrow()[..], [10, 30]);
}
