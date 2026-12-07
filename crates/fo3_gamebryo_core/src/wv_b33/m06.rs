//! Sixth group: payload selection, holder/reference release
//! helpers, map clearing, flag dispatch, transform inversion,
//! object initialisation, key-index search and sink/callback
//! plumbing.

use crate::wv_b33::m02::dispatch_to_inner;
use crate::wv_b33::model::{Vec3, Vec4};

/// A float-plus-word pair copied by the small copier (second
/// variant).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopyPairB {
    pub head: f32,
    pub tail: u32,
}

/// Canon line 4565: copy both fields.
pub fn copy_pair_b(dest: &mut CopyPairB, src: &CopyPairB) {
    dest.head = src.head;
    dest.tail = src.tail;
}

/// A value record carrying a four-word payload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PayloadRecord {
    pub payload: [u32; 4],
}

/// Canon line 3649: select a payload by threshold — below 1.0
/// copies the first record's payload, otherwise the second's.
pub fn select_payload_by_threshold(
    threshold: f32,
    a: &PayloadRecord,
    b: &PayloadRecord,
) -> [u32; 4] {
    if threshold < 1.0 {
        a.payload
    } else {
        b.payload
    }
}

/// Canon line 3772: dispatch to successive 0x14-byte records,
/// `count` times, counting down.
pub fn dispatch_strided_records(
    a: u32,
    mut b: u32,
    count: u32,
    call_callback: &mut dyn FnMut(u32, u32),
    inner_call: &mut dyn FnMut(u32, u32),
) {
    if count == 0 {
        return;
    }
    let mut i = count;
    loop {
        dispatch_to_inner(a, b, call_callback, inner_call);
        b += 0x14;
        i -= 1;
        if i == 0 {
            break;
        }
    }
}

/// A holder of an object handle and a text handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HolderState {
    pub object: u32,
    pub text: u32,
}

/// Canon line 3800: release the held object (decrement its count;
/// on zero, delete it; the slot is then cleared), release the
/// text allocation header when the text differs from the empty
/// text handle, and finally repeat the object check against the
/// (now cleared) slot exactly as canon does.
pub fn release_holder(
    state: &mut HolderState,
    empty_text: u32,
    decrement_object: &mut dyn FnMut(u32) -> i32,
    delete_object: &mut dyn FnMut(u32),
    decrement_at: &mut dyn FnMut(u32),
) {
    let held = state.object;
    if held != 0 {
        if decrement_object(held) == 0 {
            delete_object(held);
        }
        state.object = 0;
    }
    if state.text != empty_text {
        decrement_at(state.text - 8);
    }
    let held = state.object;
    if held != 0 && decrement_object(held) == 0 {
        delete_object(held);
    }
}

/// Canon line 3821: forward all five arguments to the cross-fade
/// method, unchanged and in order.
pub fn forward_cross_fade(
    this: u32,
    arg1: i32,
    arg2: f32,
    arg3: i32,
    arg4: f32,
    arg5: f32,
    cross_fade: &mut dyn FnMut(u32, i32, f32, i32, f32, f32),
) {
    cross_fade(this, arg1, arg2, arg3, arg4, arg5);
}

/// Canon line 221: clear map entries — for each nonzero entry,
/// release its items and zero its word at +0x40; then run the two
/// base clearing calls (holder base, then map remove-all).
pub fn clear_entries(
    entries: &[u32],
    release_items: &mut dyn FnMut(u32),
    zero_entry_word: &mut dyn FnMut(u32),
    clear_holder_base: &mut dyn FnMut(),
    remove_all: &mut dyn FnMut(),
) {
    for &entry in entries {
        if entry != 0 {
            release_items(entry);
            zero_entry_word(entry);
        }
    }
    clear_holder_base();
    remove_all();
}

/// One flag-dispatch entry: a target handle and a filter value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagEntry {
    pub target: u32,
    pub filter: u32,
}

/// Canon line 3963: for each entry with a nonzero target, invoke
/// the target's slot-56 call with the entry's filter value.
pub fn dispatch_flag_entries(
    entries: &[FlagEntry],
    call_target: &mut dyn FnMut(u32, u32),
) {
    for entry in entries {
        if entry.target != 0 {
            call_target(entry.target, entry.filter);
        }
    }
}

/// Two held reference handles released by the helper below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefPair {
    pub p0: u32,
    pub p1: u32,
}

/// Canon line 369: release the second handle first, then the
/// first. Each release decrements the count word at handle+4 and
/// calls the deleting slot when the count reaches zero. The
/// fields themselves are not cleared by this variant.
pub fn release_refs(
    state: &RefPair,
    decrement_at: &mut dyn FnMut(u32) -> i32,
    delete_object: &mut dyn FnMut(u32),
) {
    let p = state.p1;
    if p != 0 {
        if decrement_at(p + 4) == 0 {
            delete_object(p);
        }
    }
    let p = state.p0;
    if p != 0 {
        if decrement_at(p + 4) == 0 {
            delete_object(p);
        }
    }
}

/// Canon line 341: release both handles (each followed by
/// clearing its field), clear the third field unconditionally,
/// then store the seam-supplied flag byte and the constant 0xff.
pub fn release_refs_and_flags(
    state: &mut crate::wv_b33::m06::RefPairWithFlags,
    decrement_at: &mut dyn FnMut(u32) -> i32,
    delete_object: &mut dyn FnMut(u32),
    flag_byte: u8,
) {
    let obj = state.p0;
    if obj != 0 {
        if decrement_at(obj + 4) == 0 {
            delete_object(obj);
        }
        state.p0 = 0;
    }
    let obj = state.p1;
    if obj != 0 {
        if decrement_at(obj + 4) == 0 {
            delete_object(obj);
        }
        state.p1 = 0;
    }
    state.p2 = 0;
    state.b3 = flag_byte;
    state.b4 = 0xff;
}

/// The three-handle-plus-flags state for the release above.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefPairWithFlags {
    pub p0: u32,
    pub p1: u32,
    pub p2: u32,
    pub b3: u8,
    pub b4: u8,
}

/// Canon line 88: invoke the five-argument initialiser with the
/// same global handle in every position.
pub fn init_global_five(global_handle: u32, call: &mut dyn FnMut(u32, u32, u32, u32, u32)) {
    call(
        global_handle,
        global_handle,
        global_handle,
        global_handle,
        global_handle,
    );
}

/// A transform: uniform scale, rotation quaternion and position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    pub scale: f32,
    pub rot: Vec4,
    pub pos: Vec3,
}

/// Canon line 4112: invert a transform. The sentinel is the
/// pinned float constant -3.4028235e38 (negative float max, word
/// 0xff7fffff in the executable). A sentinel scale inverts to the
/// sentinel, otherwise to the reciprocal; a sentinel second
/// rotation component inverts to the sentinel, otherwise the
/// rotation goes through the conjugate seam; a sentinel position
/// x writes only the sentinel into out.x, otherwise the whole
/// position is negated.
pub fn invert_transform(
    input: &Transform,
    out: &mut Transform,
    conjugate: &mut dyn FnMut(Vec4) -> Vec4,
) {
    const SENTINEL: f32 = -f32::MAX;
    if input.scale == SENTINEL {
        out.scale = SENTINEL;
    } else {
        out.scale = 1.0 / input.scale;
    }
    if input.rot.y == SENTINEL {
        out.rot.y = SENTINEL;
    } else {
        out.rot = conjugate(input.rot);
    }
    if input.pos.x == SENTINEL {
        out.pos.x = SENTINEL;
    } else {
        out.pos = Vec3::new(-input.pos.x, -input.pos.y, -input.pos.z);
    }
}

/// Object state initialised below: table word, the eight words at
/// 0x30..0x4c, the item array handle and its spare word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InitObjectState {
    pub table_word: u32,
    pub words30: [u32; 8],
    pub items: u32,
    pub spare: u32,
}

/// Canon line 4073: initialise an object — base initialiser seam
/// first, then the table word and the global words in canon order
/// (three from the first global triple, four from the second,
/// then the pinned sentinel word 0xff7fffff), clear the item
/// handle and spare, and allocate the item array only when the
/// count byte is positive.
#[allow(clippy::too_many_arguments)]
pub fn init_object(
    state: &mut InitObjectState,
    count: u8,
    table_word: u32,
    global_triple: [u32; 3],
    global_quad: [u32; 4],
    base_init: &mut dyn FnMut(),
    allocate_items: &mut dyn FnMut(u8) -> u32,
) {
    base_init();
    state.table_word = table_word;
    state.words30[0] = global_triple[0];
    state.words30[1] = global_triple[1];
    state.words30[2] = global_triple[2];
    state.words30[3] = global_quad[0];
    state.words30[4] = global_quad[1];
    state.words30[5] = global_quad[2];
    state.words30[6] = global_quad[3];
    state.words30[7] = 0xff7f_ffff;
    state.items = 0;
    state.spare = 0;
    if count > 0 {
        state.items = allocate_items(count);
    }
}

/// Canon line 554: write the scaled vector through the Set seam
/// and return the out handle (here, the written components).
pub fn scale_vec4(v: Vec4, scale: f32) -> [f32; 4] {
    [
        v.x * scale,
        v.y * scale,
        v.z * scale,
        v.w * scale,
    ]
}

/// Canon line 5333: create a controller through the creation seam
/// and return its handle.
pub fn create_controller(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// Canon line 4182: forward to the virtual slot with arguments
/// (0, arg1, arg2, 1).
pub fn forward_virtual40(
    arg1: i32,
    arg2: i32,
    call: &mut dyn FnMut(i32, i32, i32, i32),
) {
    call(0, arg1, arg2, 1);
}

/// Canon line 4215: create a float interpolator — allocate
/// through the seam; on success construct in place and return
/// the handle, otherwise return 0.
pub fn create_float_interpolator(
    allocate: &mut dyn FnMut() -> u32,
    construct: &mut dyn FnMut(u32),
) -> u32 {
    let memory = allocate();
    if memory != 0 {
        construct(memory);
        return memory;
    }
    0
}

/// Canon line 4223: float equality as an int — 1 when the two
/// floats are equal, 0 otherwise.
pub fn are_floats_equal(a: f32, b: f32) -> i32 {
    if a == b {
        1
    } else {
        0
    }
}

/// Canon line 4664: find a key index in a strided byte buffer
/// (time at +0 of each key). Scans while key times are below the
/// target; an exact time match clears the result flag. Returns
/// the flag and the final index (the count when nothing matched).
pub fn find_key_index(keys: &[u8], time: f32, count: u32, key_size: u8) -> (bool, u32) {
    let mut result = true;
    let mut idx = 0u32;
    while idx < count {
        let off = idx as usize * key_size as usize;
        let key_time = f32::from_le_bytes(keys[off..off + 4].try_into().unwrap());
        if key_time < time {
            idx += 1;
            continue;
        }
        if !(key_time > time) {
            result = false;
        }
        break;
    }
    if idx >= count {
        idx = count;
    }
    (result, idx)
}

/// Canon line 4246: accumulate through the animation sink found
/// via the owner handle. The sink call carries (sink, this, 4,
/// the local word 4, 1); its result is added to the sink's
/// accumulator through the seam.
pub fn accumulate_anim_sink(
    owner: u32,
    this: u32,
    get_sink: &mut dyn FnMut(u32) -> u32,
    sink_call: &mut dyn FnMut(u32, u32, i32, i32, i32) -> i32,
    add_to_sink: &mut dyn FnMut(u32, i32),
) {
    let sink = get_sink(owner);
    let result = sink_call(sink, this, 4, 4, 1);
    add_to_sink(sink, result);
}

/// Canon line 4414: run the animation callback — the call carries
/// (anim, index, 4, the local word 4, 1) through the seam; the
/// result is added to the animation's length and returned.
pub fn call_anim_callback(
    owner: u32,
    index: i32,
    length: &mut i32,
    call_fn: &mut dyn FnMut(u32, i32) -> i32,
) -> i32 {
    let result = call_fn(owner, index);
    *length += result;
    result
}

/// Codec descriptor for the texel sampler.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodecInfo {
    pub converter_index: u32,
    pub bytes_per_element: u8,
    pub offset0c: u32,
}

/// Canon line 5348: sample a texel length. Without a codec the
/// type and base are zero (the rgb offset stays zero); the table
/// seam fills the three components; the result is the square root
/// of their squared sum.
pub fn sample_length(
    codec: Option<CodecInfo>,
    x: u32,
    y: u32,
    value: f32,
    sample: &mut dyn FnMut(u32, f32, u32, u32, &mut [f32; 3]),
) -> f32 {
    let (ty, base, rgb) = match codec {
        Some(c) => (
            c.converter_index,
            c.bytes_per_element as u32,
            c.offset0c,
        ),
        None => (0, 0, 0),
    };
    let mut components = [0.0f32; 3];
    sample(ty, value, base * x + rgb, base * y + rgb, &mut components);
    let stride = components[0] * components[0]
        + components[1] * components[1]
        + components[2] * components[2];
    stride.sqrt()
}

/// State for the flagged update: a flag halfword and the stored
/// value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlaggedState {
    pub flags: u16,
    pub value: f32,
}

/// Canon line 100: when the low flag bit is set, store the
/// accumulated value and clear the bit.
pub fn update_if_flagged(
    state: &mut FlaggedState,
    get_accumulated: &mut dyn FnMut() -> f32,
) {
    if (state.flags & 1) != 0 {
        state.value = get_accumulated();
        state.flags &= 0xfffe;
    }
}
