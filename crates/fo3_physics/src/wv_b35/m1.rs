//! Small bodies of the 00a40000 block: dispatch calls, a linear
//! search, the version string pick, an argument reorder, a delete, a
//! warning build, copies and constructs, and a record write.

/// 00a4b860: invokes the callee with the constant 1.
pub fn call_with_one(events: &mut Vec<i32>) {
    events.push(1);
}

/// 00a46010: linear search over the records: returns the index of
/// the first record whose compare against the key returns zero, or
/// -1.
pub fn linear_search<T: Copy>(
    records: &[T],
    key: T,
    compare: &dyn Fn(&T, &T) -> i32,
) -> i32 {
    for (index, record) in records.iter().enumerate() {
        if compare(record, &key) == 0 {
            return index as i32;
        }
    }
    -1
}

/// 00a45ef0: picks the version string: the contents version unless
/// its first byte is the 0xff marker, in which case file version 1
/// selects the first global string, version 2 the second, and
/// anything else null (modelled as None).
pub fn version_string(
    first_byte: i8,
    contents: usize,
    file_version: u32,
    string_v1: usize,
    string_v2: usize,
) -> Option<usize> {
    if first_byte != -1 {
        return Some(contents);
    }
    if file_version == 1 {
        return Some(string_v1);
    }
    if file_version == 2 {
        Some(string_v2)
    } else {
        None
    }
}

/// 00a498a0: forwards (a, d, b) to the callee; the third argument is
/// dropped.
pub fn reorder_forward(a: i32, b: i32, _c: i32, d: i32, callee: &dyn Fn(i32, i32, i32) -> i32) -> i32 {
    callee(a, d, b)
}

/// 00a483b0: deletes the held object when the holder is non-null;
/// the holder itself is not cleared.
pub fn delete_held(holder: Option<usize>, events: &mut Vec<usize>) {
    if let Some(object) = holder {
        events.push(object);
    }
}

/// 00a49aa0: builds and logs a warning when the check fails: the
/// message stream appends the four global strings and the object
/// name and kind string in chain order, then the log seam fires
/// with the fixed code and line.
pub fn warn_build(
    check: &dyn Fn() -> bool,
    name: &str,
    kind: &dyn Fn() -> String,
    parts: [&str; 4],
    log: &mut Vec<(u32, String)>,
    events: &mut Vec<&'static str>,
) {
    if check() {
        return;
    }
    events.push("stream_init");
    let mut buffer = String::new();
    buffer.push_str(parts[0]);
    buffer.push_str(name);
    buffer.push_str(parts[1]);
    buffer.push_str(&kind());
    buffer.push_str(parts[2]);
    events.push("stream_chain");
    log.push((0x7aef6c06, buffer));
    let _ = parts[3];
    events.push("stream_close");
}

/// An eight-field record copied by 00a530e0.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct EightFields {
    pub fields: [u32; 8],
}

/// 00a530e0: the copy constructor copies all eight fields in order.
pub fn copy_eight(other: &EightFields) -> EightFields {
    let mut out = EightFields::default();
    for i in 0..8 {
        out.fields[i] = other.fields[i];
    }
    out
}

/// 00a4def0: collection construct: the table is installed, the
/// collection is initialized through its three seams, capacity is
/// reserved for the count, and each item is added with flag 1.
pub fn collection_construct(
    items: &[usize],
    events: &mut Vec<(&'static str, usize)>,
) {
    events.push(("install_table", 0));
    events.push(("collect_init_a", 0));
    events.push(("collect_init_b", 0));
    events.push(("reserve", items.len()));
    for item in items {
        events.push(("add_item", *item));
    }
}

/// 00a46000: returns the address of element `index` of the 0x30-byte
/// element array.
pub fn element_address(base: usize, index: i32) -> usize {
    base + (index as usize) * 0x30
}

/// 00a4b870: dispatches the callee on the all-ones sentinel object
/// and returns its result.
pub fn sentinel_dispatch(callee: &dyn Fn() -> i32) -> i32 {
    callee()
}

/// 00a483d0: scans the global prefix table: true when the input
/// starts with any entry (compared over the entry's length).
pub fn has_known_prefix(
    input: &str,
    table: &[&str],
    compare_prefix: &dyn Fn(&str, &str, usize) -> i32,
) -> bool {
    for entry in table {
        let len = entry.len();
        if compare_prefix(input, entry, len) == 0 {
            return true;
        }
    }
    false
}

/// Map-set state built by 00a4aa20.
#[derive(Default)]
pub struct MapSetState {
    pub first_inserts: Vec<(usize, i32)>,
    pub field8c: i32,
    pub field90: i32,
    pub field94: i32,
    pub field98: i32,
}

/// 00a4aa20: constructs the map set: four maps are constructed with
/// the false flag (events), the scalar fields take -1, -1, 0, 0,
/// and three global keys are inserted into the first collection
/// with value -1.
pub fn map_set_construct(keys: [usize; 3], events: &mut Vec<&'static str>) -> MapSetState {
    let mut state = MapSetState { field8c: -1, field90: -1, field94: 0, field98: 0, ..Default::default() };
    for _ in 0..4 {
        events.push("map_construct");
    }
    for key in keys {
        state.first_inserts.push((key, -1));
    }
    state
}

/// 00a45470: placement-constructs the refcounted object: the
/// reference count is set to 1; the size/flags word is untouched.
pub fn placement_construct(size_and_flags: u16) -> (u16, u16) {
    (size_and_flags, 1)
}

/// 00a4e3c0: writes one output record: four floats copy, the middle
/// int lands at offset 16, the first float gains the global offset,
/// the first byte is then overwritten with 0x18, and the out cursor
/// advances by 0x20. Returns the written record.
pub fn record_write(src: [f32; 4], middle: i32, offset: f32) -> [u8; 0x20] {
    let mut dst = [0u8; 0x20];
    for (i, value) in src.iter().enumerate() {
        dst[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    dst[16..20].copy_from_slice(&middle.to_le_bytes());
    let first = f32::from_le_bytes(dst[0..4].try_into().unwrap()) + offset;
    dst[0..4].copy_from_slice(&first.to_le_bytes());
    dst[0] = 0x18;
    dst
}
