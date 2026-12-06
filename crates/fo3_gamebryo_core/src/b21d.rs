//! Fourth batch: creation helpers, load/save variants, string
//! interning sequences, and the plane-classification loop.

// 00c43190: spawn: create the object, initialise it with the
// global data token, return it.
pub fn spawn_object(
    data_token: usize,
    create: &mut dyn FnMut() -> usize,
    init: &mut dyn FnMut(usize, usize),
) -> usize {
    let obj = create();
    init(obj, data_token);
    obj
}

// 00c437c0: create object and run the copy-forward on it.
pub fn create_and_forward(
    stream: u32,
    create: &mut dyn FnMut() -> usize,
    forward: &mut dyn FnMut(usize, u32),
) -> usize {
    let p = create();
    forward(p, stream);
    p
}

// 00c452c0: register-streamables converted to unsigned char.
pub fn register_stream_as_char(stream: usize, register: &mut dyn FnMut(usize) -> bool) -> u8 {
    if !register(stream) {
        return 0;
    }
    1
}

// 00c46cd0: load from stream: read the child list, then take the
// stream's loaded object into the member.
pub fn load_from_stream(
    stream: usize,
    member: &mut Option<usize>,
    read_children: &mut dyn FnMut(usize),
    get_loaded: &mut dyn FnMut(usize) -> Option<usize>,
) {
    read_children(stream);
    *member = get_loaded(stream);
}

// 00c4ada0: forward through a function-pointer cast.
pub fn forward_via_fnptr(a: i32, callee: &mut dyn FnMut(i32)) {
    callee(a);
}

// 00c4b020: one-argument forward (variant).
pub fn forward_one_arg_e(value: i32, callee: &mut dyn FnMut(i32)) {
    callee(value);
}

// 00c5d610: registry-settings strings: intern "RegSettings" and
// add it; collect through the seam; intern the formatted total
// string and add it; return the collected value.
pub fn add_reg_settings_strings(
    arr: usize,
    intern: &mut dyn FnMut(&str) -> u32,
    add_first_empty: &mut dyn FnMut(usize, u32),
    collect: &mut dyn FnMut(usize) -> u32,
    intern_total: &mut dyn FnMut(&str, u32) -> u32,
) -> u32 {
    let p = intern("RegSettings");
    add_first_empty(arr, p);
    let v6 = collect(arr);
    let p2 = intern_total("Total RegSettings", v6);
    add_first_empty(arr, p2);
    v6
}

// 00c5e620: load binary, serialise the field at 0xba, and when the
// stream version word exceeds 0xf read one unsigned integer.
pub fn load_with_version_gate(
    stream: usize,
    field_at_ba: usize,
    stream_version: u32,
    load: &mut dyn FnMut(usize),
    serialise: &mut dyn FnMut(usize, usize),
    read_uint: &mut dyn FnMut(usize),
) {
    load(stream);
    serialise(stream, field_at_ba);
    if stream_version > 0xf {
        read_uint(stream);
    }
}

// line515: build the entry value array: allocate count ints; the
// first slot takes the head value; subsequent slots take each
// item's value while i < limit1 + 1 and i < count.
pub fn build_entry_value_array(
    count: i32,
    limit1: i32,
    head_value: i32,
    item_values: &[i32],
    alloc: &mut dyn FnMut(i32) -> Vec<i32>,
) -> Vec<i32> {
    let mut result = alloc(count * 4);
    result[0] = head_value;
    let mut i = 1;
    while i < limit1 + 1 && i < count {
        result[i as usize] = item_values[(i - 1) as usize];
        i += 1;
    }
    result
}

// 00c46700: copy modifier: member-data copy, then the float field
// copies across.
pub fn copy_modifier(
    dst_float: &mut f32,
    self_float: f32,
    copy: &mut dyn FnMut(),
) {
    copy();
    *dst_float = self_float;
}

// 00c46810: one-argument forward (variant).
pub fn forward_one_arg_f(value: i32, callee: &mut dyn FnMut(i32)) {
    callee(value);
}

// 00c4cf00: zero the C field of every item (via the original's
// copy-out / zero / copy-back, which nets to the same store).
pub fn zero_item_field_c(items: &mut [[f32; 4]]) {
    for i in 0..items.len() {
        items[i][3] = 0.0;
    }
}

// 00c505c0: emitter dispatch: a found entry receives the emitter;
// otherwise the warning seam fires with the emitter's name field
// and the index.
pub fn dispatch_emitter(
    index: i32,
    emitter: usize,
    emitter_name: &str,
    get_entry: &mut dyn FnMut(i32) -> Option<usize>,
    call: &mut dyn FnMut(usize, usize),
    warning: &mut dyn FnMut(&str, i32),
) {
    match get_entry(index) {
        Some(p) => call(p, emitter),
        None => warning(emitter_name, index),
    }
}

// 00c5b5d0: fetch the unsigned short at 0x48, widened.
pub fn fetch_short_at_48(value: u16) -> u32 {
    value as u32
}

// line615: two-vector equality: the base check must pass; then the
// first vector compares componentwise, and the result is ANDed
// with the second vector's comparison.
pub fn equal_two_vectors(
    other: usize,
    self_a: [f32; 3],
    other_a: [f32; 3],
    self_b: [f32; 3],
    other_b: [f32; 3],
    base_check: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let mut result = base_check(other);
    if result {
        result = self_a == other_a;
        result = result && (self_b == other_b);
    }
    result
}

// 00c438a0: load value node: base load; read a value into the
// field at 0xb0; when the stream version exceeds 0x18, serialise
// the field at 0xac.
pub fn load_value_node(
    stream: usize,
    field_at_b0: &mut u32,
    field_at_ac: usize,
    stream_version: u32,
    base_load: &mut dyn FnMut(usize),
    read_value: &mut dyn FnMut(usize) -> u32,
    serialise: &mut dyn FnMut(usize, usize),
) {
    base_load(stream);
    *field_at_b0 = read_value(stream);
    if stream_version > 0x18 {
        serialise(stream, field_at_ac);
    }
}

// 00c5ffd0: load then animation callback (variant).
pub fn load_then_anim_callback_b(
    stream: usize,
    self_plus_18: usize,
    load: &mut dyn FnMut(usize),
    anim_callback: &mut dyn FnMut(usize, usize),
) {
    load(stream);
    anim_callback(stream, self_plus_18);
}

// line406: destroy entries: each present entry object is stepped
// and freed; then the entries array is freed and the trailing
// word is released through the raw-free seam.
pub fn destroy_entries(
    entries: &[Option<usize>],
    entries_token: usize,
    trailing_token: usize,
    step: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
    raw_free: &mut dyn FnMut(usize),
) {
    for entry in entries {
        if let Some(item) = entry {
            step(*item);
            heap_free(*item);
        }
    }
    heap_free(entries_token);
    raw_free(trailing_token);
}

// line549: add-first-empty from the global: prep the array, intern
// the global value, add it.
pub fn add_first_empty_from_global(
    arr: i32,
    global_value: i32,
    prep: &mut dyn FnMut(i32),
    intern: &mut dyn FnMut(i32) -> u32,
    add_first_empty: &mut dyn FnMut(i32, u32),
) {
    prep(arr);
    let result = intern(global_value);
    add_first_empty(arr, result);
}

// 00c40b20: timer reset: the elapsed field (u64) zeroes.
pub fn reset_timer(elapsed: &mut u64) {
    *elapsed = 0;
}

// 00c448f0: arena field init: two words zero, the third takes the
// word at 0x24, then the arena-ensure seam runs on the first.
pub struct ArenaInit {
    pub at_50: i32,
    pub at_54: i32,
    pub at_58: i32,
}

pub fn init_arena_fields(
    state: &mut ArenaInit,
    word_at_24: i32,
    ensure: &mut dyn FnMut(usize),
    self_token: usize,
) {
    state.at_50 = 0;
    state.at_54 = 0;
    state.at_58 = word_at_24;
    ensure(self_token);
}

// 00c4ab40: one-argument forward (variant).
pub fn forward_one_arg_g(value: i32, callee: &mut dyn FnMut(i32)) {
    callee(value);
}

// 00c4f2d0: pop item: the counter decrements; the item at that
// index in the array becomes the current field.
pub struct PopState {
    pub counter: i32,
    pub current: i32,
}

pub fn pop_item(state: &mut PopState, array: &[i32]) {
    state.counter -= 1;
    state.current = array[state.counter as usize];
}

// 00c5cc30: load with clamp: load binary; serialise the field at
// 0x60; clamp the short there to at least 1; the object field
// takes the deserialised object.
pub fn load_with_clamp(
    stream: usize,
    short_at_60: &mut u16,
    object_slot: &mut Option<usize>,
    load: &mut dyn FnMut(usize),
    serialise: &mut dyn FnMut(usize),
    deserialize: &mut dyn FnMut(usize) -> Option<usize>,
) {
    load(stream);
    serialise(stream);
    if *short_at_60 < 1 {
        *short_at_60 = 1;
    }
    *object_slot = deserialize(stream);
}

// 00c5fec0: copy member data forward (variant).
pub fn copy_member_forward_b(dst: usize, proc_: usize, callee: &mut dyn FnMut(usize, usize)) {
    callee(dst, proc_);
}

// 00c4ab00: add string from the global: prep the array, intern the
// global string token, add it.
pub fn add_string_from_global(
    arr: i32,
    global_str: usize,
    prep: &mut dyn FnMut(i32),
    intern: &mut dyn FnMut(usize) -> u32,
    add_first_empty: &mut dyn FnMut(i32, u32),
) {
    prep(arr);
    let x = intern(global_str);
    add_first_empty(arr, x);
}

// line479: array header construction: the table token installs;
// count and value fields store; two fields zero; the result
// buffer is allocated through the seam when count > 0, else null.
pub struct HeaderState {
    pub table: usize,
    pub item_count: u16,
    pub field_0e: u16,
    pub field_0a: u16,
    pub field_0c: u16,
    pub result: usize,
}

pub fn construct_header(
    state: &mut HeaderState,
    table_token: usize,
    count: u16,
    value: u16,
    alloc: &mut dyn FnMut(u16) -> usize,
) {
    state.table = table_token;
    state.item_count = count;
    state.field_0e = value;
    state.field_0a = 0;
    state.field_0c = 0;
    if state.item_count > 0 {
        state.result = alloc(state.item_count);
    } else {
        state.result = 0;
    }
}

// 00c40910: call the member object when present.
pub fn call_member_if_present(member: Option<usize>, call: &mut dyn FnMut(usize)) {
    if let Some(m) = member {
        call(m);
    }
}

// 00c450d0: construction: base constructor seam; table token;
// the four bytes at 0xad..0xaf take 0, 1, 0, 0xff in the original's
// store order (0xae=0, 0xaf=0xff, 0xad=0, 0xac=1).
pub struct CtorBytes {
    pub table: usize,
    pub byte_ac: u8,
    pub byte_ad: u8,
    pub byte_ae: u8,
    pub byte_af: u8,
}

pub fn construct_with_bytes(
    state: &mut CtorBytes,
    table_token: usize,
    base_ctor: &mut dyn FnMut(),
) {
    base_ctor();
    state.table = table_token;
    state.byte_ae = 0;
    state.byte_af = 0xff;
    state.byte_ad = 0;
    state.byte_ac = 1;
}

// 00c4a840: table store, then release the buffer with 1.
pub fn store_table_and_release(
    table: &mut usize,
    table_token: usize,
    release: &mut dyn FnMut(i32),
) {
    *table = table_token;
    release(1);
}

// 00c5e4d0: create node: create, copy into it with the argument,
// return it.
pub fn create_node(
    arg: usize,
    create: &mut dyn FnMut() -> usize,
    copy: &mut dyn FnMut(usize, usize),
) -> usize {
    let object = create();
    copy(object, arg);
    object
}

// 00c46670: clone via copy-modifier: create, copy-modifier into
// it with the process, return it.
pub fn clone_via_copy_modifier(
    process: usize,
    create: &mut dyn FnMut() -> usize,
    copy_modifier: &mut dyn FnMut(usize, usize),
) -> usize {
    let p = create();
    copy_modifier(p, process);
    p
}

// 00c4b040: non-zero check through the callee.
pub fn check_via_callee(value: i32, callee: &mut dyn FnMut(i32) -> bool) -> i8 {
    if !callee(value) {
        return 0;
    }
    1
}

// 00c51640: field init sequence with the global string pointer
// changing hands between stores, in the original's exact order.
pub struct InitSeq {
    pub string_slot: usize,
    pub byte_at_4: u8,
    pub word_at_8: i32,
    pub byte_at_c: u8,
    pub word_at_10: i32,
}

pub fn init_field_sequence(
    state: &mut InitSeq,
    first_global: usize,
    literal: usize,
    second_global: usize,
) -> usize {
    state.string_slot = first_global;
    state.byte_at_4 = 0;
    state.string_slot = literal;
    state.word_at_8 = 0;
    state.byte_at_c = 1;
    state.word_at_10 = 0;
    state.string_slot = second_global;
    state.string_slot
}

// 00c5c3c0: init with params: base init seam; table token; the
// value at 0x5c and the short at 0x60 store; returns this.
pub struct ParamInit {
    pub table: usize,
    pub at_5c: i32,
    pub at_60: u16,
}

pub fn init_with_params(
    state: &mut ParamInit,
    table_token: usize,
    arg: i32,
    value: i32,
    short_value: u16,
    base_init: &mut dyn FnMut(i32),
) {
    base_init(arg);
    state.table = table_token;
    state.at_5c = value;
    state.at_60 = short_value;
}

// line529: classify against up to 6 planes: a zero mask returns
// false. Each set bit classifies; a result other than 1 stops the
// loop (return true); a result of 1 clears the bit and continues.
// Finishing all six returns false.
pub fn classify_against_planes(
    mask: &mut u32,
    classify: &mut dyn FnMut(i32) -> i32,
) -> bool {
    if *mask == 0 {
        return false;
    }
    let mut i = 0;
    while i < 6 {
        if (*mask & (1u32 << i)) != 0 {
            let result = classify(i);
            if result != 1 {
                break;
            } else {
                *mask &= !(1u32 << i);
            }
        }
        i += 1;
    }
    if i == 6 {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_array() {
        let r = build_entry_value_array(5, 2, 99, &[10, 20, 30], &mut |bytes| vec![0; (bytes / 4) as usize]);
        assert_eq!(r, vec![99, 10, 20, 0, 0]);
    }

    #[test]
    fn classify_loop() {
        let mut mask = 0b000111u32;
        // plane 0 → 1 (cleared), plane 1 → 1 (cleared), plane 2 → 0 (stop, true)
        let results = [1, 1, 0];
        let mut i = 0;
        let r = classify_against_planes(&mut mask, &mut |_| {
            let v = results[i];
            i += 1;
            v
        });
        assert!(r);
        assert_eq!(mask, 0b000100);
        let mut mask2 = 0b111111u32;
        let r2 = classify_against_planes(&mut mask2, &mut |_| 1);
        assert!(!r2);
        assert_eq!(mask2, 0);
    }

    #[test]
    fn pop_and_clamp() {
        let mut s = PopState {
            counter: 2,
            current: 0,
        };
        pop_item(&mut s, &[7, 8, 9]);
        assert_eq!((s.counter, s.current), (1, 8));
        let mut short = 0u16;
        let mut slot = None;
        load_with_clamp(
            1,
            &mut short,
            &mut slot,
            &mut |_| {},
            &mut |_| {},
            &mut |_| Some(55),
        );
        assert_eq!(short, 1);
        assert_eq!(slot, Some(55));
    }
}
