//! Bundle B096, part 2: cell texture write, holder teardown,
//! scaled value, stream link copy, motion factory switch and
//! small table lookups of the 0x00CA staging block.
//!
//! Unmodelled callees and the values of the original's data
//! words are named seams; the branch order and store order of
//! every body is the ledger trace order.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 194: cell texture byte write (VA 004d58c0).
// ---------------------------------------------------------------------------

/// Locked rectangle stand-in: only the bits pointer is read.
#[repr(C)]
pub struct LockedRect {
    pub bits: *mut u8,
}

/// Seams for the cell texture write body.
pub struct CellWriteSeams {
    /// Finds a cell by grid coordinates and world pointer.
    pub find_cell: fn(i32, i32, *mut u8, i32) -> *mut u8,
    /// Reads the texture and rectangle out of the cell.
    pub cell_extra_lookup: fn(*mut u8, &mut *mut u8, &mut *mut LockedRect),
    /// Fallback texture/rectangle producer.
    pub produce: fn(*mut u8, &mut *mut u8, &mut *mut LockedRect),
    /// Locks the rectangle through the texture's renderer data.
    pub lock_rect: fn(*mut u8, *mut LockedRect),
}

/// Writes one byte into the locked rectangle: when the slot
/// is already non-zero it becomes 0xff, otherwise it takes
/// `value`. The rectangle is produced on demand when the
/// caller passes a null rectangle pointer slot.
pub unsafe fn cell_texture_write(
    cell_flags: u32,
    world_space: *mut u8,
    x: i32,
    y: i32,
    rect: &mut *mut LockedRect,
    index: i32,
    value: u8,
    seams: &CellWriteSeams,
) {
    unsafe {
        let mut texture: *mut u8 = ptr::null_mut();
        if rect.is_null() {
            let mut world: *mut u8 = ptr::null_mut();
            if cell_flags & 1 == 0 {
                world = world_space;
            }
            let cell = (seams.find_cell)(x, y, world, 0);
            if cell.is_null() {
                return;
            }
            (seams.cell_extra_lookup)(cell, &mut texture, rect);
            if texture.is_null() {
                (seams.produce)(cell, &mut texture, rect);
            }
            if rect.is_null() {
                return;
            }
        }
        if (*(*rect)).bits.is_null() {
            (seams.lock_rect)(texture, *rect);
        }
        let bits = (*(*rect)).bits;
        let slot = bits.add(index as usize);
        if *slot != 0 {
            *slot = 0xff;
        } else {
            *slot = value;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 197: ensure objects created (VA 0054e950).
// ---------------------------------------------------------------------------

/// Owner with three sub-object slots at 0x50-sized strides;
/// only their addresses are passed on.
#[repr(C)]
pub struct EnsureOwner {
    pub _pad_0x00: [u8; 0x10],
    pub first: u8,
    pub _pad_0x11: [u8; 0x3f],
    pub second: u8,
    pub _pad_0x51: [u8; 0x3f],
    pub third: u8,
}

/// Runs the base ensure call, then — only when flag 0x200 is
/// set — the per-slot ensure call on first, second and third
/// in that order, each with argument 1.
pub unsafe fn ensure_objects_created(
    this: *mut u8,
    flags: i32,
    base_ensure: fn(*mut u8, i32),
    slot_ensure: fn(*mut u8, i32),
) {
    unsafe {
        base_ensure(this, flags);
        if flags & 0x200 != 0 {
            let base = this as *const EnsureOwner;
            slot_ensure(ptr::addr_of!((*base).first) as *mut u8, 1);
            slot_ensure(ptr::addr_of!((*base).second) as *mut u8, 1);
            slot_ensure(ptr::addr_of!((*base).third) as *mut u8, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// Line 200: holder teardown sequence (VA 0057b4d0).
// ---------------------------------------------------------------------------

/// Holder state: part pointer, three node pointers at
/// 0x28/0x30/0x34 and the link pointer.
#[repr(C)]
pub struct HolderState {
    pub part: *mut u8,
    pub _pad_0x08: [u8; 0x20],
    pub node_0x28: *mut u8,
    pub _pad_0x2c: [u8; 4],
    pub node_0x30: *mut u8,
    pub node_0x34: *mut u8,
    pub _pad_0x38: [u8; 0x10],
    pub link: *mut LinkState,
}

/// Link state: owner pointer and held object pointer.
#[repr(C)]
pub struct LinkState {
    pub owner: *mut u8,
    pub object: *mut u8,
}

/// Seams for the holder teardown body.
pub struct HolderSeams {
    pub part_first: fn(*mut u8),
    pub part_second: fn(*mut u8),
    pub node_call: fn(*mut u8),
    pub detach: fn(*mut u8, *mut u8),
}

/// Runs the teardown calls in trace order: part pair, node at
/// 0x30, node at 0x34, node at 0x28, then the link detach and
/// the link object clear.
pub unsafe fn holder_teardown(this: *mut HolderState, seams: &HolderSeams) {
    unsafe {
        if !(*this).part.is_null() {
            (seams.part_first)((*this).part);
            (seams.part_second)((*this).part);
        }
        if !(*this).node_0x30.is_null() {
            (seams.node_call)((*this).node_0x30);
        }
        if !(*this).node_0x34.is_null() {
            (seams.node_call)((*this).node_0x34);
        }
        if !(*this).node_0x28.is_null() {
            (seams.node_call)((*this).node_0x28);
        }
        let link = (*this).link;
        if !link.is_null() {
            let owner = (*link).owner;
            if !owner.is_null() {
                (seams.detach)(owner, (*link).object);
            }
            (*link).object = ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Line 208: scaled value submit (VA 006fbf40).
// ---------------------------------------------------------------------------

/// When the slot predicate holds and the global gate word is
/// zero, reinterprets the encoded value as a float, scales it
/// by the seam factor and submits it with kind 0x0c.
pub fn scaled_value_submit(
    encoded_value: usize,
    slot_predicate: bool,
    gate_word: i32,
    scale_factor: fn() -> f32,
    submit: fn(i32, f32),
) {
    if slot_predicate && gate_word == 0 {
        let mut value = f32::from_bits(encoded_value as u32);
        value *= scale_factor();
        submit(0x0c, value);
    }
}

// ---------------------------------------------------------------------------
// Line 225: copy value from stream into linked data (VA 008f9a10).
// ---------------------------------------------------------------------------

/// When both the linked data and the stream object exist,
/// copies the object's value word into the data; the base
/// stream call runs unconditionally afterwards.
pub unsafe fn copy_havok_value_from_stream(
    this: *mut u8,
    stream: *mut u8,
    read_object: fn(*mut u8) -> *mut u8,
    get_data: fn(*mut u8, &mut u8) -> *mut u8,
    object_value: fn(*const u8) -> i32,
    base_call: fn(*mut u8, *mut u8),
) {
    unsafe {
        let object = read_object(stream);
        let mut flag: u8 = 0;
        let data = get_data(this, &mut flag);
        if !data.is_null() && !object.is_null() {
            *(data as *mut i32) = object_value(object);
        }
        base_call(this, stream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};


    #[test]
    fn cell_write_marks_nonzero_slot_ff() {
        let mut bits = [0u8, 3, 0];
        let mut rect = LockedRect { bits: bits.as_mut_ptr() };
        let mut rect_slot: *mut LockedRect = &mut rect;
        let seams = CellWriteSeams {
            find_cell: |_, _, _, _| ptr::null_mut(),
            cell_extra_lookup: |_, _, _| {},
            produce: |_, _, _| {},
            lock_rect: |_, _| {},
        };
        unsafe { cell_texture_write(0, ptr::null_mut(), 0, 0, &mut rect_slot, 1, 0x55, &seams) };
        assert_eq!(bits[1], 0xff);
        unsafe { cell_texture_write(0, ptr::null_mut(), 0, 0, &mut rect_slot, 2, 0x55, &seams) };
        assert_eq!(bits[2], 0x55);
    }
}
