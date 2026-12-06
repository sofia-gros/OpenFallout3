//! Eleventh group of the 005e0000 block: the deleted-node prune,
//! the path build, the get-or-create, the locked update, the group
//! iteration, and the element resize.

/// 0x005e53b0: prunes the deleted-node chain against the queue's
/// keep set: the limit is twice the thread count; the keep list is
/// copied from the queue's buffers (an input slice here). Each chain
/// node found in the keep set is retained (prepended to the
/// retained chain, count incremented); the others are freed
/// (events). The keep buffer is freed (event); the head becomes the
/// retained chain and the count field takes the retained count.
pub fn prune_deleted(
    chain: &[u64],
    keep: &[u64],
    events: &mut Vec<(&'static str, u64)>,
) -> (Vec<u64>, u32) {
    events.push(("context_enter", 6));
    let mut retained: Vec<u64> = vec![];
    let mut count = 0u32;
    for node in chain {
        if keep.contains(node) {
            count += 1;
            retained.insert(0, *node);
        } else {
            events.push(("free_node", *node));
        }
    }
    events.push(("free_keep", 0));
    events.push(("context_exit", 0));
    (retained, count)
}

/// 0x005ed500: builds a path: with the global flag clear the result
/// is 2. On a tasklet thread the direct seam runs. Otherwise a
/// request is assembled (copies of start and goal through the copy
/// body, type 2, the owner field), the search seam runs, and a
/// result of 1 moves the path out (event) and returns 1; anything
/// else returns 2. The temporary objects are destroyed in reverse
/// order (events).
pub fn build_path(
    global_flag: u8,
    is_tasklet: &dyn Fn() -> bool,
    direct: &dyn Fn() -> i32,
    search: &dyn Fn() -> i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    if global_flag == 0 {
        return 2;
    }
    if is_tasklet() {
        return direct();
    }
    events.push("request_create");
    events.push("copy_start");
    events.push("copy_goal");
    events.push("result_create");
    events.push("search_create");
    let outcome = search();
    let result = if outcome == 1 {
        events.push("move_path_out");
        1
    } else {
        2
    };
    events.push("search_destroy");
    events.push("result_destroy");
    events.push("request_destroy");
    result
}

/// 0x005e4ce0: gets or creates the item for the input's key: a map
/// hit returns the found item. Otherwise an 88-byte allocation is
/// made (event); when it succeeds the item is constructed through
/// the construct seam and the allocation's ownership is released
/// without freeing; the result (possibly none) is inserted into the
/// map (event) and returned.
pub fn get_or_create(
    key: u32,
    lookup: &dyn Fn(u32) -> Option<u64>,
    allocate: &dyn Fn(u32) -> Option<u64>,
    construct: &dyn Fn(u64) -> Option<u64>,
    events: &mut Vec<(&'static str, u32)>,
) -> Option<u64> {
    if let Some(found) = lookup(key) {
        return Some(found);
    }
    let mut result = None;
    if let Some(memory) = allocate(88) {
        events.push(("allocate", 88));
        result = construct(memory);
    }
    events.push(("insert", key));
    result
}

/// 0x005ffb40: the locked update: the lock seam enters; the field
/// is set through the set seam (event) and the value field takes
/// the argument; a result object is constructed (event); when the
/// compute seam answers nonzero the apply seam runs (event),
/// otherwise the value field is zeroed. The result object is
/// destroyed (event) and the lock seam exits. Returns the final
/// value field.
pub fn locked_update(
    value: f32,
    compute: &dyn Fn(f32) -> bool,
    events: &mut Vec<&'static str>,
) -> f32 {
    events.push("lock");
    events.push("set_field");
    let mut field = value;
    events.push("construct_result");
    if compute(value) {
        events.push("apply_result");
    } else {
        field = 0.0;
    }
    events.push("destroy_result");
    events.push("unlock");
    field
}

/// 0x005e80b0: iterates the map's groups in order: for each item of
/// each group, a reference wrapper is taken (increment event), the
/// process seam runs, and the wrapper releases (event); each
/// group's owned reference releases after its items (event).
pub fn process_groups(
    groups: &[Vec<u64>],
    events: &mut Vec<(&'static str, u64)>,
) {
    for group in groups {
        for item in group {
            events.push(("inc_item", *item));
            events.push(("process_item", *item));
            events.push(("dec_item", *item));
        }
        events.push(("release_group", 0));
    }
}

/// An element array for the resize body.
#[derive(Default)]
pub struct ElemArray {
    pub data: Option<u64>,
    pub size: u32,
    pub capacity: u32,
}

/// 0x005ebdf0: resizes the element array: index zero defers to the
/// clear seam. Growth past capacity allocates on a zero capacity or
/// reserves through the reserve seam, sets the capacity, constructs
/// the new tail, and sets the size. Shrinking destroys the tail,
/// sets the size, and — with the flag and the index at most a
/// quarter of capacity — reserves down. In between, the tail is
/// constructed up to the index.
pub fn resize_elements(
    array: &mut ElemArray,
    index: u32,
    flag: bool,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    if index == 0 {
        events.push(("clear", flag as u32));
        return;
    }
    if index > array.capacity {
        if array.capacity == 0 {
            array.data = Some(allocate(index));
            events.push(("allocate", index));
        } else {
            events.push(("reserve", index));
        }
        array.capacity = index;
        events.push(("construct", index - array.size));
        array.size = index;
    } else if index < array.size {
        events.push(("destroy", array.size - index));
        array.size = index;
        if flag && index <= (array.capacity >> 2) {
            events.push(("reserve", index));
            array.capacity = index;
        }
    } else {
        events.push(("construct", index - array.size));
        array.size = index;
    }
}
