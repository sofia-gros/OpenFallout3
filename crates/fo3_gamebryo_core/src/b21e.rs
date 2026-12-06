//! Fifth batch: counting loops, refcount assignment, decision
//! tree evaluation, range removal, and geometry tests.

// 00c48fe0: count entries of type 7 or 8 — a hit also skips the
// next entry (the inner increment plus the loop increment).
pub fn count_type_7_or_8(values: &[i32]) -> i32 {
    let mut count = 0;
    let mut i = 0;
    while i < values.len() {
        if values[i] == 7 || values[i] == 8 {
            count += 1;
            i += 1;
        }
        i += 1;
    }
    count
}

// 00c5ce40: pop the front node: the head advances to the node's
// next; the result is the node's value at offset 8; when the head
// becomes null it is restored from the field at 0xac.
pub fn pop_front_node(
    head: &mut Option<usize>,
    field_at_ac: Option<usize>,
    next_of: &mut dyn FnMut(usize) -> Option<usize>,
    value_at_8: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    let node = head.expect("pop from empty list in the original is a null dereference");
    let result = value_at_8(node);
    *head = next_of(node);
    if head.is_none() {
        *head = field_at_ac;
    }
    result
}

// 00c5ede0: entry fetch: the array at offset 0x10 indexed.
pub fn get_entry_at(array: &[i32], index: i32) -> i32 {
    array[index as usize]
}

// 00c5ee90: copy extra data: base copy seam, then the sub-object
// array copy seam into the destination's sub-object.
pub fn copy_extra_data(
    dest: usize,
    cloning: usize,
    base_copy: &mut dyn FnMut(usize, usize),
    sub_copy: &mut dyn FnMut(usize),
) {
    base_copy(dest, cloning);
    sub_copy(dest);
}

// 00c46ba0: create a copy with a value.
pub fn create_copy_with_value(
    value: i32,
    create: &mut dyn FnMut() -> usize,
    init: &mut dyn FnMut(usize, i32),
) -> usize {
    let copy = create();
    init(copy, value);
    copy
}

// 00c4afc0: add value to array: prep, intern the global object,
// add-first-empty.
pub fn add_value_to_array(
    array: usize,
    global_object: usize,
    prep: &mut dyn FnMut(usize),
    intern: &mut dyn FnMut(usize) -> u32,
    add_first_empty: &mut dyn FnMut(usize, u32),
) {
    prep(array);
    let p = intern(global_object);
    add_first_empty(array, p);
}

// 00c4b190: call the base only when flag bit 0 is clear.
pub fn call_base_if_flag_clear(flag_word: u32, a: i32, b: i32, callee: &mut dyn FnMut(i32, i32)) {
    if (flag_word & 1) == 0 {
        callee(a, b);
    }
}

// line476: set slot with lazy global initialisation: the first
// call sets the flag, clears the global empty-reference, and
// registers the cleanup seam. Growing past the size increments
// the count when the slot is non-empty; replacing adjusts the
// count on empty/non-empty transitions. The assign seam stores.
pub struct SlotTable {
    pub size: u32,
    pub count: u32,
    pub data: Vec<Option<usize>>,
}

pub fn set_slot(
    table: &mut SlotTable,
    index: u32,
    slot: Option<usize>,
    global_flags: &mut u32,
    global_empty: &mut Option<usize>,
    register_cleanup: &mut dyn FnMut(),
    assign: &mut dyn FnMut(u32, Option<usize>),
) {
    if (*global_flags & 1) == 0 {
        *global_flags |= 1;
        *global_empty = None;
        register_cleanup();
    }
    let empty = *global_empty;
    if index >= table.size {
        table.size = index + 1;
        if table.data.len() <= index as usize {
            table.data.resize(index as usize + 1, None);
        }
        if slot != empty {
            table.count += 1;
        }
    } else if slot != empty {
        if table.data[index as usize] == empty {
            table.count += 1;
        }
    } else if table.data[index as usize] != empty {
        table.count -= 1;
    }
    assign(index, slot);
    table.data[index as usize] = slot;
}

// line621: conditional member call: only for a non-zero value,
// with the value's address.
pub fn call_member_on_value(value: i32, call: &mut dyn FnMut(i32)) {
    if value != 0 {
        call(value);
    }
}

// 00c5d4e0: one-time global initialisation: seven init seams in
// order, then the flag sets.
pub fn init_once(global_flag: &mut u8, inits: &mut [&mut dyn FnMut()]) {
    if *global_flag == 0 {
        for init in inits.iter_mut() {
            init();
        }
        *global_flag = 1;
    }
}

// 00c5d300: linear interpolation.
pub fn lerp(factor: f32, start: f32, end: f32) -> f32 {
    factor * (end - start) + start
}

// line607: recursive max update: each active child recurses with
// a local max seeded from the incoming max; a child result above
// the shared max raises it. Afterwards the context lookup either
// yields a value (raising the max) or inserts the current max.
pub struct MaxTree {
    pub children: Vec<Vec<usize>>,
    pub active: Vec<bool>,
}

pub fn update_max_value(
    tree: &MaxTree,
    node: usize,
    max: &mut u32,
    lookup: &mut dyn FnMut(usize) -> Option<u32>,
    insert: &mut dyn FnMut(usize, u32),
) {
    let best = *max;
    for &child in &tree.children[node] {
        if tree.active[child] {
            let mut local = best;
            update_max_value(tree, child, &mut local, lookup, insert);
            if local > *max {
                *max = local;
            }
        }
    }
    match lookup(node) {
        Some(value) => {
            if value > *max {
                *max = value;
            }
        }
        None => insert(node, *max),
    }
}

// 00c5da10: state result mapping: state 0 → 3, state 6 → 1,
// anything else → 4; the state comes from params[2].
pub fn get_state_result(params: &[i32; 3], state_of: &mut dyn FnMut(i32) -> i32) -> i32 {
    let state = state_of(params[2]);
    match state {
        0 => 3,
        6 => 1,
        _ => 4,
    }
}

// 00c46270: refcounted assignment: on change, the old object is
// decremented (deleted through the seam at zero), the new object
// stored and incremented.
pub fn assign_ref_counted(
    member: &mut Option<usize>,
    other: Option<usize>,
    decref: &mut dyn FnMut(usize) -> i32,
    delete: &mut dyn FnMut(usize),
    incref: &mut dyn FnMut(usize),
) {
    if *member != other {
        if let Some(old) = *member {
            if decref(old) == 0 {
                delete(old);
            }
        }
        *member = other;
        if let Some(new) = *member {
            incref(new);
        }
    }
}

// 00c465a0: construction: base init seam; the table takes the
// global vtable token; the float field becomes 1.0; c becomes 4000.
pub struct GeomCtor {
    pub table: usize,
    pub float_field: f32,
    pub c: i32,
}

pub fn construct_geometry(state: &mut GeomCtor, vtable_token: usize, base_init: &mut dyn FnMut()) {
    base_init();
    state.table = vtable_token;
    state.float_field = 1.0;
    state.c = 4000;
}

// 00c4edf0: dispatch with the flag converted from bool; success
// is a zero result.
pub fn dispatch_execute_b(a1: i32, flag_arg: bool, execute: &mut dyn FnMut(i32, i32, i32) -> i32) -> bool {
    let flag = flag_arg as i32;
    execute(a1, 4, flag) == 0
}

// 00c50f30: entry value lookup: out-of-range yields 0; the table
// value -1 yields 0; otherwise the base array at that index.
pub fn get_entry_value(index: i32, count: u32, table: &[i32], base: &[i32]) -> i32 {
    let mut r = 0;
    if (index as u32) < count {
        let v = table[index as usize];
        if v != -1 {
            r = base[v as usize];
        }
    }
    r
}

// 00c5fb80: concatenate prefix and suffix: the total length is
// prefix (0 when null) + suffix + 1; the buffer is allocated; the
// prefix copies in when present; the tail append produces the
// result.
pub fn concat_prefix_suffix(
    prefix: Option<&str>,
    suffix: &str,
    alloc: &mut dyn FnMut(u32) -> String,
    copy_prefix: &mut dyn FnMut(&mut String, &str),
    append_tail: &mut dyn FnMut(String, &str) -> String,
) -> String {
    let prefix_len = prefix.map(|p| p.len()).unwrap_or(0);
    let total = (prefix_len + suffix.len() + 1) as u32;
    let mut buf = alloc(total);
    if let Some(prefix) = prefix {
        copy_prefix(&mut buf, prefix);
    }
    append_tail(buf, suffix)
}

// line518: decision-tree evaluation: the bounds check (unless
// skipped) gates the walk; nodes of type 2/3 terminate; type 7
// tests with the volume of the next node and the global token,
// type 8 negates its test; the walk follows true/false indices;
// the result is whether the terminal node is type 2.
pub struct DecisionNode {
    pub ty: i32,
    pub true_index: usize,
    pub false_index: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn evaluate_query(
    skip_bounds: bool,
    nodes: &[DecisionNode],
    volumes: &[usize],
    root_index: usize,
    global_token: usize,
    bounds_check: &mut dyn FnMut() -> bool,
    test7: &mut dyn FnMut(usize, i32, usize) -> bool,
    test8: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let mut result = true;
    if !skip_bounds {
        result = bounds_check();
    }
    if result && !nodes.is_empty() {
        let mut index = root_index;
        while nodes[index].ty != 2 && nodes[index].ty != 3 {
            let mut passed = false;
            match nodes[index].ty {
                7 => {
                    let volume = volumes[nodes[index + 1].ty as usize];
                    passed = test7(volume, 0, global_token);
                }
                8 => {
                    let volume = volumes[nodes[index + 1].ty as usize];
                    passed = !test8(volume);
                }
                _ => {}
            }
            index = if passed {
                nodes[index].true_index
            } else {
                nodes[index].false_index
            };
        }
        result = nodes[index].ty == 2;
    }
    result
}

// 00c47a70: append with value 5: growth when index + 1 >= cap
// (grow with cap + 0xa, true); the first byte of the object
// zeroes; 5 is written at base + index * 0xc; the index grows.
pub struct AppendState5 {
    pub first_byte: u8,
    pub base: usize,
    pub cap: i32,
    pub index: i32,
}

pub fn append_entry_5(
    state: &mut AppendState5,
    grow: &mut dyn FnMut(i32, bool),
    write: &mut dyn FnMut(usize, i32),
) {
    let cap = state.cap;
    if state.index + 1 >= cap {
        grow(cap + 0xa, true);
    }
    state.first_byte = 0;
    write(state.base + (state.index as usize) * 0xc, 5);
    state.index += 1;
}

// 00c4a9c0: release buffer: with a buffer present, a non-zero
// argument frees it and clears the pointer (twice, as written) and
// the shape-keys pointer; the item count zeroes either way.
pub struct BufferState {
    pub buffer: Option<usize>,
    pub shape_keys: Option<usize>,
    pub item_count: i32,
}

pub fn release_buffer(state: &mut BufferState, free_arg: u8, free: &mut dyn FnMut(usize)) {
    if let Some(buffer) = state.buffer {
        if free_arg != 0 {
            free(buffer);
            state.buffer = None;
            state.buffer = None;
            state.shape_keys = None;
        }
        state.item_count = 0;
    }
}

// 00c54e30: bind and attach both sub-objects in order.
pub fn bind_and_attach(
    a1: i32,
    bind: &mut dyn FnMut(i32),
    attach_first: &mut dyn FnMut(i32),
    attach_second: &mut dyn FnMut(i32),
) {
    bind(a1);
    attach_first(a1);
    attach_second(a1);
}

// 00c5bef0: remove range: the tail count is min(len - start - b,
// b); every one of the b elements in the range is destroyed; the
// tail block moves down over the range; the length drops by b.
pub fn remove_range(
    len: &mut u32,
    start: u32,
    b: u32,
    destroy: &mut dyn FnMut(u32),
    move_block: &mut dyn FnMut(u32, u32, u32),
) {
    let limit = *len - start - b;
    let count = if limit < b { limit } else { b };
    for i in 0..b {
        destroy(start + i);
    }
    move_block(start, *len - count, count);
    *len -= b;
}

// 00c43490: checked extra-data fetch: a null object yields null;
// the extra data must exist and its type token must match the
// expected global token.
pub fn get_extra_data_checked(
    object: Option<usize>,
    name_token: usize,
    expected_token: usize,
    get_extra: &mut dyn FnMut(usize, usize) -> Option<usize>,
    type_of: &mut dyn FnMut(usize) -> usize,
) -> Option<usize> {
    let object = object?;
    let extra = get_extra(object, name_token)?;
    if type_of(extra) == expected_token {
        Some(extra)
    } else {
        None
    }
}

// 00c44960: invoke the stored callback on the member object.
pub fn call_member_callback(member: usize, call: &mut dyn FnMut(usize)) {
    call(member);
}

// 00c5de70: reset the sub-object, then walk the tree with it.
pub fn reset_and_walk(self_token: usize, sub_reset: &mut dyn FnMut(), walk: &mut dyn FnMut(usize)) {
    sub_reset();
    walk(self_token);
}

// 00c4e0a0: contains a matching triple: each consecutive triple
// is tested in (v0, v1, v2) order.
pub fn contains_matching_triple(
    values: &[u16],
    arg1: i32,
    arg2: i32,
    test: &mut dyn FnMut(i32, i32, u16, u16, u16) -> bool,
) -> bool {
    let n = values.len() / 3;
    for i in 0..n {
        if test(
            arg1,
            arg2,
            values[i * 3],
            values[i * 3 + 1],
            values[i * 3 + 2],
        ) {
            return true;
        }
    }
    false
}

// 00c5cd80: add the master-system strings: prep, intern the
// global, add; intern the two named values with their fields, add
// each.
pub fn add_master_strings(
    arr: usize,
    global_value: usize,
    field_5c: u32,
    field_60: u32,
    prep: &mut dyn FnMut(usize),
    intern: &mut dyn FnMut(usize) -> u32,
    intern_named: &mut dyn FnMut(&str, u32) -> u32,
    add_first_empty: &mut dyn FnMut(usize, u32),
) {
    prep(arr);
    let full = intern(global_value);
    add_first_empty(arr, full);
    let named = intern_named("Master Particle System", field_5c);
    add_first_empty(arr, named);
    let slot = intern_named("Max Full Emitters", field_60);
    add_first_empty(arr, slot);
}

// 00c5cf30: shape construction: the base constructor runs with
// all shape arguments; the table token installs; the bounds land
// at 0xc4..0xd0 in order.
#[allow(clippy::too_many_arguments)]
pub fn construct_shape(
    table: &mut usize,
    bounds: &mut [i32; 4],
    table_token: usize,
    shape_args: (u16, usize, usize, usize, usize, u16, i32, u16, usize),
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    base_ctor: &mut dyn FnMut((u16, usize, usize, usize, usize, u16, i32, u16, usize)),
) {
    base_ctor(shape_args);
    *table = table_token;
    bounds[0] = left;
    bounds[1] = top;
    bounds[2] = right;
    bounds[3] = bottom;
}

// 00c43be0: trailing-suffix scan: from the end, digits, '#' and
// '@' are consumed; the remainder is non-empty exactly when a
// suffix was found; the parse seam consumes the remainder into
// the member.
pub fn has_trailing_suffix(
    name: &str,
    member: &mut i32,
    parse: &mut dyn FnMut(&str) -> i32,
) -> bool {
    let bytes = name.as_bytes();
    let len = bytes.len();
    let mut i = 1usize;
    while i <= len {
        let c = bytes[len - i];
        if (c.is_ascii_digit() || c == b'#' || c == b'@') {
            i += 1;
        } else {
            break;
        }
    }
    let rest = &name[len + 1 - i..];
    let found = !rest.is_empty();
    *member = parse(rest);
    found
}

// 00c5fac0: clone node: create; forward to base with (clone,
// context); virtual slot call on the clone; return it.
pub fn clone_node(
    context: usize,
    create: &mut dyn FnMut() -> usize,
    forward: &mut dyn FnMut(usize, usize),
    slot_call: &mut dyn FnMut(usize),
) -> usize {
    let clone = create();
    forward(clone, context);
    slot_call(clone);
    clone
}

// 00c41050: assign reference (non-atomic variant): on change, the
// old object is released through its destructor seam; the new one
// stores and is incremented through the seam.
pub fn assign_ref(
    member: &mut Option<usize>,
    other: Option<usize>,
    release: &mut dyn FnMut(usize),
    incref: &mut dyn FnMut(usize),
) {
    if *member != other {
        if let Some(old) = *member {
            release(old);
        }
        *member = other;
        if let Some(new) = *member {
            incref(new);
        }
    }
}

// line574: key validity: with a word set present and non-empty, a
// contained key is invalid; each non-excluded word's element
// position is tested through the helper — a hit invalidates.
// All other paths are valid.
pub fn is_key_valid(
    words: Option<&[i32]>,
    key: i32,
    exclude_a: i32,
    exclude_b: i32,
    contains: &mut dyn FnMut(u16) -> bool,
    elem_pos: &mut dyn FnMut(i32) -> (f32, f32),
    helper: &mut dyn FnMut((f32, f32), i32, i32, i32) -> bool,
) -> bool {
    if let Some(words) = words {
        if !words.is_empty() {
            if contains(key as u16) {
                return false;
            }
            for &w in words {
                if w == exclude_a || w == exclude_b {
                    continue;
                }
                let pos = elem_pos(w);
                if helper(pos, exclude_a, key, exclude_b) {
                    return false;
                }
            }
            return true;
        }
    }
    true
}

// line575: point-in-triangle by cross-product signs, with the
// original's exact operand order and float/double mix: the three
// cross terms must all be <= 0.
pub fn point_in_triangle(
    x: f32,
    y: f32,
    verts: &[(f32, f32); 3],
    a: usize,
    b: usize,
    c: usize,
) -> bool {
    let (ax, ay) = verts[a];
    let (bx, by) = verts[b];
    let (cx, cy) = verts[c];
    let eb = cx as f64 - bx as f64;
    let fa = cy - by;
    let cf = ax as f64 - cx as f64;
    let fe = ay - cy;
    let h = bx as f64 - ax as f64;
    let fk = by - ay;
    let p = x as f64 - ax as f64;
    let ff = y - ay;
    let ba = x as f64 - bx as f64;
    let fb = y - by;
    let q = x as f64 - cx as f64;
    let fc = y - cy;
    let l = eb * fb as f64 - fa as f64 * ba;
    let i = h * ff as f64 - fk as f64 * p;
    let s = cf * fc as f64 - fe as f64 * q;
    l <= 0.0 && s <= 0.0 && i <= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_skip() {
        assert_eq!(count_type_7_or_8(&[7, 7, 8, 1, 8]), 3);
        assert_eq!(count_type_7_or_8(&[7, 8]), 1);
        assert_eq!(count_type_7_or_8(&[1, 2]), 0);
    }

    #[test]
    fn triangle_test() {
        let v = [(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)];
        // Winding as in the original test: (A, B, C) with the
        // computed signs — check centre-ish point consistency by
        // comparing both windings.
        let inside = point_in_triangle(1.0, 1.0, &v, 0, 2, 1);
        let outside = point_in_triangle(3.0, 3.0, &v, 0, 2, 1);
        assert!(inside);
        assert!(!outside);
    }

    #[test]
    fn suffix_scan() {
        // The remainder is the trailing suffix itself.
        let mut m = 0;
        assert!(has_trailing_suffix("abc123", &mut m, &mut |s| {
            assert_eq!(s, "123");
            5
        }));
        assert_eq!(m, 5);
        let mut m2 = 0;
        assert!(has_trailing_suffix("123", &mut m2, &mut |s| {
            assert_eq!(s, "123");
            0
        }));
        let mut m3 = 0;
        assert!(!has_trailing_suffix("abc", &mut m3, &mut |s| {
            assert_eq!(s, "");
            0
        }));
    }

    #[test]
    fn remove_range_counts() {
        let mut len = 10u32;
        let mut destroyed = Vec::new();
        remove_range(
            &mut len,
            2,
            3,
            &mut |i| destroyed.push(i),
            &mut |dst, src, n| {
                assert_eq!((dst, src, n), (2, 7, 3));
            },
        );
        assert_eq!(destroyed, vec![2, 3, 4]);
        assert_eq!(len, 7);
    }

    #[test]
    fn decision_walk() {
        let nodes = [
            DecisionNode { ty: 7, true_index: 1, false_index: 2 },
            DecisionNode { ty: 2, true_index: 0, false_index: 0 },
            DecisionNode { ty: 3, true_index: 0, false_index: 0 },
            DecisionNode { ty: 0, true_index: 0, false_index: 0 },
        ];
        let volumes = [10, 11, 12];
        let r = evaluate_query(
            true,
            &nodes,
            &volumes,
            0,
            99,
            &mut || true,
            &mut |vol, zero, tok| {
                // volumes[next node's type] = volumes[2] = 12
                assert_eq!((vol, zero, tok), (12, 0, 99));
                true
            },
            &mut |_| false,
        );
        assert!(r);
    }
}
