// WV-D3 bundle B batch 16: six routines (0x0079c690, 0x0079c710,
// 0x0079c7c0, 0x0079c9a0, 0x0079ca80, 0x0079cb80).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const FIND_CALL2: u32 = 0x00be_a7b0;
pub const TABLE_REMOVE: u32 = 0x0079_c360;
pub const ERASE_CALL: u32 = 0x0089_9cf0;
pub const GROW_CALL: u32 = 0x005b_b6f0;
pub const REF_ENTER: u32 = 0x0086_cc50;
pub const REF_LEAVE: u32 = 0x0086_cde0;
pub const OBJ_CALL_L1: u32 = 0x0079_c710;
pub const OBJ_CALL_L2: u32 = 0x0079_c7c0;
pub const HEAP_ALLOC_L: u32 = 0x0086_b930;
pub const LOCK_ENTER_S: u32 = 0xFFFF_01bb;
pub const LOCK_LEAVE_S: u32 = 0xFFFF_01bc;
pub const ALLOC4_S: u32 = 0xFFFF_01b1;
pub const DELETE_S4: u32 = 0xFFFF_01a4;

/// 0x0079c690 - erase a key under lock: when the config has a
/// key (premise): enter the lock (modelled seams); find the
/// holder (0x00bea7b0 with the config key; the holder id is a
/// premise); when found, the holder's table removal
/// (0x0079c360 with (key, config)) deciding: on success delete
/// the holder (modelled seam) and erase the config key
/// (0x00899cf0 with it); the config's active word (premise
/// offset) is zeroed. Leave the lock. (The original reads the
/// holder pointer uninitialised before assigning it from the
/// found value - undefined behaviour, out of scope; the found
/// holder is used, matching the assignment the original makes
/// immediately after.)
pub fn und_79c690(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    holders: &mut [Obj],
    config: &mut Obj,
    key: i64,
    holder: i64,
    config_key: i64,
    active_off: usize,
) {
    if config_key == 0 {
        return;
    }
    seam_call(seam, LOCK_ENTER_S, this, &[]);
    if seam_call(seam, FIND_CALL2, heap, &[config_key, holder]) != 0 && holder != 0 {
        if seam_call(seam, TABLE_REMOVE, &mut holders[(holder - 1) as usize], &[key]) != 0 {
            seam_call(seam, DELETE_S4, heap, &[holder]);
            seam_call(seam, ERASE_CALL, heap, &[config_key]);
        }
        config.set_word(active_off, 0);
    }
    seam_call(seam, LOCK_LEAVE_S, this, &[]);
}

/// Shared table growth for the two insert routines: when the
/// size reached the capacity, allocate 4 when empty (modelled
/// seam), else grow by the given step rule through the grow
/// call (0x005bb6f0 with (next, size)).
fn grow_table(
    seam: Seam,
    heap: &mut Obj,
    size: i64,
    capacity: &mut i64,
    threshold: i64,
    step: i64,
) {
    if size == *capacity {
        if *capacity == 0 {
            seam_call(seam, ALLOC4_S, heap, &[4]);
            *capacity = 4;
        } else {
            let next = if *capacity > threshold {
                *capacity + step
            } else {
                *capacity * 2
            };
            seam_call(seam, GROW_CALL, heap, &[next, size]);
            *capacity = next;
        }
    }
}

/// 0x0079c710 - insert into the table (entries are a modelled
/// vector of (key, value) pairs; size is its length, capacity
/// is modelled state): an existing key returns at once. When
/// the second word (modelled state) is clear, it and the first
/// word take the input's fields (premise). The flags word
/// (premise offset) gains ((2 << (width - 1)) - 1) << shift
/// (premise input fields). Grow at capacity (threshold 1024,
/// step 1024). Append (key, input).
#[allow(clippy::too_many_arguments)]
pub fn und_79c710(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    entries: &mut Vec<(i64, i64)>,
    capacity: &mut i64,
    first: &mut i64,
    second: &mut i64,
    key: i64,
    input: i64,
    in_first: i64,
    in_second: i64,
    width: i64,
    shift: i64,
    flags_off: usize,
) {
    for &(k, _) in entries.iter() {
        if k == key {
            return;
        }
    }
    if *second == 0 {
        *first = in_first;
        *second = in_second;
    }
    let bits = ((2i64 << (width - 1)) - 1) << shift;
    let flags = this.word(flags_off);
    this.set_word(flags_off, flags | bits as u32);
    grow_table(seam, heap, entries.len() as i64, capacity, 1024, 1024);
    entries.push((key, input));
}

/// 0x0079c7c0 - insert with a mask (the bool variant): an
/// existing key returns false. When the b word (modelled
/// state) is clear, it and the a word take the input's fields
/// (premise). The bits ((2 << (width - 1)) - 1) << shift
/// (premise) must not intersect the mask word (premise offset):
/// intersection returns false; else the mask gains the bits.
/// Grow at capacity (threshold 0x400, step 0x400). Append
/// (key, input) and return true.
#[allow(clippy::too_many_arguments)]
pub fn und_79c7c0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    entries: &mut Vec<(i64, i64)>,
    capacity: &mut i64,
    a_word: &mut i64,
    b_word: &mut i64,
    key: i64,
    input: i64,
    in_a: i64,
    in_b: i64,
    width: i64,
    shift: i64,
    mask_off: usize,
) -> bool {
    for &(k, _) in entries.iter() {
        if k == key {
            return false;
        }
    }
    if *b_word == 0 {
        *a_word = in_a;
        *b_word = in_b;
    }
    let bits = ((2i64 << (width - 1)) - 1) << shift;
    let mask = this.word(mask_off);
    if mask as i64 & bits != 0 {
        return false;
    }
    this.set_word(mask_off, mask | bits as u32);
    grow_table(seam, heap, entries.len() as i64, capacity, 0x400, 0x400);
    entries.push((key, input));
    true
}

/// Shared map fetch for the two map inserts: the map is a
/// modelled vector of (key, value) pairs; returns the object
/// id for the input key, creating and registering a fresh one
/// (premise) on a miss, with its +0x16 field taking the
/// input's byte.
fn map_fetch(
    map: &mut Vec<(i64, i64)>,
    objs: &mut [Obj],
    input_key: i64,
    fresh: i64,
    unk02: i64,
) -> i64 {
    for &(k, v) in map.iter() {
        if k == input_key {
            return v;
        }
    }
    objs[(fresh - 1) as usize].set_word(0x16, unk02 as u32);
    map.push((input_key, fresh));
    fresh
}

/// 0x0079c9a0 - map insert (void variant): enter the reference
/// guard (0x0086cc50 on the premise ref object); fetch or
/// create the object for the input's key (premise) in the
/// modelled map, a created object taking the input's byte at
/// +0x16; run the object's insert (0x0079c710 with (key,
/// input)); set the input's byte at +0x01; leave the guard
/// (0x0086cde0).
#[allow(clippy::too_many_arguments)]
pub fn und_79c9a0(
    seam: Seam,
    refs: &mut [Obj],
    objs: &mut [Obj],
    inputs: &mut [Obj],
    map: &mut Vec<(i64, i64)>,
    ref_id: i64,
    key: i64,
    input: i64,
    input_key: i64,
    fresh: i64,
) {
    seam_call(seam, REF_ENTER, &mut refs[(ref_id - 1) as usize], &[]);
    let unk02 = inputs[(input - 1) as usize].byte(0x02) as i64;
    let obj = map_fetch(map, objs, input_key, fresh, unk02);
    seam_call(seam, OBJ_CALL_L1, &mut objs[(obj - 1) as usize], &[key, input]);
    inputs[(input - 1) as usize].set_byte(0x01, 1);
    seam_call(seam, REF_LEAVE, &mut refs[(ref_id - 1) as usize], &[]);
}

/// 0x0079ca80 - map insert (bool variant): like the void
/// variant, but the object's insert is 0x0079c7c0, its result
/// becomes the input's byte at +0x01 and the return value.
#[allow(clippy::too_many_arguments)]
pub fn und_79ca80(
    seam: Seam,
    refs: &mut [Obj],
    objs: &mut [Obj],
    inputs: &mut [Obj],
    map: &mut Vec<(i64, i64)>,
    ref_id: i64,
    key: i64,
    input: i64,
    input_key: i64,
    fresh: i64,
) -> bool {
    seam_call(seam, REF_ENTER, &mut refs[(ref_id - 1) as usize], &[]);
    let unk02 = inputs[(input - 1) as usize].byte(0x02) as i64;
    let obj = map_fetch(map, objs, input_key, fresh, unk02);
    let result = seam_call(seam, OBJ_CALL_L2, &mut objs[(obj - 1) as usize], &[key, input]) != 0;
    inputs[(input - 1) as usize].set_byte(0x01, result as u8);
    seam_call(seam, REF_LEAVE, &mut refs[(ref_id - 1) as usize], &[]);
    result
}

/// 0x0079cb80 - lazy global: when the global word (modelled
/// state) is zero, it takes a fresh allocation (0x0086b930
/// with size 1) from the heap.
pub fn und_79cb80(seam: Seam, heap: &mut Obj, global: &mut i64) {
    if *global == 0 {
        *global = seam_call(seam, HEAP_ALLOC_L, heap, &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cb80_lazy() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 9 };
        let mut heap = Obj::new(None);
        let mut g = 0i64;
        und_79cb80(&mut seam, &mut heap, &mut g);
        assert_eq!(g, 9);
    }
}
