//! Module m01: string and error-record bodies — a name accessor, an
//! error constructor that appends the system error text, a derived
//! string constructor, an error copy constructor, and a record copy
//! constructor.

use crate::{ev, Events, Point3};

// 0x00ba2fa0: return the owner name's C string. The name lives in a
// standard string member at offset 0x0c; the result is its buffer.
pub fn owner_name(name: &str) -> &str {
    name
}

// 0x00ba3920: error-record constructor. The base record is constructed
// from the composed text: the message, then " [", then — only for a
// system error — the text for the current error number (the number is
// read through the error-location callee first, then converted by the
// error-text callee; both are cross-file seams supplied as inputs),
// otherwise an empty string, then "]". The string concatenations are
// the string type's own operator+ callees (already drafted by an
// earlier lane); their result is the composed text.
pub struct ErrorRecord {
    /// The composed message stored by the base record.
    pub message: String,
}

pub fn construct_error(
    message: &str,
    system_error: bool,
    error_number: i32,
    error_text: &str,
    events: &mut Events,
) -> ErrorRecord {
    let inner = if system_error {
        ev(events, "error_number");
        ev(events, &format!("error_text:{error_number}"));
        error_text.to_string()
    } else {
        String::new()
    };
    let composed = format!("{message} [{inner}]");
    ev(events, &format!("base_ctor:{composed}"));
    ErrorRecord { message: composed }
}

// 0x00ba37a0: derived string constructor. The argument arrives by
// value (one copy), the base string is constructed from it (a second
// copy), the body is empty, and the argument is destroyed on exit.
// The result is the base string's value.
pub fn construct_derived_string(base_value: String, events: &mut Events) -> String {
    ev(events, "param_copy");
    let result = base_value.clone();
    ev(events, "base_init");
    ev(events, "param_destroy");
    result
}

// 0x00ba3f00: error-record copy constructor. The base part is copied
// first, then the message member (the original's initializer order).
#[derive(Clone, Debug, PartialEq)]
pub struct ErrorCopy {
    pub message: String,
}

pub fn copy_error_record(other: &ErrorCopy, events: &mut Events) -> ErrorCopy {
    ev(events, "base_copy");
    let message = other.message.clone();
    ev(events, "message_copy");
    ErrorCopy { message }
}

// 0x00bbdf60: record copy constructor. Fields copy in the original's
// initializer order: kind byte, first point, float, name (the only
// member with a real copy constructor), then the three points.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRecord {
    pub kind: u8,
    pub point_04: Point3,
    pub value_10: f32,
    pub name: String,
    pub point_30: Point3,
    pub point_3c: Point3,
    pub point_48: Point3,
}

pub fn copy_tree_record(other: &TreeRecord, events: &mut Events) -> TreeRecord {
    let kind = other.kind;
    let point_04 = other.point_04;
    let value_10 = other.value_10;
    let name = other.name.clone();
    ev(events, "copy:name");
    let point_30 = other.point_30;
    let point_3c = other.point_3c;
    let point_48 = other.point_48;
    TreeRecord {
        kind,
        point_04,
        value_10,
        name,
        point_30,
        point_3c,
        point_48,
    }
}
