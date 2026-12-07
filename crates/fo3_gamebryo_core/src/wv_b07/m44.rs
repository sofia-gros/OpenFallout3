//! m44: record difference, guarded script init, simple record load.
use crate::common::*;

// ---- 0054e5b0: record difference ----

pub struct RecordView {
    pub code_differs: bool,
    pub fields_differ: [bool; 4],
    pub component_value: i32,
    pub other_component_value: i32,
    pub get_b: u32,
    pub other_get_b: u32,
    pub get_a: u32,
    pub other_get_a: u32,
    pub f154_differs: bool,
    pub own_flag8: bool,
    pub group_state: u8, // 0 both null, 1 mine only, 2 theirs only, 3 both
    pub group_differs: bool,
    pub fallback_value: i32,
    pub other_fallback_value: i32,
    pub f14c_differs: bool,
    pub f158_differs: bool,
}

/// Cast failure or base difference means different; then the 4-byte
/// code, fields 130, 134, 13C, 138, the component values, getters B
/// then A, and field 154. With own flag bit 8 the group pointers
/// compare (one-sided presence differs; both present use the group
/// compare); without it the fallback getters compare. Fields 14C and
/// 158 close.
pub fn record_differs(cast: Option<(bool, RecordView)>) -> bool {
    let (base_differs, o) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs || o.code_differs {
        return true;
    }
    if o.fields_differ.iter().any(|d| *d) {
        return true;
    }
    if o.component_value != o.other_component_value {
        return true;
    }
    if o.get_b != o.other_get_b {
        return true;
    }
    if o.get_a != o.other_get_a {
        return true;
    }
    if o.f154_differs {
        return true;
    }
    if o.own_flag8 {
        match o.group_state {
            1 | 2 => return true,
            3 => {
                if o.group_differs {
                    return true;
                }
            }
            _ => {}
        }
    } else if o.fallback_value != o.other_fallback_value {
        return true;
    }
    if o.f14c_differs || o.f158_differs {
        return true;
    }
    false
}

// ---- 00543df0: guarded result-script init ----

/// The TLS error dance around the member init: save the error, bump
/// and clamp the counter, zero the error, run the init, decrement and
/// clamp, read and restore. A captured error logs the perk message.
pub fn guarded_script_init(sub_error: i32, counter: &mut i32, trace: &mut Trace) {
    ev(trace, "save-tls-error".into());
    ev(trace, "inc-counter".into());
    *counter += 1;
    if *counter < 0 {
        *counter = 0;
        ev(trace, "clamp-counter".into());
    }
    ev(trace, "zero-tls-error".into());
    ev(trace, "member-init".into());
    ev(trace, "dec-counter".into());
    *counter -= 1;
    if *counter < 0 {
        *counter = 0;
        ev(trace, "clamp-counter".into());
    }
    ev(trace, "restore-tls-error".into());
    if sub_error != 0 {
        ev(trace, "log:inititem-errors".into());
    }
}

// ---- 0054a0b0: simple record load ----

pub enum SimpleChunk {
    EditorId,
    Bounds,
    ByteField,
    Other(u32),
}

/// Type byte must be 0x5D. Base load; EDID goes through the virtual
/// editor-id setter, OBND through the virtual bounds reader, DNAM
/// reads one byte at field 18.
pub fn load_simple_record(type_ok: bool, chunks: &[SimpleChunk], trace: &mut Trace) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    for chunk in chunks {
        match chunk {
            SimpleChunk::EditorId => ev(trace, "virtual-set-editor-id".into()),
            SimpleChunk::Bounds => ev(trace, "virtual-read-bounds".into()),
            SimpleChunk::ByteField => ev(trace, "read-byte:18".into()),
            SimpleChunk::Other(_) => {}
        }
    }
    true
}
