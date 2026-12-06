//! First batch of the 00c40000 wave: small forwards, copies, and
//! guarded calls. Unported callees and globals are named seams.

// line415: plain two-argument forward to the base helper.
pub fn forward_two_args(a1: i32, a2: i32, callee: &mut dyn FnMut(i32, i32)) {
    callee(a1, a2);
}

// line419: plain one-argument forward.
pub fn forward_one_arg(value: i32, callee: &mut dyn FnMut(i32)) {
    callee(value);
}

// line423: set-name with the global default name string (passed in
// as the seam value).
pub fn set_default_name(name: &str, set_name: &mut dyn FnMut(&str)) {
    set_name(name);
}

// line445: forward with the field at offset 0x50 of this object.
pub fn forward_field_at_50(field: usize, callee: &mut dyn FnMut(usize)) {
    callee(field);
}

// line545: plain one-argument forward (variant).
pub fn forward_one_arg_b(a: i32, callee: &mut dyn FnMut(i32)) {
    callee(a);
}

// line556: copy-state forward with two arguments.
pub fn copy_state_to(a1: i32, a2: i32, callee: &mut dyn FnMut(i32, i32)) {
    callee(a1, a2);
}

// line558: plain one-argument forward (variant).
pub fn forward_one_arg_c(value: i32, callee: &mut dyn FnMut(i32)) {
    callee(value);
}

// line597: identity-shaped forward returning the callee's result.
pub fn forward_returning(arg: usize, callee: &mut dyn FnMut(usize) -> usize) -> usize {
    callee(arg)
}

// line612: link-object forward to the base implementation.
pub fn link_object_forward(stream: usize, callee: &mut dyn FnMut(usize)) {
    callee(stream);
}

// line702: forward-to-base with (node, arg).
pub fn forward_to_base(node: usize, arg: usize, callee: &mut dyn FnMut(usize, usize)) {
    callee(node, arg);
}

// line488: load: the stream load runs first, then the animation
// callback with (stream, this + 0x18).
pub fn load_then_anim_callback(
    stream: usize,
    self_plus_18: usize,
    load: &mut dyn FnMut(usize),
    anim_callback: &mut dyn FnMut(usize, usize),
) {
    load(stream);
    anim_callback(stream, self_plus_18);
}

// line562: base-class call result returned as char (i8).
pub fn call_base_as_char(a1: i32, callee: &mut dyn FnMut(i32) -> i8) -> i8 {
    callee(a1)
}

// line631: clone shell: create a fresh object through the seam,
// run the copy seam on it with the process argument, return it.
pub fn clone_shell(
    process: usize,
    create: &mut dyn FnMut() -> usize,
    copy: &mut dyn FnMut(usize, usize),
) -> usize {
    let clone = create();
    copy(clone, process);
    clone
}

// line632: copy member data, then copy the unsigned short at
// offset 0x60 from this object into the target.
pub fn copy_with_short_at_60(
    target: usize,
    arg: usize,
    self_short: u16,
    copy: &mut dyn FnMut(usize, usize),
    write_short: &mut dyn FnMut(usize, u16),
) {
    copy(target, arg);
    write_short(target, self_short);
}

// line713: stream base call, then the field-serialise seam with
// the field at 0x18.
pub fn link_and_serialise_field(
    stream: usize,
    field_at_18: usize,
    base: &mut dyn FnMut(usize),
    serialise: &mut dyn FnMut(usize, usize),
) {
    base(stream);
    serialise(stream, field_at_18);
}

// 0063d470: store the two callback pointers at offsets 0xc and
// 0x18, then store the lookup result for (a, 0xe04940) at 0x14.
pub struct StoredCallback {
    pub at_0c: usize,
    pub at_14: i32,
    pub at_18: usize,
}

pub fn call_stored_callback(
    state: &mut StoredCallback,
    a: usize,
    b: usize,
    lookup: &mut dyn FnMut(usize, u32) -> i32,
) {
    state.at_0c = a;
    state.at_18 = b;
    state.at_14 = lookup(a, 0xe04940);
}

// line432: register-child result converted to char: 0 on failure,
// 1 on success.
pub fn register_child_as_char(stream: usize, register: &mut dyn FnMut(usize) -> bool) -> i8 {
    if !register(stream) {
        return 0;
    }
    1
}

// line454: clone: create, copy member data with the cloning
// process, return.
pub fn clone_object(
    cloning: usize,
    create: &mut dyn FnMut() -> usize,
    copy: &mut dyn FnMut(usize, usize),
) -> usize {
    let clone = create();
    copy(clone, cloning);
    clone
}

// line544: callee result converted to char: 0 on failure, 1 on
// success.
pub fn check_as_char(a: i32, callee: &mut dyn FnMut(i32) -> bool) -> i8 {
    if !callee(a) {
        return 0;
    }
    1
}

// line580: one-shot global clear: when the global flag word is
// set, it is cleared and the member's slot 0x18 runs with 1.
pub fn clear_global_and_notify(
    global_flag: &mut i32,
    notify: &mut dyn FnMut(i32),
) {
    if *global_flag != 0 {
        *global_flag = 0;
        notify(1);
    }
}

// line676: copy member data into the node, then copy the unsigned
// short at offset 0xba from this object into the node.
pub fn copy_with_short_at_ba(
    node: usize,
    b: usize,
    self_short: u16,
    copy: &mut dyn FnMut(usize, usize),
    write_short: &mut dyn FnMut(usize, u16),
) {
    copy(node, b);
    write_short(node, self_short);
}

// line665: reset: two fields zero and the sub-object reset seam
// runs (the scratch locals of the original have no effect).
pub struct ResetState {
    pub at_b8: i32,
    pub at_c0: i32,
}

pub fn reset_fields(state: &mut ResetState, sub_reset: &mut dyn FnMut()) {
    state.at_b8 = 0;
    state.at_c0 = 0;
    sub_reset();
}

// line689: add-animation forward returning the container's result.
pub fn add_animation(anim: usize, add: &mut dyn FnMut(usize) -> u32) -> u32 {
    add(anim)
}

// line691: create object with value: the create seam makes the
// object, the init seam fills it with the value, it is returned.
pub fn create_object_with_value(
    value: i32,
    create: &mut dyn FnMut() -> usize,
    init: &mut dyn FnMut(usize, i32),
) -> usize {
    let object = create();
    init(object, value);
    object
}

// 00c45820: global word store.
pub fn store_global_word(global: &mut i32, value: i32) {
    *global = value;
}

// line433: stream registration, then read the word at 0xb0, pass a
// copy of it to the animation callback with the stream, then the
// serialise seam with (stream, this + 0xac).
pub fn register_and_callback(
    stream: usize,
    word_at_b0: i32,
    field_at_ac: usize,
    register: &mut dyn FnMut(usize),
    anim_callback: &mut dyn FnMut(usize, i32),
    serialise: &mut dyn FnMut(usize, usize),
) {
    register(stream);
    let a = word_at_b0;
    anim_callback(stream, a);
    serialise(stream, field_at_ac);
}

// line582: dispatch: the flag becomes 1 when enabled else 0; the
// execute seam runs with (code, 4, flag); a zero result is true,
// anything else false.
pub fn dispatch_execute(code: i32, enabled: bool, execute: &mut dyn FnMut(i32, i32, i32) -> i32) -> bool {
    let flag = if enabled { 1 } else { 0 };
    let result = execute(code, 4, flag);
    result == 0
}

// line408: step loop: while the field at 0x20 is non-zero, the
// step seam runs.
pub fn step_while_field(field_at_20: &dyn Fn() -> i32, step: &mut dyn FnMut()) {
    while field_at_20() != 0 {
        step();
    }
}

// line489: equality: the pre-check seam must pass; then the float
// at 0x18 compares equal against the other's.
pub fn equal_by_float(
    other: usize,
    self_float: f32,
    other_float: f32,
    pre_check: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let mut ok = pre_check(other);
    if ok {
        ok = self_float == other_float;
    }
    ok
}

// line694: load-children sequence: base load with the target, the
// count read seam fills n, the per-child seam runs n times on the
// target, and the tail seam runs with (n, 1).
pub fn load_children(
    target: i32,
    base_load: &mut dyn FnMut(i32),
    read_count: &mut dyn FnMut(i32) -> i32,
    per_child: &mut dyn FnMut(i32),
    tail: &mut dyn FnMut(i32, i32),
) {
    base_load(target);
    let n = read_count(target);
    for _ in 0..n {
        per_child(target);
    }
    tail(n, 1);
}

// 00c45ad0: global word fetch.
pub fn fetch_global_word(global: i32) -> i32 {
    global
}

// line455: copy-state: the base forward runs with (target, b);
// the bytes at 0xae and 0xaf copy to the target; the byte at 0xad
// goes through the target's setter seam.
pub fn copy_state_bytes(
    target: usize,
    b: usize,
    byte_ae: u8,
    byte_af: u8,
    byte_ad: u8,
    forward: &mut dyn FnMut(usize, usize),
    write_byte: &mut dyn FnMut(usize, u32, u8),
    setter: &mut dyn FnMut(usize, u8),
) {
    forward(target, b);
    write_byte(target, 0xae, byte_ae);
    write_byte(target, 0xaf, byte_af);
    setter(target, byte_ad);
}

// line474: the member is set to null first, so the guarded
// reference increment never runs (dead branch in the original,
// preserved as written).
pub fn clear_member_dead_branch(member: &mut Option<usize>, incref: &mut dyn FnMut(usize)) {
    *member = None;
    if let Some(m) = *member {
        incref(m);
    }
}

// line695: link then refill: for count below the count field, each
// slot in the array takes the stream getter's next value.
pub fn link_and_refill_slots(
    slots: &mut [u32],
    count_field: u32,
    link: &mut dyn FnMut(),
    next_value: &mut dyn FnMut() -> u32,
) {
    link();
    let mut count = 0u32;
    while count < count_field {
        slots[count as usize] = next_value();
        count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_callback_order() {
        let mut s = StoredCallback {
            at_0c: 0,
            at_14: 0,
            at_18: 0,
        };
        call_stored_callback(&mut s, 10, 20, &mut |a, key| {
            assert_eq!((a, key), (10, 0xe04940));
            77
        });
        assert_eq!((s.at_0c, s.at_18, s.at_14), (10, 20, 77));
    }

    #[test]
    fn dispatch_flag() {
        assert!(dispatch_execute(3, true, &mut |code, four, flag| {
            assert_eq!((code, four, flag), (3, 4, 1));
            0
        }));
        assert!(!dispatch_execute(3, false, &mut |_, _, flag| {
            assert_eq!(flag, 0);
            5
        }));
    }

    #[test]
    fn load_children_count() {
        let mut calls = 0;
        load_children(
            9,
            &mut |_| {},
            &mut |_| 3,
            &mut |_| calls += 1,
            &mut |n, one| assert_eq!((n, one), (3, 1)),
        );
        assert_eq!(calls, 3);
    }

    #[test]
    fn refill_slots() {
        let mut slots = [0u32; 3];
        let mut v = 100;
        link_and_refill_slots(&mut slots, 3, &mut || {}, &mut || {
            v += 1;
            v
        });
        assert_eq!(slots, [101, 102, 103]);
    }
}
