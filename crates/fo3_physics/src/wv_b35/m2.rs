//! Second group: nested and virtual calls, a hash probe, a name
//! check, range bounds, an xml scope, a bag loop and an array
//! removal.

/// 00a4a9c0: forwards to the inner collection with the transformed
/// second argument.
pub fn nested_forward(
    a: i32,
    b: i32,
    transform: &dyn Fn(i32) -> i32,
    inner: &dyn Fn(i32, i32) -> i32,
) -> i32 {
    inner(a, transform(b))
}

/// 00a49920: virtual call passing the value and the service's
/// queried value.
pub fn service_forward(value: i32, service_value: i32, sink: &mut Vec<(i32, i32)>) {
    sink.push((value, service_value));
}

/// 00a45930: copies the four floats into the fields at +0x20.
pub fn copy_vec4(fields: &mut [f32; 4], v: &[f32; 4]) {
    fields[0] = v[0];
    fields[1] = v[1];
    fields[2] = v[2];
    fields[3] = v[3];
}

/// 00a45ec0: hash probe: zero returns itself; the start index is
/// a/4 rounded down to a multiple of b, steps back by b while the
/// entry is negative, and the result is one step past.
pub fn hash_probe(a: i32, b: i32, at: &dyn Fn(i32) -> i32) -> i32 {
    if a == 0 {
        return a;
    }
    let mut idx = a / 4;
    idx -= idx % b;
    while at(idx) < 0 {
        idx -= b;
    }
    idx + b
}

/// 00a45f70: returns 1 when the class name differs from all four
/// reserved names (short-circuit in order), else 0.
pub fn is_unreserved_name(name: &str, compare: &dyn Fn(&str, &str) -> i32) -> i32 {
    if compare(name, "hkClass") != 0
        && compare(name, "hkClassMember") != 0
        && compare(name, "hkClassEnum") != 0
        && compare(name, "hkClassEnumItem") != 0
    {
        return 1;
    }
    0
}

/// 00a46060: when both bounds are non-negative the set-bounds slot
/// fires with them; otherwise the error is reported and the same
/// slot, reinterpreted, receives the error code.
pub fn range_apply(
    low: i32,
    high: i32,
    set_bounds: &mut Vec<(i32, i32)>,
    report: &dyn Fn() -> i32,
    set_code: &mut Vec<i32>,
) {
    if low >= 0 && high >= 0 {
        set_bounds.push((low, high));
        return;
    }
    let code = report();
    set_code.push(code);
}

/// 00a49670: xml read with a scope guard: the scope is built
/// (callback registered, inner constructed with 4), the primary
/// reader runs, and only on a zero result the fallback reader runs;
/// the scope is cleaned on both paths.
pub fn xml_read(
    primary: &dyn Fn() -> i32,
    fallback: &dyn Fn() -> i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("scope_callback");
    events.push("scope_inner");
    let mut result = primary();
    if result == 0 {
        result = fallback();
        events.push("scope_cleanup");
        return result;
    }
    events.push("scope_cleanup");
    result
}

/// 00a56770: invokes virtual slot 9 on the target.
pub fn call_slot9(events: &mut Vec<u32>) {
    events.push(9);
}

/// 00a58130: float pick: negative a gives 2 - b; otherwise positive
/// b gives b; otherwise 4 - b.
pub fn float_pick(a: f32, b: f32) -> f32 {
    if a < 0.0 {
        2.0 - b
    } else if b > 0.0 {
        b
    } else {
        4.0 - b
    }
}

/// 00a4c650: processes every bag item against the row through the
/// local workspace, then returns whether the byte read back through
/// the argument slot is zero; the local is closed on the way out.
pub fn bag_process(
    item_count: i32,
    item: &dyn Fn(i32) -> usize,
    process: &mut Vec<usize>,
    readback: u8,
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("local_init");
    for i in 0..item_count {
        process.push(item(i));
    }
    let result = (readback == 0) as i32;
    events.push("local_close");
    result
}

/// 00a4e360: writes two source quads: eight floats copy, the first
/// gains the global offset (in double precision), its first byte is
/// overwritten with 0x17, and the cursor advances by eight floats.
pub fn record_write_pair(first: [f32; 4], second: [f32; 4], offset: f64) -> [u8; 0x20] {
    let mut dst = [0u8; 0x20];
    for (i, value) in first.iter().chain(second.iter()).enumerate() {
        dst[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    let head = f32::from_le_bytes(dst[0..4].try_into().unwrap());
    let widened = (head as f64 + offset) as f32;
    dst[0..4].copy_from_slice(&widened.to_le_bytes());
    dst[0] = 0x17;
    dst
}

/// 00a46620: removes the value from the array: on the first match
/// the size drops, the last element moves into the slot, the value
/// is freed through the heap seam, and the call returns.
pub fn remove_value(data: &mut Vec<usize>, value: usize, freed: &mut Vec<usize>) {
    let count = data.len();
    let mut i = 0;
    while i < count {
        if data[i] == value {
            let last = count - 1;
            data[i] = data[last];
            data.truncate(last);
            freed.push(value);
            return;
        }
        i += 1;
    }
}
