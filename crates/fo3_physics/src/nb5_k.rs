//! NB5 segment F drafts, physics side: dispatch-and-delete
//! owners, agent registration records, multi-sphere processing,
//! child data extraction, phantom pair notification, the pair
//! processor, pair quicksort, MOPP mediator helpers, proxy target
//! removal, finite checks, terminal removal, packed appends and
//! assorted forwarders. Unported callees are seam closures;
//! byte-level canon accesses use explicit offsets on slices.

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(bytes[off..off + 2].try_into().unwrap())
}

/// Dispatches every entry's offset to the target handler, then
/// the owner is deleted (the deletion itself is the caller's
/// lifecycle concern).
pub fn dispatch_and_delete(offsets: &[i32], arg: i32, call: &mut dyn FnMut(i32, i32)) {
    for &off in offsets {
        call(off, arg);
    }
}

/// The static agent function record: four handler tokens plus the
/// flipped/predictive flags.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct AgentFuncs {
    pub create: u8,
    pub query: u8,
    pub get: u8,
    pub cast: u8,
    pub flipped: bool,
    pub predictive: bool,
}

/// Registers the static collision agent (box-box): the function
/// record with predictive set and flipped clear, for type pair
/// (1, 1).
pub fn register_static_agent(register: &mut dyn FnMut(&AgentFuncs, i32, i32)) {
    let funcs = AgentFuncs { create: 0, query: 1, get: 2, cast: 3, flipped: false, predictive: true };
    register(&funcs, 1, 1);
}

/// Builds a collector over the value and processes the spheres
/// with the first two arguments swapped.
pub fn run_with_collector(first: i32, second: i32, third: i32, value: i32, process: &mut dyn FnMut(i32, i32, i32, i32)) {
    process(second, first, third, value);
}

/// Notifies every listener with the value, then finishes with
/// code 1.
pub fn notify_all(listeners: &[i32], value: u32, notify: &mut dyn FnMut(i32, u32), finish: &mut dyn FnMut(i32)) {
    for &l in listeners {
        notify(l, value);
    }
    finish(1);
}

/// Processes a multi-sphere body's child spheres in reverse
/// entry order: each sphere center is rotated by the motion
/// rotation and offset by the body translation, the sphere radius
/// is the point's fourth component, and processing stops when the
/// collector asks for early out. The per-entry key passed to the
/// agent is the remaining count.
pub fn process_spheres(
    spheres: &[[f32; 4]],
    entries: &[u32],
    columns: &[[f32; 3]; 3],
    translation: &[f32; 4],
    process: &mut dyn FnMut([f32; 4], f32, i32) -> bool,
) {
    let count = entries.len() as i32;
    for (pos, &key) in entries.iter().enumerate() {
        let remaining = count - 1 - pos as i32;
        let point = spheres[key as usize];
        let (v0, v1, v2) = (point[0], point[1], point[2]);
        let rotated = [
            columns[0][0] * v0 + columns[1][0] * v1 + columns[2][0] * v2,
            columns[0][1] * v0 + columns[1][1] * v1 + columns[2][1] * v2,
            columns[0][2] * v0 + columns[1][2] * v1 + columns[2][2] * v2,
            0.0,
        ];
        let center = [
            translation[0] + rotated[0],
            translation[1] + rotated[1],
            translation[2] + rotated[2],
            translation[3] + rotated[3],
        ];
        let early = process(center, point[3], remaining);
        if early {
            break;
        }
    }
}

/// Extracts child data for a key list: each key splits into child
/// index (high byte) and child key (low byte); the output key is
/// rebuilt as (old & 0xc0ffffff) + (child index << 8) | 0x3f000000.
pub fn get_child_data(
    keys: &[u16],
    out_keys: &mut [u32],
    child_data: &mut dyn FnMut(u32, u8, usize),
) {
    for i in 0..keys.len() {
        let key = keys[i] as u32;
        let child_idx = (key >> 8) as u32;
        let child_key = (key & 0xff) as u8;
        child_data(child_idx, child_key, i);
        out_keys[i] = ((out_keys[i] & 0xc0ff_ffff) + (child_idx << 8)) | 0x3f00_0000;
    }
}

/// Sums the virtual values of all container items.
pub fn sum_virtual_results(items: &[i32], get_value: &mut dyn FnMut(i32) -> i32) -> i32 {
    let mut total = 0;
    for &item in items {
        total += get_value(item);
    }
    total
}

/// Notifies a phantom pair: two type-3 objects do nothing; a
/// type-3 side's phantom is notified with the other side's owner.
pub fn notify_phantom_collision(
    type_a: u8,
    type_b: u8,
    owner_a: i32,
    owner_b: i32,
    notify: &mut dyn FnMut(bool, i32),
) {
    if type_a == 3 && type_b == 3 {
        return;
    }
    if type_a == 3 {
        notify(true, owner_b);
    }
    if type_b == 3 {
        notify(false, owner_a);
    }
}

/// Compares two object keys through their referenced values.
pub fn compare_object_keys(left_value: i32, right_value: i32) -> bool {
    left_value < right_value
}

/// A growable pair array state.
pub struct PairArrayState {
    pub data: Vec<(i32, i32)>,
    pub cap_flags: u32,
}

/// Processes one broadphase pair, per the canon body: the two
/// objects resolve through their signed-byte self offsets (at +5
/// and +0x10). When the world's flag byte is set, both resolved
/// type bytes differ from 7 and the group words differ, the pair
/// is appended to the world's pair array. Otherwise the two-level
/// table lookup runs: a nonzero entry byte stores the mapped word
/// into the context and fires the pair callback.
#[allow(clippy::too_many_arguments)]
pub fn process_pair(
    arena: &mut [u8],
    world: usize,
    pair: (i32, i32),
    arr: &mut PairArrayState,
    grow: &mut dyn FnMut(&mut PairArrayState),
    callback: &mut dyn FnMut(i32, i32, usize),
) {
    let a = pair.0 as usize;
    let x = (pair.0 + arena[a + 5] as i8 as i32) as usize;
    let b = pair.1 as usize;
    let y = (pair.1 + arena[b + 5] as i8 as i32) as usize;
    let x2 = (x as i32 + arena[x + 0x10] as i8 as i32) as usize;
    let y2 = (y as i32 + arena[y + 0x10] as i8 as i32) as usize;
    if arena[world + 0x68] != 0
        && arena[x2 + 0xd8] != 7
        && arena[y2 + 0xd8] != 7
        && read_i32(arena, x2 + 0xb8) != read_i32(arena, y2 + 0xb8)
    {
        if arr.data.len() as u32 == (arr.cap_flags & 0x3fff_ffff) {
            grow(arr);
        }
        arr.data.push(pair);
        return;
    }
    let context = read_i32(arena, world + 0x0c) as usize;
    let sub = read_i32(arena, context + 0x6c) as usize;
    let base = read_i32(arena, sub) as usize;
    let p_index = base + read_u16(arena, y + 0x1a) as usize;
    let i_offset = read_u16(arena, x + 0x1a) as usize * 5;
    let t = arena[p_index + i_offset * 2 + 0x1bb0] as i8;
    if t != 0 {
        let v = read_i32(arena, base + ((t as usize) << 6) + 0x1c30);
        arena[sub + 0x10..sub + 0x14].copy_from_slice(&v.to_le_bytes());
        callback(x as i32, y as i32, sub);
    }
}

/// Quicksort over 8-byte pairs with a caller comparator.
pub fn quicksort_pairs(pairs: &mut [[i32; 2]], lo: i32, hi: i32, less: &mut dyn FnMut(&[i32; 2], &[i32; 2]) -> bool) {
    let mut lo = lo;
    let mut hi = hi;
    loop {
        let mut j = hi;
        let mut i = lo;
        let pivot = pairs[((lo + hi) >> 1) as usize];
        loop {
            while less(&pairs[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &pairs[j as usize]) {
                j -= 1;
            }
            if j < i {
                break;
            }
            if j != i {
                pairs.swap(i as usize, j as usize);
            }
            j -= 1;
            i += 1;
            if i > j {
                break;
            }
        }
        if lo < j {
            quicksort_pairs(pairs, lo, j, less);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

/// Reads the integer field at offset 4 and reports success.
pub fn read_int_field(bytes: &[u8]) -> (i32, i32) {
    (read_i32(bytes, 4), 1)
}

/// One projection sample.
#[derive(Clone, Copy, Default)]
pub struct ProjectionSample {
    pub key: u32,
    pub min_corner: f32,
    pub max_corner: f32,
}

/// Computes the projection range over the samples: each sample's
/// shape gives its maximum projection along the direction and its
/// negation for the minimum (missing shapes give zero corners);
/// the running extremes are reported.
pub fn compute_projection_range(
    direction: &[f32; 4],
    samples: &mut [ProjectionSample],
    get_shape: &mut dyn FnMut(u32) -> Option<i32>,
    max_projection: &mut dyn FnMut(i32, &[f32; 4]) -> f32,
) -> (f32, f32) {
    let neg = [-direction[0], -direction[1], -direction[2], -direction[3]];
    let mut min_proj = 0.0f32;
    let mut max_proj = 0.0f32;
    for i in 0..samples.len() {
        let key = samples[i].key;
        let (min_c, max_c) = match get_shape(key) {
            Some(shape) => {
                let hi = max_projection(shape, direction);
                let lo = -max_projection(shape, &neg);
                (lo, hi)
            }
            None => (0.0, 0.0),
        };
        samples[i].min_corner = min_c;
        samples[i].max_corner = max_c;
        if i == 0 {
            min_proj = min_c;
            max_proj = max_c;
        } else {
            if min_c < min_proj {
                min_proj = min_c;
            }
            if max_c > max_proj {
                max_proj = max_c;
            }
        }
    }
    (min_proj, max_proj)
}

/// A proxy element: shape token, type word and self offset.
#[derive(Clone, Copy, Default)]
pub struct ProxyElement {
    pub shape: i32,
    pub shape_type: i32,
    pub shape_off: i32,
}

/// Removes a target from the proxy: the stub removal runs first
/// (with the proxy pointer, or null when the base check fails);
/// then elements are scanned in reverse — a matching element
/// (key = shape + its offset when its type word is 1, else null)
/// is swap-removed, and its id is swap-removed from the id list.
/// Per the trace, a missing id makes the index -1 and the final
/// store writes out of bounds in the original; that write is
/// undefined behavior there and is not reproduced.
pub fn remove_target(
    elements: &mut Vec<ProxyElement>,
    ids: &mut Vec<i32>,
    target: i32,
    base_valid: bool,
    stub_remove: &mut dyn FnMut(i32, bool),
) {
    stub_remove(target, base_valid);
    let mut i = elements.len() as i32 - 1;
    while i >= 0 {
        let e = elements[i as usize];
        let key = if e.shape_type == 1 { e.shape + e.shape_off } else { 0 };
        if key == target {
            let last = elements.len() - 1;
            elements[i as usize] = elements[last];
            elements.truncate(last);
            let n = ids.len() as i32;
            let mut idx: i32 = -1;
            let mut j = 0;
            while j < n {
                if ids[j as usize] == target {
                    idx = j;
                    break;
                }
                j += 1;
            }
            let new_len = (n - 1) as usize;
            if idx >= 0 {
                ids[idx as usize] = ids[new_len];
            }
            ids.truncate(new_len);
        }
        i -= 1;
    }
}

/// Checks three floats for finiteness: any with the all-ones
/// exponent pattern makes the result byte zero.
pub fn check_floats_finite(values: &[f32; 3]) -> bool {
    for &v in values {
        if (v.to_bits() & 0x7f80_0000) == 0x7f80_0000 {
            return false;
        }
    }
    true
}

/// Notifies every live index (0xffff skipped) through the
/// callback, then clears with code 1.
pub fn notify_and_clear(
    indices: &[u16],
    value: i32,
    has_callback: bool,
    invoke: &mut dyn FnMut(u16, i32),
    clear: &mut dyn FnMut(i32),
) {
    if has_callback {
        for &item in indices {
            if item != 0xffff {
                invoke(item, value);
            }
        }
    }
    clear(1);
}

/// Whether the terminal id is in the removal list.
pub fn is_terminal_removed(ids: &[u32], id: u32) -> bool {
    ids.iter().any(|&x| x == id)
}

/// A packed pair array.
pub struct PackedArray {
    pub entries: Vec<(i32, i32)>,
    pub cap_flags: u32,
}

/// Appends a packed value: the new entry's low word is zero and
/// its high word the value, growing when full.
pub fn append_packed_value(arr: &mut PackedArray, value: i32, grow: &mut dyn FnMut(&mut PackedArray)) {
    if arr.entries.len() as u32 == (arr.cap_flags & 0x3fff_ffff) {
        grow(arr);
    }
    arr.entries.push((0, value));
}

/// Forwards four arguments to the capsule handler.
pub fn forward_to_handler(call: &mut dyn FnMut(i32, i32, i32, i32), a1: i32, a2: i32, a3: i32, a4: i32) {
    call(a1, a2, a3, a4);
}

/// The capsule handler set: two flag bytes and four handler
/// tokens.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct HandlerSet {
    pub flag_a: u8,
    pub flag_b: u8,
    pub handlers: [u8; 4],
}

/// Registers the capsule-capsule handlers for type pair (6, 6).
pub fn register_capsule_handlers(register: &mut dyn FnMut(&HandlerSet, i32, i32)) {
    let set = HandlerSet { flag_a: 0, flag_b: 0, handlers: [0, 1, 2, 3] };
    register(&set, 6, 6);
}

/// Processes every live value (0xffff skipped) with the argument,
/// then the owner is deleted (lifecycle left to the caller).
pub fn process_values_and_delete(values: &[u16], argument: i32, process: &mut dyn FnMut(u16, i32)) {
    for &index in values {
        if index != 0xffff {
            process(index, argument);
        }
    }
}

/// Releases the held id (when not the 0xffff sentinel) through the
/// target and resets it, then the owner is deleted (lifecycle
/// left to the caller).
pub fn release_and_delete(held: &mut u16, arg: i32, release: &mut dyn FnMut(u16, i32)) {
    if *held != 0xffff {
        release(*held, arg);
        *held = 0xffff;
    }
}

/// The value-source call buffer.
#[derive(Clone, Copy, Default)]
pub struct CallBuffer {
    pub f00: i32,
    pub f04: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f14: i32,
    pub f18: i32,
}

/// Fetches the source's value and calls the target with the
/// assembled buffer (field assignment order per the original:
/// arg0, source, arg1, arg2, fetched value, arg3).
pub fn call_with_value_source(
    target: i32,
    arg0: i32,
    source: i32,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    get_value: &mut dyn FnMut(i32) -> i32,
    call: &mut dyn FnMut(i32, &CallBuffer),
) {
    let result = get_value(source);
    let mut buffer = CallBuffer::default();
    buffer.f00 = arg0;
    buffer.f04 = source;
    buffer.f10 = arg1;
    buffer.f14 = arg2;
    buffer.f0c = result;
    buffer.f18 = arg3;
    call(target, &buffer);
}

/// Quicksort over unsigned words with a caller comparator,
/// following the original's tail-loop shape.
pub fn quicksort_range(array: &mut [u32], mut lo: i32, hi: i32, less: &mut dyn FnMut(u32, u32) -> bool) {
    'setpoint: loop {
        let mut right = hi;
        let mut left = lo;
        let pivot = array[((lo + hi) >> 1) as usize];
        loop {
            while less(array[left as usize], pivot) {
                left += 1;
            }
            while less(pivot, array[right as usize]) {
                right -= 1;
            }
            if right >= left {
                if right != left {
                    array.swap(left as usize, right as usize);
                }
                right -= 1;
                left += 1;
            }
            if left > right {
                break;
            }
        }
        if lo < right {
            quicksort_range(array, lo, right, less);
        }
        if left < hi {
            lo = left;
            continue 'setpoint;
        }
        break;
    }
}

/// The maintenance manager's two anchor points.
#[derive(Clone, Copy, Default)]
pub struct MaintenanceAnchors {
    pub point_a: f32,
    pub point_b: f32,
}

/// Constructs the maintenance anchors: 33.0 and 63.0.
pub fn maintenance_anchors_new() -> MaintenanceAnchors {
    MaintenanceAnchors { point_a: 33.0, point_b: 63.0 }
}

/// The penetration test wrapper: profiled construction and run;
/// a result of 3 falls back to the alternate solver and reports 1.
pub fn test_penetration(
    run: &mut dyn FnMut() -> i32,
    fallback: &mut dyn FnMut(),
    timer: &mut dyn FnMut(bool),
) -> i32 {
    timer(true);
    let mut res = run();
    if res == 3 {
        fallback();
        res = 1;
    }
    timer(false);
    res
}

/// Converts a pair's flags: the base conversion runs, the flags
/// mask to the high nibble, and type-3 records add their bits
/// (5 for the first, 10 for the second).
pub fn convert_pair_flags(
    first_type: i32,
    second_type: i32,
    flags: &mut u8,
    convert: &mut dyn FnMut(&mut u8) -> i32,
) -> i32 {
    let converted = convert(flags);
    *flags &= 0xf0;
    if first_type == 3 {
        *flags |= 5;
    }
    if second_type == 3 {
        *flags |= 10;
    }
    converted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_sort() {
        let mut pairs = [[3, 0], [1, 0], [2, 0]];
        quicksort_pairs(&mut pairs, 0, 2, &mut |a, b| a[0] < b[0]);
        assert_eq!(pairs, [[1, 0], [2, 0], [3, 0]]);
    }

    #[test]
    fn finite_check() {
        assert!(check_floats_finite(&[1.0, -2.0, 0.0]));
        assert!(!check_floats_finite(&[1.0, f32::INFINITY, 0.0]));
        assert!(!check_floats_finite(&[f32::NAN, 0.0, 0.0]));
    }

    #[test]
    fn range_sort() {
        let mut a = [5u32, 1, 4, 2, 3];
        quicksort_range(&mut a, 0, 4, &mut |x, y| x < y);
        assert_eq!(a, [1, 2, 3, 4, 5]);
    }
}
