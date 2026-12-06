//! Fifth group of the 005e0000 block: append element, the shape
//! query, the entry-flags predicate, an array construction variant,
//! the owner process, the collect body, capacity-ensure dispatch,
//! and the copy construction.

use crate::wv_b15_m2::grow_slot;
use crate::wv_b15_m4::PathingLocation;

/// 0x005f3c10: appends an element: a local is constructed from the
/// three arguments (seam), its check seam runs with 0, a slot index
/// comes from the grow body (0x005eb230 trace), and the element is
/// placement-constructed from the local at that slot (event).
/// Returns the index.
pub fn append_element(
    grow_size: &mut u32,
    grow_capacity: &mut u32,
    events: &mut Vec<(&'static str, u32)>,
) -> u32 {
    events.push(("construct_local", 0));
    events.push(("check_local", 0));
    let index = grow_slot(grow_size, grow_capacity, &|_| 0, &|_, _| {}, events);
    events.push(("place_element", index));
    index
}

/// 0x005fe020: shape query: the check seam runs first. A missing
/// owner or a zero owner field returns false, as does the 0xffff
/// marker. A non-positive radius returns true. Otherwise the four
/// offset probes run in order (x-r, x+r, y-r, y+r) through the query
/// seam, each required to pass.
pub fn query_shape(
    owner_field: Option<i32>,
    marker: u16,
    position: [f32; 3],
    radius: f32,
    probe: &dyn Fn([f32; 3]) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("check");
    match owner_field {
        None => return false,
        Some(0) => return false,
        _ => {}
    }
    if marker == 0xffff {
        return false;
    }
    if radius <= 0.0 {
        return true;
    }
    let mut v = position;
    v[0] = position[0] - radius;
    if !probe(v) {
        return false;
    }
    v = position;
    v[0] = position[0] + radius;
    if !probe(v) {
        return false;
    }
    v = position;
    v[1] = position[1] - radius;
    if !probe(v) {
        return false;
    }
    v = position;
    v[1] = position[1] + radius;
    probe(v)
}

/// 0x005ead50: entry-flags predicate over the entry's flag word:
/// bit 9 rejects; bit 4 rejects when the owner's byte is set; bit 31
/// rejects; the result is whether bit 12 is clear.
pub fn entry_allowed(flags: u32, owner_byte: u8) -> bool {
    if (flags >> 9) & 1 != 0 {
        return false;
    }
    if (flags >> 4) & 1 != 0 && owner_byte != 0 {
        return false;
    }
    if (flags >> 31) & 1 != 0 {
        return false;
    }
    ((flags >> 12) & 1) == 0
}

/// An array built by the pool construction variant.
#[derive(Default)]
pub struct PooledArray {
    pub data: Option<u64>,
    pub size: u32,
    pub capacity: u32,
    pub pool: u64,
}

/// 0x005ecf40: pool array construction: the pool is the argument or
/// the heap seam's token; the allocation count is the larger of the
/// capacity and count arguments; allocation and capacity follow,
/// then the count becomes the size.
pub fn construct_pooled_array(
    cap: u32,
    count: u32,
    pool: Option<u64>,
    heap_token: u64,
    allocate: &dyn Fn(u32) -> u64,
) -> PooledArray {
    let pool = pool.unwrap_or(heap_token);
    let mut out = PooledArray { data: None, size: 0, capacity: 0, pool };
    let mut n = cap;
    if count > cap {
        n = count;
    }
    if n > 0 {
        out.data = Some(allocate(n));
        out.capacity = n;
    }
    if count > 0 {
        out.size = count;
    }
    out
}

/// 0x005fed40: owner process: the request's acquire seam yields a
/// retained shared object; its build seam fills the index list for
/// the request id; each in-range entry runs through the entry seam
/// and any true sets the result (the loop does not stop). The
/// retained object is released on scope exit (event). Without a
/// retained object the result is false.
pub fn process_entries(
    entry_count: u32,
    acquire: &dyn Fn() -> Option<usize>,
    build_indices: &dyn Fn(usize) -> Vec<u32>,
    entry_call: &dyn Fn(u32) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    let shared = match acquire() {
        Some(s) => s,
        None => return false,
    };
    let indices = build_indices(shared);
    let mut result = false;
    for index in indices {
        if index < entry_count {
            if entry_call(index) {
                result = true;
            }
        }
    }
    events.push("release_retained");
    result
}

/// 0x005f64f0: collects every registered item into the sink log:
/// with an active group, its registry items in order; otherwise,
/// for each group slot (skipping empty ones), that group's registry
/// items. Missing registries are skipped. Returns true.
pub fn collect_items(
    active_group: Option<u64>,
    groups: &[Option<u64>],
    registry_size: &dyn Fn(u64) -> Option<u32>,
    get_item: &dyn Fn(u64, u32) -> u64,
    sink: &mut Vec<u64>,
) -> bool {
    match active_group {
        Some(g) => {
            if let Some(size) = registry_size(g) {
                for i in 0..size {
                    sink.push(get_item(g, i));
                }
            }
        }
        None => {
            for g in groups.iter().flatten() {
                if let Some(size) = registry_size(*g) {
                    for i in 0..size {
                        sink.push(get_item(*g, i));
                    }
                }
            }
        }
    }
    true
}

/// The array header for the capacity-ensure body.
#[derive(Default)]
pub struct EnsureArray {
    pub field08: u32,
    pub field0c: u32,
}

/// 0x005f41d0: ensures capacity then dispatches: missing target or
/// array returns 0. A capacity below 0x20 clamps the count field to
/// 0x20, reserves (0x20, count) through the seam, and sets the
/// capacity to 0x20. A target whose byte is 0x41 is resolved through
/// the resolve seam; a null resolution returns 0. The call seam's
/// result is returned.
pub fn ensure_and_call(
    target: Option<u64>,
    target_byte: u8,
    array: Option<&mut EnsureArray>,
    resolve: &dyn Fn(u64) -> Option<u64>,
    call: &dyn Fn(u64) -> i32,
    events: &mut Vec<(&'static str, u32)>,
) -> i32 {
    let target = match target {
        Some(t) => t,
        None => return 0,
    };
    let array = match array {
        Some(a) => a,
        None => return 0,
    };
    if array.field0c < 0x20 {
        if array.field08 > 0x20 {
            array.field08 = 0x20;
        }
        events.push(("reserve", array.field08));
        array.field0c = 0x20;
    }
    let p = if target_byte == 0x41 {
        match resolve(target) {
            Some(p) => p,
            None => return 0,
        }
    } else {
        target
    };
    call(p)
}

/// 0x005fc430: copy construction: the class vtable is installed
/// (event) and every member is copied from the source record.
pub fn copy_construct(
    other: &PathingLocation,
    events: &mut Vec<&'static str>,
) -> PathingLocation {
    events.push("install_vtable");
    *other
}
