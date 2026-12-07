//! m01: small accessors, bit-field extractors and short walks.
//! Each function reproduces the canon computation trace (condition order,
//! arithmetic order, constants) for its source body in this block.
use crate::common::*;

// ---- 00541c40: text accessor with global default ----

/// If the stored text pointer is non-null, return it; otherwise return the
/// shared default text.
pub fn text_or_default<'a>(text: Option<&'a str>, default_text: &'a str) -> &'a str {
    if let Some(t) = text {
        return t;
    }
    default_text
}

// ---- 00544690: singly linked list pointer membership ----

/// Walk the node chain in order; stop at the first node whose data equals
/// the needle; the result is whether such a node was reached.
pub fn list_contains(nodes_in_order: &[usize], needle: usize) -> bool {
    for &data in nodes_in_order {
        if data == needle {
            return true;
        }
    }
    false
}

// ---- 00545190 / 005451a0 / 005451b0: typed payload accessors ----

/// Payload holder: a data pointer plus a one-byte type tag at the tail.
pub struct TypedPayload {
    pub data: Option<usize>,
    pub data_type: u8,
}

impl TypedPayload {
    /// Type tag 0 yields the payload, anything else yields null.
    pub fn payload_if_type0(&self) -> Option<usize> {
        if self.data_type == 0 {
            return self.data;
        }
        None
    }
    /// Type tag 2 yields the payload, anything else yields null.
    pub fn payload_if_type2(&self) -> Option<usize> {
        if self.data_type == 2 {
            return self.data;
        }
        None
    }
    /// Type tag 1 yields the payload, anything else yields null.
    pub fn payload_if_type1(&self) -> Option<usize> {
        if self.data_type == 1 {
            return self.data;
        }
        None
    }
}

// ---- 0054b730: packed index arithmetic ----

/// (((a + d*8) << 4) + b) * 256 + c, all in wrapping u32 arithmetic;
/// d is a byte widened to u32 first.
pub fn pack_index(a: u32, b: u32, c: u32, d: u8) -> u32 {
    let widened = d as u32;
    ((a.wrapping_add(widened * 8) << 4).wrapping_add(b))
        .wrapping_mul(256)
        .wrapping_add(c)
}

// ---- 0054b750 / 0054b760: flag field extractors ----

pub fn flags_field_12_3(flags: u32) -> u32 {
    (flags >> 12) & 7
}

pub fn flags_field_8_4(flags: u32) -> u32 {
    (flags >> 8) & 15
}

// ---- 0054b850: record-type range predicate ----

/// type - 0x8E (wrapping) <= 10.
pub fn type_in_letter_range(record_type: u32) -> bool {
    record_type.wrapping_add(0xffffff72) <= 10
}

// ---- 0054ba70: bounded entry flag/value store ----

#[derive(Clone, Copy, Default)]
pub struct FlagEntry {
    pub flag: u8,
    pub value: i32,
}

/// Canon guard is `index <= count` (equality allowed) plus a non-null
/// entries pointer; both stores happen only inside the guard, flag first.
pub fn store_entry(
    entries: Option<&mut [FlagEntry]>,
    count: u32,
    index: u32,
    flag: u8,
    value: i32,
) {
    if index <= count {
        if let Some(table) = entries {
            table[index as usize].flag = flag;
            table[index as usize].value = value;
        }
    }
}

// ---- 0054bf30: global record-table type probe ----

/// A truncated-to-u16 index of 255 fails outright; otherwise the byte index
/// selects a table record and its type field is compared against 9.
pub fn table_type_is_nine(table_types: &[u32; 256], index: u32) -> bool {
    if index as u16 == 255 {
        return false;
    }
    table_types[index as u8 as usize] == 9
}

// ---- 00541590: record difference predicate ----

/// The fields compared, in canon comparison order after the five values.
pub struct ComparedRecord {
    pub values: [u16; 5],
    pub field_48: i32,
    pub byte_45: u8,
    pub byte_44: u8,
    pub byte_46: u8,
    pub field_4c: u16,
    pub field_4e: u16,
    pub field_5a: u16,
    pub field_5c: i32,
    pub field_60: i32,
    pub field_64: i32,
}

/// The input is first run through a dynamic-cast seam; a null cast result
/// already means "different". Then the five values compare in index order,
/// then the scalar fields in canon order, then a callee predicate on the
/// cast record decides the tail.
pub fn record_differs(
    this: &ComparedRecord,
    cast_result: Option<&ComparedRecord>,
    callee_predicate_on_other: bool,
    trace: &mut Trace,
) -> bool {
    let other = match cast_result {
        None => return true,
        Some(o) => o,
    };
    for i in 0..5 {
        if other.values[i] != this.values[i] {
            return true;
        }
    }
    if other.field_48 != this.field_48
        || other.byte_45 != this.byte_45
        || other.byte_44 != this.byte_44
        || other.byte_46 != this.byte_46
        || other.field_4c != this.field_4c
        || other.field_4e != this.field_4e
        || other.field_5a != this.field_5a
        || other.field_5c != this.field_5c
        || other.field_60 != this.field_60
        || other.field_64 != this.field_64
    {
        return true;
    }
    ev(trace, "tail-predicate".into());
    if callee_predicate_on_other {
        return true;
    }
    false
}

// ---- 00543920: conditional u32 read with optional byte swap ----

/// Only when the file's kind field equals 4 does the read happen: the seam
/// read fills the value, then a set swapped flag byte-swaps it in place.
pub fn read_u32_if_kind4(kind_field: u32, swapped: bool, read_value: u32) -> Option<u32> {
    if kind_field != 4 {
        return None;
    }
    let mut output = read_value;
    if swapped {
        output = output.swap_bytes();
    }
    Some(output)
}

// ---- 00544390: gated attach-or-list-insert ----

/// A gate callee decides first. Inside, a null list or null object stops;
/// an object whose low flag bit is set routes to a part update call,
/// otherwise the object is handed to the list insert call.
pub fn gated_attach(
    gate_ok: bool,
    has_list: bool,
    object_flag: Option<u8>,
    descriptor_key: u32,
    part_present: bool,
    trace: &mut Trace,
) {
    ev(trace, "gate-check".into());
    if !gate_ok {
        return;
    }
    let flag = match object_flag {
        Some(f) => f,
        None => return,
    };
    if !has_list {
        return;
    }
    if flag & 1 != 0 {
        if part_present {
            ev(trace, format!("part-update:{}", descriptor_key));
        }
    } else {
        ev(trace, "list-insert".into());
    }
}

// ---- 00544ff0: three-call construction sequence ----

/// Build the gate record, initialise the embedded part, then finish the
/// build — strictly in that order.
pub fn build_sequence(trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "init-part".into());
    ev(trace, "finish-build".into());
}

// ---- 005450a0: field reset ----

#[derive(Default)]
pub struct ResetState {
    pub value_6c: u32,
    pub value_70: u32,
    pub byte_7c: u8,
    pub byte_7d: u8,
}

/// Canon store order: byte 0x7C, dword 0x6C, dword 0x70, byte 0x7D.
pub fn reset_state(state: &mut ResetState) {
    state.byte_7c = 0;
    state.value_6c = 0;
    state.value_70 = 0;
    state.byte_7d = 0;
}

// ---- 00545fa0: byte pair difference ----

pub fn byte_pair_differs(first: u8, second: u8, other_first: u8, other_second: u8) -> bool {
    if first != other_first {
        return true;
    }
    if second != other_second {
        return true;
    }
    false
}

// ---- 0054a790: twelve-step slot refresh ----

/// do { refresh(i); ++i } while (--remaining) with remaining starting at
/// 12: exactly twelve calls, indices 0 through 11 in order.
pub fn refresh_twelve_slots(trace: &mut Trace) {
    let mut i: u32 = 0;
    let mut remaining: u32 = 12;
    loop {
        ev(trace, format!("refresh-slot:{}", i));
        i += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

// ---- 0054bb10: bounded float store ----

/// Null array fails; index >= count fails; otherwise store and succeed.
pub fn store_float_bounded(values: Option<&mut [f32]>, count: u32, index: u32, value: f32) -> bool {
    let table = match values {
        None => return false,
        Some(v) => v,
    };
    if index >= count {
        return false;
    }
    table[index as usize] = value;
    true
}

// ---- 0054bdf0: creature-type predicate ----

/// type byte 0xAA, or in (0xB2, 0xB6].
pub fn type_is_special_creature(type_byte: u8) -> bool {
    let t = type_byte as i32;
    t == 0xaa || (t > 0xb2 && t <= 0xb6)
}

// ---- 0054bed0 / 0054bee0: u16 field extractors ----

pub fn field_12_3_of_u16(value: u16) -> u32 {
    let mut v = value as u32;
    v >>= 12;
    v &= 7;
    v
}

pub fn field_8_4_of_u16(value: u16) -> u32 {
    let mut v = value as u32;
    v >>= 8;
    v &= 15;
    v
}

// ---- 0054dd90: scaled quantity ----

/// Base quantity; when the scaled flag (bit 7 of flags) is set, a callee
/// factor is fetched, clamped up to 1 when its signed view is below 1, and
/// the product truncates back to u16.
pub fn scaled_quantity(quantity: u16, flags: u32, scale_factor: u32) -> u16 {
    let mut n = quantity;
    if (flags >> 7) & 1 != 0 {
        let mut factor = scale_factor;
        if (factor as i16) < 1 {
            factor = 1;
        }
        n = (factor.wrapping_mul(n as u32)) as u16;
    }
    n
}

// ---- 0054de30 / 0054de60 / 0054de80: single-bit extractors ----

pub fn bit_11(word: u32) -> u8 {
    ((word >> 11) as u8) & 1
}

pub fn bit_17(word: u32) -> u8 {
    ((word >> 17) as u8) & 1
}

pub fn bit_19(word: u32) -> u8 {
    ((word >> 19) as u8) & 1
}

// ---- 0054dfe0: owner-chain lookup ----

/// Node in a parent/child chain: an owns bit inside the flags word decides
/// whether the link field means parent (bit clear) or child (bit set).
pub struct ChainNode {
    pub flags: u32,
    pub link: Option<usize>,
}

impl ChainNode {
    pub fn owns(&self) -> bool {
        (self.flags >> 8) & 1 != 0
    }
    pub fn parent(&self) -> Option<usize> {
        if self.owns() {
            None
        } else {
            self.link
        }
    }
    pub fn child(&self) -> Option<usize> {
        if self.owns() {
            self.link
        } else {
            None
        }
    }
}

/// Climb parents until an owning node is found (null parent ends with
/// null), then ask that node's child to resolve the input; a null child
/// yields null without a call.
pub fn resolve_through_owner(
    nodes: &[ChainNode],
    start: usize,
    input: i32,
    child_result: Option<usize>,
    trace: &mut Trace,
) -> Option<usize> {
    let mut current = start;
    while !nodes[current].owns() {
        current = nodes[current].parent()?;
    }
    let target = nodes[current].child()?;
    ev(trace, format!("resolve-on-child:{}", input));
    child_result
}

// ---- 0054e9a0: flagged byte-field save ----

/// Always forwards to the base save callee first; only when flag 0x200 is
/// set are the three trailing bytes written, in field order, size 1 each.
pub fn save_with_flagged_bytes(flags: u32, arg: i32, trace: &mut Trace) {
    ev(trace, format!("base-save:{}:{}", flags, arg));
    if flags & 0x200 != 0 {
        ev(trace, "write-byte:12d".into());
        ev(trace, "write-byte:12e".into());
        ev(trace, "write-byte:12f".into());
    }
}

// ---- 0054e9f0: flagged byte-field load ----

/// Base load callee first; the file's flag bit 9 then gates three one-byte
/// reads into the three trailing fields, in order.
pub fn load_with_flagged_bytes(file_flag_bit9: bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    if file_flag_bit9 {
        ev(trace, "read-byte:first".into());
        ev(trace, "read-byte:second".into());
        ev(trace, "read-byte:third".into());
    }
}

// ---- 0054ead0: owned child teardown ----

/// When this node owns its link: refresh the child's twelve slots, release
/// the child to the heap, and clear the link — all only when the child is
/// non-null, except the link clear, which happens for any owning node.
/// The trailing marker byte is then set to 0xFF unconditionally.
pub fn teardown_owned_child(state: &mut TeardownState, trace: &mut Trace) {
    if state.owns() {
        if state.child_present {
            refresh_twelve_slots(trace);
            ev(trace, "heap-release-child".into());
        }
        state.child_present = false;
    }
    state.marker = 0xff;
}

pub struct TeardownState {
    pub flags: u32,
    pub child_present: bool,
    pub marker: u8,
}

impl TeardownState {
    pub fn owns(&self) -> bool {
        (self.flags >> 8) & 1 != 0
    }
}
