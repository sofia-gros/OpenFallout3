//! NB6 segment B drafts, physics side: flipped cd points, sector
//! statistics, list shape access, chain data initialization, MOPP
//! sizing, broadphase pair dispatch, mesh shape keys, box extents,
//! the character state setter and assorted query helpers.
//! Unported callees are seam closures; byte-level canon accesses
//! use explicit offsets on slices.

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// Adds a flipped cd point: the bodies swap, the flip math copies
/// the rest from the original point, the child collector receives
/// it, and its early-out distance is copied back.
pub fn add_flipped_cd_point(
    point: (i32, i32, i32),
    early_out: &mut f32,
    flip_math: &mut dyn FnMut(i32) -> i32,
    add: &mut dyn FnMut(i32, i32, i32) -> f32,
) {
    let flipped_rest = flip_math(point.2);
    let new_early = add(point.1, point.0, flipped_rest);
    *early_out = new_early;
}

/// Collects sector statistics: the sector array chunk is reported
/// when heap-owned; each sector's entries (walked to the sector
/// end, or the used-bytes mark in the last sector) report their
/// contact managers for entry types 2, 4 and 6.
pub fn collect_sectors(
    cap_flags: u32,
    logical_size: i32,
    capacity: i32,
    bytes_used_last: i32,
    entries_in_range: &mut dyn FnMut(i32, i32) -> Vec<(i32, i32)>,
    add_chunk: &mut dyn FnMut(i32, i32),
    add_child: &mut dyn FnMut(i32),
) {
    if cap_flags & 0x8000_0000 == 0 {
        add_chunk(logical_size * 8, capacity * 8);
    }
    for i in 0..logical_size {
        let limit = if i == logical_size - 1 { bytes_used_last } else { 0x200 };
        for (ty, mgr) in entries_in_range(i, limit) {
            match ty {
                2 | 4 | 6 => add_child(mgr),
                _ => {}
            }
        }
    }
}

/// Reads a list-shape element: the word at the element base (from
/// this+8) plus (index << 4) + 4.
pub fn list_get_element_at(arena: &[u8], this: usize, index: i32) -> i32 {
    let base = read_i32(arena, this + 8) as usize;
    read_i32(arena, base + ((index << 4) + 4) as usize)
}

/// Writes a list-shape child: the word at the element base (from
/// this+0x18) plus (index << 4) + 4.
pub fn list_set_child_shape(arena: &mut [u8], this: usize, index: i32, shape: i32) {
    let base = read_i32(arena, this + 0x18) as usize;
    let at = base + ((index << 4) + 4) as usize;
    arena[at..at + 4].copy_from_slice(&shape.to_le_bytes());
}

/// The hinge target values: a set parameter yields (0x28, 5) in
/// (first, second) order, otherwise (0, 0).
pub fn hinge_set_target_values(param: u8) -> (i32, i32) {
    if param != 0 {
        (0x28, 5)
    } else {
        (0, 0)
    }
}

/// Reports whether the spring's f44 value is positive.
pub fn spring_check_positive(f44: f32) -> bool {
    f44 > 0.0
}

/// Initializes the ball-socket chain data block, per the canon
/// body (word offsets in the output): the self pointer at +0x10,
/// zeroed words, the size word computed from the constraint count
/// (((count * 0x134 + 0x33) aligned down to 16) + 0x10), and the
/// tripled count at +8 and +0xc.
pub fn init_chain_data(out: &mut [i32; 6], this_addr: i32, this_count: i32) {
    out[4] = this_addr + 0xc;
    let zero = 0;
    out[2] = zero;
    out[3] = zero;
    out[0] = zero;
    out[1] = 0x10;
    out[5] = 0xc;
    let triple = this_count * 3;
    out[1] = ((this_count.wrapping_mul(0x134) + 0x33) & -16) + 0x10;
    out[2] = triple;
    out[3] = triple;
}

/// The constraint size info: enabled gives (8 * 3 * count,
/// 3 * count) as (x, y), otherwise (0, 0).
pub fn chain_size_info(enabled: bool, count: i32) -> (i32, i32) {
    if enabled {
        let y = 3 * count;
        (y * 8, y)
    } else {
        (0, 0)
    }
}

/// Whether a quaternion is normalized: the finite check must pass
/// and the squared length must lie within 0.001 of 1.
pub fn quaternion_is_normalized(q: &[f32; 4], finite: &mut dyn FnMut(&[f32; 4]) -> bool) -> bool {
    let finite_ok = finite(q);
    let length_sq = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    let diff = (length_sq - 1.0).abs();
    finite_ok && diff < 0.001
}

/// The MOPP buffer requirement: capacity (fixed 4096 when the
/// fixed flag is set, else the count) times 224 plus count times
/// 20.
pub fn mopp_required_size(provider_count: i32, additional: i32, fixed: bool) -> i32 {
    let count = provider_count + additional;
    let capacity = if fixed { 4096 } else { count };
    capacity.wrapping_mul(224).wrapping_add(count.wrapping_mul(20))
}

/// Dispatches pairs in order through the type table (index
/// type_a * 8 + type_b).
pub fn dispatch_pairs(pairs: &[(i32, i32, i32)], process: &mut dyn FnMut(i32, i32)) {
    for &(type_a, type_b, pair) in pairs {
        process(type_a * 8 + type_b, pair);
    }
}

/// The extended-mesh owner's shape key: nothing when both part
/// counts are zero; otherwise the key (0 or the high-bit form),
/// returned directly unless the shape is a triangle (type 4)
/// whose degeneracy flag is set, in which case the next-key
/// virtual answers.
pub fn mesh_get_shape_key(
    count_a: i32,
    count_b: i32,
    shape_type: &mut dyn FnMut(u32) -> i32,
    degenerate_flag: &mut dyn FnMut(u32) -> u8,
    next_key: &mut dyn FnMut(u32) -> i32,
) -> i32 {
    if count_a + count_b == 0 {
        return -1;
    }
    let key: u32 = if count_a != 0 { 0 } else { 0x8000_0000 };
    if shape_type(key) != 4 {
        return key as i32;
    }
    if degenerate_flag(key) == 0 {
        return key as i32;
    }
    next_key(key)
}

/// Finds the next non-degenerate shape key, per the ledger trace:
/// triangle subparts advance first; exhausting them switches to
/// the shape subparts (with the high bit set and the index
/// restarting through -1); exhausting those yields the all-ones
/// key. Degenerate triangle keys are skipped.
pub fn find_next_nondegenerate_key(
    initial_key: u32,
    num_bits: i32,
    tri_counts: &[i32],
    shape_counts: &[i32],
    is_degenerate: &mut dyn FnMut(u32) -> bool,
) -> u32 {
    let mut subpart = (initial_key & 0x7fff_ffff).wrapping_shr((32 - num_bits) as u32);
    let mut terminal: i32 = (initial_key & u32::MAX.wrapping_shr(num_bits as u32)) as i32;
    let mut subpart_type = initial_key & 0x8000_0000;
    loop {
        if subpart_type == 0 {
            terminal += 1;
            if terminal >= tri_counts[subpart as usize] {
                subpart += 1;
                terminal = 0;
                if subpart as usize >= tri_counts.len() {
                    if shape_counts.is_empty() {
                        return u32::MAX;
                    }
                    subpart = 0;
                    subpart_type = 0x8000_0000;
                    terminal = -1;
                    continue;
                }
            }
        } else {
            terminal += 1;
            if terminal >= shape_counts[subpart as usize] {
                subpart += 1;
                if subpart as usize >= shape_counts.len() {
                    return u32::MAX;
                }
                terminal = 0;
            }
        }
        let key = (subpart.wrapping_shl((32 - num_bits) as u32)) | subpart_type | terminal as u32;
        if !is_degenerate(key) {
            return key;
        }
    }
}

/// Forwards to the local object's target with the member word at
/// +0x10.
pub fn mopp_forward_to_target(member: i32, a: i32, b: i32, c: f32, d: i32, call: &mut dyn FnMut(i32, i32, i32, f32, i32)) {
    call(member, a, b, c, d);
}

/// Forwards three arguments through the interface.
pub fn mopp_interface_forward(a: i32, b: f32, c: i32, call: &mut dyn FnMut(i32, f32, i32)) {
    call(a, b, c);
}

/// Sets the box half extents: copied, then the w component becomes
/// the smallest of x, y and z.
pub fn box_set_half_extents(half: [f32; 4]) -> [f32; 4] {
    let mut out = half;
    let smaller = if out[0] < out[1] { out[0] } else { out[1] };
    out[3] = smaller;
    out[3] = if out[2] < out[3] { out[2] } else { out[3] };
    out
}

/// The centered point bounds record.
#[derive(Clone, Copy, Default)]
pub struct PointBounds {
    pub radius: f32,
    pub ref_count: i16,
    pub user_data: u32,
    pub type_: i32,
    pub table: u32,
    pub half_extents: [f32; 4],
}

/// Sets extents and radius on the bounds record: header fields
/// (reference count 1, type 5, the bounds table), then the half
/// extents with the w-min fixup.
pub fn point_bounds_set_extents(extents: [f32; 4], radius: f32, table_token: u32) -> PointBounds {
    let mut bounds = PointBounds {
        radius,
        ref_count: 1,
        user_data: 0,
        type_: 5,
        table: table_token,
        half_extents: extents,
    };
    bounds.half_extents = box_set_half_extents(bounds.half_extents);
    bounds
}

/// Sets the character state: the old state's leave runs, the
/// stored state updates, then the new state's enter runs with the
/// previous state as its argument.
pub fn character_set_state(
    stored: &mut i32,
    new_state: i32,
    leave: &mut dyn FnMut(i32, i32),
    enter: &mut dyn FnMut(i32, i32),
) {
    let prev = *stored;
    leave(prev, new_state);
    *stored = new_state;
    enter(new_state, prev);
}

/// The threshold flag byte: 1 when the holder's value (at +16) is
/// below 1.0, else 0.
pub fn threshold_flag(value: f32) -> u8 {
    if value < 1.0 {
        1
    } else {
        0
    }
}

/// Validates AABB bounds: every axis's minimum and maximum must
/// be finite and ordered.
pub fn validate_bounds(minimum: &[f32; 4], maximum: &[f32; 4]) -> bool {
    for axis in 0..3 {
        if (minimum[axis].to_bits() & 0x7f80_0000) == 0x7f80_0000 {
            return false;
        }
        if (maximum[axis].to_bits() & 0x7f80_0000) == 0x7f80_0000 || minimum[axis] > maximum[axis] {
            return false;
        }
    }
    true
}

/// The motion-state object construction, per the ledger trace:
/// base construction with the first argument, a temporary built
/// from the second, the swept transform initialized with
/// (second + 0x30, temporary), and finally the state pointer field
/// at +0x18 is stored with the address of the swept block at +0xa0
/// (a real store into the object's storage, readable afterwards).
pub fn motion_state_construct(
    object: &mut [u8],
    this: usize,
    a: i32,
    b: i32,
    base_init: &mut dyn FnMut(i32),
    tmp_init: &mut dyn FnMut(i32) -> i32,
    swept_init: &mut dyn FnMut(i32, i32),
) {
    base_init(a);
    let tmp = tmp_init(b);
    swept_init(b + 0x30, tmp);
    let swept_addr = (this + 0xa0) as i32;
    object[this + 0x18..this + 0x18 + 4].copy_from_slice(&swept_addr.to_le_bytes());
}

/// The dispatch local record for the null-filter record-and-
/// dispatch: input, owner, the adjusted-derived pointers and the
/// copied vector.
#[derive(Clone, Copy, Default)]
pub struct DispatchLocal {
    pub unk04: i32,
    pub unk0c: i32,
    pub unk08: i32,
    pub unk34: i32,
    pub vec: [f32; 4],
    pub extra: i32,
    pub info: i32,
    pub size: i32,
    pub context: i32,
}

/// Records and dispatches, per the ledger trace: profiled on both
/// ends; the record fields derive from the input and the adjusted
/// object (offset +0x14 always when present, +0x10 only when the
/// input's unk20 word is set).
#[allow(clippy::too_many_arguments)]
pub fn record_and_dispatch(
    target: i32,
    input: i32,
    input_vec: [f32; 4],
    input_unk20: i32,
    input_info: i32,
    context: i32,
    adjusted: Option<i32>,
    extra: i32,
    owner: i32,
    profile: &mut dyn FnMut(bool),
    dispatch: &mut dyn FnMut(i32, &DispatchLocal),
) {
    profile(true);
    let mut local = DispatchLocal {
        unk04: input,
        unk0c: owner,
        unk08: adjusted.map(|a| a + 0x14).unwrap_or(0),
        unk34: 0,
        vec: input_vec,
        extra,
        info: input_info,
        size: 0x30,
        context,
    };
    if input_unk20 != 0 {
        local.unk34 = adjusted.map(|a| a + 0x10).unwrap_or(0);
    }
    dispatch(target, &local);
    profile(false);
}

/// Invokes a slot handler, per the canon body: the target pointer
/// resolves through the record's offset byte; when it exists and
/// differs from the current slot, a match test gates the dispatch.
/// The dispatch resolves the handler from the entries table at
/// table base + 0x9ac: the entry for the table byte at the computed
/// index (entries are 0x14 bytes, function pointer in the first
/// word), and the resolved handler is called with the five canon
/// arguments (current slot, slot address, address of the table
/// pointer field, the result holder, the m10 word). The result
/// float is returned either way.
#[allow(clippy::too_many_arguments)]
pub struct SlotSelf {
    pub m14: usize,
    pub m18: i32,
    pub m20: usize,
    /// Address of the table pointer field itself (the value canon
    /// passes as the dispatch's third argument).
    pub m20_addr: usize,
    /// The result holder pointer (the dispatch's fourth argument);
    /// `result` below is the float read back out of it.
    pub m0c: i32,
    pub result: f32,
    pub m10: i32,
}

pub fn invoke_slot_handler(
    arena: &[u8],
    record: usize,
    state: &SlotSelf,
    match_test: &mut dyn FnMut(usize, usize) -> bool,
    handler: &mut dyn FnMut(i32, usize, usize, usize, i32, i32),
) -> f32 {
    let m05 = arena[record + 5] as usize;
    let target = read_i32(arena, record + m05);
    let slot_addr = record + m05;
    if target != 0 && state.m14 != slot_addr {
        if match_test(state.m14, slot_addr) {
            let target_m0c = read_i32(arena, target as usize + 0x0c);
            let index = (((state.m18 + 0xd) << 5) + target_m0c) as usize;
            let code = arena[state.m20 + index];
            let entries_base = state.m20 + 0x9ac;
            let pfn = read_i32(arena, entries_base + code as usize * 0x14);
            handler(pfn, state.m14, slot_addr, state.m20_addr, state.m0c, state.m10);
        }
        return state.result;
    }
    state.result
}

/// Composes the contained shape's transform with the motion
/// transform and queries the AABB.
pub fn convex_get_aabb(
    motion_token: i32,
    compose: &mut dyn FnMut(i32) -> i32,
    get_aabb: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let tmp = compose(motion_token);
    get_aabb(tmp)
}

/// Sets the cylinder value fields: f14 takes the value; f2c and
/// f3c both take f10 plus the value.
pub fn cylinder_set_value(state: &mut (f32, f32, f32, f32), value: f32) {
    state.1 = value;
    state.2 = state.0 + value;
    state.3 = value + state.0;
}

/// The support-point dot product plus the stored offset: the
/// method fills the vector, the dot runs in the trace's lane
/// order (1, 0, 2).
pub fn get_dot_product_offset(
    arg: &[f32; 4],
    offset: f32,
    method: &mut dyn FnMut(&mut [f32; 4]),
) -> f32 {
    let mut v = [0.0f32; 4];
    method(&mut v);
    let dot = arg[1] * v[1] + arg[0] * v[0] + arg[2] * v[2];
    dot + offset
}

/// Collects a linked list's values in reverse: nodes with a
/// successor are gathered (the terminal node is excluded), then
/// written back-to-front up to capacity − 1, followed by the −1
/// terminator; returns the total written including the
/// terminator.
pub fn collect_values_reversed(values: &[i32], out: &mut [i32]) -> usize {
    let capacity = out.len() as i32;
    let entries: Vec<i32> = values[..values.len().saturating_sub(1)].to_vec();
    let mut count = entries.len() as i32;
    let mut written: i32 = 0;
    if count > 0 {
        let limit = capacity - 1;
        loop {
            if written >= limit {
                break;
            }
            count -= 1;
            out[written as usize] = entries[count as usize];
            written += 1;
            if count <= 0 {
                break;
            }
        }
    }
    out[written as usize] = -1;
    (written + 1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_block() {
        let mut out = [0i32; 6];
        init_chain_data(&mut out, 0x1000, 2);
        assert_eq!(out[4], 0x100c);
        assert_eq!(out[1], ((2 * 0x134 + 0x33) & -16) + 0x10);
        assert_eq!(out[2], 6);
        assert_eq!(out[5], 0xc);
    }

    #[test]
    fn reversed_collect() {
        let mut out = [0i32; 8];
        let n = collect_values_reversed(&[10, 20, 30, 99], &mut out);
        assert_eq!(n, 4);
        assert_eq!(&out[..4], &[30, 20, 10, -1]);
    }

    #[test]
    fn motion_state_final_store() {
        // The final store lands in the object's own storage: the word
        // at this+0x18 reads back as this+0xa0 after construction.
        let mut object = vec![0u8; 0x200];
        let this = 0x10usize;
        let mut base_calls: Vec<i32> = Vec::new();
        let mut tmp_calls: Vec<i32> = Vec::new();
        let mut swept_calls: Vec<(i32, i32)> = Vec::new();
        motion_state_construct(
            &mut object,
            this,
            7,
            0x200,
            &mut |a| base_calls.push(a),
            &mut |b| {
                tmp_calls.push(b);
                0x77
            },
            &mut |x, t| swept_calls.push((x, t)),
        );
        assert_eq!(base_calls, [7]);
        assert_eq!(tmp_calls, [0x200]);
        assert_eq!(swept_calls, [(0x230, 0x77)]);
        assert_eq!(read_i32(&object, this + 0x18), (this + 0xa0) as i32);
        // The stored value tracks `this`, it is not a constant pair.
        let mut object2 = vec![0u8; 0x200];
        motion_state_construct(
            &mut object2,
            0x40,
            1,
            2,
            &mut |_| {},
            &mut |_| 0,
            &mut |_, _| {},
        );
        assert_eq!(read_i32(&object2, 0x40 + 0x18), 0x40 + 0xa0);
    }

    #[test]
    fn slot_handler_dispatch() {
        fn put(arena: &mut [u8], off: usize, v: i32) {
            arena[off..off + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut arena = vec![0u8; 0x2000];
        let record = 0x100usize;
        arena[record + 5] = 0x20; // record offset byte
        put(&mut arena, record + 0x20, 0x400); // target pointer
        put(&mut arena, 0x400 + 0x0c, 3); // target's index word
        let m20 = 0x1000usize;
        // index = ((1 + 0xd) << 5) + 3 = 0x1c3; the code byte there is 2
        arena[m20 + 0x1c3] = 2;
        // entries at m20 + 0x9ac, 0x14 bytes each, pfn in the first word
        put(&mut arena, m20 + 0x9ac, 0x1111);
        put(&mut arena, m20 + 0x9ac + 0x14, 0x2222);
        put(&mut arena, m20 + 0x9ac + 2 * 0x14, 0xbeef);
        let state = SlotSelf {
            m14: 0x555,
            m18: 1,
            m20,
            m20_addr: 0x888,
            m0c: 0x999,
            result: 1.5,
            m10: 0x42,
        };
        let mut calls: Vec<(i32, usize, usize, usize, i32, i32)> = Vec::new();
        let out = invoke_slot_handler(
            &arena,
            record,
            &state,
            &mut |_, _| true,
            &mut |pfn, a1, a2, a3, a4, a5| calls.push((pfn, a1, a2, a3, a4, a5)),
        );
        assert_eq!(out, 1.5);
        // entries[code].pfn resolved, called with the five canon arguments
        assert_eq!(calls, [(0xbeef, 0x555, record + 0x20, 0x888, 0x999, 0x42)]);
        // A failed match test gates the dispatch off; result still returned.
        let mut calls2: Vec<(i32, usize, usize, usize, i32, i32)> = Vec::new();
        let out2 = invoke_slot_handler(
            &arena,
            record,
            &state,
            &mut |_, _| false,
            &mut |pfn, a1, a2, a3, a4, a5| calls2.push((pfn, a1, a2, a3, a4, a5)),
        );
        assert_eq!(out2, 1.5);
        assert!(calls2.is_empty());
    }

    #[test]
    fn key_walk() {
        // one triangle subpart with 2 triangles, no shape subparts:
        // from key 0 the next is terminal 1 (key 1) when not degenerate
        let mut deg = |_: u32| false;
        assert_eq!(find_next_nondegenerate_key(0, 8, &[2], &[], &mut deg), 1);
    }
}
