//! Stored-value queries: the recurring shape is "no data -> 0 or a default,
//! a stored flag bit clear -> the stored value, otherwise ask the provider".

/// Integer query: source value when present, else 77.0, truncated to int.
pub fn query_int_value(source: Option<f32>) -> i32 {
    let result = source.unwrap_or(77.0);
    result as i32
}

/// Integer query: value when present, else the supplied global default,
/// truncated to int.
pub fn query_int_value_or(source: Option<f32>, default: f32) -> i32 {
    let value = source.unwrap_or(default);
    value as i32
}

/// Unsigned query: value when the global exists, else 1.0, truncated.
pub fn query_unsigned_value(global: Option<f32>) -> u32 {
    let value = global.unwrap_or(1.0);
    value as u32
}

/// Unsigned query scaled by 24 and floored before truncation.
pub fn query_unsigned_value_scaled(global: Option<f32>) -> u32 {
    let value = global.unwrap_or(1.0);
    // The product is stored as float (fstp DWORD at 0x6e2b21) before it
    // is reloaded and passed, as a double, to floor.
    let product = (value as f64 * 24.0) as f32;
    let value = (product as f64).floor();
    (value as f32) as u32
}

/// Table lookup by a computed index: the stored float (or 1.0) truncated,
/// taken modulo 7; a valid slot yields its second field, an empty slot 0,
/// and an out-of-range remainder yields the sentinel 0x0e10e10.
pub fn query_table_entry(source: Option<f32>, table: &[Option<i32>]) -> i32 {
    let value = source.unwrap_or(1.0);
    let count = value as u32;
    let remainder = (count % 7) as i32;
    if remainder != -1 && remainder < 7 {
        if let Some(entry) = table.get(remainder as usize).copied().flatten() {
            return entry;
        }
        return 0;
    }
    0x0e10_e10
}

/// The stored-or-provider family, parameterised by which flag bit decides.
pub fn stored_or_provider(
    data: Option<(f32, u32)>,
    flag_shift: u32,
    provider: &mut dyn FnMut() -> f32,
) -> f32 {
    let Some((value, flags)) = data else {
        return 0.0;
    };
    if ((!(flags >> flag_shift)) & 1) == 0 {
        value
    } else {
        provider()
    }
}

/// Same family where the deciding bit is the stored bitfield flag itself.
pub fn stored_or_provider_stored_bit(
    data: Option<(f32, bool)>,
    provider: &mut dyn FnMut() -> f32,
) -> f32 {
    let Some((value, stored)) = data else {
        return 0.0;
    };
    if !stored {
        return provider();
    }
    value
}

/// Same family where the data itself reports whether it is dynamic
/// (negation of bit 1 of its flags).
pub fn stored_or_dynamic(
    data: Option<(f32, u32)>,
    provider: &mut dyn FnMut() -> f64,
) -> f32 {
    let Some((value, flags)) = data else {
        return 0.0;
    };
    if ((flags >> 1) & 1) != 0 {
        value
    } else {
        provider() as f32
    }
}

/// Floor of a provider value, as an integer (ties and negatives follow the
/// canon's branch: below the whole part subtracts one more).
pub fn floored_provider_value(provider_value: f32) -> i32 {
    let whole = provider_value as i32 as f32;
    let result = if !(provider_value - whole >= 0.0) {
        whole - 1.0
    } else {
        whole
    };
    result as i32
}

/// Nested forward: read the value held inside the state object.
pub fn forward_nested_value(state_value: i32) -> i32 {
    state_value
}

/// Holder query: ask the holder for its value object; when it exists, run
/// its predicate, otherwise false.
pub fn holder_predicate(
    holder_value: Option<bool>,
) -> bool {
    holder_value.unwrap_or(false)
}

/// Three-gate predicate: all three checks in order, short-circuited.
pub fn three_gate_predicate(
    first: &mut dyn FnMut() -> bool,
    second: &mut dyn FnMut() -> bool,
    third: &mut dyn FnMut() -> bool,
) -> i32 {
    if !first() && second() && !third() {
        return 1;
    }
    0
}

/// Capacity sanity: false only when the upper bound exceeds the lower by
/// more than 0x500000.
pub fn capacity_is_sane(lower: u32, upper: u32) -> bool {
    let mut result = true;
    if upper > lower && upper - lower > 0x50_0000 {
        result = false;
    }
    result
}

/// State predicate: present and its byte flag clear.
pub fn present_and_flag_clear(present: u32, flag: u8) -> bool {
    if present != 0 && flag == 0 {
        return true;
    }
    false
}

/// Child value query: the child's stored value when a child exists, else 0.
pub fn child_stored_value(child: Option<i32>) -> i32 {
    if let Some(value) = child {
        return value;
    }
    0
}

/// Process predicate query: the process's predicate result when a process
/// exists, else false.
pub fn process_predicate(process: Option<bool>) -> bool {
    if let Some(result) = process {
        return result;
    }
    false
}

/// Selector index adjustment: a non-positive timer on present state returns
/// the index unchanged; matching the current actor with state absent or
/// without the 0x44 mask adds 3; not matching with state absent or with the
/// inverted bit adds 3; otherwise unchanged.
pub fn selector_index(
    state: Option<(f32, u32, u32)>,
    is_current_actor: bool,
    index: i32,
) -> i32 {
    if let Some((timer, _, _)) = state {
        if timer <= 0.0 {
            return index;
        }
    }
    if is_current_actor && (state.is_none() || (state.unwrap().1 & 0x44) == 0) {
        return index + 3;
    }
    if !is_current_actor && (state.is_none() || (((!((state.unwrap().2 >> 8) as u8)) & 1) != 0)) {
        return index + 3;
    }
    index
}

/// Animation state predicate: states 2, 5, 6, 8 and 9 are true.
pub fn animation_state_is_active(state: i8) -> bool {
    matches!(state, 2 | 5 | 6 | 8 | 9)
}

/// Query with a double fetch: the fallback object is replaced only when the
/// query returns an object (the query runs twice when it returns one, once
/// otherwise in this model the seam records its own calls); the result is
/// bit 1 of the object's flags.
pub fn query_selected_bit(
    fallback: Option<u32>,
    query: &mut dyn FnMut() -> Option<u32>,
) -> bool {
    let mut object = fallback;
    if query().is_some() {
        object = query();
    }
    if let Some(flags) = object {
        let flag = ((flags >> 1) & 1) as u8;
        return flag != 0;
    }
    false
}

/// Date string parts: year (or its default), day (or its default) and the
/// month converted through a char cast (or 7), formatted as
/// (month + 1, day as char, year % 100).
pub fn date_parts(
    year: Option<f32>,
    month: Option<f32>,
    day: Option<f32>,
    year_default: f32,
    day_default: f32,
) -> String {
    let y = year.unwrap_or(year_default);
    let d = day.unwrap_or(day_default);
    let m = if let Some(v) = month {
        v as i8 as i32
    } else {
        7
    };
    format!("{:02}.{:02}.{:02}", m + 1, d as i8 as i32, (y as u32) % 100)
}

/// Value reset constructor: eleven float fields and the first int field to
/// -1.0 / -1, the second int to -1, two floats to 0, a bool to false and a
/// trailing int to 0. Returns the field tuple in canon assignment order.
pub fn reset_values() -> ([f32; 11], i32, i32, f32, f32, bool, i32) {
    let value = -1.0f32;
    let floats = [value; 11];
    (floats, -1, -1, 0.0, 0.0, false, 0)
}

/// Pair insertion into two parallel arrays: the index is the first array's
/// count, both arrays insert at that index, and the index is returned.
pub fn insert_pair<T: Copy>(
    first: &mut Vec<T>,
    second: &mut Vec<T>,
    a: T,
    b: T,
    insert_at: &mut dyn FnMut(&mut Vec<T>, usize, T),
) -> usize {
    let index = first.len();
    insert_at(first, index, a);
    insert_at(second, index, b);
    index
}

/// One linked queue node: a value plus the next node id (0 = none).
#[derive(Clone, Copy)]
pub struct QueueNode<T: Copy> {
    pub value: T,
    pub next: usize,
    pub id: usize,
}

/// Queue pop: when a head node exists, copy its value out, advance the head
/// to its next node, free the old node through the pool seam and return the
/// value; otherwise return None.
pub fn queue_pop<T: Copy>(
    head: &mut Option<QueueNode<T>>,
    nodes: &[QueueNode<T>],
    free: &mut dyn FnMut(usize),
) -> Option<T> {
    let node = (*head)?;
    let out = node.value;
    *head = if node.next == 0 {
        None
    } else {
        nodes.iter().find(|n| n.id == node.next).copied()
    };
    free(node.id);
    Some(out)
}

/// Map iteration step: run the iterator (which yields its new position and
/// the produced pair's key and value), store the position, return the key.
pub fn map_step_key(
    iterate: &mut dyn FnMut() -> (i32, i32, i32),
    position_slot: &mut i32,
) -> i32 {
    let (pos, key, _value) = iterate();
    *position_slot = pos;
    key
}

/// Map value store: run the map assignment for a key converted to a 64-bit
/// value, discarding the produced result value, and keep the returned map
/// value in the owner's slot.
pub fn map_store(slot: &mut u32, key: i32, assign: &mut dyn FnMut(i64) -> (u32, u64)) {
    let (value, _result) = assign(key as i64);
    *slot = value;
}

/// Child flag bit query: the child's flag word (0 without a child),
/// shifted right by 9 and masked to one bit.
pub fn child_flag_bit(child_flags: Option<u32>) -> u8 {
    let flags = child_flags.unwrap_or(0);
    ((flags >> 9) & 1) as u8
}

/// Self forward: pass this object to the callee and return its result.
pub fn forward_self_query(id: u32, callee: &mut dyn FnMut(u32) -> i32) -> i32 {
    callee(id)
}

/// Nested forward returning a byte: read the sub-object's result.
pub fn forward_nested_byte(sub_result: u8) -> u8 {
    sub_result
}

/// Child-list update: run the list update with (a, b, 0), store its return
/// as the new data handle, and return the 64-bit result truncated to int.
pub fn list_child_update(
    data_slot: &mut u32,
    update: &mut dyn FnMut() -> (u32, u64),
) -> i32 {
    let (data, result) = update();
    *data_slot = data;
    result as i32
}

/// Two-stage predicate: the first stage returns true immediately when the
/// owner test fails and the node's three checks pass in order; otherwise
/// the query stage (with code 0x35) decides the result, default false.
pub fn two_stage_predicate(
    owner_test: &mut dyn FnMut() -> bool,
    node_first: &mut dyn FnMut() -> bool,
    node_second: &mut dyn FnMut() -> bool,
    node_third: &mut dyn FnMut() -> bool,
    query_stage: &mut dyn FnMut(u32) -> bool,
) -> bool {
    let mut result = false;
    if !owner_test() && !node_first() && node_second() && !node_third() {
        return true;
    }
    if query_stage(0x35) {
        result = true;
    }
    result
}