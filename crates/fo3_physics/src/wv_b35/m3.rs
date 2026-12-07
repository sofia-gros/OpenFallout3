//! Third group: shared forwards, count adjustments, guarded calls,
//! serialization visits, an any-match query, an array release, a
//! swap-remove, a partial copy, a support query and a grid lookup.

/// 00a486b0: forwards the shared value into the inner sink with
/// flag 0.
pub fn shared_forward(value: i32, sink: &mut Vec<(i32, i32)>) {
    sink.push((value, 0));
}

/// 00a49480: adjusts the count by input kind while the count is
/// positive (kind 1 decrements, kind 2 increments), then forwards
/// the input onward in all cases.
pub fn count_adjust(count: &mut u32, kind: i32, forwarded: &mut Vec<i32>) {
    if *count > 0 {
        if kind == 1 {
            *count -= 1;
        } else if kind == 2 {
            *count += 1;
        }
    }
    forwarded.push(kind);
}

/// 00a461a0: returns the slot pointer plus the offset when the slot
/// is non-null, else null.
pub fn slot_offset(slot: Option<usize>, offset: i32) -> Option<usize> {
    slot.map(|base| (base as i64 + offset as i64) as usize)
}

/// 00a48530: virtual slot 12 with (arg, 0).
pub fn call_slot12(arg: i32, sink: &mut Vec<(i32, i32)>) -> i32 {
    sink.push((arg, 0));
    arg
}

/// 00a56780: serialization visit: the named object, the named
/// child, then the finish call, in order.
pub fn serialize_visit(child: usize, events: &mut Vec<(&'static str, usize)>) {
    events.push(("CvxTranslate", 0));
    events.push(("Child", child));
    events.push(("finish", 0));
}

/// 00a47c20: any-match query: the two direct checks, then the
/// per-index check over the info count, then the aggregate check;
/// each compared in the original form.
pub fn any_match(
    x: i32,
    count: i32,
    check_a: &dyn Fn(i32, i32) -> bool,
    check_b: &dyn Fn(i32, i32) -> bool,
    check_c: &dyn Fn(i32, i32, i32) -> i32,
    check_d: &dyn Fn() -> i32,
) -> i32 {
    if check_a(x, 0) || check_b(x, 0) {
        return 1;
    }
    for i in 0..count {
        if check_c(x, i, 0) == 1 {
            return 1;
        }
    }
    (check_d() == 1) as i32
}

/// 00a47e60: array release: when the capacity is not marked
/// external, the buffer is freed with capacity * 8 bytes under tag
/// 0x17; when flag bit 0 is set the array itself goes to the free
/// list, flushing through the memory seam when the list is at its
/// limit.
pub fn array_release(
    capacity_and_flags: i32,
    flags: u32,
    free_list_count: i32,
    limit: i32,
    events: &mut Vec<(&'static str, i32)>,
) {
    if (capacity_and_flags as u32 & 0x8000_0000) == 0 {
        let capacity = capacity_and_flags & 0x3fff_ffff;
        events.push(("free_buffer", capacity * 8));
    }
    if flags & 1 != 0 {
        if free_list_count >= limit {
            events.push(("flush_list", 2));
        } else {
            events.push(("push_list", 0));
        }
    }
}

/// 00a494d0: guarded call: the counter rises, the callee runs with
/// the three arguments, the counter falls.
pub fn guarded_call(counter: &mut i32, args: (i32, i32, i32), sink: &mut Vec<(i32, i32, i32)>) {
    *counter += 1;
    sink.push(args);
    *counter += -1;
}

/// An entry of the 00a4e1b0 array.
#[derive(Clone, Copy, Default)]
pub struct ReleaseEntry {
    pub flag: u16,
    pub counter: i16,
}

/// 00a4e1b0: removes the entry at the index: a flagged entry's
/// counter drops and releases at zero; the count drops and the
/// last entry moves into the slot.
pub fn entry_remove(entries: &mut Vec<ReleaseEntry>, index: usize, released: &mut Vec<i32>) {
    let mut entry = entries[index];
    if entry.flag != 0 {
        entry.counter -= 1;
        if entry.counter == 0 {
            released.push(1);
        }
        entries[index] = entry;
    }
    let last = entries.len() - 1;
    let swapped = entries[last];
    entries[index] = swapped;
    entries.truncate(last);
}

/// Source and destination shapes for 00a546b0.
#[derive(Clone, Copy, Default)]
pub struct CopySrc {
    pub vec: [f32; 4],
    pub aux: [f32; 4],
    pub int_field: i32,
    pub byte_field: u8,
}

/// 00a546b0: copies the source fields — canonically the fourth
/// vector component is NOT copied (the destination keeps its own),
/// a preserved quirk.
#[derive(Clone, Copy, Default)]
pub struct CopyDst {
    pub vec: [f32; 4],
    pub aux: [f32; 4],
    pub int_field: i32,
    pub byte_field: u8,
}

/// 00a546b0 body.
pub fn partial_copy(dst: &mut CopyDst, src: &CopySrc) {
    dst.vec[0] = src.vec[0];
    dst.vec[1] = src.vec[1];
    dst.vec[2] = src.vec[2];
    dst.aux = src.aux;
    dst.int_field = src.int_field;
    dst.byte_field = src.byte_field;
}

/// 00a567d0: translated support: the translation dotted with the
/// direction plus the shape's own support.
pub fn translated_support(translation: [f32; 3], direction: [f32; 3], shape_support: f32) -> f32 {
    translation[0] * direction[0] + translation[1] * direction[1] + translation[2] * direction[2] + shape_support
}

/// 00a460a0: grid lookup of the current cell when both coordinates
/// are non-negative, else null.
pub fn grid_get(x: i32, y: i32, get_at: &dyn Fn(i32, i32) -> usize) -> Option<usize> {
    if x >= 0 && y >= 0 {
        return Some(get_at(x, y));
    }
    None
}
