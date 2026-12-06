//! Tile state mutation, pooling, dispatch forwarding, and cleanup helpers.
//! Allocation, heap frees, and callee objects are named seams.
use crate::b114::tile_cleanup::PoolItem;

/// Sets the low 10 bits of a packed field; values above 0x3ff are ignored.
/// When the stored value changes, the notify seam runs (after the store).
pub fn set_packed_low_bits(packed: &mut u32, value: u32, notify: &mut dyn FnMut()) {
    if value <= 0x3ff {
        let old = *packed;
        let next = (old & 0xffff_fc00) | value;
        let changed = next != old;
        *packed = next;
        if changed {
            notify();
        }
    }
}

/// ORs a value into the low 10 bits of a flags word; values above 0x3ff
/// are ignored. When the stored value changes, the notify seam runs.
pub fn or_packed_low_bits(flags: &mut u32, value: u32, notify: &mut dyn FnMut()) {
    if value <= 0x3ff {
        let previous = *flags;
        *flags = previous | value;
        if *flags != previous {
            notify();
        }
    }
}

/// Forwards a (float, int) update to the owner resolved from a block
/// through the seam; unresolved blocks do nothing.
pub fn forward_to_owner(
    block: usize,
    value: f32,
    arg: i32,
    resolve: &mut dyn FnMut(usize) -> Option<usize>,
    send: &mut dyn FnMut(usize, f32, i32),
) {
    if let Some(owner) = resolve(block) {
        send(owner, value, arg);
    }
}

/// Marks a tile dirty: appends it to the first list and sets bit 0x400
/// when clear; removes it from the second list and clears bit 0x800 when
/// set. List operations are seams that receive the tile id.
pub fn mark_tile_dirty(
    flags: &mut u32,
    present: bool,
    append_first: &mut dyn FnMut(),
    remove_second: &mut dyn FnMut(),
) {
    if !present {
        return;
    }
    if *flags & 0x400 == 0 {
        append_first();
        *flags |= 0x400;
    }
    if *flags & 0x800 != 0 {
        remove_second();
        *flags &= !0x800;
    }
}

/// Binary-search insertion into a sorted pointer array: probes with the
/// comparator seam (1 = go right, -1 = go left, 0 = stop with lower set to
/// the probe index), then inserts at the final lower bound through the
/// insert seam.
pub fn binary_insert_position(
    size: i32,
    compare_at: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let mut lower = 0i32;
    let mut upper = size - 1;
    while lower <= upper {
        let middle = lower + ((upper - lower) >> 1);
        match compare_at(middle) {
            1 => lower = middle + 1,
            -1 => upper = middle - 1,
            0 => {
                lower = middle;
                upper = -1;
            }
            _ => {}
        }
    }
    lower
}

/// Guards a shared reference-style object: when its flag word has bit 11
/// clear and it is not the current global object (or no global check is
/// active), it increments the counter seam, enqueues the object, sets bit
/// 11, and clears bit 12.
pub fn guard_enqueue(
    flags: &mut u32,
    is_current_global: bool,
    global_check_active: bool,
    increment_counter: &mut dyn FnMut(),
    enqueue: &mut dyn FnMut(),
) {
    if (*flags >> 11) & 1 == 0 {
        if !global_check_active || !is_current_global {
            increment_counter();
            enqueue();
            *flags |= 0x800;
            *flags &= 0xffff_efff;
        }
    }
}

/// Allocates a trait record from the free pool when one is available
/// (popping the last pooled record and re-initialising it), otherwise
/// constructs a fresh one through the seam. Returns which path was taken.
pub fn obtain_trait_record(pool_len: &mut i32, construct: &mut dyn FnMut() -> i32) -> (bool, i32) {
    if *pool_len > 0 {
        *pool_len -= 1;
        (true, *pool_len)
    } else {
        (false, construct())
    }
}

/// Clears a pooled string item: frees its buffer when present, zeroes
/// data/length/capacity, and frees the item itself when flags bit 0 is set.
pub fn clear_string_item(
    item: &mut PoolItem,
    flags: u32,
    free: &mut dyn FnMut(&'static str),
) {
    if item.has_buffer {
        free("buffer");
    }
    item.has_buffer = false;
    item.count = 0;
    item.capacity = 0;
    if flags & 1 != 0 {
        free("item");
    }
}

/// Cleans up all 8 font entries: each present entry is reset through the
/// seam and then freed; every slot is nulled either way.
pub fn cleanup_font_entries(
    entries: &mut [Option<usize>; 8],
    reset: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) {
    for slot in entries.iter_mut() {
        if let Some(entry) = *slot {
            reset(entry);
            free(entry);
        }
        *slot = None;
    }
}

/// Trait-image flag raising: image traits (0xfa1/0xfa2) raise bit 1 when
/// clear; sound traits (0xfb0/0xfb1) raise bit 16 when clear; trait 0xfcc
/// raises bit 16 when trait 0xff9 resolves. Always returns None (the
/// canon body returns 0 in all paths).
pub fn raise_image_flags(
    flags: u32,
    trait_id: i32,
    raise: &mut dyn FnMut(u32),
    resolves: &mut dyn FnMut(i32) -> bool,
) -> Option<usize> {
    if (trait_id == 0xfa1 || trait_id == 0xfa2) && flags & 1 == 0 {
        raise(1);
    } else if (trait_id == 0xfb1 || trait_id == 0xfb0) && flags & 16 == 0 {
        raise(16);
    } else if trait_id == 0xfcc && resolves(0xff9) {
        raise(16);
    }
    None
}

/// Menu fade start: fade is the menu tile's trait 0xfc1, or 0.25 when
/// there is no tile; a zero fade falls back to trait 0xfc2 (queried on the
/// tile even when the tile is absent in canon only when it exists here —
/// the seam returns 0.0 for an absent tile, matching the null call being
/// impossible in canon). Then the fade is applied, the state becomes 8,
/// and the commit seam runs.
pub fn start_menu_fade(
    has_tile: bool,
    trait_lookup: &mut dyn FnMut(i32) -> f32,
    apply: &mut dyn FnMut(f32),
    fade_state: &mut i32,
    commit: &mut dyn FnMut(),
) {
    let mut fade = if has_tile { trait_lookup(0xfc1) } else { 0.25 };
    if fade == 0.0 {
        fade = trait_lookup(0xfc2);
    }
    apply(fade);
    *fade_state = 8;
    commit();
}

/// Menu visibility: always pushes trait 0xfa3 = 0.0 with update flag set;
/// when hiding, runs the fade-start seam; then runs the two global seams
/// in order.
pub fn set_menu_visible(
    visible: bool,
    set_trait: &mut dyn FnMut(i32, f32, bool),
    start_fade: &mut dyn FnMut(),
    order: &mut Vec<&'static str>,
) {
    set_trait(0xfa3, 0.0, true);
    if !visible {
        start_fade();
    }
    order.push("layout");
    order.push("recalc");
}

/// Text tile initialisation sequence: base init, then trait writes in the
/// exact canon order, finishing with the state setter.
pub fn init_text_tile(
    base_init: &mut dyn FnMut(),
    set_text_trait: &mut dyn FnMut(i32, &str, bool),
    set_float_trait: &mut dyn FnMut(i32, f32, bool),
    set_state: &mut dyn FnMut(i32),
) {
    base_init();
    set_text_trait(0xfc4, "", true);
    set_float_trait(0xff5, 255.0, true);
    set_float_trait(0xfb2, 255.0, true);
    set_float_trait(0xfb3, 255.0, true);
    set_float_trait(0xfb4, 255.0, true);
    set_float_trait(0xfa9, 255.0, true);
    set_float_trait(0xfa3, 1.0, true);
    set_state(3);
}

/// Conditional trait change on a text tile: for id 0xfc4 the current text
/// must be absent or equal to the new name; for id 0xfb7 the new value
/// must differ from the current trait float. When the check passes, bit 2
/// is raised through the seam and the tile is returned; otherwise None.
pub fn maybe_update_text_tile(
    id: i32,
    value: f32,
    name: &str,
    current_text: &mut dyn FnMut(i32) -> Option<String>,
    current_float: &mut dyn FnMut(i32) -> f32,
    raise: &mut dyn FnMut(i32),
) -> bool {
    let mut ok = false;
    if id == 0xfc4 {
        let s = current_text(id);
        ok = match &s {
            None => true,
            Some(s) => s == name,
        };
    } else if id == 0xfb7 {
        let v = value as f64;
        ok = v != current_float(id) as f64;
    }
    if !ok {
        return false;
    }
    raise(2);
    true
}

/// Argument-shuffling dispatch forwarders (the permutation is the trace).
pub fn forward_dispatch_a(target: &mut dyn FnMut(i32, i32, i32, i32, &i32, i32), a: i32, b: i32, c: i32) {
    target(a, 0, 1, b, &c, 0);
}

pub fn forward_dispatch_b(target: &mut dyn FnMut(i32, i32, i32, &i32, i32), a: i32, b: i32, c: i32, d: i32) {
    target(a, b, c, &d, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_bits() {
        let mut packed = 0xffff_fc00u32;
        let mut notified = 0;
        set_packed_low_bits(&mut packed, 0x155, &mut || notified += 1);
        assert_eq!(packed, 0xffff_fd55);
        assert_eq!(notified, 1);
        set_packed_low_bits(&mut packed, 0x155, &mut || notified += 1);
        assert_eq!(notified, 1);
        set_packed_low_bits(&mut packed, 0x400, &mut || notified += 1);
        assert_eq!(packed, 0xffff_fd55);
        let mut flags = 0u32;
        or_packed_low_bits(&mut flags, 0x10, &mut || notified += 1);
        assert_eq!(flags, 0x10);
        assert_eq!(notified, 2);
    }

    #[test]
    fn binary_insert() {
        // sorted [10,20,30], inserting 25 -> probes mid 20 (go right), then 30 (go left) -> 2
        let values = [10, 20, 30];
        let target = 25;
        let pos = binary_insert_position(3, &mut |mid| {
            if target > values[mid as usize] {
                1
            } else if target < values[mid as usize] {
                -1
            } else {
                0
            }
        });
        assert_eq!(pos, 2);
        let pos0 = binary_insert_position(3, &mut |mid| {
            if 5 > values[mid as usize] { 1 } else if 5 < values[mid as usize] { -1 } else { 0 }
        });
        assert_eq!(pos0, 0);
    }


    #[test]
    fn image_flags() {
        let mut raised = Vec::new();
        raise_image_flags(0, 0xfa1, &mut |b| raised.push(b), &mut |_| false);
        raise_image_flags(0, 0xfb0, &mut |b| raised.push(b), &mut |_| false);
        raise_image_flags(0, 0xfcc, &mut |b| raised.push(b), &mut |_| true);
        raise_image_flags(1, 0xfa1, &mut |b| raised.push(b), &mut |_| false);
        assert_eq!(raised, vec![1, 16, 16]);
    }

    #[test]
    fn text_tile_update_rules() {
        let mut raised = Vec::new();
        assert!(maybe_update_text_tile(0xfc4, 0.0, "abc", &mut |_| Some("abc".into()), &mut |_| 0.0, &mut |b| raised.push(b)));
        assert!(!maybe_update_text_tile(0xfc4, 0.0, "abc", &mut |_| Some("xyz".into()), &mut |_| 0.0, &mut |b| raised.push(b)));
        assert!(maybe_update_text_tile(0xfb7, 2.0, "", &mut |_| None, &mut |_| 1.0, &mut |b| raised.push(b)));
        assert!(!maybe_update_text_tile(0xfb7, 2.0, "", &mut |_| None, &mut |_| 2.0, &mut |b| raised.push(b)));
        assert_eq!(raised, vec![2, 2]);
    }
}

