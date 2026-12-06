//! First group of the 005e0000 block: locked getters, the refcount
//! assignment, the guarded clear, the input processing body, the
//! entry-range init, the array reserve, and the resource init.

/// A recursive lock: owner token plus recursion count.
#[derive(Clone, Copy, Default)]
pub struct Lock {
    pub owner: i32,
    pub count: i32,
}

impl Lock {
    /// The unlock step: decrement the count; when it reaches zero,
    /// the owner is released through the compare-exchange seam
    /// (modelled as clearing the owner, with an event).
    pub fn unlock(&mut self, events: &mut Vec<&'static str>) {
        self.count = self.count.wrapping_sub(1);
        if self.count == 0 {
            self.owner = 0;
            events.push("release_owner");
        }
    }
}

/// Shared shape of 0x005e3120 / 0x005e3160: lock through the lock seam
/// (event), read the value field, unlock, return the value.
pub fn locked_get(lock: &mut Lock, value: u64, events: &mut Vec<&'static str>) -> u64 {
    events.push("lock");
    let result = value;
    lock.unlock(events);
    result
}

/// 0x005e3120: locked getter for the value at offset 0xf0.
pub fn locked_get_a(lock: &mut Lock, value: u64, events: &mut Vec<&'static str>) -> u64 {
    locked_get(lock, value, events)
}

/// 0x005e3160: locked getter for the value at offset 0xe0.
pub fn locked_get_b(lock: &mut Lock, value: u64, events: &mut Vec<&'static str>) -> u64 {
    locked_get(lock, value, events)
}

/// A reference cell for the assignment body.
#[derive(Clone, Copy, Default)]
pub struct RefCell {
    pub count: i32,
    pub destroyed: bool,
}

/// The value assigned by the assignment body: a first reference, two
/// scalars, and a tail holding a target whose embedded reference is
/// managed the same way.
#[derive(Clone, Copy, Default)]
pub struct RefValue {
    pub first: Option<usize>,
    pub second: i32,
    pub third: i32,
    pub tail_target: Option<usize>,
}

/// 0x005ea320: assignment with refcount management. The decrement
/// seam is bound once at the start. When the first reference changes:
/// the old one is decremented and destroyed when the decrement
/// returns zero, the new one is stored and incremented. The two
/// scalars copy unconditionally. The tail target is then assigned
/// with the same release/acquire pattern on its embedded reference.
pub fn assign_ref_value(
    this: &mut RefValue,
    other: &RefValue,
    refs: &mut [RefCell],
    targets: &mut [RefCell],
    decrement: &dyn Fn(&mut i32) -> i32,
    increment: &dyn Fn(&mut i32),
    events: &mut Vec<(&'static str, usize)>,
) {
    if this.first != other.first {
        if let Some(old) = this.first {
            if decrement(&mut refs[old].count) == 0 {
                refs[old].destroyed = true;
                events.push(("destroy_ref", old));
            }
        }
        this.first = other.first;
        if let Some(n) = this.first {
            increment(&mut refs[n].count);
        }
    }
    this.second = other.second;
    this.third = other.third;
    if this.tail_target != other.tail_target {
        if let Some(old) = this.tail_target {
            if decrement(&mut targets[old].count) == 0 {
                targets[old].destroyed = true;
                events.push(("destroy_target_ref", old));
            }
        }
        this.tail_target = other.tail_target;
        if let Some(n) = this.tail_target {
            increment(&mut targets[n].count);
        }
    }
}

/// An owning buffer for the guarded clear.
#[derive(Default)]
pub struct GuardedBuffer {
    pub vtable: &'static str,
    pub data: Option<u64>,
    pub size: u32,
    pub capacity: u32,
}

/// 0x005ebb20: installs the guard vtable (event); the guard's scope
/// exit restores the base vtable and clears through the member seam.
/// Inside the scope, a present buffer is freed through the global
/// seam and the fields are zeroed — so the scope-exit clear finds no
/// data. Event order reflects the full trace.
pub fn guarded_clear(buf: &mut GuardedBuffer, events: &mut Vec<&'static str>) {
    buf.vtable = "guard_table";
    events.push("install_guard_vtable");
    if buf.data.is_some() {
        events.push("free_global");
        buf.data = None;
        buf.capacity = 0;
        buf.size = 0;
    }
    // guard destruction: ClearBase
    buf.vtable = "base_table";
    events.push("install_base_vtable");
    if buf.data.is_some() {
        events.push("free_member");
        buf.data = None;
        buf.capacity = 0;
        buf.size = 0;
    }
}

/// Three token lists for the input-processing body.
#[derive(Default)]
pub struct TokenLists {
    pub list_a: Vec<u64>,
    pub list_b: Vec<u64>,
    pub list_c: Vec<u64>,
}

/// 0x005e6780: processes one input. When the input's form has type
/// byte 0x1c and its flag seam is clear, the process seam runs. The
/// first list removes the input token. When the second list contains
/// the input token, it removes it there too and the body returns.
/// Otherwise, when the third list lacks the input's id, the id is
/// added to it.
pub fn process_input(
    form_type: u8,
    form_flag: &dyn Fn() -> bool,
    input_token: u64,
    input_id: u64,
    lists: &mut TokenLists,
    events: &mut Vec<&'static str>,
) {
    if form_type == 0x1c && !form_flag() {
        events.push("process_form");
    }
    if let Some(pos) = lists.list_a.iter().position(|t| *t == input_token) {
        lists.list_a.remove(pos);
    }
    events.push("remove_from_a");
    if lists.list_b.contains(&input_token) {
        if let Some(pos) = lists.list_b.iter().position(|t| *t == input_token) {
            lists.list_b.remove(pos);
        }
        events.push("remove_from_b");
        return;
    }
    if !lists.list_c.contains(&input_id) {
        lists.list_c.push(input_id);
        events.push("add_to_c");
    }
}

/// 0x005eb010: runs the entry-init seam on each of `count` consecutive
/// entries, in order. With count zero nothing runs.
pub fn init_entry_range(count: u32, events: &mut Vec<u32>) {
    let mut i = 0;
    let mut remaining = count;
    if remaining > 0 {
        loop {
            events.push(i);
            i += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// A growable array header for the reserve body.
#[derive(Default)]
pub struct ArrayHeader {
    pub data: Option<u64>,
    pub size: u32,
    pub capacity: u32,
}

/// 0x005eb040: reserves the array. With data present and copy_count
/// equal to capacity, the reallocate seam replaces the buffer (the
/// capacity field is not updated on this path). With data present
/// otherwise, a new buffer is allocated, the move seam copies
/// copy_count elements, the old buffer is freed, and the new buffer
/// is stored (capacity again unchanged). Without data, the allocate
/// seam runs and both capacity and data are set.
pub fn array_reserve(
    array: &mut ArrayHeader,
    next_capacity: u32,
    copy_count: u32,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    if array.data.is_some() {
        if copy_count == array.capacity {
            events.push(("reallocate", next_capacity));
            array.data = Some(allocate(next_capacity));
        } else {
            let next = allocate(next_capacity);
            events.push(("allocate", next_capacity));
            events.push(("move", copy_count));
            events.push(("free_old", 0));
            array.data = Some(next);
        }
    } else {
        let next = allocate(next_capacity);
        events.push(("allocate", next_capacity));
        array.capacity = next_capacity;
        array.data = Some(next);
    }
}

/// 0x005e31d0: resource init: the manager seam's first check must
/// pass, then its second check (the manager is fetched again, as in
/// the original); then the two sub-objects are created through the
/// allocation seams in order.
pub fn init_resource(
    check_a: &dyn Fn() -> bool,
    check_b: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if !check_a() {
        return false;
    }
    if !check_b() {
        return false;
    }
    events.push("create_a");
    events.push("create_b");
    true
}
