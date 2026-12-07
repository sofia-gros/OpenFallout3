//! First group of the animation staging wave: map/array teardown,
//! string equality, stream load wrappers, key allocation, record
//! equality and insertion, and key-op table registration.
//! Unported callees and address-bound table words are received as
//! seam closures or seam values; every store, comparison and call
//! order follows the canon bodies.

use crate::wv_b33::model::Vec3;

/// State of the fixed-string map being destroyed: its table word and
/// one owned pointer word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FixedStringMapState {
    pub table_word: u32,
    pub extra: u32,
}

/// Canon line 537: install the map table word, remove all entries,
/// free the owned pointer, and deallocate self only when the low bit
/// of `deleting` is set. Returns nothing; the state models `this`.
pub fn destroy_fixed_string_map(
    state: &mut FixedStringMapState,
    deleting: u8,
    map_table_word: u32,
    remove_all: &mut dyn FnMut(),
    free_pointer: &mut dyn FnMut(u32),
    deallocate_self: &mut dyn FnMut(),
) {
    state.table_word = map_table_word;
    remove_all();
    free_pointer(state.extra);
    if deleting & 1 != 0 {
        deallocate_self();
    }
}

/// Sparse object-pointer array: raw slots plus the canon bookkeeping
/// words (maximum index seen, live element count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparseObjectArray {
    pub max_index: u16,
    pub element_count: u16,
}

/// Globals used by the array assignment: the one-time init flag word
/// and the shared empty-object handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SparseArrayGlobals {
    pub init_word: u32,
    pub empty_handle: u32,
}

/// Canon line 3855: assign `new_handle` into `slots[index]`, keeping
/// the count bookkeeping and reference counts in canon order. The
/// one-time init runs first: set the flag, clear the empty handle,
/// and register the exit handler through the seam.
#[allow(clippy::too_many_arguments)]
pub fn sparse_array_assign(
    slots: &mut [u32],
    array: &mut SparseObjectArray,
    globals: &mut SparseArrayGlobals,
    index: u32,
    new_handle: u32,
    register_exit_handler: &mut dyn FnMut(),
    decrement_ref: &mut dyn FnMut(u32) -> i32,
    delete_object: &mut dyn FnMut(u32),
    increment_ref: &mut dyn FnMut(u32),
) {
    if globals.init_word & 1 == 0 {
        globals.init_word |= 1;
        globals.empty_handle = 0;
        register_exit_handler();
    }
    let idx = index as usize;
    if index >= array.max_index as u32 {
        array.max_index = (index + 1) as u16;
        if new_handle != globals.empty_handle {
            array.element_count = array.element_count.wrapping_add(1);
        }
    } else if new_handle != globals.empty_handle {
        if slots[idx] == globals.empty_handle {
            array.element_count = array.element_count.wrapping_add(1);
        }
    } else if slots[idx] != globals.empty_handle {
        array.element_count = array.element_count.wrapping_sub(1);
    }
    let old_handle = slots[idx];
    if old_handle != new_handle {
        if old_handle != 0 {
            if decrement_ref(old_handle) == 0 {
                delete_object(old_handle);
            }
        }
        slots[idx] = new_handle;
        if new_handle != 0 {
            increment_ref(new_handle);
        }
    }
}

/// Canon line 3983: fixed-string equality. Pointer identity (same
/// token) is equality, a null on either side is inequality, otherwise
/// the string bytes decide.
pub fn fixed_string_equals(
    text_ptr: u32,
    text: &[u8],
    other_ptr: u32,
    other: &[u8],
) -> bool {
    if text_ptr == other_ptr {
        return true;
    }
    if other_ptr == 0 || text_ptr == 0 {
        return false;
    }
    text == other
}

/// Canon line 410: base accumulation load, then the diffuse colour
/// load, in that order.
pub fn load_anim_material_a(
    accumulate_base: &mut dyn FnMut(),
    load_diffuse: &mut dyn FnMut(),
) {
    accumulate_base();
    load_diffuse();
}

/// Canon line 467: same-named base accumulation load, then the
/// diffuse colour load, in that order.
pub fn load_anim_material_b(
    accumulate_base: &mut dyn FnMut(),
    load_diffuse: &mut dyn FnMut(),
) {
    accumulate_base();
    load_diffuse();
}

/// Canon line 5434: allocate a colour-key array through the memory
/// manager. The array-size computation and the element construction
/// are seams; the body stores the count cookie and returns the first
/// element handle, or 0 when allocation fails.
pub fn allocate_color_keys(
    count: u32,
    array_size: &mut dyn FnMut(u32) -> usize,
    allocate: &mut dyn FnMut(usize) -> u32,
    write_cookie: &mut dyn FnMut(u32, u32),
    construct_elements: &mut dyn FnMut(u32, u32),
) -> u32 {
    let requested = array_size(count);
    let block = allocate(requested);
    if block != 0 {
        write_cookie(block, count);
        let first = block + 1;
        construct_elements(first, count);
        return first;
    }
    0
}

/// A two-float record used by the record-equality helpers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatRecord {
    pub first: f32,
    pub second: f32,
}

/// Canon line 570: record equality — the float-block comparison runs
/// first; only then is the second float compared.
pub fn are_records_equal(
    a: &FloatRecord,
    b: &FloatRecord,
    floats_equal: &mut dyn FnMut(&FloatRecord, &FloatRecord) -> bool,
) -> bool {
    if !floats_equal(a, b) {
        return false;
    }
    a.second == b.second
}

/// Canon line 8: copy four floats in index order.
pub fn copy_float4(dest: &mut [f32; 4], src: &[f32; 4]) {
    dest[0] = src[0];
    dest[1] = src[1];
    dest[2] = src[2];
    dest[3] = src[3];
}

/// Canon line 4475: scalar key evaluation — the helper receives
/// (a, b[1], b[3], c[1], c[2]) in that order.
pub fn evaluate_key_scalar(
    a: f32,
    b: &[f32],
    c: &[f32],
    helper: &mut dyn FnMut(f32, f32, f32, f32, f32) -> f32,
) -> f32 {
    helper(a, b[1], b[3], c[1], c[2])
}

/// A 16-byte bezier float key: time, value, in-tangent, out-tangent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezFloatKey {
    pub time: f32,
    pub value: f32,
    pub in_tangent: f32,
    pub out_tangent: f32,
}

/// Canon line 638: insert a bezier float key at the found index.
/// Returns false without changes when the index search fails. The
/// tangent repair runs only for interior insertions; the old array
/// release seam runs after the count grows, before the new array is
/// published through `keys`.
#[allow(clippy::too_many_arguments)]
pub fn insert_bez_float_key(
    keys: &mut Vec<BezFloatKey>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[BezFloatKey]) -> Option<usize>,
    interpolate_value: &mut dyn FnMut(f32, &[BezFloatKey]) -> f32,
    repair_tangents: &mut dyn FnMut(f32, f32, f32, f32, f32, f32, f32, f32) -> (f32, f32, f32, f32),
    release_old_array: &mut dyn FnMut(),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<BezFloatKey> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(BezFloatKey::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let value = interpolate_value(time, keys);
    new_keys[idx].time = time;
    new_keys[idx].value = value;
    new_keys[idx].in_tangent = 0.0;
    new_keys[idx].out_tangent = 0.0;
    if idx != 0 && idx != old_count {
        let prev = new_keys[idx - 1];
        let next = new_keys[idx + 1];
        let (prev_out, new_in, new_out, next_in) = repair_tangents(
            prev.value,
            prev.time,
            prev.out_tangent,
            next.value,
            next.time,
            next.in_tangent,
            time,
            value,
        );
        new_keys[idx - 1].out_tangent = prev_out;
        new_keys[idx].in_tangent = new_in;
        new_keys[idx].out_tangent = new_out;
        new_keys[idx + 1].in_tangent = next_in;
    }
    release_old_array();
    *keys = new_keys;
    true
}

/// An animation float key with its two tangents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimFloatKey {
    pub time: f32,
    pub value: f32,
    pub forward_tangent: f32,
    pub backward_tangent: f32,
}

/// Canon line 756: load `count` float keys; each key loads itself,
/// then its forward tangent, then its backward tangent.
pub fn load_float_keys(
    count: u32,
    load_key: &mut dyn FnMut(&mut AnimFloatKey),
    load_float: &mut dyn FnMut(&mut f32),
) -> Vec<AnimFloatKey> {
    let mut keys = vec![AnimFloatKey::default(); count as usize];
    for key in keys.iter_mut() {
        load_key(key);
        load_float(&mut key.forward_tangent);
        load_float(&mut key.backward_tangent);
    }
    keys
}

/// Canon line 784: run the animation callback, then apply on the
/// target's node, in that order.
pub fn apply_anim_to_target(
    arg: i32,
    target: u32,
    call_callback: &mut dyn FnMut(i32, u32),
    apply_node: &mut dyn FnMut(u32, i32),
) {
    call_callback(arg, target);
    apply_node(target, arg);
}

/// Identity of a registered key-operation entry point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpRef {
    None,
    FillDerived,
    FillDerivedB,
    CurveNiA,
    CurveNiB,
    CurveNiC,
    CurveAltA,
    CurveAltB,
    CurveAltC,
    AreDataEqual,
    EqualAlt,
    HelperEqual,
    Interpolate,
    EvaluateCubic,
    EvaluateTcb,
    EvaluateScalar,
    BezKeyEqual,
    ComputeTangents,
    InsertTcbKey,
    InsertLinPosKey,
    InterpVec,
    VecDifference,
    ZeroPointInit,
}

/// One row of a key-operation registration table: seven slots.
/// Each registration function below fills the slots in its own
/// canon store order; the slot meanings are the table positions in
/// the order the canon body stores them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyOpRow {
    pub slots: [OpRef; 7],
}

impl Default for OpRef {
    fn default() -> Self {
        OpRef::None
    }
}

/// Canon line 4939: register the float-key operation row — six
/// stores of named entry points and a null store in the last slot,
/// in canon order.
pub fn register_float_key_ops(row: &mut KeyOpRow) {
    row.slots = [
        OpRef::FillDerived,
        OpRef::CurveNiA,
        OpRef::CurveNiB,
        OpRef::CurveNiC,
        OpRef::AreDataEqual,
        OpRef::Interpolate,
        OpRef::None,
    ];
}

/// A 52-byte record plus its 12-byte tail: sixteen words copied in
/// field order (thirteen record words, then three tail words).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimRecord64 {
    pub words: [u32; 16],
}

/// Canon line 814: copy the record field by field, then the tail.
pub fn copy_anim_record(dest: &mut AnimRecord64, src: &AnimRecord64) {
    for i in 0..13 {
        dest.words[i] = src.words[i];
    }
    for i in 13..16 {
        dest.words[i] = src.words[i];
    }
}

/// A bezier key: base part plus value, tangents and the TCB triple.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezKey {
    pub value: f32,
    pub in_tangent: f32,
    pub out_tangent: f32,
    pub tcb: Vec3,
}

/// Canon line 862: bezier key equality — base equality first, then
/// value, in-tangent, out-tangent and the TCB triple, short-circuit
/// in that order.
pub fn bez_key_equal(
    a: &BezKey,
    b: &BezKey,
    base_equal: &mut dyn FnMut(&BezKey, &BezKey) -> bool,
) -> bool {
    if !base_equal(a, b) {
        return false;
    }
    a.value == b.value
        && a.in_tangent == b.in_tangent
        && a.out_tangent == b.out_tangent
        && a.tcb == b.tcb
}

/// Canon line 902: allocate an array of 64-byte elements through
/// the array-allocation seam and return its handle.
pub fn allocate_elem64_array(
    count: u32,
    allocate_array: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    allocate_array(count, 64)
}
