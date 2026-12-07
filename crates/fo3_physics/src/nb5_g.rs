//! NB5 segment D drafts, physics side: geometry building, group
//! filters, contact init, MOPP mediator items, the simulation time
//! clamp, the linear-cast collector setup, gsk manifold sets, the
//! MOPP stack growth and the reflection class stream writer.
//! Unported callees are seam closures; byte-level canon accesses
//! use explicit offsets on slices.

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(bytes[off..off + 2].try_into().unwrap())
}

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn read_usize(bytes: &[u8], off: usize) -> usize {
    read_i32(bytes, off) as usize
}

/// Subtracts a value from the w component of every element.
pub fn subtract_from_w(elements: &mut [[f32; 4]], val: f32) {
    for e in elements.iter_mut() {
        e[3] -= val;
    }
}

/// Builds collision geometry from a shape: gathers the shape's
/// vertices; when any exist, builds through the strided view,
/// otherwise zeroes the geometry counts. The vertex buffer is
/// released when its capacity is heap-owned.
pub fn build_geometry_from_shape(
    gather: &mut dyn FnMut() -> (i32, u32, i32),
    build_strided: &mut dyn FnMut(i32) -> i32,
    free_buffer: &mut dyn FnMut(i32, usize),
) -> (i32, i32) {
    let (count, cap_flags, data_token) = gather();
    let geometry;
    if count > 0 {
        let triangles = build_strided(count);
        geometry = (triangles, count);
    } else {
        geometry = (0, 0);
    }
    if cap_flags & 0x8000_0000 == 0 {
        let n = (cap_flags & 0x3fff_ffff) as usize;
        free_buffer(data_token, n * 16);
    }
    geometry
}

/// Group collision filter: same-system pairs use the subsystem bit
/// tests (either direction suppresses), others fall to the group
/// mask table.
pub fn group_should_collide(masks: &[u32; 32], info_a: u32, info_b: u32) -> bool {
    if ((info_a ^ info_b) & 0xffff_0000) == 0 && (info_a & 0xffff_0000) != 0 {
        if (((info_b >> 5) ^ info_a) & 0x3e0) == 0 {
            return false;
        }
        if (((info_a >> 5) ^ info_b) & 0x3e0) == 0 {
            return false;
        }
        return true;
    }
    (masks[(info_a & 0x1f) as usize] & (1u32 << (info_b & 0x1f))) != 0
}

/// Clears cross bits in the 32 mask words starting at the filter's
/// mask block: a set bit in either mask clears the other mask's bits
/// from that word.
pub fn clear_masked_bits(masks: &mut [u32; 32], mask_a: u32, mask_b: u32) {
    for i in 0..32 {
        let bit = 1u32 << i;
        if mask_a & bit != 0 {
            masks[i] &= !mask_b;
        }
        if mask_b & bit != 0 {
            masks[i] &= !mask_a;
        }
    }
}

/// Forwards all six arguments to the sub-object's virtual at the
/// fixed slot.
pub fn forward_to_vf44(call: &mut dyn FnMut(i32, f32, i32, i32, i32, i32), a: i32, b: f32, c: i32, d: i32, e: i32, f: i32) {
    call(a, b, c, d, e, f);
}

/// The initialized contact record's scalar fields.
#[derive(Clone, Copy, Default)]
pub struct ContactState {
    pub state06: i32,
    pub unk08: i32,
    pub table: u32,
    pub first0c: usize,
    pub unk10: i32,
    pub unk12: i32,
    pub cache_mode: i32,
    pub data_mode: i32,
    pub active_index: u16,
}

/// Initializes a contact record, per the ledger trace: flags and
/// table first, cache/data setup calls, pointer stores, mode
/// clears, then the active index resolved through the two-level
/// table in the first object's arena (base pointer at +0x74, signed
/// entry byte at base+0x1bb0+idx1*10+idx2, index word at
/// base+0x1c58+(entry<<6)).
pub fn init_contact(
    arena: &[u8],
    first: usize,
    second: usize,
    third: usize,
    table_token: u32,
    cache_init: &mut dyn FnMut(usize, usize),
    data_setup: &mut dyn FnMut(i32),
    set_active: &mut dyn FnMut(u16),
) -> ContactState {
    let mut state = ContactState {
        state06: 1,
        unk08: 0,
        table: table_token,
        ..Default::default()
    };
    cache_init(second, third);
    data_setup(1);
    state.first0c = first;
    state.unk12 = 0;
    state.unk10 = 0;
    state.cache_mode = 0;
    state.data_mode = 0;
    let base = read_usize(arena, first + 0x74);
    let idx1 = read_u16(arena, second + 0x2a) as usize;
    let idx2 = read_u16(arena, third + 0x2a) as usize;
    let entry = arena[base + 0x1bb0 + idx1 * 10 + idx2] as i8;
    let active_index = read_u16(arena, base + 0x1c58 + ((entry as usize) << 6));
    state.active_index = active_index;
    set_active(active_index);
    state
}

/// The constrained-system filter: a child filter veto applies
/// first; missing bodies pass; otherwise the lower-valued entity's
/// constraint list is scanned — a constraint of non-11 type linking
/// to the other entity suppresses the pair.
pub fn constraint_collision_filter(
    body_a: Option<i32>,
    body_b: Option<i32>,
    child_enabled: Option<bool>,
    entity_value: &mut dyn FnMut(i32) -> i32,
    constraint_at: &mut dyn FnMut(i32, i32) -> Option<(i32, i32, i32)>,
) -> bool {
    if let Some(enabled) = child_enabled {
        if !enabled {
            return false;
        }
    }
    let (a, b) = match (body_a, body_b) {
        (Some(a), Some(b)) => (a, b),
        _ => return true,
    };
    let swap = entity_value(a) > entity_value(b);
    let (entity_a, entity_b) = if swap { (b, a) } else { (a, b) };
    let num = entity_value(entity_a);
    for i in 0..num {
        if let Some((data_type, ea, eb)) = constraint_at(entity_a, i) {
            if data_type != 11 && (ea == entity_b || eb == entity_b) {
                return false;
            }
        }
    }
    true
}

/// Evaluates a constraint filter delegate: no delegate passes;
/// otherwise the delegate's pointed result decides.
pub fn constraint_filter_evaluate(
    has_delegate: bool,
    evaluate: &mut dyn FnMut(i32, i32, i32, i32, i32) -> i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
) -> bool {
    !has_delegate || evaluate(a5, a1, a2, a3, a4) != 0
}

/// Stores zero and reports success.
pub fn init_int_to_zero(value: &mut i32) -> i32 {
    *value = 0;
    1
}

/// Copies five pointer words.
pub fn copy_five_pointers(src: &[u32; 5], dst: &mut [u32; 5]) {
    *dst = *src;
}

/// Iterates the manager's items: for each, item kinds 1, 2, 4, 5,
/// 7, 12 and 13 compute axis ranges; the cursor advances each round
/// until the count is exhausted.
pub fn mopp_process_items(
    first: i32,
    second: i32,
    count: &mut dyn FnMut() -> i32,
    begin: &mut dyn FnMut() -> i32,
    item_kind: &mut dyn FnMut(i32) -> i32,
    next: &mut dyn FnMut(i32) -> i32,
    compute: &mut dyn FnMut(i32, i32, i32),
) {
    let total = count();
    let mut cursor = begin();
    if total > 0 {
        let mut remaining = total;
        loop {
            let kind = item_kind(cursor);
            match kind {
                1 | 2 | 4 | 5 | 7 | 12 | 13 => compute(cursor, first, second),
                _ => {}
            }
            cursor = next(cursor);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// Writes the bv-tree agent to a stream: header record, the pointer
/// array block when heap-owned, and one record per live entry.
pub fn bv_tree_write_to_stream(
    flags: u32,
    entry_values: &[i32],
    elem_size: i32,
    header: &mut dyn FnMut(),
    write_array: &mut dyn FnMut(i32, i32),
    write_entry: &mut dyn FnMut(i32),
) {
    header();
    if flags & 0x8000_0000 == 0 {
        write_array(entry_values.len() as i32 * elem_size, (flags & 0x3fff_ffff) as i32 * elem_size);
    }
    for &v in entry_values {
        if v != 0 {
            write_entry(v);
        }
    }
}

/// Simulation time clamped to the frame marker: a marker within
/// the snap epsilon of the simulation time snaps to it; a missing
/// marker yields the simulation time; otherwise the earlier of the
/// two wins.
#[derive(Clone, Copy, Default)]
pub struct SimTimes {
    pub frame_marker: f32,
    pub simulation: f32,
    pub snap: f32,
}

pub fn get_clamped_simulation_time(sim: &mut SimTimes) -> f32 {
    if sim.frame_marker != -1.0 {
        if (sim.frame_marker - sim.simulation).abs() < sim.snap {
            sim.frame_marker = sim.simulation;
        }
    }
    if sim.frame_marker == -1.0 {
        sim.simulation
    } else if sim.simulation < sim.frame_marker {
        sim.simulation
    } else {
        sim.frame_marker
    }
}

/// Sets up a linear-cast collection, per the ledger trace:
/// collector fields reset, the input takes the dispatcher's first
/// agent's contact ids and the type's create function, the cast
/// runs, then the manager flag decides the state — and only a
/// non-default state with heap collector storage falls through to
/// the penetration query.
pub struct LinearCastState {
    pub early_out: f32,
    pub hit_count: i32,
    pub uses_heap_storage: bool,
    pub contact_ids: i32,
    pub create_func: i32,
    pub manager_state: i32,
}

pub fn collect_linear_cast(
    early_out_distance: f32,
    agent0_ids: i32,
    create_func: i32,
    run_cast: &mut dyn FnMut(),
    manager_flag: &mut dyn FnMut() -> bool,
    get_penetrations: &mut dyn FnMut(),
) -> LinearCastState {
    let mut state = LinearCastState {
        early_out: early_out_distance,
        hit_count: 0,
        uses_heap_storage: false,
        contact_ids: agent0_ids,
        create_func,
        manager_state: 0,
    };
    run_cast();
    if !manager_flag() {
        state.manager_state = 1;
    }
    if state.manager_state != 1 && state.uses_heap_storage {
        get_penetrations();
    }
    state
}

/// One gsk manifold set entry: id counts and four id offsets.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct ManifoldEntry {
    pub num_a: i32,
    pub num_b: i32,
    pub offs: [i32; 4],
}

/// A lookup key of the same shape.
#[derive(Clone, Copy, Default)]
pub struct ManifoldKey {
    pub num_a: i32,
    pub num_b: i32,
    pub ids: [i32; 4],
}

/// Finds a set entry matching the key (counts and resolved ids);
/// promotes it to the front and reports success. When the key has
/// a singleton side, entries matching that singleton are cleared
/// instead.
pub fn find_and_promote_entry(
    entries: &mut [ManifoldEntry],
    key: &ManifoldKey,
    id_of: &mut dyn FnMut(i32) -> i32,
) -> bool {
    for i in 0..entries.len() {
        let entry = entries[i];
        if key.num_a == entry.num_a && key.num_b == entry.num_b {
            let id_count = key.num_a + key.num_b;
            if key.ids[0] == id_of(entry.offs[0])
                && key.ids[1] == id_of(entry.offs[1])
                && (id_count <= 2 || key.ids[2] == id_of(entry.offs[2]))
                && (id_count <= 3 || key.ids[3] == id_of(entry.offs[3]))
            {
                if i > 0 {
                    entries.swap(i, 0);
                }
                return true;
            }
        }
    }
    if key.num_a == 1 || key.num_b == 1 {
        for entry in entries.iter_mut() {
            if key.num_a == 1 && entry.num_a == 1 && id_of(entry.offs[0]) == key.ids[0] {
                entry.num_a = 0;
                entry.num_b = 0;
                return false;
            }
            if key.num_b == 1 && entry.num_b == 1 && id_of(entry.offs[entry.num_a as usize]) == key.ids[key.num_a as usize] {
                entry.num_a = 0;
                entry.num_b = 0;
                return false;
            }
        }
    }
    false
}

/// Releases every live entry id (0xffff is the empty marker) and
/// zeroes the set header.
pub fn release_all_entries(
    ids: &[u16],
    release: &mut dyn FnMut(u16),
) -> (i32, i32, i32) {
    for &id in ids {
        if id != 0xffff {
            release(id);
        }
    }
    (0, 0, 0)
}

/// Doubles the MOPP assembler stack buffer: the new buffer's first
/// half is filled with 0xcd bytes, the old contents land in the
/// second half, and the old buffer is freed.
pub fn grow_buffer(
    buffer: &mut Vec<u8>,
    cursor: &mut usize,
    alloc: &mut dyn FnMut(usize) -> Vec<u8>,
    free: &mut dyn FnMut(),
) {
    let new_capacity = *cursor * 2;
    let mut new_buffer = alloc(new_capacity);
    for i in 0..*cursor {
        new_buffer[i] = 0xcd;
    }
    new_buffer[*cursor..*cursor + buffer.len().min(*cursor)]
        .copy_from_slice(&buffer[..buffer.len().min(*cursor)]);
    free();
    *cursor *= 2;
    *buffer = new_buffer;
}

/// One reflection member record.
#[derive(Clone, Copy, Default)]
pub struct MemberInfo {
    pub name: i32,
    pub type_: u16,
    pub subtype: u16,
    pub array_size: u16,
    pub flags: u16,
    pub has_class: bool,
    pub class_enum: bool,
}

/// Writes a class record to the stream: interface count, each enum,
/// enum count, then each member — with the array-type flag fixup
/// (subtype width folded into the flags), the 0x400 indirection
/// swap, parent class records written first, and the class enum —
/// then the member count and the stream close.
#[allow(clippy::too_many_arguments)]
pub fn class_write_to_stream(
    num_interfaces: i32,
    num_enums: i32,
    enums: &[i32],
    members: &[MemberInfo],
    type_width: &mut dyn FnMut(u16) -> u16,
    write_enum: &mut dyn FnMut(i32),
    write_parent: &mut dyn FnMut(i32),
    write_class_enum: &mut dyn FnMut(i32),
    write_int: &mut dyn FnMut(i32),
    write_name: &mut dyn FnMut(i32),
    write_u16: &mut dyn FnMut(u16),
    close: &mut dyn FnMut(),
) {
    write_int(num_interfaces);
    for &e in enums {
        write_enum(e);
    }
    write_int(num_enums);
    for member in members {
        let mut info = *member;
        if info.type_ == 0x18 || info.type_ == 0x1f {
            let width = type_width(info.subtype);
            info.flags ^= width * 8;
            info.subtype = 0;
        }
        let mut alt_type = 0u16;
        if info.flags & 0x400 != 0 {
            info.flags ^= 0x400;
            if info.subtype != 0 {
                alt_type = info.subtype;
            }
            info.subtype = info.type_;
            info.type_ = 0x13;
        }
        if info.has_class && member.type_ != 0x14 && member.subtype != 0x14 {
            write_parent(member.name);
        }
        if info.class_enum {
            write_class_enum(member.name);
        }
        write_name(info.name);
        write_u16(info.type_);
        write_u16(info.subtype);
        if alt_type != 0 {
            write_u16(alt_type);
        }
        write_u16(info.array_size);
        write_u16(info.flags);
    }
    write_int(members.len() as i32);
    close();
}

/// Stores typed data into a variant when the type's element count
/// fits the 0x40-byte inline buffer: the type token is stored and
/// the bytes copied; otherwise nothing changes and 1 is returned.
pub fn variant_set_data(
    stored_type: &mut i32,
    type_token: i32,
    elem_count: u16,
    copy: &mut dyn FnMut(i32),
) -> i32 {
    if elem_count <= 0x40 {
        *stored_type = type_token;
        copy(elem_count as i32);
        return 0;
    }
    1
}

/// One alignment member: type, subtype, flags and child members
/// for struct types.
pub struct AlignMember {
    pub type_: i32,
    pub subtype: i32,
    pub flags: i32,
    pub children: Vec<AlignMember>,
}

/// Computes a member's alignment: enum/flags types defer to their
/// subtype; struct types take the largest child alignment (at
/// least 1); other types read the native property table. The
/// explicit 8/16 alignment flags raise the result when larger.
pub fn get_alignment(
    member: &AlignMember,
    enum_type: i32,
    flags_type: i32,
    struct_type: i32,
    native_align: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let mut ty = member.type_;
    if ty == enum_type || ty == flags_type {
        ty = member.subtype;
    }
    let mut align;
    if ty == struct_type {
        let mut struct_align = 1;
        for child in &member.children {
            let child_align = get_alignment(child, enum_type, flags_type, struct_type, native_align);
            if child_align > struct_align {
                struct_align = child_align;
            }
        }
        align = struct_align;
    } else {
        align = native_align(ty);
    }
    if member.flags & 0x300 != 0 {
        let required = if (member.flags >> 8) & 1 != 0 { 16 } else { 8 };
        if required > align {
            align = required;
        }
    }
    align
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_filter_paths() {
        let mut masks = [0u32; 32];
        masks[3] = 1 << 5;
        assert!(group_should_collide(&masks, 3, 5));
        assert!(!group_should_collide(&masks, 3, 4));
        // same system, subsystem bits suppress
        let a = 0x0001_0000u32;
        let b = 0x0001_0000u32 | (0 << 5);
        assert!(!group_should_collide(&masks, a, b));
    }

    #[test]
    fn sim_clamp() {
        let mut sim = SimTimes { frame_marker: -1.0, simulation: 2.0, snap: 0.1 };
        assert_eq!(get_clamped_simulation_time(&mut sim), 2.0);
        let mut sim2 = SimTimes { frame_marker: 1.5, simulation: 2.0, snap: 0.1 };
        assert_eq!(get_clamped_simulation_time(&mut sim2), 1.5);
    }
}
