//! m05: initialisers, comparators, gated gates and list scans.
use crate::common::*;

// ---- 0054bd70: small type set predicate ----

pub fn type_in_small_set(record_type: u8) -> bool {
    matches!(record_type, 0 | 1 | 0x8b)
}

// ---- 0054dc40: default field initialisation ----

#[derive(Default)]
pub struct WeatherDefaults {
    pub f134: f32,
    pub f138: f32,
    pub f13c: f32,
    pub b12c: u8,
    pub b12d: u8,
    pub b12e: u8,
    pub b12f: u8,
    pub b130: u8,
    pub f128: i32,
    pub f140: i32,
    pub f144: i32,
    pub f148: i32,
    pub f14c: i32,
    pub b150: u8,
    pub f154: i32,
    pub f158: i32,
    pub b15c: u8,
    pub f0b4: i32,
}

/// Canon store order: three floats, five bytes, the dword group, two
/// member flag writes (0x40 then 0x200), and the final dword 0xB4 = 50.
pub fn init_weather_defaults(state: &mut WeatherDefaults, global_default: f32, trace: &mut Trace) {
    state.f134 = 0.0;
    state.f138 = global_default;
    state.f13c = 1.0;
    state.b12c = 0;
    state.b12d = 50;
    state.b12e = 50;
    state.b12f = 50;
    state.b130 = 32;
    state.f14c = 0;
    state.f158 = 0;
    state.f128 = 0;
    state.f140 = 0;
    state.f144 = 0;
    state.b150 = 0;
    state.f154 = 1;
    state.f148 = 6;
    state.b15c = 0xff;
    ev(trace, "member-write:64:1:0".into());
    ev(trace, "member-write:512:1:0".into());
    state.f0b4 = 50;
}

// ---- 00550110: one-shot matching-item sweep ----

pub struct SweepItem {
    pub kind: u8,
    pub flags: u32,
    pub compare_fails: bool,
}

/// Runs at most once (the done flag) and only with a non-null input.
/// Scan from the head; an item whose record kind is 0x28 with flag 0x20
/// is resolved and compared: a failed compare removes the item and
/// restarts the scan from the head. The done flag is set at the end.
pub fn sweep_matching_items(
    done: &mut bool,
    has_input: bool,
    items: &mut Vec<SweepItem>,
    trace: &mut Trace,
) {
    if !*done && has_input {
        let mut i = 0;
        while i < items.len() {
            let matched = items[i].kind == 0x28 && (items[i].flags & 0x20) != 0;
            if matched {
                ev(trace, format!("resolve-item:{}", i));
                if items[i].compare_fails {
                    ev(trace, format!("remove-item:{}", i));
                    items.remove(i);
                    i = 0;
                    continue;
                }
            }
            i += 1;
        }
        *done = true;
    }
}

// ---- 00550380: resolved value application ----

pub fn apply_resolved_value(key: i32, add: i32, resolved: i32, trace: &mut Trace) {
    let total = resolved + add;
    ev(trace, format!("apply:{}:{}", key, total));
}

// ---- 00551320: unset-action registration ----

pub fn register_if_unset(is_set: bool, trace: &mut Trace) {
    if !is_set {
        ev(trace, "register-action".into());
        ev(trace, "set-flag:1".into());
    }
}

// ---- 005544d0: cleanup vtable reseat ----

pub fn reseat_and_cleanup(trace: &mut Trace) {
    ev(trace, "reseat-vtable".into());
    ev(trace, "cleanup-map".into());
}

// ---- 00541960: priority flag mapping ----

pub fn map_priority_flag(flags: u32) -> u32 {
    let mut result = 0u32;
    if flags & 0x10 != 0 {
        result = 0x10;
    } else if flags & 0x200 != 0 {
        result = 0x2000000;
    } else if flags & 0x400 != 0 {
        result = 0x4000000;
    }
    result
}

// ---- 00542070: interface broadcast ----

/// A non-empty name (stored length 0xFFFF means measure the string)
/// triggers the manager call first; then each of the six nullable
/// sub-object interfaces receives the pair, in field order.
pub fn broadcast_pair(
    stored_length: u16,
    measured_length: usize,
    present: &[bool; 6],
    a: i32,
    b: i32,
    trace: &mut Trace,
) {
    let length = if stored_length == 0xffff {
        measured_length
    } else {
        stored_length as usize
    };
    if length != 0 {
        ev(trace, format!("manager-apply:{}:{}", a, b));
    }
    for (i, p) in present.iter().enumerate() {
        if *p {
            ev(trace, format!("iface-apply:{}:{}:{}", i, a, b));
        }
    }
}

// ---- 005435e0: the shared parameter gate ----

/// Kind must equal the expected kind; the global table's count for the
/// kind must equal the supplied count; every entry must be non-null;
/// when an object is present its status is queried and, on mismatch,
/// queried *again* before failing.
pub fn parameter_gate(
    kind: u32,
    status: u8,
    expected: u32,
    count: u8,
    table_counts: &[u32],
    entries_present: &[bool],
    object_status: Option<u8>,
    trace: &mut Trace,
) -> bool {
    if kind != expected {
        return false;
    }
    if table_counts[kind as usize] != count as u32 {
        return false;
    }
    for i in 0..count as usize {
        if !entries_present[i] {
            return false;
        }
    }
    if let Some(actual) = object_status {
        ev(trace, "status-query".into());
        if actual != status {
            ev(trace, "status-query".into());
            return false;
        }
    }
    true
}

// ---- 00545f80: two-byte copy ----

pub fn copy_two_bytes(dst: &mut [u8; 2], src: &[u8; 2]) {
    dst[0] = src[0];
    dst[1] = src[1];
}

// ---- 005522c0: seven-call model build sequence ----

pub fn build_model_sequence(trailing_byte: u8, trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "init-name".into());
    ev(trace, "set-model:LDOM:TDOM".into());
    ev(trace, "set-icon:NOCI".into());
    ev(trace, format!("write-tag:ATAD:{}", trailing_byte));
    ev(trace, "finish-build".into());
}

// ---- 005526f0: partial reset ----

#[derive(Default)]
pub struct PartialReset {
    pub b38: u8,
    pub b39: u8,
    pub b3a: u8,
    pub w3c: u16,
    pub b3e: u8,
    pub f44: i32,
    pub f48: i32,
}

pub fn reset_partial(state: &mut PartialReset) {
    state.b38 = 7;
    state.b39 = 0;
    state.b3a = 0;
    state.w3c = 0;
    state.b3e = 0;
    state.f44 = 0;
    state.f48 = 0;
}

// ---- 005439f0: typed float-pair save ----

/// The type code comes from the virtual getter and is written under the
/// first tag; the two floats follow under the second tag as eight bytes,
/// byte-swapped first when the global swap flag is set.
pub fn save_float_pair(type_code: u8, a: f32, b: f32, swap: bool, trace: &mut Trace) -> [u8; 8] {
    ev(trace, format!("chunk:TFPE:{}", type_code));
    let mut bits_a = a.to_bits();
    let mut bits_b = b.to_bits();
    if swap {
        bits_a = bits_a.swap_bytes();
        bits_b = bits_b.swap_bytes();
    }
    let mut out = [0u8; 8];
    out[..4].copy_from_slice(&bits_a.to_le_bytes());
    out[4..].copy_from_slice(&bits_b.to_le_bytes());
    ev(trace, "chunk:DFPE:8".into());
    out
}

// ---- 0054b620: multi-part load ----

/// Base load, then the four part loads in canon order (offsets 0x30,
/// 0x7C, 0xB8, 0x90), then a set name flag (bit 5) reads the stream name
/// and assigns it to the text member.
pub fn load_parts(has_name: bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    ev(trace, "part-load:30".into());
    ev(trace, "part-load:7c".into());
    ev(trace, "part-load:b8".into());
    ev(trace, "part-load:90".into());
    if has_name {
        ev(trace, "read-name".into());
        ev(trace, "set-text".into());
    }
}

// ---- 00555690: fixed-mask flag write ----

pub fn write_fixed_mask(enable: i32, trace: &mut Trace) {
    ev(trace, format!("member-write:2048:{}:1", enable));
}

// ---- 00541df0: creature defaults initialisation ----

#[derive(Default)]
pub struct CreatureDefaults {
    pub f00: f32,
    pub b06: u8,
    pub f14: f32,
    pub b07: u8,
    pub b08: u8,
    pub b09: u8,
    pub b0a: u8,
    pub f0c: u32,
    pub f18: f32,
    pub f10: u32,
    pub f50: f32,
    pub b1c: u8,
    pub f28: f32,
    pub f20: u32,
    pub f24: u32,
    pub first: [f32; 3],
    pub second: [f32; 3],
    pub f44: u32,
    pub f48: u32,
    pub b4c: u8,
    pub b4d: u8,
}

/// Canon store order preserved field by field; both vectors take the
/// shared global vector.
pub fn init_creature_defaults(state: &mut CreatureDefaults, global_vector: [f32; 3]) {
    state.f00 = 1.0;
    state.b06 = 5;
    state.f14 = 0.0;
    state.b07 = 0xff;
    state.b08 = 100;
    state.b09 = 0;
    state.b0a = 0;
    state.f0c = 0;
    state.f18 = 1.0;
    state.f10 = 0;
    state.f50 = 1.0;
    state.b1c = 0;
    state.f28 = 1.0;
    state.f20 = 0;
    state.f24 = 0;
    state.first = global_vector;
    state.second = global_vector;
    state.f44 = 0;
    state.f48 = 0;
    state.b4c = 0;
    state.b4d = 0;
}

// ---- 00546210: byte forward to a receiver ----

pub fn forward_byte(has_receiver: bool, byte: u8, trace: &mut Trace) {
    if has_receiver {
        ev(trace, format!("forward-byte:{}", byte));
    }
}

// ---- 00551cc0: faction construction ----

/// Base components construct first; then the three table pointers are
/// reseated, the four trailing dwords and the flags are zeroed, and the
/// type byte becomes 8 — in canon order.
pub fn construct_faction(trace: &mut Trace) -> (u8, u32) {
    ev(trace, "base-construct".into());
    ev(trace, "reseat-tables".into());
    let record_type = 8u8;
    let flags = 0u32;
    (record_type, flags)
}

// ---- 00545040: marker predicate inversion ----

/// A failed cast yields true; otherwise the callee predicate on the
/// marker is returned as a bool.
pub fn marker_absent_or_flagged(cast_ok: bool, callee_result: u8) -> bool {
    if !cast_ok {
        return true;
    }
    callee_result != 0
}

// ---- 00546b70: three-key item comparator ----

/// Byte 04 ascending, byte 05 descending, then the virtual key
/// ascending. Each key comparison re-queries both keys in canon order.
pub fn compare_items(
    a4: u8,
    a5: u8,
    key_a: i32,
    b4: u8,
    b5: u8,
    key_b: i32,
) -> i32 {
    if a4 < b4 {
        return -1;
    }
    if a4 > b4 {
        return 1;
    }
    if a5 > b5 {
        return -1;
    }
    if a5 < b5 {
        return 1;
    }
    if key_a < key_b {
        return -1;
    }
    if key_a > key_b {
        return 1;
    }
    0
}

// ---- 00546be0: two-key entry comparator ----

/// Byte b descending, then byte a ascending; the final arm returns the
/// boolean (a > other a) as an integer rather than a signed tri-state.
pub fn compare_entries(a_a: u8, a_b: u8, b_a: u8, b_b: u8) -> i32 {
    if a_b > b_b {
        return -1;
    }
    if a_b < b_b {
        return 1;
    }
    if a_a < b_a {
        return -1;
    }
    (a_a > b_a) as i32
}

// ---- 0054adf0: dual-check dispatch ----

pub fn dispatch_checked(manager_ok: bool, other_ok: bool, argument: i32, trace: &mut Trace) {
    if manager_ok && other_ok {
        ev(trace, format!("part-call:{}", argument));
    } else {
        ev(trace, format!("base-call:{}", argument));
    }
}

// ---- 0055c790: conditional flag-bit clear ----

pub fn clear_flag_bit30(flags: u32, field_5c: i32) -> u32 {
    let mut flags = flags;
    if ((flags >> 30) as u8) & 1 != 0 && field_5c == 0 {
        flags &= !0x4000_0000;
    }
    flags
}

// ---- 00543640: gated value copy ----

pub fn gated_copy(gate_ok: bool, out_value: f32, source_value: f32) -> f32 {
    if gate_ok {
        return source_value;
    }
    out_value
}

// ---- 00546870: perk-entry chunk save ----

/// Header chunk (kind 2, the two flag bytes) under the first tag, three
/// bytes from byte 08 under the data tag, then for each entry whose
/// check passes: an indexed chunk tag and the entry save. A non-null
/// tail object gets its slot-4 call, and the final tag call closes.
pub fn save_perk_entries(entry_checks: &[bool], has_tail: bool, trace: &mut Trace) {
    ev(trace, "chunk:EKRP:header".into());
    ev(trace, "chunk:ATAD:3".into());
    for (i, ok) in entry_checks.iter().enumerate() {
        if *ok {
            ev(trace, format!("chunk:CKRP:{}", i));
            ev(trace, format!("entry-save:{}", i));
        }
    }
    if has_tail {
        ev(trace, "tail-slot4".into());
    }
    ev(trace, "chunk:FKRP".into());
}

// ---- 0054a180: voice-type copy ----

/// Cast first; a failed cast returns silently. The data byte copies
/// *before* the base load call on the original form.
pub fn copy_voice_type(cast_data: Option<u8>, data: &mut u8, trace: &mut Trace) {
    if let Some(value) = cast_data {
        *data = value;
        ev(trace, "base-load".into());
    }
}

// ---- 00552630: hair construction ----

pub fn construct_hair(trace: &mut Trace) -> (u8, u8) {
    ev(trace, "base-construct".into());
    (10, 0)
}

// ---- 00553b20: name map lookup ----

pub fn lookup_named(name: Option<&str>, lookup: &dyn Fn(&str) -> Option<u32>) -> Option<u32> {
    let name = name?;
    if name.is_empty() {
        return None;
    }
    lookup(name)
}

// ---- 00554500: scalar deleting destructor ----

pub fn deleting_destructor(flags: u8, self_id: u32, trace: &mut Trace) -> u32 {
    ev(trace, "destroy".into());
    if flags & 1 != 0 {
        ev(trace, format!("heap-free:{}", self_id));
    }
    self_id
}

// ---- 005550e0: non-negative clamp ----

pub fn clamp_non_negative(value: i32) -> i32 {
    let mut value = value;
    if value < 0 {
        value = 0;
    }
    value
}

// ---- 0055a0a0: vector resize with fill ----

pub fn resize_fill(values: &mut Vec<f32>, new_size: usize, fill: f32) {
    if values.len() < new_size {
        let extra = new_size - values.len();
        for _ in 0..extra {
            values.push(fill);
        }
    } else if new_size < values.len() {
        values.truncate(new_size);
    }
}

// ---- 005472a0: condition-owner copy ----

/// The virtual slot-6 call runs first. A successful cast of the input
/// then copies the value and flag, runs the base load on the input,
/// copies the conditions block, and clones every non-null item of the
/// source list into this list, in list order.
pub fn copy_condition_owner(
    cast: Option<(i32, u8, Vec<Option<u32>>)>,
    value: &mut i32,
    flag: &mut u8,
    trace: &mut Trace,
) {
    ev(trace, "vtable-slot6".into());
    if let Some((other_value, other_flag, items)) = cast {
        *value = other_value;
        *flag = other_flag;
        ev(trace, "base-load".into());
        ev(trace, "copy-conditions".into());
        for item in items {
            if let Some(id) = item {
                ev(trace, format!("clone-item:{}", id));
                ev(trace, format!("insert-clone:{}", id));
            }
        }
    }
}

// ---- 00548290: structured data difference ----

pub struct DataSet {
    pub records_equal: Vec<bool>,
    pub names: Vec<String>,
    pub lead_byte: u8,
}

/// diff starts false. A record-count mismatch sets it; otherwise records
/// compare pairwise with short-circuit. A name-count mismatch sets it;
/// otherwise (only when still equal) names compare with strcmp order.
/// The tail forces diff when the lead bytes differ.
pub fn data_differs(this: &DataSet, other: &DataSet) -> bool {
    let mut diff = false;
    if this.records_equal.len() != other.records_equal.len() {
        diff = true;
    } else {
        for eq in &this.records_equal {
            if diff {
                break;
            }
            if !eq {
                diff = true;
            }
        }
    }
    if this.names.len() != other.names.len() {
        diff = true;
    } else if !diff {
        for (a, b) in this.names.iter().zip(other.names.iter()) {
            if diff {
                break;
            }
            if a != b {
                diff = true;
            }
        }
    }
    if diff || this.lead_byte != other.lead_byte {
        diff = true;
    }
    diff
}

// ---- 00551230: eyes construction ----

pub fn construct_eyes(trace: &mut Trace) -> (u8, u8) {
    ev(trace, "base-construct".into());
    (0x0b, 0)
}

// ---- 0055eef0: form resolution with else-log and part tail ----

/// With a stored form: resolve and cast as in the sibling routine; a
/// null result logs with the resolved value, id and name. Without a
/// stored form, the other log format fires directly. The part call at
/// the end is unconditional.
pub fn resolve_form_with_part(
    stored: Option<u32>,
    resolved_value: u32,
    cast_ok: bool,
    context_id: i32,
    trace: &mut Trace,
) {
    if stored.is_some() {
        ev(trace, "resolve-id".into());
        if !cast_ok {
            ev(trace, format!("log-unresolved:{}:{}", resolved_value, context_id));
        }
    } else {
        ev(trace, format!("log-no-form:{}", context_id));
    }
    ev(trace, "part-apply".into());
}

// ---- 00543c90: heap string assignment ----

pub struct HeapString {
    pub text: Option<String>,
}

/// Free the old buffer and null it; a non-null value then allocates
/// length+1 and copies the string in.
pub fn assign_heap_string(state: &mut HeapString, value: Option<&str>, trace: &mut Trace) {
    if state.text.is_some() {
        ev(trace, "heap-free-text".into());
    }
    state.text = None;
    if let Some(v) = value {
        ev(trace, format!("heap-alloc:{}", v.len() + 1));
        state.text = Some(v.to_string());
    }
}

// ---- 00544c00: head-part construction ----

pub fn construct_head_part(trace: &mut Trace) -> (u8, u8) {
    ev(trace, "base-construct".into());
    ev(trace, "reseat-tables".into());
    (9, 0)
}

// ---- 005476b0: perk construction ----

/// (type, trait, min level, ranks, playable, hidden) after base
/// construction, in canon assignment order.
pub fn construct_perk(trace: &mut Trace) -> (u8, u8, u8, u8, u8, u8) {
    ev(trace, "base-construct".into());
    (0x56, 0, 0, 1, 1, 0)
}

// ---- 0055ed60: item list cleanup ----

pub struct CleanupNode {
    pub item: Option<u32>,
    pub next: Option<usize>,
}

fn cleanup_is_empty(nodes: &[CleanupNode], idx: usize) -> bool {
    nodes[idx].next.is_none() && nodes[idx].item.is_none()
}

/// Same absorb-the-next-node walk as the purge family, except a present
/// item is destroyed by its own cleanup call before being freed.
pub fn cleanup_list(nodes: &mut Vec<CleanupNode>, head: usize, trace: &mut Trace) {
    loop {
        if cleanup_is_empty(nodes, head) {
            break;
        }
        if let Some(item) = nodes[head].item {
            ev(trace, format!("destroy-item:{}", item));
            ev(trace, format!("heap-free-item:{}", item));
        }
        match nodes[head].next {
            Some(next_idx) => {
                nodes[head].next = nodes[next_idx].next;
                nodes[head].item = nodes[next_idx].item;
                nodes[next_idx].next = None;
                ev(trace, format!("destroy-node:{}", next_idx));
                ev(trace, format!("heap-free-node:{}", next_idx));
            }
            None => {
                nodes[head].item = None;
            }
        }
    }
}

// ---- 0054a240: text accessor with global default (sibling layout) ----

pub fn text_or_default_sibling<'a>(text: Option<&'a str>, default_text: &'a str) -> &'a str {
    if let Some(t) = text {
        return t;
    }
    default_text
}
