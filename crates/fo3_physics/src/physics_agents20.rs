//! AABB-tree and record-pool bodies: map stores, recursive node
//! merges and bounds updates, pool growth and record pops.

/// A 32-byte block value (two four-float halves).
pub type Block32 = [[f32; 4]; 2];

/// The map store: when the current key matches, copy the halves in
/// reverse order into the existing entry; otherwise probe, copy
/// in forward order, and insert with the old key.
pub fn map_store_block(
    current_key: i32,
    key: i32,
    src: &Block32,
    get_entry: &mut dyn FnMut(i32) -> usize,
    read_block: &mut dyn FnMut(usize) -> Block32,
    write_block: &mut dyn FnMut(usize, &Block32),
    probe: &mut dyn FnMut(i32) -> u32,
    insert: &mut dyn FnMut(i32, i32, u32),
) {
    if current_key == key {
        let out = get_entry(key);
        let mut block = read_block(out);
        block[1] = src[1];
        block[0] = src[0];
        write_block(out, &block);
        return;
    }
    let tmp = probe(key);
    let out = get_entry(key);
    let mut block = read_block(out);
    block[0] = src[0];
    block[1] = src[1];
    write_block(out, &block);
    insert(current_key, key, tmp);
}

/// A tree node for the merge: flags, two child keys, a value word
/// and the min/max corners.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MergeNode {
    pub flags: u32,
    pub pad_0x04: [u8; 0x1c],
    pub child_left: i32,
    pub child_right: i32,
    pub value_0x2c: i32,
    pub min_corner: [f32; 4],
    pub max_corner: [f32; 4],
}

/// Merges the node: stores the value, and for non-leaf nodes sets
/// both children's flag words, recurses into both, then takes the
/// component-wise min/max of the children's corners.
pub fn merge_node(
    node: &mut MergeNode,
    a: i32,
    b: i32,
    get_node: &mut dyn FnMut(i32) -> usize,
    read_node: &mut dyn FnMut(usize) -> MergeNode,
    write_node: &mut dyn FnMut(usize, &MergeNode),
) {
    node.value_0x2c = b;
    if (node.flags & 0x8000_0000) == 0 {
        let left_addr = get_node(node.child_left);
        let right_addr = get_node(node.child_right);
        let mut left = read_node(left_addr);
        let mut right = read_node(right_addr);
        left.flags = (left.flags & 0x8000_0000) | (a as u32);
        right.flags = (right.flags & 0x8000_0000) | (a as u32);
        let left_key = node.child_left;
        let right_key = node.child_right;
        merge_node(&mut left, left_key, right_key, get_node, read_node, write_node);
        merge_node(&mut right, right_key, b, get_node, read_node, write_node);
        for i in 0..4 {
            node.min_corner[i] = left.min_corner[i].min(right.min_corner[i]);
            node.max_corner[i] = left.max_corner[i].max(right.max_corner[i]);
        }
        write_node(left_addr, &left);
        write_node(right_addr, &right);
    }
}

/// A bounds node: six unsigned-short bound fields and the flag
/// word at 0x10, with child keys at 0x0c and 0x0e.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct BoundsNode {
    pub bound_0x00: u16,
    pub bound_0x02: u16,
    pub bound_0x04: u16,
    pub bound_0x06: u16,
    pub bound_0x08: u16,
    pub bound_0x0a: u16,
    pub child_0x0c: u16,
    pub child_0x0e: u16,
    pub flags_0x10: u16,
    pub value_0x12: u16,
}

/// Updates the bounds node: stores the second value, and for
/// non-leaf nodes propagates the first value into both children,
/// recurses, then takes the component-wise maxima of the six
/// bound fields (each takes the smaller of the two children).
pub fn update_bounds_node(
    node: &mut BoundsNode,
    value: u16,
    value2: u16,
    get_child: &mut dyn FnMut(u16) -> usize,
    read_node: &mut dyn FnMut(usize) -> BoundsNode,
    write_node: &mut dyn FnMut(usize, &BoundsNode),
) {
    node.value_0x12 = value2;
    if (node.flags_0x10 & 0x8000) != 0 {
        return;
    }
    let c1_addr = get_child(node.child_0x0c);
    let c2_addr = get_child(node.child_0x0e);
    let mut c1 = read_node(c1_addr);
    let mut c2 = read_node(c2_addr);
    c1.flags_0x10 = (c1.flags_0x10 & 0x8000) | value;
    c2.flags_0x10 = (c2.flags_0x10 & 0x8000) | value;
    let k1 = node.child_0x0c;
    let k2 = node.child_0x0e;
    update_bounds_node(&mut c1, k1, k2, get_child, read_node, write_node);
    update_bounds_node(&mut c2, k2, value2, get_child, read_node, write_node);
    node.bound_0x06 = c1.bound_0x06.min(c2.bound_0x06);
    node.bound_0x00 = c1.bound_0x00.min(c2.bound_0x00);
    node.bound_0x08 = c1.bound_0x08.min(c2.bound_0x08);
    node.bound_0x02 = c1.bound_0x02.min(c2.bound_0x02);
    node.bound_0x0a = c1.bound_0x0a.min(c2.bound_0x0a);
    node.bound_0x04 = c1.bound_0x04.min(c2.bound_0x04);
    write_node(c1_addr, &c1);
    write_node(c2_addr, &c2);
}

/// The tree header clear: the subobject at +0x1c is cleared, then
/// the three fields are reset (0, 0x7fffffff, 0).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct TreeHeader {
    pub pad_0x00: [u8; 0x10],
    pub field_0x10: i32,
    pub field_0x14: i32,
    pub field_0x18: i32,
}

impl TreeHeader {
    pub fn clear(&mut self, clear_sub: &mut dyn FnMut(usize)) {
        clear_sub((self as *mut Self as usize) + 0x1c);
        self.field_0x10 = 0;
        self.field_0x14 = 0x7fff_ffff;
        self.field_0x18 = 0;
    }

    /// The short variant: the middle field is an unsigned short
    /// reset to 0x7fff.
    pub fn clear_short(&mut self, clear_sub: &mut dyn FnMut(usize)) {
        clear_sub((self as *mut Self as usize) + 0x1c);
        self.field_0x10 = 0;
        self.field_0x14 = 0x7fff;
        self.field_0x18 = 0;
    }
}

/// Appends an element to the short array, growing by a factor of
/// two when the count reaches the masked capacity; returns the
/// element address token.
pub fn append_short_element(
    count: &mut i32,
    capacity: u32,
    elements: usize,
    value: u16,
    grow: &mut dyn FnMut(i32),
    write: &mut dyn FnMut(usize, u16),
) -> usize {
    if *count == (capacity & 0x3fff_ffff) as i32 {
        grow(2);
    }
    let element = elements + (*count as usize) * 2;
    write(element, value);
    *count += 1;
    element
}

/// The record-pool add: when empty, allocate (type + 0x80)
/// records first; then take the top available slot, decrement the
/// count, store the record and return the slot.
pub fn record_pool_add(
    count: &mut i32,
    pool_type: i32,
    available: &[u16],
    first: i32,
    second: i32,
    allocate: &mut dyn FnMut(u16, i32, i32),
    store: &mut dyn FnMut(u16),
) -> u16 {
    if *count == 0 {
        allocate((pool_type + 0x80) as u16, first, second);
    }
    let slot = available[(*count - 1) as usize];
    *count -= 1;
    store(slot);
    slot
}

/// The glyph-record pop: when the stack is empty, allocate more
/// records; then pop the top char and return the record address.
pub fn glyph_record_pop(
    stack_count: &mut i32,
    record_count: i32,
    stack: &[u16],
    records: usize,
    allocate: &mut dyn FnMut(u16),
    out_char: &mut u16,
) -> usize {
    if *stack_count == 0 {
        allocate((0x80 + record_count) as u16);
    }
    *out_char = stack[(*stack_count - 1) as usize];
    *stack_count -= 1;
    records + (*out_char as usize) * 0x20
}

/// The handle-pool grow: resize the handles, reserve the free
/// list, push the new indices in reverse, and resolve the handle
/// when the index is not the sentinel.
pub fn handle_pool_grow(
    old_size: i32,
    new_size: i32,
    index: i32,
    handles: usize,
    set_size: &mut dyn FnMut(i32),
    reserve: &mut dyn FnMut(i32),
    push: &mut dyn FnMut(i32),
) -> usize {
    set_size(new_size);
    reserve(new_size);
    let mut i = new_size - 1;
    while i >= old_size {
        push(i);
        i -= 1;
    }
    if index != 0x7fff_ffff {
        return handles + (index as usize) * 0x20;
    }
    0
}

/// The tree-node release: with the leaf flag clear, find the
/// other node and free it; otherwise reset the value and node
/// pointer. The node itself is always freed and the length
/// decremented.
pub fn tree_node_release(
    flags: u16,
    node: usize,
    find_other: &mut dyn FnMut(usize) -> usize,
    free: &mut dyn FnMut(usize),
    reset: &mut dyn FnMut(),
    length: &mut i32,
) {
    if (flags & 0x8000) == 0 {
        let other = find_other(node);
        free(other);
    } else {
        reset();
    }
    free(node);
    *length -= 1;
}

/// The element-pool allocation: grow by cursor + 128 when the
/// free list is empty, then pop the back index and store the
/// element there.
pub fn elem_pool_alloc(
    free_count: i32,
    cursor: i32,
    a1: i32,
    a2: i32,
    grow: &mut dyn FnMut(i32, i32, i32),
    pop_back: &mut dyn FnMut() -> i32,
    store: &mut dyn FnMut(i32),
) -> i32 {
    if free_count == 0 {
        grow(cursor + 128, a1, a2);
    }
    let idx = pop_back();
    store(idx);
    idx
}

/// The item pop: grow when empty, then take the top item,
/// decrement, and return base + (item * 3 << 4).
pub fn item_pop(
    count: &mut i32,
    value: i32,
    items: &[i32],
    base: usize,
    grow: &mut dyn FnMut(i32, i32, i32),
    first: i32,
    second: i32,
) -> usize {
    if *count == 0 {
        grow(value + 0x80, first, second);
    }
    let output = items[(*count - 1) as usize];
    *count -= 1;
    ((output * 3) << 4) as usize + base
}

/// The deleting destroy: installs the class table, releases the
/// base and the subobject, and frees the memory (size 0x80) when
/// flag bit 0 is set; returns this.
pub fn pool_destroy(
    object: usize,
    table: usize,
    flags: u8,
    set_table: &mut dyn FnMut(usize, usize),
    release_base: &mut dyn FnMut(usize),
    release_sub: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize, i32),
) -> usize {
    set_table(object, table);
    release_base(object);
    release_sub(object);
    if flags & 1 != 0 {
        free(object, 0x80);
    }
    object
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_clear() {
        let mut h = TreeHeader { field_0x10: 5, field_0x14: 5, field_0x18: 5, ..Default::default() };
        let mut clear = |_: usize| {};
        h.clear(&mut clear);
        assert_eq!((h.field_0x10, h.field_0x14, h.field_0x18), (0, 0x7fff_ffff, 0));
    }

    #[test]
    fn item_pop_address() {
        let mut count = 2;
        let items = [10, 20];
        let mut grow = |_: i32, _: i32, _: i32| {};
        let addr = item_pop(&mut count, 0, &items, 0x1000, &mut grow, 0, 0);
        assert_eq!(addr, 0x1000 + ((20 * 3) << 4) as usize);
        assert_eq!(count, 1);
    }
}
