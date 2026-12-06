//! m06: flag writes, lookups, comparators and chunk saves.
use crate::common::*;

// ---- 0054a990: flag bit 0x80000 set/clear ----

pub fn set_clear_high_flag(flags: u32, set: bool) -> u32 {
    let mut flags = flags;
    if set {
        flags |= 0x80000;
    } else {
        flags &= !0x80000;
    }
    flags
}

// ---- 00553bf0: directory root lookup ----

/// A null directory or an empty first byte yields null. The map is keyed
/// by the directory pointer itself; a hit with a non-null root yields
/// the root offset by 0x18.
pub fn lookup_directory_root(
    directory: Option<&str>,
    map_root: Option<u32>,
) -> Option<u32> {
    let directory = directory?;
    if directory.is_empty() {
        return None;
    }
    map_root.map(|root| root + 0x18)
}

// ---- 00543b50: entry chunk head save ----

pub fn save_entry_head(type_code: u8, form_id: Option<u32>, trace: &mut Trace) {
    ev(trace, format!("chunk:EFPF:{}", type_code));
    if let Some(id) = form_id {
        ev(trace, format!("chunk:EFPD:{}", id));
    }
}

// ---- 005470e0: enabled query walk ----

pub struct QueryItem {
    pub record_type: u16,
    pub check_result: bool,
}

/// valid starts at the enabled byte. The do-while walk breaks at the
/// terminal node (no next, no item — a None entry here); each item of
/// type 0x46 replaces valid with its check result, and the loop only
/// continues while valid holds.
pub fn query_valid(enabled: bool, nodes: &[Option<QueryItem>]) -> bool {
    let mut valid = enabled;
    if valid {
        for node in nodes {
            let item = match node {
                None => break,
                Some(i) => i,
            };
            if item.record_type == 0x46 {
                valid = item.check_result;
            }
            if !valid {
                break;
            }
        }
    }
    valid
}

// ---- 0054a1c0: voice-type difference byte ----

pub fn voice_type_differs(cast_byte: Option<u8>, own_byte: u8, callee_result: u8) -> u8 {
    let cast = match cast_byte {
        None => return 1,
        Some(b) => b,
    };
    if own_byte != cast {
        return 1;
    }
    (callee_result != 0) as u8
}

// ---- 0054b860: large type set predicate ----

pub fn type_in_large_set(record_type: u32) -> bool {
    matches!(
        record_type,
        0x14 | 0x15 | 0x16 | 0x1d | 0x1e | 0x1f | 0x23 | 0x24 | 0x25 | 0x29 | 0x2a | 0x2b
            | 0x2f | 0x30 | 0x31 | 0x35 | 0x36 | 0x37 | 0x3b | 0x3c | 0x3d | 0x41 | 0x42 | 0x43
            | 0x47 | 0x48 | 0x49 | 0x4d | 0x4e | 0x4f | 0x53 | 0x54 | 0x55 | 0x59 | 0x5a | 0x5b
            | 0x64 | 0x65 | 0x66 | 0x6a | 0x6b | 0x6c | 0x70 | 0x71 | 0x72 | 0x76 | 0x77 | 0x78
            | 0x7c | 0x7d | 0x7e | 0x82 | 0x83 | 0x84 | 0x88 | 0x89 | 0x8a
    )
}

// ---- 0055edd0: element destruction ----

pub fn destroy_element(trace: &mut Trace) {
    ev(trace, "cleanup-list".into());
    ev(trace, "destroy-member".into());
}

// ---- 00543680: gated value addition ----

pub fn gated_add(gate_ok: bool, first_value: f32, source_value: f32) -> f32 {
    if gate_ok {
        return first_value + source_value;
    }
    first_value
}

// ---- 00544cb0: sub-object construction ----

pub fn construct_sub_object(trace: &mut Trace) -> u8 {
    ev(trace, "base-construct".into());
    0x30
}

// ---- 00546110: reference chunk save with swap dance ----

/// Header (type 0, the two bytes) under the first tag. The reference
/// union is read as a form pointer: a present form replaces the stored
/// id with the form's id. The id is byte-swapped when the global swap
/// flag is set, the eight-byte reference block is written under the
/// data tag, the swap is undone, the form pointer is restored, and the
/// closing tag call runs.
pub fn save_reference_chunk(
    stored_id: u32,
    form_id: Option<u32>,
    payload: u32,
    swap: bool,
    trace: &mut Trace,
) -> [u8; 8] {
    ev(trace, "chunk:EKRP:header".into());
    let mut id = stored_id;
    if let Some(fid) = form_id {
        id = fid;
    }
    if swap {
        id = id.swap_bytes();
    }
    let mut out = [0u8; 8];
    out[..4].copy_from_slice(&id.to_le_bytes());
    out[4..].copy_from_slice(&payload.to_le_bytes());
    ev(trace, "chunk:ATAD:8".into());
    ev(trace, "chunk:FKRP".into());
    out
}

// ---- 005477e0: object chunk save with entry walk ----

/// Id chunk first, then the name chunk: the stored length is used
/// unless it is 0xFFFF, in which case the string is measured; a null
/// name falls back to the shared default text; the written size is
/// length + 1. Then every entry in the intrusive list is saved in
/// order (the walk stops at the terminal node).
pub fn save_object_chunk(
    id: u32,
    name: Option<&str>,
    stored_length: u16,
    default_text: &str,
    entry_count: usize,
    trace: &mut Trace,
) {
    ev(trace, format!("chunk:QBOJ:{}", id));
    let text = name.unwrap_or(default_text);
    let size = if stored_length == 0xffff {
        text.len()
    } else {
        stored_length as usize
    };
    ev(trace, format!("chunk:NNAM:{}:{}", text, size + 1));
    for i in 0..entry_count {
        ev(trace, format!("entry-save:{}", i));
    }
}

// ---- 00546660: entry clone ----

/// Allocate the copy; copy the three leading bytes; duplicate the
/// function data when present; when the third byte is non-zero,
/// allocate that many condition blocks and copy each in order; finally
/// run the virtual base copy. Return the copy marker.
pub fn clone_entry(
    bytes: [u8; 4],
    has_function_data: bool,
    trace: &mut Trace,
) -> [u8; 4] {
    ev(trace, "alloc-entry".into());
    let mut copy = [0u8; 4];
    copy[0] = bytes[0];
    copy[1] = bytes[1];
    copy[2] = bytes[2];
    if has_function_data {
        ev(trace, "duplicate-function-data".into());
    }
    if bytes[2] != 0 {
        ev(trace, format!("alloc-conditions:{}", bytes[2]));
        for i in 0..bytes[2] {
            ev(trace, format!("copy-condition:{}", i));
        }
    }
    ev(trace, "base-copy-from".into());
    copy
}

// ---- 00547790: one-time context broadcast ----

pub fn broadcast_context_once(
    initialized: &mut bool,
    entry_count: usize,
    trace: &mut Trace,
) {
    if !*initialized {
        for i in 0..entry_count {
            ev(trace, format!("entry-resolve:{}", i));
        }
        *initialized = true;
    }
}

// ---- 0054ada0: eligibility-gated apply ----

/// Eligible id: the accept hook decides — a pass applies through the
/// sub-object, a fail returns silently. Ineligible: the direct path.
pub fn apply_gated(eligible: bool, accepted: bool, value: i32, trace: &mut Trace) {
    if eligible {
        if accepted {
            ev(trace, format!("sub-apply:{}", value));
        }
        return;
    }
    ev(trace, format!("direct-apply:{}", value));
}

// ---- 00559590: indexed insert with growth ----

pub fn insert_indexed(
    count: u16,
    index: u16,
    extra: u16,
    trace: &mut Trace,
) -> u16 {
    if index >= count {
        ev(trace, format!("grow:{}", extra + index));
    }
    ev(trace, format!("insert:{}", index));
    index
}

// ---- 00543110: door construction ----

pub fn construct_door(trace: &mut Trace) -> u8 {
    ev(trace, "base-construct".into());
    ev(trace, "reseat-tables".into());
    ev(trace, "zero-block:60".into());
    0x57
}

// ---- 0054d440: class copy ----

/// Cast first; on success the base load runs on the form, then seven
/// dwords copy from the source's offset-0x44 block.
pub fn copy_class(cast_block: Option<[u32; 7]>, block: &mut [u32; 7], trace: &mut Trace) {
    if let Some(source) = cast_block {
        ev(trace, "base-load".into());
        *block = source;
    }
}

// ---- 00552710: idle-form difference chain ----

pub struct IdleFields {
    pub base_differs: bool,
    pub anim_differs: bool,
    pub b38: u8,
    pub b39: u8,
    pub b3a: u8,
    pub w3c: u16,
    pub b3e: u8,
}

pub fn idle_differs(cast: Option<(&IdleFields, &IdleFields)>) -> bool {
    let (this, other) = match cast {
        None => return true,
        Some(p) => p,
    };
    if this.base_differs {
        return true;
    }
    if this.anim_differs {
        return true;
    }
    if this.b38 != other.b38 {
        return true;
    }
    if this.b39 != other.b39 {
        return true;
    }
    if this.b3a != other.b3a {
        return true;
    }
    if this.w3c != other.w3c {
        return true;
    }
    this.b3e != other.b3e
}

// ---- 0055c910: package save sequence ----

/// Gate build; member saves in A, C, B order (B with the NOCI tag); the
/// eight-byte data block writes with the swap dance on its second word;
/// member D saves; both entry lists walk in order; finish call last.
pub fn save_package(
    swap: bool,
    list_a: usize,
    list_b: usize,
    data: &mut [u8; 8],
    trace: &mut Trace,
) {
    ev(trace, "build-gate-record".into());
    ev(trace, "member-a-save".into());
    ev(trace, "member-c-save".into());
    ev(trace, "member-b-save:NOCI".into());
    let mut second = u32::from_le_bytes(data[4..].try_into().unwrap());
    if swap {
        second = second.swap_bytes();
    }
    let written = second;
    if swap {
        second = second.swap_bytes();
    }
    let _ = written;
    data[4..].copy_from_slice(&second.to_le_bytes());
    ev(trace, "write-data:8".into());
    ev(trace, "member-d-save".into());
    for i in 0..list_a {
        ev(trace, format!("list-a-save:{}", i));
    }
    for i in 0..list_b {
        ev(trace, format!("list-b-save:{}", i));
    }
    ev(trace, "finish-build".into());
}

// ---- 0055e8a0: visited-guard broadcast ----

/// A set visited byte returns early unless the input exists and carries
/// flag 8. Otherwise visited is set and every non-null item is visited
/// in list order (the next pointer is read before each call).
pub fn visit_once(
    visited: &mut u8,
    input_flags: Option<u8>,
    items: &[Option<u32>],
    trace: &mut Trace,
) {
    if *visited != 0 {
        match input_flags {
            None => return,
            Some(f) => {
                if f & 8 == 0 {
                    return;
                }
            }
        }
    }
    *visited = 1;
    for item in items {
        if let Some(id) = item {
            ev(trace, format!("visit:{}", id));
        }
    }
}

// ---- 00543b10: leveled-list data difference ----

pub fn leveled_data_differs(cast_value: Option<i32>, own_value: i32) -> bool {
    match cast_value {
        None => true,
        Some(other) => own_value != other,
    }
}

// ---- 00546450: payload delivery via deep vtable slot ----

pub fn deliver_deep_slot(has_payload: bool, trace: &mut Trace) {
    if !has_payload {
        return;
    }
    ev(trace, "arg-vtable-slot247".into());
    ev(trace, "arg-finish:0".into());
}

// ---- 0054ad30: global-mode acceptance test ----

/// result starts true. When the global byte's shifted bit survives the
/// AND with result, the high path runs: the object's bit 21 and the
/// global check with mask 0x8000020 can clear it. Otherwise the low
/// path: the object's own table test with argument 0 and the global
/// check with mask 0x400 can clear it.
pub fn acceptance_test(
    global_byte: u8,
    object_bits: u32,
    object_test_result: bool,
    global_check_result: bool,
) -> bool {
    let mut result = true;
    if ((global_byte >> 1) & (result as u8)) != 0 {
        if ((object_bits >> 21) as u8 & (result as u8)) != 0 && global_check_result {
            result = false;
        }
    } else {
        if object_test_result && global_check_result {
            result = false;
        }
    }
    result
}

// ---- 0054baa0: scaled byte store ----

/// Guard `index < count` plus non-null entries; the stored byte is the
/// float product value * 250.0 truncated to a byte.
pub fn store_scaled_byte(entries: Option<&mut [u8]>, count: u32, index: u32, value: f32) {
    if index < count {
        if let Some(table) = entries {
            table[index as usize] = (value * 250.0) as u8;
        }
    }
}

// ---- 00546ec0: owner teardown ----

/// With a data array: read the count from the header word before the
/// array, run the array destructor over (data, size 8, count), free the
/// header. A present object is destroyed with flag 1. Then the three
/// bytes clear in order, and the two pointers null, data first.
pub fn teardown_owner(
    array_count: Option<u32>,
    has_object: bool,
    trace: &mut Trace,
) -> (bool, bool) {
    if let Some(count) = array_count {
        ev(trace, format!("array-destroy:8:{}", count));
        ev(trace, "heap-free-header".into());
    }
    if has_object {
        ev(trace, "object-destroy:1".into());
    }
    (false, false)
}

// ---- 00547be0: tuning constants construction ----

pub fn tuning_constants() -> ([f32; 13], i32, i32) {
    (
        [
            0.9, 0.8, 0.4, 0.2, 0.1, 0.3, 0.0, 50.0, 50.0, 25.0, 25.0, 50.0, 50.0,
        ],
        10000,
        30000,
    )
}

// ---- 0054a250: name string set ----

pub fn set_name_string(trace: &mut Trace) -> bool {
    ev(trace, "set-name".into());
    true
}

// ---- 00542a00: bounded slot fetch ----

pub fn fetch_slot(entries: &[Option<u32>; 15], index: u32) -> Option<u32> {
    let mut result = None;
    if index <= 14 {
        result = entries[index as usize];
    }
    result
}

// ---- 005510b0: eyes difference chain ----

pub fn eyes_differs(
    cast: Option<(bool, bool, bool)>,
    own: (bool, bool, bool),
    base_differs: bool,
) -> bool {
    let other = match cast {
        None => return true,
        Some(o) => o,
    };
    if base_differs {
        return true;
    }
    if other.0 != own.0 {
        return true;
    }
    if other.1 != own.1 {
        return true;
    }
    if other.2 != own.2 {
        return true;
    }
    false
}

// ---- 00541c50: component text set ----

pub fn set_component_text(trace: &mut Trace) -> bool {
    ev(trace, "set-text:0".into());
    true
}

// ---- 00553fe0: pointer-array compaction ----

pub struct PointerArray {
    pub buffer: Vec<Option<u32>>,
    pub capacity: u16,
    pub size: u16,
    pub count: u16,
}

/// No-op when count == size. Otherwise compact non-null entries toward
/// the front in place, reseat capacity and size to count, allocate a
/// fresh buffer of capacity * 4 bytes when count > 0 and copy the
/// compacted entries over (or null the buffer), and free the old one.
pub fn compact_array(array: &mut PointerArray, trace: &mut Trace) {
    if array.count == array.size {
        return;
    }
    if array.count != 0 {
        let mut out = 0usize;
        for i in 0..array.size as usize {
            if array.buffer[i].is_some() {
                if array.buffer[out] != array.buffer[i] {
                    array.buffer[out] = array.buffer[i];
                }
                out += 1;
            }
        }
    }
    let old_len = array.buffer.len();
    let _ = old_len;
    array.capacity = array.count;
    array.size = array.count;
    if array.count > 0 {
        let mut fresh = vec![None; array.size as usize];
        fresh[..array.size as usize].copy_from_slice(&array.buffer[..array.size as usize]);
        array.buffer = fresh;
        ev(trace, format!("alloc:{}", array.capacity as u32 * 4));
    } else {
        array.buffer = Vec::new();
    }
    ev(trace, "free-old-buffer".into());
}

// ---- 0055ee90: empty destructor ----

pub fn destroy_empty(trace: &mut Trace) {
    ev(trace, "destroy-members".into());
}

// ---- 005413f0: value copy construction ----

#[derive(Clone, Copy)]
pub struct CopyState {
    pub lead: i32,
    pub value: f64,
    pub flag: bool,
}

/// Members initialise to zero/false first, then the three values copy
/// from the source in order, then the list copies through its seam.
pub fn copy_construct(source: &CopyState, trace: &mut Trace) -> CopyState {
    let mut state = CopyState { lead: 0, value: 0.0, flag: false };
    state.lead = source.lead;
    state.value = source.value;
    state.flag = source.flag;
    ev(trace, "copy-list".into());
    state
}

// ---- 005439a0: two-value difference ----

pub fn two_value_differs(cast: Option<(f32, f32)>, own: (f32, f32)) -> bool {
    let other = match cast {
        None => return true,
        Some(o) => o,
    };
    if own.0 != other.0 {
        return true;
    }
    if own.1 != other.1 {
        return true;
    }
    false
}

// ---- 00546320: ability-entry difference ----

/// Type and level compare against the *uncast* entry; the payload
/// pointer compares against the cast entry.
pub fn ability_differs(
    own: (u8, u8, u32),
    entry: (u8, u8),
    cast_payload: Option<u32>,
) -> bool {
    let payload = match cast_payload {
        None => return true,
        Some(p) => p,
    };
    if own.0 != entry.0 {
        return true;
    }
    if own.1 != entry.1 {
        return true;
    }
    if own.2 != payload {
        return true;
    }
    false
}

// ---- 00552a40: model extension check ----

/// Find the last '.' in the model path; the result is whether it exists
/// and compares equal (CRT strcmp == 0) to the expected extension.
pub fn model_extension_matches(path: &str, expected_extension: &str) -> bool {
    let mut result = false;
    if let Some(at) = path.rfind('.') {
        if &path[at..] == expected_extension {
            result = true;
        }
    }
    result
}

// ---- 00543960: two-float clone ----

pub fn clone_two_floats(own: (f32, f32), trace: &mut Trace) -> (f32, f32) {
    ev(trace, "alloc-object".into());
    own
}

// ---- 0054a8f0 / 0054a950: type-gated flag bits ----

pub fn flag_bit5_if_type43(record_type: u8, flags: u32) -> u8 {
    if record_type == 43 {
        return ((flags >> 5) as u8) & 1;
    }
    0
}

pub fn flag_bit4_if_type42(record_type: u8, flags: u32) -> u8 {
    if record_type == 42 {
        return ((flags >> 4) as u8) & 1;
    }
    0
}

// ---- 00551570: binary save with member ----

pub fn save_binary_with_member(trace: &mut Trace) {
    ev(trace, "base-save".into());
    ev(trace, "member-save".into());
}

// ---- 00542a60: delete all fifteen slots ----

pub fn delete_all_slots(slots: &mut [Option<u32>; 15], trace: &mut Trace) {
    for i in 0..15 {
        if let Some(id) = slots[i] {
            ev(trace, format!("delete-slot:{}:{}", i, id));
        }
        slots[i] = None;
    }
}

// ---- 00551c00: append a fresh item ----

/// Walk to the terminal node counting real nodes; append after the last
/// node, or at the head when the list is empty; return the count taken
/// before insertion.
pub fn append_fresh(current_len: usize, trace: &mut Trace) -> usize {
    let count = current_len;
    if count == 0 {
        ev(trace, "insert-head".into());
    } else {
        ev(trace, "append-after-last".into());
    }
    count
}

// ---- 00553b60: form-id name lookup ----

/// Zero form id yields null. Otherwise the form's name is derived into
/// a path (marker derivation) and, when non-empty, looked up in the
/// map; a hit with a value yields that value.
pub fn lookup_by_form_id(
    form_id: u32,
    form_name: Option<&str>,
    marker: &str,
    map_value: &dyn Fn(&str) -> Option<u32>,
) -> Option<u32> {
    if form_id == 0 {
        return None;
    }
    let raw = form_name?;
    let derived = crate::m02::derive_marker_path(Some(raw), marker);
    if derived.is_empty() {
        return None;
    }
    map_value(&derived)
}

// ---- 00553c30: reference name lookup ----

/// Null reference yields null. The derived path is looked up; a hit
/// yields the node pointer offset by 0x18.
pub fn lookup_by_reference(
    has_reference: bool,
    form_name: Option<&str>,
    marker: &str,
    map_node: &dyn Fn(&str) -> Option<u32>,
) -> Option<u32> {
    if !has_reference {
        return None;
    }
    let raw = form_name?;
    let derived = crate::m02::derive_marker_path(Some(raw), marker);
    if derived.is_empty() {
        return None;
    }
    map_node(&derived).map(|node| node + 0x18)
}

// ---- 00546f10: reset all list items ----

pub fn reset_all_items(items: &[Option<u32>], trace: &mut Trace) {
    for item in items {
        if let Some(id) = item {
            ev(trace, format!("reset-item:{}:1", id));
        }
    }
    ev(trace, "destroy-list".into());
    ev(trace, "member-call".into());
}
