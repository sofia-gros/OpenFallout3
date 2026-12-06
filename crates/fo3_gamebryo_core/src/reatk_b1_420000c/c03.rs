//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c03.rs
use crate::reatk_b1_420000c::chain::Chain;

#[cfg(test)]
#[path = "c03_tests.rs"]
mod tests;

/// 0x00436420: remember the buffer offset, write each non-null entry's
/// form (flags 0) and its 2-byte value, patch the count back at the
/// offset, write the grid size (4 bytes), then for every (x, y) in the
/// size*size grid write the cell's ref id when the cell exists and the
/// checker accepts its id, else 0.
pub fn save_grid(entries: &Chain, forms: &[u32], values: &[i16], grid_size: u32,
                 cell_at: &mut dyn FnMut(u32, u32) -> Option<u32>,
                 checker: &mut dyn FnMut(u32) -> bool,
                 event: &mut dyn FnMut(&str)) {
    event("offset");
    let mut count = 0i32;
    for (idx, &item) in entries.items.iter().enumerate() {
        if item != 0 {
            event(&format!("write_form:{}", forms[idx]));
            event(&format!("write_value:{}", values[idx]));
            count += 1;
        }
    }
    event(&format!("patch_count:{count}"));
    event(&format!("write_size:{grid_size}"));
    for x in 0..grid_size {
        for y in 0..grid_size {
            let ref_id = match cell_at(x, y) {
                Some(id) if checker(id) => id,
                _ => 0,
            };
            event(&format!("write_ref:{ref_id}"));
        }
    }
}

pub struct GridEntry {
    /// Whether the slot's ref pointer is non-null.
    pub present: bool,
    /// The ref's auxiliary count field; processing requires it > 0.
    pub aux_count: i16,
    /// The ref's holder object id, 0/None = none.
    pub holder: Option<u32>,
    /// The holder's virtual result id, None = none.
    pub target: Option<u32>,
    pub flags: u32,
    pub counter: i32,
}

/// Shared trace of 0x004370a0 (bit 0x100000; its `flag` argument is the
/// inverse: flag false sets) and 0x00436ff0 (bit 0x4000; its `alarmed`
/// argument true sets). When the slot is missing or empty, return. For
/// each of the four entries: skip when the ref is absent (the original
/// dereferences it; absent is recorded as undefined-input in STATUS),
/// skip when aux count <= 0, when there is no holder, or when the
/// holder's virtual result is null; resolve entry index 3 (modelled by
/// `resolve_ok`); then set/clear: when setting, zero the counter only if
/// the bit was clear, then set the bit; when clearing, zero the counter
/// only if the bit was set, then clear the bit.
pub fn grid_flag_op(slot: Option<u32>, entries: &mut [GridEntry], set_flag: bool, bit: u32,
                    resolve_ok: &mut dyn FnMut(u32) -> bool) {
    if slot.is_none() { return; }
    for e in entries.iter_mut() {
        if !e.present { continue; }
        if e.aux_count <= 0 { continue; }
        let holder = match e.holder { Some(h) => h, None => continue };
        let _ = holder;
        let target = match e.target { Some(t) => t, None => continue };
        if !resolve_ok(target) { continue; }
        if set_flag {
            if e.flags & bit == 0 { e.counter = 0; }
            e.flags |= bit;
        } else {
            if e.flags & bit != 0 { e.counter = 0; }
            e.flags &= !bit;
        }
    }
}

/// 0x0043c390: call the update on each list item in order; the walk stops
/// at the first node whose item is null.
pub fn update_list(chain: &Chain, update: &mut dyn FnMut(u32)) {
    for &item in &chain.items {
        if item == 0 { break; }
        update(item);
    }
}
