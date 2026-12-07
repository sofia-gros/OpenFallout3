//! The two remaining bodies of the 00980000 block: both are
//! scalar deleting destructors — the destructor body runs first,
//! and when flag bit 0 is set the object frees itself through the
//! thread allocator with its recorded size and the class tag; the
//! object pointer is returned either way.

/// 009814b0: deleting destructor: the body teardown runs, then
/// flag bit 0 frees the object with its size under tag 0x15.
pub fn deleting_destruct_a(
    flags: u32,
    mem_size: u16,
    events: &mut Vec<(&'static str, u32)>,
) {
    events.push(("destruct_body", 0));
    if flags & 1 != 0 {
        events.push(("free", mem_size as u32));
        events.push(("free_tag", 0x15));
    }
}

/// 009984f0: the 3-axis sweep's deleting destructor: the body
/// teardown runs, then flag bit 0 frees the object with its
/// size-and-flags word under tag 0x21.
pub fn deleting_destruct_b(
    flags: u32,
    mem_size_and_flags: u16,
    events: &mut Vec<(&'static str, u32)>,
) {
    events.push(("destruct_body", 0));
    if flags & 1 != 0 {
        events.push(("free", mem_size_and_flags as u32));
        events.push(("free_tag", 0x21));
    }
}
