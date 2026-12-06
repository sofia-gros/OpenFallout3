//! Fourth group of the 005e0000 block: the cover comparator, the
//! initial-state construction, the reserve wrapper, the location
//! load, the pair-set body, the grow wrapper, the location copy, and
//! the slot counter.

use crate::wv_b15_m1::{array_reserve, ArrayHeader};
use crate::wv_b15_m2::{grow_slot, ReadCursor};

/// A cover sort item: score and angle decide the order.
#[derive(Clone, Copy)]
pub struct CoverItem {
    pub score: f32,
    pub angle: f32,
}

/// 0x005f11b0: cover comparator: an item is in range when its angle
/// is strictly between -64 and 180. In-range sorts before
/// out-of-range; within a class, the score decides; ties return 0.
pub fn cover_compare(a: &CoverItem, b: &CoverItem) -> i32 {
    let first_in = a.angle > -64.0 && a.angle < 180.0;
    let right_in = b.angle > -64.0 && b.angle < 180.0;
    if first_in && !right_in {
        return -1;
    }
    if !first_in && right_in {
        return 1;
    }
    if a.score < b.score {
        return -1;
    }
    if a.score > b.score {
        return 1;
    }
    0
}

/// The initial state built by the construction body.
pub struct InitialState {
    pub first: [f32; 3],
    pub second: [f32; 3],
    pub distance: f32,
    pub scale: f32,
    pub table: u64,
    pub fields: [u32; 5],
    pub active: bool,
}

/// 0x005f4550: construction: both vectors take the global vector
/// seam's value, the distance is zero, the scale is the negative
/// float maximum (a volatile store in the original), the table is
/// the global table seam, the five fields are zero, inactive.
pub fn construct_initial_state(global_vector: [f32; 3], table: u64) -> InitialState {
    InitialState {
        first: global_vector,
        second: global_vector,
        distance: 0.0,
        scale: -f32::MAX,
        table,
        fields: [0; 5],
        active: false,
    }
}

/// 0x005f24e0: the array reserve trace of 0x005eb040 (see m1).
pub fn array_reserve_c(
    array: &mut ArrayHeader,
    next_capacity: u32,
    copy_count: u32,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    array_reserve(array, next_capacity, copy_count, allocate, events);
}

/// Fields loaded by the location load body.
pub struct LoadedLocation {
    pub position: [f32; 3],
    pub navmesh: Option<u64>,
    pub cell: Option<u64>,
    pub world: Option<u64>,
    pub flags: u32,
    pub triangle: u16,
    pub state: u8,
    pub meshes: Option<u64>,
}

/// 0x005fc950: loads a location: position (12), the navmesh id
/// (resolved through the pathing find seam), the cell and world ids
/// (each read, looked up, and cast through seams), flags (4), the
/// triangle (2 — then overwritten with 65535), the state (1), and a
/// has-meshes byte; with meshes, the world seam wins over the cell
/// seam when a world exists.
pub fn load_location(
    cursor: &mut ReadCursor,
    find_navmesh: &dyn Fn(u32) -> Option<u64>,
    lookup_form: &dyn Fn(u32) -> u64,
    cast_cell: &dyn Fn(u64) -> Option<u64>,
    cast_world: &dyn Fn(u64) -> Option<u64>,
    meshes_for_world: &dyn Fn(u64, u32) -> u64,
    meshes_for_cell: &dyn Fn(u64) -> u64,
) -> LoadedLocation {
    let position = cursor.read_f32x3();
    let id = cursor.read_u32();
    let navmesh = find_navmesh(id);
    let cell_id = cursor.read_u32();
    let cell = cast_cell(lookup_form(cell_id));
    let world_id = cursor.read_u32();
    let world = cast_world(lookup_form(world_id));
    let flags = cursor.read_u32();
    let tri_bytes = cursor.read(2);
    let _triangle_read = u16::from_le_bytes([tri_bytes[0], tri_bytes[1]]);
    let triangle = 65535u16;
    let state = cursor.read(1)[0];
    let has_meshes = cursor.read(1)[0] != 0;
    let mut meshes = None;
    if has_meshes {
        if let Some(w) = world {
            meshes = Some(meshes_for_world(w, flags));
        } else if let Some(c) = cell {
            meshes = Some(meshes_for_cell(c));
        }
    }
    LoadedLocation { position, navmesh, cell, world, flags, triangle, state, meshes }
}

/// One slot entry for the pair-set body.
#[derive(Clone, Copy, Default)]
pub struct SlotEntry {
    pub mask: u32,
    pub slots: [u16; 3],
}

/// A slot reference: root token, word index, and slot index.
#[derive(Clone, Copy)]
pub struct SlotRef {
    pub root: u64,
    pub word: u16,
    pub index: u32,
}

/// Applies one set: the entry at (root, word) gains the bit for the
/// slot's index and stores the value at that slot.
fn apply_set(
    entries: &mut std::collections::BTreeMap<(u64, u16), SlotEntry>,
    root_of: u64,
    slot: &SlotRef,
    value: u16,
) {
    let e = entries.entry((root_of, slot.word)).or_default();
    e.mask |= 1u32.wrapping_shl(slot.index);
    e.slots[slot.index as usize] = value;
}

/// 0x005e4710: builds the first key from d (id -1, d's root and word)
/// and sets b's slot in a's root to a-root's lookup of that key; then
/// builds the second key from b and sets d's slot in c's root to
/// c-root's lookup. Returns true.
pub fn set_slot_pair(
    a_root: u64,
    c_root: u64,
    b: &SlotRef,
    d: &SlotRef,
    lookup: &dyn Fn(u64, u16) -> u16,
    entries: &mut std::collections::BTreeMap<(u64, u16), SlotEntry>,
) -> bool {
    let v1 = lookup(d.root, d.word);
    apply_set(entries, a_root, b, v1);
    let v2 = lookup(b.root, b.word);
    apply_set(entries, c_root, d, v2);
    true
}

/// 0x005eb230: grow-slot on the element array; its reserve seam is
/// the 0x005eb040 body and its zero-capacity branch returns from
/// inside — the same observable trace as the grow-slot family.
pub fn grow_slot_elem(size: &mut u32, capacity: &mut u32, events: &mut Vec<(&'static str, u32)>) -> u32 {
    grow_slot(size, capacity, &|_| 0, &|_, _| {}, events)
}

/// A pathing location record for the copy body.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PathingLocation {
    pub position: [f32; 3],
    pub navmesh: u64,
    pub info_array: u64,
    pub cell: u64,
    pub world: u64,
    pub flags: u32,
    pub triangle: u16,
    pub ui_flags: u8,
}

/// 0x005fc480: copies the eight location fields from the other
/// record in order (the vtable is not copied).
pub fn copy_location(this: &mut PathingLocation, other: &PathingLocation) {
    this.position = other.position;
    this.navmesh = other.navmesh;
    this.info_array = other.info_array;
    this.cell = other.cell;
    this.world = other.world;
    this.flags = other.flags;
    this.triangle = other.triangle;
    this.ui_flags = other.ui_flags;
}

/// 0x005f1460: counts, among the three consecutive words starting at
/// byte address base + index * 16 + 6 (read through the memory seam
/// at two-byte steps), how many differ from 0xffff.
pub fn count_valid_slots(base: u64, index: u16, read_word: &dyn Fn(u64) -> u16) -> i8 {
    let mut result: i8 = 0;
    let mut addr = base + (index as u64) * 16 + 6;
    for _ in 0..3 {
        if read_word(addr) != 0xffff {
            result += 1;
        }
        addr += 2;
    }
    result
}
