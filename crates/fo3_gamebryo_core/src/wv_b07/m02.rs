//! m02: short sequences, inverted bits, gated loads and small predicates.
use crate::common::*;

// ---- 00550ed0: five-call build sequence with chunk tags ----

/// Gate-record build, member A init, member B set with the NOCI tag, a
/// free write of the ATAD tag carrying the trailing byte, then finish.
pub fn build_sequence_tagged(trailing_byte: u8, trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "init-member-a".into());
    ev(trace, "set-member-b:NOCI".into());
    ev(trace, format!("write-tag:ATAD:{}", trailing_byte));
    ev(trace, "finish-build".into());
}

// ---- 005512e0: three-field reset ----

#[derive(Default)]
pub struct TripleReset {
    pub value_34: u32,
    pub value_40: u32,
    pub value_44: u32,
}

/// Canon store order: 0x40, 0x44, then 0x34.
pub fn reset_triple(state: &mut TripleReset) {
    state.value_40 = 0;
    state.value_44 = 0;
    state.value_34 = 0;
}

// ---- 005524f0 / 00552500: inverted single bits of a byte ----

pub fn inverted_bit1(byte: u8) -> u8 {
    let mut value = byte;
    value >>= 1;
    value = !value;
    value & 1
}

pub fn inverted_bit2(byte: u8) -> u8 {
    let mut value = byte;
    value >>= 2;
    value = !value;
    value & 1
}

// ---- 00552ad0: bounded random value from two byte fields ----

/// Either byte zero yields 0. A low byte of 0xFF yields the bytewise OR.
/// high <= low yields high - 1. Otherwise a random draw in [0, high-low)
/// is taken and low - 1 added; the sum truncates to a byte. The random
/// draw happens only on that last path.
pub fn bounded_random(low: u8, high: u8, random_draw: u32) -> u8 {
    if low == 0 || high == 0 {
        return 0;
    }
    if low == 0xff {
        return high | low;
    }
    if high <= low {
        return high - 1;
    }
    (random_draw + (low as u32) - 1) as u8
}

// ---- 005538c0: directory path derivation around a marker name ----

/// Output starts empty. With a non-empty input: if the marker occurs in
/// the path, the output is the path truncated right after the marker;
/// else if a backslash exists, the output is the path through the last
/// backslash with the marker appended; otherwise the output stays empty.
/// (The canon marker is nine bytes, matching the truncation offset.)
pub fn derive_marker_path(input: Option<&str>, marker: &str) -> String {
    let mut output = String::new();
    if let Some(text) = input {
        if !text.is_empty() {
            if let Some(at) = text.find(marker) {
                output = text[..at + marker.len()].to_string();
                return output;
            }
            if let Some(at) = text.rfind('\\') {
                output = text[..=at].to_string();
                output.push_str(marker);
            }
        }
    }
    output
}

// ---- 005555a0: change-flag size with extension bonus ----

/// Base size from a callee; flag 0x200 adds 14.
pub fn change_size(flags: u32, base_size: u32) -> u32 {
    let mut result = base_size;
    if flags & 0x200 != 0 {
        result += 14;
    }
    result
}

// ---- 005556b0 / 0055a010: single-bit extractors ----

pub fn bit_12(word: u32) -> u8 {
    ((word >> 12) as u8) & 1
}

pub fn bit_15(word: u32) -> u8 {
    ((word >> 15) as u8) & 1
}

// ---- 0055f580: root-climb and file-name formatting ----

/// Climb parent links to the root reference, fetch its file through a
/// seam; a null file fails. Otherwise a formatting seam renders the file
/// name with the id and the call succeeds.
pub fn root_file_name(
    parent_links: usize,
    file_name: Option<&str>,
    id: u32,
    trace: &mut Trace,
) -> bool {
    let _root = parent_links;
    let name = match file_name {
        None => return false,
        Some(n) => n,
    };
    ev(trace, format!("format-name:{}:{}", name, id));
    true
}

// ---- 00541d80: flag store with running aggregate ----

pub struct FlagRecord {
    pub id: u16,
    pub flags: u8,
}

/// The aggregate restarts at 0; every entry is visited in order: entries
/// whose id matches take the new flags, and every entry's (possibly new)
/// flags are OR-ed into the aggregate.
pub fn store_flags_aggregate(entries: &mut [FlagRecord], id: u16, flags: u8) -> u8 {
    let mut aggregate = 0u8;
    for entry in entries.iter_mut() {
        if entry.id == id {
            entry.flags = flags;
        }
        aggregate |= entry.flags;
    }
    aggregate
}

// ---- 00543820 / 00543860: gated absolute-value writes ----

/// Gate callee first; on success the pointed value becomes its absolute
/// value.
pub fn gated_abs(gate_ok: bool, value: f32) -> f32 {
    if gate_ok {
        return value.abs();
    }
    value
}

/// Gate callee first; on success the pointed value becomes the negated
/// absolute value.
pub fn gated_neg_abs(gate_ok: bool, value: f32) -> f32 {
    if gate_ok {
        let absolute = value.abs();
        return -absolute;
    }
    value
}

// ---- 00545300: input apply with sign-flag state clear ----

pub fn apply_input_state(input_flags: u32, state: &mut bool, trace: &mut Trace) {
    ev(trace, "apply-input".into());
    if input_flags & 0x8000_0000 != 0 {
        *state = false;
    }
}

// ---- 0054a080: one-byte chunk build ----

/// Gate-record build, a one-byte MAND chunk write from the byte field,
/// then the finish callee whose result is returned.
pub fn build_mand_chunk(finish_result: bool, trace: &mut Trace) -> bool {
    ev(trace, "build-gate-record".into());
    ev(trace, "write-chunk:MAND:1".into());
    ev(trace, "finish-build".into());
    finish_result
}

// ---- 0054bbf0: animation file-name classification ----

/// Parse the base name after the last backslash. Outputs start zeroed.
/// A two-character special prefix match sets the special flag and is
/// skipped. Then the first matching prefix from table A (indices 1..4)
/// sets `first`; the first matching prefix from table B (indices 1..12)
/// sets `second`. Prefix compares are case-insensitive CRT compares over
/// the candidate's full length.
pub fn classify_anim_name(
    path: &str,
    special_prefix: &str,
    table_a: &[&str],
    table_b: &[&str],
) -> (u32, u32, bool) {
    let mut special = false;
    let mut first = 0u32;
    let mut second = 0u32;
    let slash = match path.rfind('\\') {
        Some(at) => at,
        None => return (first, second, special),
    };
    let mut name = &path[slash + 1..];
    if name.len() >= 2 && name[..2].eq_ignore_ascii_case(&special_prefix[..2.min(special_prefix.len())]) {
        special = true;
        name = &name[2..];
    }
    for i in 1..4usize {
        if i < table_a.len() {
            let cand = table_a[i];
            if name.len() >= cand.len() && name[..cand.len()].eq_ignore_ascii_case(cand) {
                first = i as u32;
                name = &name[cand.len()..];
                break;
            }
        }
    }
    for i in 1..12usize {
        if i < table_b.len() {
            let cand = table_b[i];
            if name.len() >= cand.len() && name[..cand.len()].eq_ignore_ascii_case(cand) {
                second = i as u32;
                break;
            }
        }
    }
    (first, second, special)
}

// ---- 00551510: stream load with flagged dword reads ----

/// Base load, part load, then flag bit 1 gates a dword read into the
/// first trailing field and the sign flag gates dword reads into the
/// other two, in order.
pub fn load_flagged_dwords(stream_flags: u32, trace: &mut Trace) {
    ev(trace, "base-load".into());
    ev(trace, "part-load".into());
    if (stream_flags >> 1) & 1 != 0 {
        ev(trace, "read-dword:34".into());
    }
    if stream_flags & 0x8000_0000 != 0 {
        ev(trace, "read-dword:40".into());
        ev(trace, "read-dword:44".into());
    }
}

// ---- 00551590: input apply with sign-flag pair clear ----

pub fn apply_input_pair(input_flags: u32, first: &mut i32, second: &mut i32, trace: &mut Trace) {
    ev(trace, "apply-input".into());
    if input_flags & 0x8000_0000 != 0 {
        *first = 0;
        *second = 0;
    }
}

// ---- 0055c760: nullable target notification ----

pub fn notify_target(has_target: bool, value: usize, trace: &mut Trace) {
    if has_target {
        ev(trace, format!("notify:0:{}:0:0", value));
    }
}

// ---- 0055f070 / 0055f0a0: positive-or-default floats ----

pub fn positive_or_default(value: f32, default_value: f32) -> f32 {
    if value > 0.0 {
        value
    } else {
        default_value
    }
}

// ---- 005442d0: heap allocation of a two-field object ----

/// Allocate eight bytes through the heap seam. On success the new object
/// takes the shared table pointer and a zero value, and afterwards this
/// object's value is copied over it. On allocation failure canon stores
/// through the null result (undefined behaviour); the draft records the
/// failure and returns None without reproducing that store.
pub fn allocate_value_object(
    alloc_ok: bool,
    own_value: f32,
    trace: &mut Trace,
) -> Option<(bool, f32)> {
    ev(trace, "heap-alloc:8".into());
    if !alloc_ok {
        ev(trace, "alloc-failed:null-store-not-reproduced".into());
        return None;
    }
    let mut value = 0.0f32;
    value = own_value;
    Some((true, value))
}

// ---- 00545010: cast-gated load ----

pub fn cast_gated_load(cast_ok: bool, trace: &mut Trace) {
    ev(trace, "dynamic-cast".into());
    if cast_ok {
        ev(trace, "load-form".into());
    }
}

// ---- 005460c0: asymmetric difference predicate ----

pub struct MiniRecord {
    pub byte_04: u8,
    pub byte_05: u8,
    pub field_08: u32,
    pub byte_0c: u8,
}

/// Cast failure means different (1). Then this byte 04 compares against
/// the *uncast* other's byte 04, byte 05 likewise, field 08 against the
/// *cast* record's field 08, and the tail returns byte 0C inequality
/// against the cast record.
pub fn mini_record_differs(
    this: &MiniRecord,
    other: &MiniRecord,
    cast_result: Option<&MiniRecord>,
) -> u8 {
    let cast = match cast_result {
        None => return 1,
        Some(c) => c,
    };
    if this.byte_04 != other.byte_04 {
        return 1;
    }
    if this.byte_05 != other.byte_05 {
        return 1;
    }
    if this.field_08 != cast.field_08 {
        return 1;
    }
    (this.byte_0c != cast.byte_0c) as u8
}

// ---- 00546620: record fan-out with provider tail call ----

pub fn fan_out_records(count: u8, has_provider: bool, trace: &mut Trace) {
    for i in 0..count {
        ev(trace, format!("record-apply:{}", i));
    }
    if has_provider {
        ev(trace, "provider-slot6".into());
    }
}

// ---- 0054bd90: table-driven byte reads ----

/// For each of the eight global slots, in order: a non-null slot pointer
/// triggers a read whose result lands in the matching value byte; null
/// slots leave their byte untouched.
pub fn read_table_bytes(slot_present: &[bool; 8], read_results: &[u8; 8], values: &mut [u8; 8]) {
    for i in 0..8 {
        if slot_present[i] {
            values[i] = read_results[i];
        }
    }
}

// ---- 0054bf50: global record-table kind probe (kind 6) ----

pub fn table_kind_is_six(table_kinds: &[u32; 256], index: u32) -> bool {
    if index as u16 == 255 {
        return false;
    }
    table_kinds[index as u8 as usize] == 6
}

// ---- 0054ddc0: base byte plus scaled bonus ----

/// result = base; when the part's bonus flag (bit 7) is set, its scale
/// count is clamped up to 1 in signed view and result grows by the
/// truncated product of the global rate and that count.
pub fn base_plus_bonus(base: u8, bonus: bool, scale_count: u16, rate: f32) -> u8 {
    let mut result = base;
    if bonus {
        let mut n = scale_count;
        if (n as i16) < 1 {
            n = 1;
        }
        result = result.wrapping_add((rate * (n as i16) as f32) as u8);
    }
    result
}

// ---- 0054ea50: save-side flagged byte writes ----

/// Base save callee first; the file's extended flag (bit 9) then gates
/// one-byte writes of the three trailing bytes, in field order.
pub fn save_flagged_bytes(extended: bool, trace: &mut Trace) {
    ev(trace, "base-save".into());
    if extended {
        ev(trace, "write-byte:first".into());
        ev(trace, "write-byte:second".into());
        ev(trace, "write-byte:third".into());
    }
}

// ---- 005542e0: two-pass array sweep ----

pub struct SweepObject {
    pub flags: u32,
    pub predicate_result: bool,
}

pub struct SweepArray {
    pub data: Vec<Option<SweepObject>>,
    pub size: u16,
    pub effective: u16,
}

impl SweepArray {
    fn clear_at(&mut self, index: usize) {
        if index >= self.size as usize {
            self.size = (index + 1) as u16;
        } else if self.data[index].is_some() {
            self.effective -= 1;
        }
        self.data[index] = None;
    }
}

/// Pass one: objects whose flag byte (flags >> 3) lacks bit 0 get the
/// slot-34 virtual call; everything else (including empty slots) is
/// cleared in place. Pass two: surviving objects whose predicate holds
/// are cleared. Then a compaction callee runs and ready is set.
pub fn sweep_array(array: &mut SweepArray, ready: &mut bool, trace: &mut Trace) {
    let count = array.size as usize;
    for i in 0..count {
        let call = match &array.data[i] {
            Some(obj) => ((obj.flags >> 3) as u8) & 1 == 0,
            None => false,
        };
        if call {
            ev(trace, format!("slot34-call:{}", i));
        } else {
            array.clear_at(i);
        }
    }
    for i in 0..count {
        let clear = match &array.data[i] {
            Some(obj) => obj.predicate_result,
            None => false,
        };
        if clear {
            array.clear_at(i);
        }
    }
    ev(trace, "compact".into());
    *ready = true;
}

// ---- 00554c90: nullable forwarding call ----

pub fn forward_or_null(
    has_object: bool,
    callee_result: Option<usize>,
    trace: &mut Trace,
) -> Option<usize> {
    if has_object {
        ev(trace, "forward-call:global-singleton".into());
        return callee_result;
    }
    None
}

// ---- 005450b0: typed payload replacement ----

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PayloadKind {
    None,
    Kind1,
    Kind2,
    Other(i8),
}

/// When the requested type differs from the current one: destroy the old
/// payload by its kind (kinds 1 and 2 have distinct destructors, each
/// followed by nulling the pointer), adopt the new type, then create the
/// new payload by kind.
pub fn replace_payload(
    current: &mut PayloadKind,
    has_payload: &mut bool,
    new_type: i8,
    trace: &mut Trace,
) {
    if new_type != kind_code(*current) {
        match *current {
            PayloadKind::Kind1 => {
                ev(trace, "destroy:kind1".into());
                *has_payload = false;
            }
            PayloadKind::Kind2 => {
                ev(trace, "destroy:kind2".into());
                *has_payload = false;
            }
            _ => {}
        }
        *current = kind_from_code(new_type);
        match *current {
            PayloadKind::Kind1 => {
                ev(trace, "create:kind1".into());
                *has_payload = true;
            }
            PayloadKind::Kind2 => {
                ev(trace, "create:kind2".into());
                *has_payload = true;
            }
            _ => {}
        }
    }
}

fn kind_code(kind: PayloadKind) -> i8 {
    match kind {
        PayloadKind::None => 0,
        PayloadKind::Kind1 => 1,
        PayloadKind::Kind2 => 2,
        PayloadKind::Other(c) => c,
    }
}

fn kind_from_code(code: i8) -> PayloadKind {
    match code {
        0 => PayloadKind::None,
        1 => PayloadKind::Kind1,
        2 => PayloadKind::Kind2,
        c => PayloadKind::Other(c),
    }
}
