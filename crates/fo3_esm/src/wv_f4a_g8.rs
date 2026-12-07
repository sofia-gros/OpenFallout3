//! Seventh group of the 004a0000 block: heap-release bodies, stream
//! flag bodies, the create-and-attach body, and the releasing drain.

use crate::wv_f4a_g2::ListNode;

/// 0x004b9d20: when the cast resolves, the original value is
/// registered through the register seam.
pub fn cast_and_register_input(cast_ok: bool, events: &mut Vec<&'static str>) {
    if cast_ok {
        events.push("register_input");
    }
}

/// 0x004ba610: releases both pointer fields through the heap seam, in
/// field order (offset 0x14 first, then 0x18), unconditionally.
pub fn release_two_fields(events: &mut Vec<&'static str>) {
    events.push("heap_release_14");
    events.push("heap_release_18");
}

/// 0x004a8630: loads the base stream body, then when the stream flags
/// word (at stream offset 0x17) has its top bit set and the version
/// seam reports below 13, reads one byte through the read seam.
pub fn load_stream_versioned(
    stream_flags: u32,
    version: &dyn Fn() -> u8,
    events: &mut Vec<&'static str>,
) {
    events.push("load_base");
    if stream_flags & 0x8000_0000 != 0 {
        if version() < 13 {
            events.push("read_byte");
        }
    }
}

/// 0x004ac990: when the context is present, creates the object through
/// the create seam, attaches it through the attach seam, applies the
/// float through the apply seam, and returns the object token.
pub fn create_attach_apply(
    context_present: bool,
    created: u64,
    events: &mut Vec<(&'static str, u32)>,
) -> Option<u64> {
    if context_present {
        events.push(("attach", 0));
        events.push(("apply", 0));
        return Some(created);
    }
    None
}

/// 0x004af140: cast-or-true shape (see g3) against the leveled
/// character seam pair.
pub fn cast_or_true_e(cast_ok: bool, check: &dyn Fn() -> bool) -> bool {
    if !cast_ok {
        return true;
    }
    check()
}

/// 0x004a74b0: when the form is of the collection type (seam), its
/// data is copied through the copy seam.
pub fn copy_if_collection(is_collection: bool, events: &mut Vec<&'static str>) {
    if is_collection {
        events.push("copy_form");
    }
}

/// 0x004a74e0: cast-or-true shape against the collection seam pair;
/// the check seam's byte is the result when the cast resolves.
pub fn cast_or_true_f(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    if !cast_ok {
        return true;
    }
    check() != 0
}

/// 0x004a7ca0: loads the base stream body, then when bit 23 of the
/// stream flags word (at stream offset 0x17) is set, reads an integer
/// into the field at offset 0x84 through the read seam.
pub fn load_stream_field84(stream_flags: u32, read_value: i32, field84: &mut i32, events: &mut Vec<&'static str>) {
    events.push("load_base");
    if ((stream_flags >> 23) as u8) & 1 != 0 {
        *field84 = read_value;
        events.push("read_field84");
    }
}

/// 0x004ad690: unresolved cast returns 1; otherwise the check seam
/// runs on the data at result + 0xc and its byte decides.
pub fn cast_check_offset(cast_ok: bool, check: &dyn Fn() -> u8) -> u8 {
    if !cast_ok {
        return 1;
    }
    (check() != 0) as u8
}

/// 0x004b0bc0: runs the own seam, then the member seam at offset 0x8c,
/// with the same arguments.
pub fn save_self_and_member(events: &mut Vec<&'static str>) {
    events.push("save_self");
    events.push("save_member_8c");
}

/// 0x004a8e40: equality test against the stored handle: when both the
/// pointed value and the handle are non-zero, the find seam decides;
/// both zero is equal; a mismatch of zero-ness is unequal (the seam
/// result 0 means equal, and the body returns whether it is 0).
pub fn handle_equals(pointed: i32, handle: i32, find: &dyn Fn(i32, i32) -> i32) -> bool {
    let v;
    if pointed != 0 && handle != 0 {
        v = find(handle, pointed);
    } else if pointed == 0 && handle == 0 {
        v = 0;
    } else {
        v = if pointed == 0 { 1 } else { -1 };
    }
    v == 0
}

/// Owner for the releasing drain.
pub struct ReleaseDrainOwner {
    pub head: usize,
    pub destroyed_nodes: Vec<usize>,
    pub freed_nodes: Vec<usize>,
    pub released_items: Vec<u32>,
    pub freed_items: Vec<u32>,
}

/// 0x004a9b30: drains while the head has an item or a successor: each
/// round unlinks the successor (destroyed and freed) or clears the
/// item, then releases and frees the item captured before the unlink.
pub fn drain_with_release(nodes: &mut [ListNode], owner: &mut ReleaseDrainOwner) {
    let head = owner.head;
    while nodes[head].next.is_some() || nodes[head].item.is_some() {
        let item = nodes[head].item;
        let next = nodes[head].next;
        match next {
            Some(n) => {
                nodes[head].next = nodes[n].next;
                nodes[head].item = nodes[n].item;
                nodes[n].next = None;
                owner.destroyed_nodes.push(n);
                owner.freed_nodes.push(n);
            }
            None => {
                nodes[head].item = None;
            }
        }
        if let Some(it) = item {
            owner.released_items.push(it);
            owner.freed_items.push(it);
        }
    }
}
