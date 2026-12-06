//! World-operation utility bodies: guarded add/remove with the
//! pending-operation counter bracket, cleanup lists, comparators
//! and the item quicksort.

/// The world-operation context counters: a nesting counter at
/// 0x84, a pending byte at 0x8c and the operations pointer at
/// 0x80.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WorldOpCounters {
    pub operations: usize,
    pub pad_0x04: [u8; 0x80],
    pub nesting: i32,
    pub pad_0x88: [u8; 0x04],
    pub pending: u8,
}

impl WorldOpCounters {
    /// Adds the value inside the counter bracket: both passes run
    /// (the second only when notification is wanted), and when the
    /// bracket closes with no pending byte and operations exist,
    /// the pending operations execute.
    pub fn add_with_bracket(
        &mut self,
        value: usize,
        should_notify: i32,
        pass_a: &mut dyn FnMut(usize, usize),
        pass_b: &mut dyn FnMut(usize, usize),
        execute: &mut dyn FnMut(usize),
    ) -> usize {
        let this = self as *mut Self as usize;
        self.nesting += 1;
        pass_a(this, value);
        if should_notify != 0 {
            pass_b(this, value);
        }
        self.nesting -= 1;
        if self.nesting == 0 && self.pending == 0 && self.operations != 0 {
            execute(this);
        }
        value
    }
}

/// The entity-add operation: fixes the collidable flags, then —
/// when the world is already inside a bracket — notifies and
/// detaches and returns; otherwise it brackets the same work and
/// executes pending operations at the end when appropriate.
pub fn world_add_entity(
    world: usize,
    entity: usize,
    fire_callbacks: i32,
    nesting: i32,
    has_targets: i32,
    pending_byte: u8,
    operations: usize,
    fix_flags: &mut dyn FnMut(usize),
    notify: &mut dyn FnMut(usize, usize),
    detach: &mut dyn FnMut(usize),
    set_nesting: &mut dyn FnMut(usize, i32),
    execute: &mut dyn FnMut(usize),
) {
    fix_flags(entity);
    if nesting != 0 {
        if fire_callbacks != 0 && has_targets != 0 {
            notify(world, entity);
        }
        detach(entity);
        return;
    }
    set_nesting(world, nesting + 1);
    if fire_callbacks != 0 && has_targets != 0 {
        notify(world, entity);
    }
    detach(entity);
    let remaining = nesting; // after decrement the bracket is closed
    if remaining != 0 {
        return;
    }
    if pending_byte != 0 {
        return;
    }
    if operations != 0 {
        execute(world);
    }
}

/// The cleanup list: both object lists are destroyed in reverse
/// order, then the final object.
pub fn cleanup_list_destroy(
    first: &[usize],
    second: &[usize],
    final_object: usize,
    destroy: &mut dyn FnMut(usize),
) {
    let mut i = first.len() as i32 - 1;
    while i >= 0 {
        destroy(first[i as usize]);
        i -= 1;
    }
    let mut j = second.len() as i32 - 1;
    while j >= 0 {
        destroy(second[j as usize]);
        j -= 1;
    }
    destroy(final_object);
}

/// The pointer comparator: a null second sorts after everything, a
/// null first before everything; otherwise the inner key at the
/// fixed offset decides.
pub fn compare_inner_key(a: usize, b: usize, key_of: &mut dyn FnMut(usize) -> u32) -> bool {
    if b == 0 {
        return false;
    }
    if a == 0 {
        return true;
    }
    key_of(a) < key_of(b)
}

/// The agent cleanup: clears the entity's owner field through the
/// agent, and when the agent is free and the world flag is set,
/// runs the world call and the agent's first virtual with 1.
pub fn agent_cleanup(
    context: usize,
    entity: usize,
    agent: usize,
    agent_field_20: i32,
    agent_field_4c: i32,
    world_flag: bool,
    clear_owner: &mut dyn FnMut(usize, usize),
    agent_call: &mut dyn FnMut(usize, usize),
    world_call: &mut dyn FnMut(usize, usize),
    agent_first: &mut dyn FnMut(usize, i32),
) {
    clear_owner(entity, agent);
    agent_call(agent, entity);
    if agent_field_20 != 0xffff && agent_field_4c == 0 && world_flag {
        world_call(context, agent);
        agent_first(agent, 1);
    }
}

/// The split operation: while operations are pending, build the
/// argument block (tag 0xc) and submit it; otherwise run the
/// direct worker with the two stored values.
pub fn split_operation(
    object: usize,
    pending: i32,
    owner: usize,
    other: usize,
    owner_value: i32,
    other_value: i32,
    submit: &mut dyn FnMut(usize, i32, usize, usize),
    direct: &mut dyn FnMut(usize, i32, i32),
) {
    if pending != 0 {
        submit(object, 0xc, owner, other);
        return;
    }
    direct(object, owner_value, other_value);
}

/// Propagates state: when the object's byte at 0xb8 is set, walk
/// the items in reverse and propagate into each whose low flag
/// bits are nonzero.
pub fn propagate_state(object: usize, flag_b8: u8, items: &[usize], flag_of: &mut dyn FnMut(usize) -> u8, propagate: &mut dyn FnMut(usize, usize)) {
    if flag_b8 != 0 {
        let mut index = items.len() as i32 - 1;
        while index >= 0 {
            let item = items[index as usize];
            if (flag_of(item) & 3) != 0 {
                propagate(object, item);
            }
            index -= 1;
        }
    }
}

/// The holder delta adjustment: with a node present at the
/// holder's +0x28, subtract the delta fields from this object's
/// three fields and adjust the node's packed coordinates.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct DeltaFields {
    pub field_0x0c: i32,
    pub field_0x10: i32,
    pub field_0x14: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct DeltaNode {
    pub pad_0x00: [u8; 0x14],
    pub coord_0x14: u16,
    pub coord_0x16: u16,
    pub coord_0x18: i32,
}

pub fn holder_delta_adjust(
    fields: &mut DeltaFields,
    node: Option<&mut DeltaNode>,
    delta_04: i32,
    delta_08: i32,
    delta_0c: i32,
) {
    if let Some(n) = node {
        fields.field_0x0c -= delta_04;
        fields.field_0x10 -= delta_08;
        fields.field_0x14 -= delta_0c;
        let dy = n.coord_0x18 - delta_0c;
        let dx = n.coord_0x14 as i32 - delta_04;
        n.coord_0x16 = (n.coord_0x16 as i32 - delta_08) as u16;
        n.coord_0x14 = dx as u16;
        n.coord_0x18 = dy;
    }
}

/// The item quicksort: middle pivot, two-finger partition, recurse
/// on the low side and loop on the high side.
pub fn item_quicksort(items: &mut [usize], low: i32, high: i32, less: &mut dyn FnMut(usize, usize) -> bool) {
    let mut low = low;
    let mut high = high;
    'begin: loop {
        let mut i = high;
        let mut j = low;
        let pivot = items[((low + high) >> 1) as usize];
        loop {
            while less(items[j as usize], pivot) {
                j += 1;
            }
            while less(pivot, items[i as usize]) {
                i -= 1;
            }
            if i >= j {
                if i != j {
                    items.swap(i as usize, j as usize);
                }
                i -= 1;
                j += 1;
            }
            if j > i {
                break;
            }
        }
        if low < i {
            item_quicksort(items, low, i, less);
        }
        if j < high {
            low = j;
            continue 'begin;
        }
        break;
    }
}

/// The world destructor sequence: an outer context is built, the
/// global counter decremented; inside an inner context the member
/// at 0x10 is released (virtual call, member release, null); then
/// the virtual runs again, the cleanup helper runs, five stored
/// pointers are freed through the global allocator in field
/// order, every non-null item is deleted, the count is zeroed,
/// and the tail member is released.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldDestroyState {
    pub pad_0x00: [u8; 0x10],
    pub member_0x10: usize,
    pub pad_0x18: [u8; 0x14],
    pub ptr_0x2c: i32,
    pub pad_0x30: [u8; 0x04],
    pub ptr_0x34: i32,
    pub pad_0x38: [u8; 0x04],
    pub ptr_0x3c: i32,
    pub pad_0x40: [u8; 0x04],
    pub ptr_0x44: i32,
    pub pad_0x48: [u8; 0x04],
    pub ptr_0x4c: i32,
}

pub fn world_destroy(
    state: &mut WorldDestroyState,
    items: &[usize],
    clear_items: &mut dyn FnMut(),
    counter: &mut i32,
    context: &mut dyn FnMut(i32),
    virtual_call: &mut dyn FnMut(),
    release_member: &mut dyn FnMut(usize),
    cleanup: &mut dyn FnMut(),
    free_pointer: &mut dyn FnMut(i32),
    delete_item: &mut dyn FnMut(usize),
    release_tail: &mut dyn FnMut(),
) {
    context(0x10);
    *counter -= 1;
    {
        context(0x10);
        if state.member_0x10 != 0 {
            virtual_call();
            release_member(state.member_0x10);
            state.member_0x10 = 0;
        }
    }
    virtual_call();
    cleanup();
    free_pointer(state.ptr_0x2c);
    free_pointer(state.ptr_0x34);
    free_pointer(state.ptr_0x3c);
    free_pointer(state.ptr_0x44);
    free_pointer(state.ptr_0x4c);
    for item in items {
        if *item != 0 {
            delete_item(*item);
        }
    }
    clear_items();
    release_tail();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicksort_orders() {
        let mut items = [5usize, 2, 9, 1, 7, 3];
        let mut less = |a: usize, b: usize| a < b;
        item_quicksort(&mut items, 0, 5, &mut less);
        assert_eq!(items, [1, 2, 3, 5, 7, 9]);
    }

    #[test]
    fn comparator_nulls() {
        let mut key = |_: usize| 7u32;
        assert!(!compare_inner_key(1, 0, &mut key));
        assert!(compare_inner_key(0, 1, &mut key));
        assert!(!compare_inner_key(1, 2, &mut key));
    }
}

impl Default for WorldOpCounters {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
