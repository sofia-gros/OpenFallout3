//! Third batch: base forwards, save/load sequences, entry scans.

// 00c4ab60: base-class forward with one argument.
pub fn forward_via_base(a: i32, callee: &mut dyn FnMut(i32)) {
    callee(a);
}

// 00c51550: copy member data forward.
pub fn copy_member_forward(node: usize, b: usize, callee: &mut dyn FnMut(usize, usize)) {
    callee(node, b);
}

// 00c5cc90: link-object forward (variant).
pub fn link_object_forward_c(stream: usize, callee: &mut dyn FnMut(usize)) {
    callee(stream);
}

// line497: comparison whose result is overwritten by the field
// comparison: the type-check seam runs (side effect), then the
// result is exactly whether the words at 0xAC are equal.
pub fn compare_word_overwrite(
    other: usize,
    self_word: i32,
    other_word: i32,
    type_check: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let _ = type_check(other);
    self_word == other_word
}

// line587: entry dispatch: a found entry goes to the process seam;
// a missing one goes to the global fallback seam with the key.
pub fn dispatch_entry(
    a: i32,
    get_entry: &mut dyn FnMut(i32) -> Option<usize>,
    process: &mut dyn FnMut(usize),
    fallback: &mut dyn FnMut(i32),
) {
    match get_entry(a) {
        Some(p) => process(p),
        None => fallback(a),
    }
}

// 00c430f0: single-object forward.
pub fn forward_obj(obj: usize, callee: &mut dyn FnMut(usize)) {
    callee(obj);
}

// 00c43850: forward to base, then the word at 0xb0 and the byte at
// 0xac copy into the destination.
pub fn forward_and_copy_fields(
    dst: usize,
    size: u32,
    word_at_b0: i32,
    byte_at_ac: u8,
    forward: &mut dyn FnMut(usize, u32),
    write_word: &mut dyn FnMut(usize, u32, i32),
    write_byte: &mut dyn FnMut(usize, u32, u8),
) {
    forward(dst, size);
    write_word(dst, 0xb0, word_at_b0);
    write_byte(dst, 0xac, byte_at_ac);
}

// 00c43900: read-child-list forward.
pub fn read_child_list_forward(param: usize, callee: &mut dyn FnMut(usize)) {
    callee(param);
}

// 00c4ad40: copy-state forward (variant).
pub fn copy_state_to_c(a: i32, b: i32, callee: &mut dyn FnMut(i32, i32)) {
    callee(a, b);
}

// 00c4ae10: one-argument forward (variant).
pub fn forward_one_arg_d(a: i32, callee: &mut dyn FnMut(i32)) {
    callee(a);
}

// 00c54e90: negated forward: returns the logical negation of the
// callee's int result.
pub fn negated_forward(arg: i32, callee: &mut dyn FnMut(i32) -> i32) -> i32 {
    (callee(arg) == 0) as i32
}

// 00c5d0f0: string-array forward.
pub fn forward_str_arr(arr: usize, callee: &mut dyn FnMut(usize)) {
    callee(arr);
}

// line633: lookup-store sequence: the init seam runs on the key;
// the lookup seam resolves (table object, this key) into value;
// the second lookup resolves (table object, field-at-0x5c key);
// the second value is stored at found + 0x5c through the seam.
pub fn lookup_store_sequence(
    a1: i32,
    table_object: usize,
    self_token: u32,
    field_at_5c: u32,
    init: &mut dyn FnMut(i32),
    lookup: &mut dyn FnMut(usize, u32) -> Option<usize>,
    store_at_offset: &mut dyn FnMut(usize, usize),
) {
    init(a1);
    let mut value = None;
    value = lookup(table_object, self_token);
    let found = value;
    value = lookup(table_object, field_at_5c);
    if let (Some(found), Some(value)) = (found, value) {
        store_at_offset(found, value);
    }
}

// 00c42da0: ensure-arena then slot call, returning 0.
pub fn ensure_and_call(p: usize, p_plus_24: usize, ensure: &mut dyn FnMut(usize), slot: &mut dyn FnMut(usize)) -> i32 {
    ensure(p_plus_24);
    slot(p);
    0
}

// 00c43d60: self-pointer init: stores this, returns 1.
pub fn init_self_pointer(self_slot: &mut usize, self_token: usize) -> i8 {
    *self_slot = self_token;
    1
}

// 00c4abd0: char forward through the base.
pub fn forward_char_base(a1: i32, callee: &mut dyn FnMut(i32) -> i8) -> i8 {
    callee(a1)
}

// 00c4ade0: check converted to unsigned char (variant).
pub fn check_as_char_b(a: i32, callee: &mut dyn FnMut(i32) -> bool) -> u8 {
    if !callee(a) {
        return 0;
    }
    1
}

// 00c4ae30: unsigned-char forward returning the callee result.
pub fn forward_u8(a: u32, callee: &mut dyn FnMut(u32) -> u8) -> u8 {
    callee(a)
}

// 00c4b070: forward through a cast base.
pub fn forward_via_cast(a1: i32, callee: &mut dyn FnMut(i32)) {
    callee(a1);
}

// 00c54ec0: save triple: the base save, then the sub-objects at
// 0xc and 0x18 save, all with the same stream.
pub fn save_triple(
    stream: usize,
    base_save: &mut dyn FnMut(usize),
    sub_save_c: &mut dyn FnMut(usize),
    sub_save_18: &mut dyn FnMut(usize),
) {
    base_save(stream);
    sub_save_c(stream);
    sub_save_18(stream);
}

// 00c5e6f0: base call with the argument; when the word at a+4 is
// below 0x10, the reset seam runs.
pub fn call_and_maybe_reset(
    a: usize,
    word_at_a4: u32,
    base_call: &mut dyn FnMut(usize),
    reset: &mut dyn FnMut(),
) {
    base_call(a);
    if word_at_a4 < 0x10 {
        reset();
    }
}

// 00c5fd70: reset-entry forward with (target, value).
pub fn reset_entry_forward(target: usize, value: u16, callee: &mut dyn FnMut(usize, u16)) {
    callee(target, value);
}

// line405: set argument: the virtual slot runs first; the field
// takes the argument; the two constant-folded branches clear bits
// 0 and 1 of the flags word in order.
pub struct SetArgState {
    pub at_8: i32,
    pub at_18: i32,
}

pub fn set_arg(state: &mut SetArgState, arg: i32, slot: &mut dyn FnMut()) {
    slot();
    state.at_8 = arg;
    state.at_18 &= !1;
    state.at_18 &= !2;
}

// 00c42b60: step loop while the word at 0xc is non-zero.
pub fn step_while_word(word_at_c: &dyn Fn() -> i32, step: &mut dyn FnMut()) {
    while word_at_c() != 0 {
        step();
    }
}

// 00c46ca0: load binary, then reset the stream state.
pub fn load_and_reset_stream(
    stream: usize,
    load: &mut dyn FnMut(usize),
    reset: &mut dyn FnMut(usize),
) {
    load(stream);
    reset(stream);
}

// 00c50dd0: holder call with 0.
pub fn call_holder(holder: usize, callee: &mut dyn FnMut(usize, i32)) {
    callee(holder, 0);
}

// 00c514c0: create a copy object and copy into it from the source.
pub fn create_copy(
    source: usize,
    create: &mut dyn FnMut() -> usize,
    copy: &mut dyn FnMut(usize, usize),
) -> usize {
    let object = create();
    copy(object, source);
    object
}

// 00c5ccb0: register converted to char (variant).
pub fn register_as_char_b(stream: usize, register: &mut dyn FnMut(usize) -> bool) -> i8 {
    if !register(stream) {
        return 0;
    }
    1
}

// 00c5ced0: constructor store: the table token installs, then the
// four arguments land at 0xc4, 0xc8, 0xcc, 0xd0.
pub struct QuadStore {
    pub table: usize,
    pub at_c4: i32,
    pub at_c8: i32,
    pub at_cc: i32,
    pub at_d0: i32,
}

pub fn construct_quad_store(state: &mut QuadStore, table_token: usize, a: i32, b: i32, c: i32, d: i32) {
    state.table = table_token;
    state.at_c4 = a;
    state.at_c8 = b;
    state.at_cc = c;
    state.at_d0 = d;
}

// 00c5dea0: flag all entries: for each of count entries in the
// array, a present entry gets byte 1 at offset 0xd8.
pub fn flag_all_entries(entries: &[Option<usize>], set_byte: &mut dyn FnMut(usize)) {
    for entry in entries {
        if let Some(e) = entry {
            set_byte(*e);
        }
    }
}

// 00c5f500: copy array to other: the notify seam runs on the
// other object with (count, 1) first, then the elements copy in
// order.
pub fn copy_array_to_other(
    data: &[i32],
    other_data: &mut [i32],
    notify: &mut dyn FnMut(u32, i32),
) {
    notify(data.len() as u32, 1);
    for i in 0..data.len() {
        other_data[i] = data[i];
    }
}

// 00c5ffb0: single-parameter forward.
pub fn forward_param(param: i32, callee: &mut dyn FnMut(i32)) {
    callee(param);
}

// line680: register children and stream them: registration failure
// returns 0; each present child (count from the short at 0xd6) is
// streamed through the virtual-call seam; returns 1.
pub fn register_and_stream_children(
    stream: usize,
    children: &[Option<usize>],
    register: &mut dyn FnMut(usize) -> bool,
    stream_child: &mut dyn FnMut(usize, usize),
) -> u8 {
    if !register(stream) {
        return 0;
    }
    for child in children {
        if let Some(obj) = child {
            stream_child(*obj, stream);
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_arg_bits() {
        let mut s = SetArgState { at_8: 0, at_18: 0xff };
        set_arg(&mut s, 42, &mut || {});
        assert_eq!(s.at_8, 42);
        assert_eq!(s.at_18, 0xfc);
    }

    #[test]
    fn compare_overwrite() {
        // type check fails but words equal → true (result overwritten)
        assert!(compare_word_overwrite(1, 7, 7, &mut |_| false));
        assert!(!compare_word_overwrite(1, 7, 8, &mut |_| true));
    }

    #[test]
    fn negated() {
        assert_eq!(negated_forward(1, &mut |_| 0), 1);
        assert_eq!(negated_forward(1, &mut |_| 9), 0);
    }

    #[test]
    fn stream_children_gate() {
        let mut streamed = Vec::new();
        let r = register_and_stream_children(
            5,
            &[Some(1), None, Some(3)],
            &mut |_| true,
            &mut |o, _| streamed.push(o),
        );
        assert_eq!(r, 1);
        assert_eq!(streamed, vec![1, 3]);
        assert_eq!(
            register_and_stream_children(5, &[], &mut |_| false, &mut |_, _| {}),
            0
        );
    }
}
