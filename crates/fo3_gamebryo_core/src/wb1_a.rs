//! Continuation bundle WB1, core-side bodies: collision state,
//! actor flags, interface probes, main-entry helpers and the
//! global-function cluster.

/// The collision state check: without a node, false; the kind byte
/// comes from the node's status block at 0xD8 (or 6 when there is
/// no status block); kinds 6 and 7 pass.
pub fn collision_state_is_solid(node: usize, status: usize, read_kind: &mut dyn FnMut(usize) -> u8) -> bool {
    if node != 0 {
        let kind = if status != 0 { read_kind(status + 0xD8) } else { 6 };
        return kind == 6 || kind == 7;
    }
    false
}

/// Creates a node inside a scoped memory context (tag 0x10),
/// initializes it with the parameter and returns it.
pub fn create_node_scoped(param: usize, make: &mut dyn FnMut() -> usize, init: &mut dyn FnMut(usize, usize)) -> usize {
    let obj = make();
    init(obj, param);
    obj
}

/// The effect setting construction values: the inverse bound
/// radius squared of body B and three infinity fields.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct EffectSettingValues {
    pub inv_radius_sq: f32,
    pub vector_y: f32,
    pub vector_z: f32,
    pub scalar_part: f32,
}

pub fn new_effect_setting(bound_radius_b: f32) -> EffectSettingValues {
    EffectSettingValues {
        inv_radius_sq: 1.0 / (bound_radius_b * bound_radius_b),
        vector_y: f32::INFINITY,
        vector_z: f32::INFINITY,
        scalar_part: f32::INFINITY,
    }
}

/// The actor flag controller: the target state is the stored byte
/// at 0x28c AND the argument; when the target is false and the
/// byte at 0x28e is set, the reset call runs; the byte at 0x28d
/// stores the target.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FlagControllerBytes {
    pub pad_0x00: [u8; 0x28c],
    pub byte_0x28c: u8,
    pub byte_0x28d: u8,
    pub byte_0x28e: u8,
}

impl Default for FlagControllerBytes {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl FlagControllerBytes {
    pub fn set_enabled(&mut self, enabled: bool, reset: &mut dyn FnMut(i32)) {
        let target = self.byte_0x28c != 0 && enabled;
        if !target && self.byte_0x28e != 0 {
            reset(0);
        }
        self.byte_0x28d = target as u8;
    }
}

/// Fetches the target; when it and its field at 0x18 exist, the
/// field's method runs with the target; the bit 0x8000 of the word
/// at 0x294 is always cleared.
pub fn actor_target_dispatch(
    word_0x294: &mut u32,
    get_target: &mut dyn FnMut() -> usize,
    field_0x18_of: &mut dyn FnMut(usize) -> usize,
    method: &mut dyn FnMut(usize, usize),
) {
    let p = get_target();
    if p != 0 {
        let t = field_0x18_of(p);
        if t != 0 {
            method(t, p);
        }
    }
    *word_0x294 &= 0xffff_7fff;
}

/// The deleting-destructor shape: run the cleanup, and when flag
/// bit 0 is set, free through the holder with size class 4;
/// returns this.
pub fn outer_destroy(object: usize, flags: u32, cleanup: &mut dyn FnMut(), free: &mut dyn FnMut(usize, i32)) -> usize {
    cleanup();
    if flags & 1 != 0 {
        free(object, 4);
    }
    object
}

/// The hotkey-wheel probe: probe A must pass and at least one of
/// the B probes (in the order 2, 1, 4, 3) must not return −1.
pub fn hotkey_wheel_present(probe_a: &mut dyn FnMut() -> bool, probe_b: &mut dyn FnMut(i32, i32) -> i32) -> u8 {
    let result = if probe_a()
        && (probe_b(2, 0) != -1 || probe_b(1, 0) != -1 || probe_b(4, 0) != -1 || probe_b(3, 0) != -1)
    {
        1
    } else {
        0
    };
    result
}

/// Calls the cleanup function on every non-null entry of the
/// four-pointer table.
pub fn interface_table_cleanup(entries: &[usize; 4], cleanup: &mut dyn FnMut(usize)) {
    for entry in entries {
        if *entry != 0 {
            cleanup(*entry);
        }
    }
}

/// The chargen trait step: a zero float at 0xfac resets the global
/// index; when the tile contains the trait, the player's class
/// gains the skill at the current index and the index increments.
pub fn chargen_trait_step(
    tile: usize,
    index: i32,
    trait_id: usize,
    counter: &mut i32,
    get_float: &mut dyn FnMut(usize, i32) -> f32,
    contains_trait: &mut dyn FnMut(usize, usize) -> bool,
    set_skill: &mut dyn FnMut(i32, i32),
) {
    if get_float(tile, 0xfac) == 0.0 {
        *counter = 0;
    }
    if contains_trait(tile, trait_id) {
        set_skill(*counter, index);
        *counter += 1;
    }
}

/// The explosion query: zero unless the member exists, in which
/// case its call runs on the transformed argument.
pub fn explosion_query(member: usize, arg: usize, transform: &mut dyn FnMut(usize) -> usize, call: &mut dyn FnMut(usize, usize) -> i32) -> i32 {
    let mut r = 0;
    if member != 0 {
        r = call(member, transform(arg));
    }
    r
}

/// Calls the receiver three times with 0, 1 and 2.
pub fn receiver_triple(receiver: usize, call: &mut dyn FnMut(usize, i32)) {
    call(receiver, 0);
    call(receiver, 1);
    call(receiver, 2);
}

/// The renderer initialization gate: when the check fails, the error-detail
/// text is formatted into a 512-byte buffer, shown in a "Fallout" message box, and the process exits.
pub fn renderer_init_gate(
    word2: i32,
    word3: i32,
    renderer_error_detail_text: usize,
    check: &mut dyn FnMut(i32, i32) -> bool,
    format_message: &mut dyn FnMut(&mut [u8; 512], &str, usize),
    show_message_box: &mut dyn FnMut(usize, &[u8; 512], &str, u32),
    exit_process: &mut dyn FnMut(u32),
) {
    if !check(word2, word3) {
        let mut message_buffer = [0u8; 512];
        format_message(
            &mut message_buffer,
            "Failed to initialize renderer.\n%s",
            renderer_error_detail_text,
        );
        show_message_box(0, &message_buffer, "Fallout", 0);
        exit_process(0);
    }
}

/// The holder cleanup: delete the object at offset 4 when present,
/// then zero offsets 4, 8 and 12.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct HolderCleanup {
    pub pad_0x00: [u8; 0x04],
    pub object_0x04: usize,
    pub word_0x08: i32,
    pub word_0x0c: i32,
}

impl HolderCleanup {
    pub fn cleanup(&mut self, delete: &mut dyn FnMut(usize)) {
        if self.object_0x04 != 0 {
            delete(self.object_0x04);
        }
        self.object_0x04 = 0;
        self.word_0x08 = 0;
        self.word_0x0c = 0;
    }
}

/// The query-object wait: with a handle present, mark the query
/// pending, wait indefinitely, clear the handle and the flag.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct QueryWaitState {
    pub handle: usize,
    pub query_pending: bool,
}

impl QueryWaitState {
    pub fn wait_for_object(&mut self, wait: &mut dyn FnMut(usize, u32)) {
        if self.handle != 0 {
            self.query_pending = true;
            wait(self.handle, 0xffff_ffff);
            self.handle = 0;
            self.query_pending = false;
        }
    }
}

/// The scene-graph wrapper construction: the base runs first, the
/// class table is installed, and the word at 0x48 is read through
/// the camera's pointer chain; returns this.
pub fn scene_graph_wrap(
    object: usize,
    name: usize,
    is_menu: bool,
    camera: usize,
    table: usize,
    base: &mut dyn FnMut(usize, usize, bool, usize),
    read_word: &mut dyn FnMut(usize) -> i32,
    store_table: &mut dyn FnMut(usize, usize),
    store_word: &mut dyn FnMut(usize, i32),
) -> usize {
    base(object, name, is_menu, camera);
    store_table(object, table);
    let inner = read_word(camera + 0x14) as usize;
    let value = read_word(inner + 0x60);
    store_word(object + 0x48, value);
    object
}

/// The fade-node search: recursive — a null head or a head with
/// no next gives null; a next with a nonzero flag is the answer;
/// otherwise recurse on the next.
pub fn fade_node_find(head: usize, next_of: &mut dyn FnMut(usize) -> usize, flag_of: &mut dyn FnMut(usize) -> i32) -> usize {
    if head == 0 {
        return 0;
    }
    let node = next_of(head);
    if node == 0 {
        return 0;
    }
    if flag_of(node) != 0 {
        return node;
    }
    fade_node_find(node, next_of, flag_of)
}

/// Fills the output through the member call, then reads the value
/// through the two-level chain (or zero).
pub fn global_func_fill_out(
    object: usize,
    out: usize,
    member: usize,
    fill: &mut dyn FnMut(usize, usize),
    read_value: &mut dyn FnMut(usize) -> usize,
    write_out: &mut dyn FnMut(usize, usize),
) {
    fill(object, out);
    let value = if object != 0 && member != 0 { read_value(member) } else { 0 };
    write_out(out, value);
}

/// Reads the third-level pointer through the chain with a barrier
/// between, passes it to the interface's slot 0x30, then saves.
pub fn global_func_serialize(
    object: usize,
    member: usize,
    iface: usize,
    read_l3: &mut dyn FnMut(usize) -> usize,
    read_z: &mut dyn FnMut(usize) -> usize,
    slot30: &mut dyn FnMut(usize, usize),
    save: &mut dyn FnMut(usize, usize),
) {
    let l3 = if object != 0 && member != 0 { read_l3(member) } else { 0 };
    let z = if l3 != 0 { read_z(l3) } else { 0 };
    slot30(iface, z);
    save(object, iface);
}

/// Allocates a node inside the critical section, initializes it
/// with the table and returns it.
pub fn critical_section_create(
    table: usize,
    make: &mut dyn FnMut() -> usize,
    init: &mut dyn FnMut(usize, usize),
    enter: &mut dyn FnMut(),
    leave: &mut dyn FnMut(),
) -> usize {
    enter();
    let node = make();
    init(node, table);
    leave();
    node
}

/// The stream link step: get the link pointer; when the loaded
/// object exists, copy its word at offset 8 into the link's word
/// at offset 4; then run the follow-up on the stream.
pub fn stream_link_step(
    stream: usize,
    get_link: &mut dyn FnMut() -> usize,
    loaded_object: &mut dyn FnMut(usize) -> usize,
    read_word: &mut dyn FnMut(usize) -> i32,
    write_word: &mut dyn FnMut(usize, i32),
    follow_up: &mut dyn FnMut(usize),
) {
    let p = get_link();
    let o = loaded_object(stream);
    if o != 0 {
        let v = read_word(o + 8);
        write_word(p + 4, v);
    }
    follow_up(stream);
}

/// The primitive-array append: run the base call, duplicate the
/// global string, grow the array when the index is out of range,
/// and store at the index.
pub fn primitive_array_append(
    array: usize,
    outgoing_index: u32,
    size: u32,
    capacity_base: u32,
    global_arg: usize,
    base_call: &mut dyn FnMut(usize),
    duplicate: &mut dyn FnMut(usize) -> usize,
    set_size: &mut dyn FnMut(usize, u32),
    set_at: &mut dyn FnMut(usize, u32, usize),
) {
    base_call(array);
    let v = duplicate(global_arg);
    if outgoing_index >= size {
        set_size(array, capacity_base + outgoing_index);
    }
    set_at(array, outgoing_index, v);
}

/// The placeholder handle assignment: when the handle differs,
/// increment the new string's counter (unless it is the empty
/// sentinel), decrement the old one likewise, then store.
pub fn placeholder_assign(
    handle: &mut usize,
    new_value: usize,
    empty_sentinel: usize,
    increment: &mut dyn FnMut(usize),
    decrement: &mut dyn FnMut(usize),
) {
    if *handle != new_value {
        if new_value != empty_sentinel {
            increment(new_value - 8);
        }
        if *handle != empty_sentinel {
            decrement(*handle - 8);
        }
        *handle = new_value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_find() {
        let nexts = [0usize, 2, 3, 0];
        let flags = [0i32, 0, 0, 5];
        let mut next_of = |n: usize| nexts[n];
        let mut flag_of = |n: usize| flags[n];
        assert_eq!(fade_node_find(1, &mut next_of, &mut flag_of), 3);
        assert_eq!(fade_node_find(0, &mut next_of, &mut flag_of), 0);
    }

    #[test]
    fn hotkey_probes() {
        let mut a = || true;
        let mut b = |v: i32, _: i32| if v == 4 { 0 } else { -1 };
        assert_eq!(hotkey_wheel_present(&mut a, &mut b), 1);
    }
}
