//! Third group of the 005e0000 block: fetch/attempt bodies, the
//! source-init family, array construction and resize, box overlap,
//! location match, and the smart-pointer assignment.

/// 0x005f2190: fetches a vector through the subject: the check seam
/// (argument 0) must pass, the fetch seam must yield a resource and
/// index, and the resource's get seam produces the output vector.
/// The fetched resource is released on scope exit (event).
pub fn fetch_vector(
    check: &dyn Fn(i32) -> bool,
    fetch: &dyn Fn() -> Option<(u64, i32)>,
    get: &dyn Fn(u64, i32) -> [i32; 3],
    events: &mut Vec<&'static str>,
) -> Option<[i32; 3]> {
    if !check(0) {
        return None;
    }
    let (resource, index) = fetch()?;
    let out = get(resource, index);
    events.push("release_resource");
    Some(out)
}

/// Event log for the descriptor serialize body.
pub type SerLog = Vec<(&'static str, u32)>;

/// 0x005fc810: serializes the owner: position (12 bytes), the
/// descriptor id through the id seam (0 when no descriptor), both
/// pointers through the pointer seam, the value (4), the index (2),
/// the flags (1), and the primary-present byte (1).
pub fn serialize_descriptor(
    descriptor_id: Option<u32>,
    primary_present: bool,
    log: &mut SerLog,
) {
    log.push(("write", 12));
    log.push(("write_id", descriptor_id.unwrap_or(0)));
    log.push(("write_ptr", 0));
    log.push(("write_ptr", 0));
    log.push(("write", 4));
    log.push(("write", 2));
    log.push(("write", 1));
    log.push(("write_present", primary_present as u32));
}

/// Result of the source-init pattern: the main slot (the first
/// cast's target field), the other slot, and the id/value field.
pub struct SourceInit {
    pub main_result: Option<u64>,
    pub other_result: Option<u64>,
    pub id_field: u32,
}

/// Shared source-init trace: the source object is obtained through
/// the get seam (called once per cast, as in the original); when the
/// first cast resolves, it lands in the main slot, the other slot is
/// cleared, and the id field takes the source's id; otherwise the
/// second cast's result lands in the other slot and the id field
/// becomes 0xdeaddead.
pub fn init_from_source(
    get: &dyn Fn() -> u64,
    cast_a: &dyn Fn(u64) -> Option<u64>,
    cast_b: &dyn Fn(u64) -> Option<u64>,
    source_id: u32,
) -> SourceInit {
    let a = cast_a(get());
    if a.is_some() {
        SourceInit { main_result: a, other_result: Some(0), id_field: source_id }
    } else {
        let b = cast_b(get());
        SourceInit { main_result: None, other_result: b, id_field: 0xdead_dead }
    }
}

/// 0x005fc4d0: full init: vtable seam and position are set, flags
/// cleared, then the source-init trace; flags gains bit 0 and the
/// index becomes 0xffff. (Field mapping: a_result -> second slot,
/// b_result -> first slot.)
pub fn init_record_a(
    get: &dyn Fn() -> u64,
    cast_a: &dyn Fn(u64) -> Option<u64>,
    cast_b: &dyn Fn(u64) -> Option<u64>,
    source_id: u32,
    events: &mut Vec<&'static str>,
) -> (SourceInit, u8, u16) {
    events.push("install_vtable");
    let init = init_from_source(get, cast_a, cast_b, source_id);
    (init, 1, 0xffff)
}

/// 0x005fc670: the source-init trace alone on an existing record;
/// flags gains bit 0 and the index becomes 0xffff.
pub fn init_record_b(
    get: &dyn Fn() -> u64,
    cast_a: &dyn Fn(u64) -> Option<u64>,
    cast_b: &dyn Fn(u64) -> Option<u64>,
    source_id: u32,
    flags: u8,
) -> (SourceInit, u8, u16) {
    let init = init_from_source(get, cast_a, cast_b, source_id);
    (init, flags | 1, 0xffff)
}

/// 0x005fc5a0: construction with an explicit index number; the
/// source-init trace runs against the descriptor (a_result ->
/// primary slot, b_result -> secondary slot, value field takes the
/// descriptor's value or 0xdeaddead).
pub fn init_record_c(
    get: &dyn Fn() -> u64,
    cast_a: &dyn Fn(u64) -> Option<u64>,
    cast_b: &dyn Fn(u64) -> Option<u64>,
    descriptor_value: u32,
    number: u16,
    events: &mut Vec<&'static str>,
) -> (SourceInit, u8, u16) {
    events.push("install_vtable");
    let init = init_from_source(get, cast_a, cast_b, descriptor_value);
    (init, 1, number)
}

/// An array under construction.
#[derive(Default)]
pub struct ConstructedArray {
    pub data: Option<u64>,
    pub count: u32,
    pub capacity: u32,
    pub allocator: u64,
}

/// Shared array-construction trace: the allocator is the supplied
/// memory token or the heap seam's token; the allocation count is
/// the larger of the initial capacity and count; a positive count
/// allocates through the allocate seam and sets capacity; a positive
/// initial count becomes the count.
pub fn construct_array(
    initial_capacity: u32,
    initial_count: u32,
    memory: Option<u64>,
    heap_token: u64,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) -> ConstructedArray {
    events.push(("install_vtable", 0));
    let allocator = memory.unwrap_or(heap_token);
    let mut out = ConstructedArray { data: None, count: 0, capacity: 0, allocator };
    let mut allocation = initial_capacity;
    if initial_count > allocation {
        allocation = initial_count;
    }
    if allocation > 0 {
        out.data = Some(allocate(allocation));
        events.push(("allocate", allocation));
        out.capacity = allocation;
    }
    if initial_count > 0 {
        out.count = initial_count;
    }
    out
}

/// 0x005eb4b0: array construction (first table variant).
pub fn construct_array_a(
    cap: u32,
    count: u32,
    memory: Option<u64>,
    heap_token: u64,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) -> ConstructedArray {
    construct_array(cap, count, memory, heap_token, allocate, events)
}

/// 0x005eb5e0: array construction (second table variant).
pub fn construct_array_b(
    cap: u32,
    count: u32,
    memory: Option<u64>,
    heap_token: u64,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) -> ConstructedArray {
    construct_array(cap, count, memory, heap_token, allocate, events)
}

/// An array for the resize body.
#[derive(Default)]
pub struct ResizableArray {
    pub data: Option<u64>,
    pub size: u32,
    pub capacity: u32,
}

/// 0x005fe850: resizes the array to n elements. Zero frees through
/// the free seam only when trimming (and always zeroes the size when
/// data exists). Growth allocates on a zero capacity or reserves
/// through the reserve seam (the 0x005eb1c0 body), then constructs
/// the new tail. Shrink destroys the tail, and when trimming into
/// the last quarter of capacity it also reserves down.
pub fn resize_array(
    array: &mut ResizableArray,
    n: u32,
    trim: bool,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    if n == 0 {
        if array.data.is_some() {
            if trim {
                events.push(("free", 0));
                array.data = None;
                array.capacity = 0;
            }
            array.size = 0;
        }
        return;
    }
    if n > array.capacity {
        if array.capacity == 0 {
            array.data = Some(allocate(n));
            events.push(("allocate", n));
            array.capacity = n;
        } else {
            events.push(("reserve", n));
            array.capacity = n;
        }
        events.push(("construct", n - array.size));
        array.size = n;
    } else if n < array.size {
        events.push(("destroy", array.size - n));
        array.size = n;
        if trim && n <= (array.capacity >> 2) {
            events.push(("reserve", n));
            array.capacity = n;
        }
    } else {
        events.push(("construct", n - array.size));
        array.size = n;
    }
}

/// 0x005f1280: axis-aligned box overlap: any separating axis (in the
/// canon order x-low, x-high, y-low, y-high, z-low, z-high) returns
/// false; otherwise true.
pub fn boxes_overlap(min_a: [f32; 3], max_a: [f32; 3], min_b: [f32; 3], max_b: [f32; 3]) -> bool {
    if min_b[0] >= max_a[0] {
        return false;
    }
    if max_b[0] <= min_a[0] {
        return false;
    }
    if min_b[1] >= max_a[1] {
        return false;
    }
    if max_b[1] <= min_a[1] {
        return false;
    }
    if min_b[2] >= max_a[2] {
        return false;
    }
    if max_b[2] <= min_a[2] {
        return false;
    }
    true
}

/// 0x005f25b0: the attempt body: a present destination first copies
/// the first subject (event). When the second subject's check fails,
/// the result is the negation of the first subject's check. When the
/// fetch fails, the attempt seam runs with no resource and index
/// 65535; otherwise with the fetched resource and index. The second
/// subject's vector is passed in both attempt paths.
pub fn attempt_with_subjects(
    dest_present: bool,
    first_check: &dyn Fn(i32) -> u8,
    second_check: &dyn Fn(i32) -> u8,
    fetch: &dyn Fn() -> Option<(u64, i32)>,
    attempt: &dyn Fn(Option<u64>, i32) -> u8,
    events: &mut Vec<&'static str>,
) -> u8 {
    if dest_present {
        events.push("copy_first");
    }
    if second_check(0) == 0 {
        return if first_check(0) == 0 { 1 } else { 0 };
    }
    match fetch() {
        None => attempt(None, 65535),
        Some((resource, index)) => attempt(Some(resource), index),
    }
}

/// Location fields for the match body.
pub struct Location {
    pub field18: i32,
    pub field1c: i32,
    pub field20: i32,
    pub position: [f32; 3],
}

/// 0x005fc780: location match: the 0x1c fields must agree; then the
/// 0x20 fields when 0x1c is non-zero, else the 0x18 fields; then the
/// squared distance must not exceed the radius squared.
pub fn location_matches(this: &Location, other: &Location, radius: f32) -> bool {
    if other.field1c != this.field1c {
        return false;
    }
    if this.field1c != 0 {
        if other.field20 != this.field20 {
            return false;
        }
    } else if other.field18 != this.field18 {
        return false;
    }
    let dx = other.position[0] - this.position[0];
    let dy = other.position[1] - this.position[1];
    let dz = other.position[2] - this.position[2];
    let distance = dx * dx + dy * dy + dz * dz;
    if distance > radius * radius {
        return false;
    }
    true
}

/// 0x005f1300: smart-pointer assignment: on a change, the old
/// object's count (at offset 0x14) is decremented and its destroy
/// seam runs when the decrement returns zero; the new pointer is
/// stored and its count incremented.
pub fn assign_smart_pointer(
    slot: &mut Option<usize>,
    new: Option<usize>,
    counts: &mut [i32],
    events: &mut Vec<(&'static str, usize)>,
) {
    let old = *slot;
    if old != new {
        if let Some(o) = old {
            counts[o] -= 1;
            if counts[o] == 0 {
                events.push(("destroy", o));
            }
        }
        *slot = new;
        if let Some(p) = new {
            counts[p] += 1;
        }
    }
}
