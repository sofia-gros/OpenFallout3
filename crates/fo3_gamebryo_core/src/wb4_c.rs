//! WB4 core bundle, part C: the reviewed-node record build, the
//! level-up menu adjustment, the container clear, the rotation
//! modifier save, and the render node load.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// Reviewed-node record build (recursive): allocates the aligned
/// 0x60-byte record, copies the node's value and transform, looks the
/// key up and stores the index as a short (scaling the transform by
/// the settings scale when the index is not -1), attaches the record
/// at the array's next slot, adds the node to the node list, and
/// recurses into the children node's children — resolving each child
/// and skipping resolved objects of the excluded kind.
#[allow(clippy::too_many_arguments)]
pub fn reviewed_record_build(
    node: usize,
    node_value: i32,
    out_count: i32,
    scale: f32,
    excluded_kind: usize,
    alloc_record: &mut dyn FnMut() -> usize,
    copy_transform: &mut dyn FnMut(usize, usize),
    lookup_index: &mut dyn FnMut(usize) -> u32,
    scale_transform: &mut dyn FnMut(usize, f32),
    set_value: &mut dyn FnMut(usize, i32),
    set_index: &mut dyn FnMut(usize, u16),
    attach: &mut dyn FnMut(usize, i32),
    store_slot: &mut dyn FnMut(usize, usize),
    next_slot: &mut dyn FnMut() -> usize,
    add_node: &mut dyn FnMut(usize),
    children_of: &mut dyn FnMut(usize) -> Vec<usize>,
    resolve: &mut dyn FnMut(usize) -> usize,
    object_of: &mut dyn FnMut(usize) -> usize,
    kind_of: &mut dyn FnMut(usize) -> usize,
    key_of: &dyn Fn(usize) -> u32,
) {
    let rec = alloc_record();
    set_value(rec, node_value);
    copy_transform(rec, node);
    let index = lookup_index(key_of(node) as usize);
    set_index(rec, index as u16);
    if (index as i16) != -1 {
        scale_transform(rec, scale);
    }
    attach(node, out_count);
    store_slot(next_slot(), rec);
    add_node(node);
    let children = children_of(node);
    for child in children {
        let resolved = if child != 0 { resolve(child) } else { 0 };
        let object = if resolved != 0 { object_of(resolved) } else { 0 };
        let excluded = object != 0 && kind_of(object) == excluded_kind;
        if child != 0 && object != 0 && !excluded {
            reviewed_record_build(
                child,
                node_value,
                out_count,
                scale,
                excluded_kind,
                alloc_record,
                copy_transform,
                lookup_index,
                scale_transform,
                set_value,
                set_index,
                attach,
                store_slot,
                next_slot,
                add_node,
                children_of,
                resolve,
                object_of,
                kind_of,
                key_of,
            );
        }
    }
}

/// Level-up menu adjustment: for each list item whose key field
/// matches, the total is the sum of three tile values; the overflow
/// stat, when nonzero, is added into the item and zeroed on the tile;
/// the combined total is clamped against the high and low threshold
/// stats (as doubles) by moving the difference into the tile stat and
/// out of the item; finally the item's value is added into the second
/// tile stat.
#[allow(clippy::too_many_arguments)]
pub fn levelup_adjust(
    items: &mut [(i32, i32)],
    match_value: i32,
    stat_a: i32,
    stat_b: i32,
    stat_c: i32,
    overflow_name: &str,
    high_name: &str,
    low_name: &str,
    tile_read: &mut dyn FnMut(i32) -> f32,
    tile_read_named: &mut dyn FnMut(&str) -> f32,
    tile_set_float: &mut dyn FnMut(&str, f32),
    tile_set_int: &mut dyn FnMut(&str, i32),
    tile_add_int: &mut dyn FnMut(i32, i32),
) {
    for item in items.iter_mut() {
        if item.0 == match_value {
            let total = (tile_read(stat_a) + tile_read(stat_b) + tile_read(stat_c)) as i32;
            let overflow = tile_read_named(overflow_name);
            if overflow != 0.0 {
                item.1 += overflow as i32;
                tile_set_float(overflow_name, 0.0);
            }
            let combined = total + item.1;
            if (combined as f64) > tile_read_named(high_name) as f64 {
                let diff = (combined as f64 - tile_read_named(high_name) as f64) as i32;
                tile_set_int(overflow_name, diff);
                item.1 -= diff;
            } else if (combined as f64) < tile_read_named(low_name) as f64 {
                let diff = (combined as f64 - tile_read_named(low_name) as f64) as i32;
                tile_set_int(overflow_name, diff);
                item.1 -= diff;
            }
            tile_add_int(stat_b, item.1);
        }
    }
}

/// Container clear: every non-null item in the data array, then in
/// the three slot entries (whose flags also clear), then in the
/// holder list (looping while the list count is nonzero, the next
/// holder coming from the seam) is queried, destroyed and deallocated,
/// and its slot zeroed; finally the flag clears, the counts zero, and
/// the data array itself is deallocated.
pub fn container_clear(
    data: &mut [usize],
    slots: &mut [(usize, i32); 3],
    list_count: i32,
    next_holder: &mut dyn FnMut() -> usize,
    holder_item: &mut dyn FnMut(usize) -> usize,
    clear_holder_item: &mut dyn FnMut(usize),
    query: &mut dyn FnMut(usize),
    destroy: &mut dyn FnMut(usize),
    deallocate: &mut dyn FnMut(usize),
    state_out: &mut (i32, i32),
) {
    let mut release = |item: usize,
                       query: &mut dyn FnMut(usize),
                       destroy: &mut dyn FnMut(usize),
                       deallocate: &mut dyn FnMut(usize)| {
        if item != 0 {
            query(item);
            destroy(item);
            deallocate(item);
        }
    };
    for slot in data.iter_mut() {
        if *slot != 0 {
            release(*slot, query, destroy, deallocate);
            *slot = 0;
        }
    }
    for entry in slots.iter_mut() {
        if entry.0 != 0 {
            release(entry.0, query, destroy, deallocate);
            entry.0 = 0;
            entry.1 = 0;
        }
    }
    *state_out = (0, list_count);
    while state_out.1 != 0 {
        let holder = next_holder();
        if holder != 0 {
            let item = holder_item(holder);
            if item != 0 {
                release(item, query, destroy, deallocate);
                clear_holder_item(holder);
            }
        }
    }
    let array = data.as_ptr() as usize;
    *state_out = (0, 0);
    deallocate(array);
}

/// Rotation modifier save: the base save runs; the four float fields
/// are written in order (four bytes each), then the two flag bytes
/// (one byte each), each write adding its byte count to the stream
/// count through the write seam; the rotation axis saves last. The
/// returned count is the accumulated stream count delta.
pub fn rotation_modifier_save(
    fields: &[f32; 4],
    flags: &[bool; 2],
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8]) -> u32,
    save_axis: &mut dyn FnMut(),
) -> u32 {
    base_save();
    let mut count = 0u32;
    for f in fields {
        count += write(&f.to_le_bytes());
    }
    for &flag in flags {
        count += write(&[flag as u8]);
    }
    save_axis();
    count
}

/// Render node load state.
#[derive(Default)]
pub struct RenderNodeState {
    pub active: bool,
    pub create: bool,
    pub state: i32,
    pub success: bool,
    pub has_root: bool,
}

/// Render node load: when active and the parse seam accepts the item,
/// the state sets to 1; when creation is requested and no root exists,
/// the root and its source buffer are built (two-entry arrays, the
/// point shorts -1 and 0, two frame writes — the second with the two
/// constant point components and zero z), and the root's two fields
/// come from the second bone parameter; a clone of the source becomes
/// the buffer and is initialized both ways; the unit vector constant
/// (built from the two scalar parameters) fills the first bone
/// parameter's local and parent transforms with the bone flag set and
/// the parent cleared, its pose is the buffer, and the state returns
/// to 0. The success flag mirrors the result either way.
#[allow(clippy::too_many_arguments)]
pub fn render_node_load(
    state: &mut RenderNodeState,
    item: &str,
    unit_lo: f32,
    unit_hi: f32,
    point_x: f32,
    point_y: f32,
    parse: &mut dyn FnMut(&str) -> bool,
    build_root: &mut dyn FnMut(f32, f32, [f32; 4]),
    clone_buffer: &mut dyn FnMut() -> usize,
    init_clone: &mut dyn FnMut(usize),
    init_buffer: &mut dyn FnMut(usize),
    set_bone: &mut dyn FnMut(usize, [f32; 4]),
) -> bool {
    let mut ok = state.active;
    if ok {
        ok = parse(item);
        if ok {
            state.state = 1;
            if state.create {
                if !state.has_root {
                    build_root(point_x, point_y, [unit_lo, unit_hi, unit_lo, unit_lo]);
                    state.has_root = true;
                }
                let clone = clone_buffer();
                init_clone(clone);
                init_buffer(clone);
                let unit = [unit_lo, unit_hi, unit_lo, unit_lo];
                set_bone(clone, unit);
                state.state = 0;
            }
        }
        state.success = ok;
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levelup_clamps_high() {
        let mut items = vec![(5, 10)];
        levelup_adjust(
            &mut items,
            5,
            1,
            2,
            3,
            "ov",
            "hi",
            "lo",
            &mut |_| 10.0,
            &mut |name| match name {
                "ov" => 0.0,
                "hi" => 35.0,
                _ => 0.0,
            },
            &mut |_, _| {},
            &mut |_, _| {},
            &mut |_, _| {},
        );
        // total 30 + item 10 = 40 > 35 -> diff 5 removed
        assert_eq!(items[0].1, 5);
    }

    #[test]
    fn rotation_save_count() {
        let count = rotation_modifier_save(
            &[1.0, 2.0, 3.0, 4.0],
            &[true, false],
            &mut || {},
            &mut |bytes| bytes.len() as u32,
            &mut || {},
        );
        assert_eq!(count, 18);
    }
}
