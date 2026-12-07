//! Continuation bundle WB2, manifold, GJK, MOPP and utility
//! bodies.

/// The null-pointer array compaction: scanning in reverse,
/// nulls are removed by shifting the tail left.
pub fn compact_null_pointers(data: &mut Vec<usize>) {
    let mut index = data.len() as i32 - 1;
    while index >= 0 {
        if data[index as usize] == 0 {
            data.remove(index as usize);
        }
        index -= 1;
    }
}

/// The memory task execution: only on status zero with a task
/// whose byte check passes (returning zero), stamped around
/// the execution.
pub fn memory_task_execute(
    status: u32,
    task: usize,
    check: &mut dyn FnMut(usize) -> i32,
    stamp: &mut dyn FnMut(i32),
    execute: &mut dyn FnMut(usize),
) -> u32 {
    if status == 0 && task != 0 {
        if check(task) == 0 {
            stamp(1);
            execute(task);
            stamp(2);
        }
    }
    status
}

/// The manifold entry removal: swap the last entry into the
/// hole, then copy the trailing words from beyond the old end,
/// and run the follow-up with the exhausted shift (−1).
pub fn manifold_entry_remove(
    entries: &mut [u32],
    words_per_entry: usize,
    index: usize,
    count: usize,
    shift_seed: i32,
    follow_up: &mut dyn FnMut(i32),
) {
    let last = count - 1;
    let dst_start = last * words_per_entry;
    let src_start = index * words_per_entry;
    for w in 0..words_per_entry {
        entries[src_start + w] = entries[dst_start + w];
    }
    let mut shift = shift_seed;
    let mut dst = dst_start;
    let src_base = count * words_per_entry;
    while shift >= 0 {
        entries[dst] = entries[src_base + (dst - dst_start)];
        dst += 1;
        shift -= 1;
    }
    follow_up(shift);
}

/// The contact case dispatch on 4 * numA + numB.
pub fn contact_case_dispatch(
    num_a: i32,
    num_b: i32,
    handlers: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    match 4 * num_a + num_b {
        0 => 1,
        5 | 6 | 7 | 9 | 10 | 13 => handlers(4 * num_a + num_b),
        _ => 1,
    }
}

/// The triangle plane value: cross-product normal, sign flip
/// by the reference dot, inverse-length scaling, and the
/// point's signed distance.
pub fn triangle_plane_value(
    tri: &[[f32; 4]; 3],
    reference: [f32; 4],
    point: [f32; 4],
) -> f32 {
    let e0 = [
        tri[2][0] - tri[1][0],
        tri[2][1] - tri[1][1],
        tri[2][2] - tri[1][2],
        0.0,
    ];
    let e1 = [
        tri[0][0] - tri[2][0],
        tri[0][1] - tri[2][1],
        tri[0][2] - tri[2][2],
        0.0,
    ];
    let mut normal = [
        e0[1] * e1[2] - e0[2] * e1[1],
        e0[2] * e1[0] - e0[0] * e1[2],
        e0[0] * e1[1] - e0[1] * e1[0],
        0.0,
    ];
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    let inv = if len != 0.0 { 1.0 / len } else { 0.0 };
    let dot_ref = normal[0] * reference[0] + normal[1] * reference[1] + normal[2] * reference[2];
    if dot_ref < 0.0 {
        for c in normal.iter_mut() {
            *c = -*c;
        }
    }
    for c in normal.iter_mut() {
        *c *= inv;
    }
    let d = [
        point[0] - tri[0][0],
        point[1] - tri[0][1],
        point[2] - tri[0][2],
        0.0,
    ];
    d[0] * normal[0] + d[1] * normal[1] + d[2] * normal[2]
}

/// The spawned destination copy with the three-way second
/// vector selection.
pub fn spawned_dst_copy(
    src_v: [f32; 4],
    src_scalar: f32,
    mode_a: i32,
    mode_b: i32,
    member_v20: [f32; 4],
    member_va0: [f32; 4],
    member_v130: [f32; 4],
) -> ([f32; 4], [f32; 4], f32) {
    let v00 = src_v;
    let v10 = if mode_a == 1 {
        member_v20
    } else if mode_b == 1 {
        let broadcast = [src_v[3]; 4];
        [
            broadcast[0] * v00[0] + member_va0[0],
            broadcast[1] * v00[1] + member_va0[1],
            broadcast[2] * v00[2] + member_va0[2],
            broadcast[3] * v00[3] + member_va0[3],
        ]
    } else {
        member_v130
    };
    (v00, v10, src_scalar)
}

/// The point-plane scalar: the dot product accumulated as
/// z + (y + x); the normal is also copied out.
pub fn point_plane_scalar(
    point: [f32; 4],
    origin: [f32; 4],
    normal: [f32; 4],
    normal_out: &mut [f32; 4],
) -> f32 {
    *normal_out = normal;
    let product = [
        normal[0] * (point[0] - origin[0]),
        normal[1] * (point[1] - origin[1]),
        normal[2] * (point[2] - origin[2]),
        normal[3] * (point[3] - origin[3]),
    ];
    product[2] + (product[1] + product[0])
}

/// The penetration entry set: four entries from the three
/// vectors with cleared flags, the init call, and the zeroed
/// third value.
pub fn penetration_entries_set(
    a: &[[f32; 4]; 4],
    b: &[[f32; 4]; 4],
    c: &[[f32; 4]; 4],
    entries: &mut [([f32; 4], [f32; 4], [f32; 4], i32); 4],
    init_call: &mut dyn FnMut(),
) -> i32 {
    for i in 0..4 {
        entries[i] = (a[i], b[i], c[i], 0);
    }
    init_call();
    0
}

/// The MOPP code buffer finalize: copy the used range into a
/// new sized object, free the old buffer, and reset the
/// counters (the old end becomes the new size record).
pub fn mopp_code_finalize(
    used_count: i32,
    base: usize,
    old_end: usize,
    make_object: &mut dyn FnMut(i32) -> usize,
    copy_data: &mut dyn FnMut(usize, usize, i32),
    free_buffer: &mut dyn FnMut(usize),
    state: &mut [i32; 3],
) -> usize {
    let object = make_object(used_count);
    copy_data(object, base + (old_end - (used_count as usize)), used_count);
    free_buffer(old_end);
    state[0] = 0;
    state[1] = 0;
    state[2] = used_count;
    object
}

/// The cached mediator dispatch: the input flag picks the
/// all-hits or closest collector; the result's flag is the
/// negation of the input's second flag.
pub fn cached_mediator_dispatch(
    world: usize,
    use_all: bool,
    flag_b: u8,
    process: &mut dyn FnMut(bool, usize) -> (usize, bool),
) -> (usize, bool) {
    let (result, _) = process(use_all, world);
    (result, flag_b == 0)
}

/// Copies five pointers verbatim.
pub fn copy_five_pointers(src: &[usize; 5]) -> [usize; 5] {
    *src
}

/// The interval range computation with per-entry stores and
/// ternary min/max tracking.
pub fn interval_ranges(
    ranges: &[(f32, f32)],
    store: &mut dyn FnMut(i32, f32, f32),
) -> (f32, f32) {
    let (lo, hi) = ranges[0];
    store(0, lo, hi);
    let mut mn = lo;
    let mut mx = hi;
    for (i, (lo, hi)) in ranges.iter().enumerate().skip(1) {
        store(i as i32, *lo, *hi);
        mn = if mn < *lo { mn } else { *lo };
        mx = if mx > *hi { mx } else { *hi };
    }
    (mn, mx)
}

/// The cached range query: min/max over the indexed ranges
/// with the inverted-comparison update form.
pub fn cached_range_query(ranges: &[(f32, f32)]) -> (f32, f32) {
    let mut mn = ranges[0].0;
    let mut mx = ranges[0].1;
    for (lo, hi) in ranges.iter().skip(1) {
        if !(mn < *lo) {
            mn = *lo;
        }
        if !(mx > *hi) {
            mx = *hi;
        }
    }
    (mn, mx)
}

/// Fills the records with successive values from the source.
pub fn fill_records(
    count: i32,
    first_value: i32,
    use_value: &mut dyn FnMut(i32) -> i32,
    store: &mut dyn FnMut(i32, i32, i32),
) {
    if count > 0 {
        let mut value = first_value;
        let mut remaining = count;
        let mut index = 0;
        loop {
            store(index, value, 0);
            value = use_value(value);
            remaining -= 1;
            index += 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// The MOPP VM array clear.
pub fn mopp_array_clear(
    data: usize,
    flags: u32,
    count: &mut i32,
    data_slot: &mut usize,
    flags_word: &mut u32,
    free_array: &mut dyn FnMut(usize, u32),
) {
    *count = 0;
    if (flags & 0x8000_0000) == 0 {
        free_array(data, (flags & 0x3fff_ffff) * 4);
    }
    *data_slot = 0;
    *flags_word = 0x8000_0000;
}

/// The MOPP modify VM setup: lazily allocate the global,
/// install code and modifier, build the query, compute the
/// mask from the first byte, run, and branch on a hit.
pub fn mopp_modify_vm_setup(
    global: &mut usize,
    first_byte: u8,
    allocate: &mut dyn FnMut(i32) -> usize,
    build_query: &mut dyn FnMut(),
    run: &mut dyn FnMut() -> bool,
    branch: &mut dyn FnMut(i32),
) -> bool {
    if *global == 0 {
        *global = allocate(4);
        if *global == 0 {
            return false;
        }
    }
    build_query();
    let hit = run();
    if hit {
        branch(if first_byte == 13 { 5 } else { 0 });
    }
    hit
}

/// The dashpot action construction values: the two global
/// floats and two zeroed points.
pub fn dashpot_action_values(global_a: f32, global_b: f32) -> (f32, f32, [[f32; 4]; 2]) {
    (global_a, global_b, [[0.0; 4]; 2])
}

/// The mouse spring clone attach: clone, scale the position
/// to world units (double precision), create the attachment
/// and attach it.
pub fn mouse_spring_clone(
    arg: i32,
    scale: f64,
    clone: &mut dyn FnMut(i32) -> usize,
    get_position: &mut dyn FnMut(usize) -> [f32; 3],
    make_attachment: &mut dyn FnMut(f32) -> usize,
    attach: &mut dyn FnMut(usize, usize, i32),
) -> usize {
    let copy = clone(arg);
    if copy != 0 {
        let position = get_position(copy);
        let _world = [
            (position[0] as f64 * scale) as f32,
            (position[1] as f64 * scale) as f32,
            (position[2] as f64 * scale) as f32,
        ];
        let attachment = make_attachment(6.0);
        if attachment != 0 {
            attach(copy, attachment, 1);
        }
    }
    copy
}

/// The character proxy argmin: the closest element index to
/// the argument, starting from the global best.
pub fn character_proxy_argmin(
    count: i32,
    global_best: f32,
    distance: &mut dyn FnMut(i32) -> f32,
) -> i32 {
    let mut best = global_best;
    let mut idx = -1;
    if count <= 0 {
        return -1;
    }
    let mut i = 0;
    loop {
        let d = distance(i);
        if d < best {
            best = d;
            idx = i;
        }
        i += 1;
        if i >= count {
            break;
        }
    }
    idx
}

/// The constrained system filter call: when the owner's type
/// is not 11, build the object from both member pointers and
/// process it.
pub fn constrained_system_filter(
    owner: usize,
    a: usize,
    b: usize,
    owner_type: &mut dyn FnMut(usize) -> i32,
    call_a: &mut dyn FnMut(usize, usize) -> usize,
    call_b: &mut dyn FnMut(usize),
) {
    if owner_type(owner) != 11 {
        let obj = call_a(a + 0x10, b + 0x10);
        if obj != 0 {
            call_b(obj);
        }
    }
}

/// The ref pair list processing: process and destroy each
/// pair, then release the array when not owned.
pub fn ref_pair_list_process(
    pairs: &[usize],
    capacity: u32,
    process: &mut dyn FnMut(usize),
    destroy: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(u32),
) {
    for pair in pairs {
        process(*pair);
        destroy(*pair);
    }
    if (capacity & 0x8000_0000) == 0 {
        release(capacity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_dispatch() {
        let mut handlers = |_: i32| 42;
        assert_eq!(contact_case_dispatch(1, 1, &mut handlers), 42);
        assert_eq!(contact_case_dispatch(0, 0, &mut handlers), 1);
        assert_eq!(contact_case_dispatch(3, 3, &mut handlers), 1);
    }

    #[test]
    fn plane_scalar() {
        let mut out = [0.0; 4];
        let v = point_plane_scalar([1.0, 2.0, 3.0, 0.0], [0.0; 4], [1.0, 0.0, 0.0, 0.0], &mut out);
        assert_eq!(v, 1.0);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }
}
