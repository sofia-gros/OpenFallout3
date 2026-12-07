//! NB6 segment A drafts, physics side: extended pair results, the
//! heightfield hit collection, constraint cloning, contact
//! reporting, hinge limits, broadphase border helpers, the action
//! entity setter and assorted forwarders. Unported callees are
//! seam closures; byte-level canon accesses use explicit offsets
//! on slices.

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(bytes[off..off + 2].try_into().unwrap())
}

/// An extended-object slot: record token and the unk08 word.
#[derive(Clone, Copy, Default)]
pub struct ExtSlot {
    pub record: i32,
    pub unk08: i32,
}

/// Computes the extended pair result, per the ledger trace: for
/// each flagged side, a new node record is built (value = record's
/// base + accessor + 0.002) and an extended object wrapping the old
/// slot is installed; the pair evaluation runs; then each replaced
/// slot's new record is released and the old object restored.
pub fn compute_extended_result(
    slots: &mut [ExtSlot; 2],
    copies: [i32; 6],
    flags: u8,
    record_base: &mut dyn FnMut(i32) -> f32,
    record_val: &mut dyn FnMut(i32) -> f32,
    make_node: &mut dyn FnMut(i32, f32) -> i32,
    evaluate: &mut dyn FnMut([i32; 6], i32, i32) -> f32,
    remove_ref: &mut dyn FnMut(i32),
) -> f32 {
    let mut extended = [ExtSlot::default(); 2];
    let mut old: [Option<ExtSlot>; 2] = [None, None];
    for i in 0..2 {
        if flags & (1 << i) != 0 {
            let record = slots[i].record;
            let val = record_base(record) + record_val(record) + 0.002;
            let node = make_node(record, val);
            extended[i] = ExtSlot { record: node, unk08: slots[i].unk08 };
            old[i] = Some(slots[i]);
            slots[i] = extended[i];
        }
    }
    let result = evaluate(copies, slots[0].record, slots[1].record);
    for i in 0..2 {
        if let Some(saved) = old[i] {
            remove_ref(slots[i].record);
            slots[i] = saved;
        }
    }
    result
}

/// Computes the transform AABB into a scratch buffer and collects
/// the hits from it.
pub fn process_buffer(
    a: i32,
    b: i32,
    c: f32,
    d: i32,
    compute_aabb: &mut dyn FnMut(i32, i32, f32) -> [f32; 8],
    collect: &mut dyn FnMut([f32; 8], i32),
) {
    let buffer = compute_aabb(a, b, c);
    collect(buffer, d);
}

/// Collects heightfield triangle hits for an AABB, per the ledger
/// trace: the query box expands by the shape radius, converts to
/// integer cell coordinates (clipped), rejects fully-outside
/// ranges, clamps the range, then pushes both triangle keys per
/// cell — with the optional AABB rejection test sampling heights
/// over the range plus its far border and rolling the hits back
/// when the box is entirely above or below the field.
#[allow(clippy::too_many_arguments)]
pub fn collect_heightfield_hits(
    aabb_min: [f32; 4],
    aabb_max: [f32; 4],
    radius: f32,
    x_res: u32,
    z_res: u32,
    want_rejection: bool,
    convert: &mut dyn FnMut([f32; 4]) -> [u16; 4],
    height_at: &mut dyn FnMut(u32, u32) -> f32,
    hits: &mut Vec<u32>,
) {
    let mut lo = [0.0f32; 4];
    let mut hi = [0.0f32; 4];
    for i in 0..4 {
        hi[i] = aabb_max[i] + radius;
        lo[i] = aabb_min[i] - radius;
    }
    let out_lo = convert(lo);
    let mut min_x = out_lo[0] as u32;
    let mut min_z = out_lo[2] as u32;
    let out_hi = convert(hi);
    let mut max_x = out_hi[0] as u32;
    let mut max_z = out_hi[2] as u32;
    if min_x >= x_res - 1 && max_x >= x_res - 1 {
        return;
    }
    if min_z >= z_res - 1 && max_z >= z_res - 1 {
        return;
    }
    if min_x >= x_res - 1 {
        min_x = 0;
    }
    if min_z >= z_res - 1 {
        min_z = 0;
    }
    if max_x >= x_res - 1 {
        max_x = x_res - 2;
    }
    if max_z >= z_res - 1 {
        max_z = z_res - 2;
    }
    let initial_size = hits.len();
    if want_rejection {
        let mut above = true;
        let mut below = true;
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                hits.push((z << 16) + (x << 1));
                hits.push(((z << 16) + (x << 1)) | 1);
                if above || below {
                    let height = height_at(x, z);
                    if lo[1] < height {
                        above = false;
                    }
                    if hi[1] > height {
                        below = false;
                    }
                }
            }
        }
        if above || below {
            for x in min_x..=(max_x + 1) {
                let height = height_at(x, max_z + 1);
                if lo[1] < height {
                    above = false;
                }
                if hi[1] > height {
                    below = false;
                }
            }
            for z in min_z..=(max_z + 1) {
                let height = height_at(max_x + 1, z);
                if lo[1] < height {
                    above = false;
                }
                if hi[1] > height {
                    below = false;
                }
            }
        }
        if above || below {
            hits.truncate(initial_size);
        }
    } else {
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                hits.push((z << 16) + (x << 1));
                hits.push(((z << 16) + (x << 1)) | 1);
            }
        }
    }
}

/// Clones a constraint instance from its source data: type 7
/// builds the large clone, type 2 the small clone, types 18/19
/// retain and return the source, anything else yields nothing.
/// Built clones are wrapped in a fresh instance (which takes over
/// the clone's reference).
pub fn clone_instance_from_source(
    data_type: i32,
    size_and_flags: i32,
    make_large: &mut dyn FnMut() -> i32,
    make_small: &mut dyn FnMut() -> i32,
    retain_source: &mut dyn FnMut(),
    wrap: &mut dyn FnMut(i32) -> i32,
    remove_ref: &mut dyn FnMut(i32),
) -> Option<i32> {
    let clone = match data_type {
        7 => make_large(),
        2 => make_small(),
        18 | 19 => {
            if size_and_flags != 0 {
                retain_source();
            }
            return Some(-1);
        }
        _ => return None,
    };
    let wrapped = wrap(clone);
    remove_ref(clone);
    Some(wrapped)
}

/// Whether a ragdoll constraint type is supported (0, 1, 2, 6, 7,
/// 8); unsupported types optionally report the canon error message.
pub fn is_supported_ragdoll_constraint(
    get_type: &mut dyn FnMut() -> i32,
    report_error: bool,
    report: &mut dyn FnMut(&str),
) -> bool {
    let val = get_type();
    match val {
        0 | 1 | 2 | 6 | 7 | 8 => true,
        _ => {
            if report_error {
                report("Unsupported type of constraint in rag doll");
            }
            false
        }
    }
}

/// Builds a filtered collector over the filter value and forwards
/// with the first two arguments swapped.
pub fn collect_filtered_events(a: i32, b: i32, input: i32, filter: i32, forward: &mut dyn FnMut(i32, i32, i32, i32)) {
    forward(b, a, input, filter);
}

/// Builds a local collector record (a global table token in the
/// second word, the fourth argument in the third) and forwards the
/// first two arguments swapped, with the count.
pub fn flip_and_dispatch_collector(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    table_token: u32,
    call: &mut dyn FnMut(i32, i32, i32, (u32, i32)),
) {
    let local = (table_token, arg4);
    call(arg2, arg1, arg3, local);
}

/// The assembled contact record.
#[derive(Clone, Copy, Default)]
pub struct ContactRecord {
    pub flags: u16,
    pub unk004: i32,
    pub entity_a: i32,
    pub entity_b: i32,
    pub owner: i32,
    pub state: u32,
}

/// Reports a contact: the record is assembled and sent to the
/// world, then to each entity whose listener word (at +0x1f4) is
/// nonzero.
pub fn notify_contact(
    entity_a: (i32, u16),
    entity_b: (i32, u16),
    owner: i32,
    flags: u16,
    state: u32,
    world_call: &mut dyn FnMut(&ContactRecord),
    entity_call: &mut dyn FnMut(i32, &ContactRecord),
) {
    let contact = ContactRecord {
        flags,
        unk004: 0,
        entity_a: entity_a.0,
        entity_b: entity_b.0,
        owner,
        state,
    };
    world_call(&contact);
    if entity_a.1 != 0 {
        entity_call(entity_a.0, &contact);
    }
    if entity_b.1 != 0 {
        entity_call(entity_b.0, &contact);
    }
}

/// Creates a factory element: both sources' adjusted data, a
/// 0x1c-byte allocation (granularity 0x22), the size stamp and the
/// element init with the factory's value.
pub fn create_element(
    value_at_0c: i32,
    adjusted_a: &mut dyn FnMut() -> i32,
    adjusted_b: &mut dyn FnMut() -> i32,
    alloc: &mut dyn FnMut(i32, i32) -> i32,
    init: &mut dyn FnMut(i32, i32, i32, i32),
) -> (i32, i32) {
    let first = adjusted_a();
    let second = adjusted_b();
    let element = alloc(0x1c, 0x22);
    init(element, value_at_0c, first, second);
    (element, 0x1c)
}

/// Processes a shape pair, per the canon body: the remaining
/// count gates the call (post-decrement: a nonzero count consumes
/// the call). The min of the two parts' counts (at +0x96) becomes
/// the new remaining count; the work record's scratch indices are
/// zeroed; listeners are notified and each part with a nonzero
/// listener word (at +0x1f4) is processed.
#[allow(clippy::too_many_arguments)]
pub fn process_shape_pair(
    arena: &[u8],
    shape_a: usize,
    shape_b: usize,
    sub_off_a: usize,
    sub_off_b: usize,
    range_len_bytes: usize,
    remaining: &mut i32,
    notify: &mut dyn FnMut(i32),
    process_part: &mut dyn FnMut(usize, i32),
) -> Vec<i32> {
    let old = *remaining;
    *remaining -= 1;
    if old != 0 {
        return Vec::new();
    }
    let part_a = shape_a + sub_off_a;
    let part_b = shape_b + sub_off_b;
    let count_b = read_u16(arena, part_b + 0x96);
    let count_a = read_u16(arena, part_a + 0x96);
    let next = if count_a < count_b { count_a } else { count_b };
    *remaining = next as i32;
    let entries = (range_len_bytes as i32) / 48;
    let scratch = vec![0i32; entries.max(0) as usize];
    notify(entries);
    if read_u16(arena, part_a + 0x1f4) != 0 {
        process_part(part_a, entries);
    }
    if read_u16(arena, part_b + 0x1f4) != 0 {
        process_part(part_b, entries);
    }
    scratch
}

/// The hinge limits defaults: max angle 3, min angle 28 (the
/// record's float fields take the integer values).
pub fn init_hinge_limits() -> (f32, f32) {
    (3.0, 28.0)
}

/// Dispatches an item by the dispatcher mode: modes 0 and 1 call
/// the target's fixed dispatch (7, 1, 0); mode 2 goes through the
/// owner.
pub fn dispatch_item_by_mode(mode: i32, target_call: &mut dyn FnMut(i32, i32, i32), owner_call: &mut dyn FnMut()) {
    match mode {
        0 | 1 => target_call(7, 1, 0),
        2 => owner_call(),
        _ => {}
    }
}

/// Releases the allocator owner's entries: the manager clears the
/// entry list, each of the six entries is reset and released and
/// nulled, the collection drops the manager, and the manager
/// pointer clears.
pub fn release_entries(
    has_manager: bool,
    entries: &mut [i32; 6],
    manager_clear: &mut dyn FnMut(),
    item_reset: &mut dyn FnMut(i32),
    item_release: &mut dyn FnMut(i32),
    collection_remove: &mut dyn FnMut(),
) -> bool {
    if has_manager {
        manager_clear();
        for i in 0..6 {
            item_reset(entries[i]);
            item_release(entries[i]);
            entries[i] = 0;
        }
        collection_remove();
        return false;
    }
    true
}

/// Flushes deferred entities: a nonzero dispatch byte sets the
/// busy flag and flushes through the source (clearing the flag
/// when nothing remains); otherwise every deferred entity is
/// finished and released, the flag clears, the count zeroes and
/// the workspace resets (0x500 bytes).
pub fn flush_deferred_entities(
    state: &mut (u32, i32),
    dispatch_byte: u8,
    deferred: &[i32],
    flush: &mut dyn FnMut(),
    finish: &mut dyn FnMut(i32),
    release: &mut dyn FnMut(i32),
    reset: &mut dyn FnMut(i32),
) {
    if dispatch_byte != 0 {
        state.0 |= 1;
        flush();
        if state.1 == 0 {
            state.0 &= !1;
        }
    } else {
        for &entity in deferred {
            finish(entity);
            release(entity);
        }
        state.0 &= !1;
        state.1 = 0;
        reset(0x500);
    }
}

/// A heightfield element record.
#[derive(Clone, Copy, Default)]
pub struct MinElem {
    pub v00: [f32; 4],
    pub f10: f32,
    pub i14: i32,
    pub idx40: usize,
}

/// Updates the running minimum element: when the candidate's f10
/// beats the current minimum, the destination element takes the
/// candidate's vector, f10 and i14, its current slot is marked
/// -1, and the dirty byte is set.
pub fn update_min_value(
    current_min: &mut f32,
    dst: &mut MinElem,
    dst_slots: &mut [i32],
    candidate: &MinElem,
    dirty: &mut u8,
) {
    if candidate.f10 < *current_min {
        *current_min = candidate.f10;
        dst.v00 = candidate.v00;
        dst.f10 = candidate.f10;
        dst.i14 = candidate.i14;
        dst_slots[dst.idx40] = -1;
        *dirty = 1;
    }
}

/// Sets a unary action's entity: the old entity is removed from
/// the world (when present), released and cleared; the new entity
/// is stored, retained, and added to the world (when present).
pub fn set_action_entity(
    entity: &mut Option<i32>,
    new_entity: i32,
    has_world: bool,
    remove_from_world: &mut dyn FnMut(i32),
    remove_ref: &mut dyn FnMut(i32),
    retain: &mut dyn FnMut(i32),
    add_to_world: &mut dyn FnMut(i32),
) {
    if let Some(old) = *entity {
        if has_world {
            remove_from_world(old);
        }
        remove_ref(old);
        *entity = None;
    }
    *entity = Some(new_entity);
    retain(new_entity);
    if has_world {
        add_to_world(new_entity);
    }
}

/// Dispatches a collision pair through the dispatcher quality
/// grid: both collidables' indices (at +0x1a) select a quality
/// byte; a nonzero quality installs its quality info and fires
/// the pair callback.
pub fn dispatch_collision_pair(
    arena: &[u8],
    world: usize,
    coll_a: usize,
    coll_b: usize,
    quality: &mut dyn FnMut(u16, u16) -> i8,
    quality_info: &mut dyn FnMut(i8) -> i32,
    set_info: &mut dyn FnMut(i32, i32),
    call: &mut dyn FnMut(usize, usize, i32),
) {
    let input = read_i32(arena, world + 0x6c);
    let ui_a = read_u16(arena, coll_a + 0x1a);
    let ui_b = read_u16(arena, coll_b + 0x1a);
    let q = quality(ui_a, ui_b);
    if q != 0 {
        let info = quality_info(q);
        set_info(input, info);
        call(coll_a, coll_b, input);
    }
}

/// Processes a handle pair: the pair's agent is looked up and,
/// when present, processed.
pub fn process_handle_pair(
    coll_a: i32,
    coll_b: i32,
    find: &mut dyn FnMut(i32, i32) -> Option<i32>,
    process: &mut dyn FnMut(i32),
) {
    if let Some(agent) = find(coll_a, coll_b) {
        process(agent);
    }
}

/// Dispatches a pair by type, per the canon body: two type-3
/// shapes do nothing; a type-3 side's dispatcher (base + the
/// signed byte at base+0x10) is called with the other side's base.
pub fn dispatch_pair_by_type(
    arena: &[u8],
    a: (u8, usize, i32),
    b: (u8, usize, i32),
    call: &mut dyn FnMut(usize, usize),
) {
    if a.0 == 3 && b.0 == 3 {
        return;
    }
    let base_a = (a.1 as i32 + a.2) as usize;
    let base_b = (b.1 as i32 + b.2) as usize;
    if a.0 == 3 {
        let disp = (base_a as i32 + arena[base_a + 0x10] as i8 as i32) as usize;
        call(disp, base_b);
    }
    if b.0 == 3 {
        let disp = (base_b as i32 + arena[base_b + 0x10] as i8 as i32) as usize;
        call(disp, base_a);
    }
}

/// Clamped arcsine: magnitudes at or above 1 yield ±pi/2 by the
/// original's sign, otherwise the plain arcsine.
pub fn clamp_asin(angle: f32) -> f32 {
    let original = angle;
    if angle.abs() >= 1.0 {
        if original > 0.0 {
            1.5707963705062866
        } else {
            -1.5707963705062866
        }
    } else {
        original.asin()
    }
}

/// Counts a container's children through the first/next key walk.
pub fn count_children(first: &mut dyn FnMut() -> i32, next: &mut dyn FnMut(i32) -> i32) -> i32 {
    let mut count = 0;
    let mut child = first();
    while child != -1 {
        count += 1;
        child = next(child);
    }
    count
}

/// Whether all twelve transform values are finite, skipping the
/// two homogeneous components (indices 3 and 11).
pub fn qs_has_finite_values(values: &[f32; 12]) -> bool {
    for index in 0..12 {
        if index != 3 && index != 11 {
            if (values[index].to_bits() & 0x7f80_0000) == 0x7f80_0000 {
                return false;
            }
        }
    }
    true
}

/// Forwards to the dispatcher's fourth virtual with the first two
/// arguments (the third is dropped).
pub fn dispatch_to_v04(first: i32, second: i32, call: &mut dyn FnMut(i32, i32) -> i32) -> i32 {
    call(first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asin_clamps() {
        assert_eq!(clamp_asin(2.0), 1.5707963705062866);
        assert_eq!(clamp_asin(-2.0), -1.5707963705062866);
        assert!((clamp_asin(0.5) - 0.5235988).abs() < 1e-6);
    }

    #[test]
    fn finite_skips() {
        let mut v = [1.0f32; 12];
        assert!(qs_has_finite_values(&v));
        v[3] = f32::INFINITY;
        assert!(qs_has_finite_values(&v));
        v[4] = f32::INFINITY;
        assert!(!qs_has_finite_values(&v));
    }
}
