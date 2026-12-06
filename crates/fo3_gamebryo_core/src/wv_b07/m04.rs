//! m04: remaining mid-size bodies from the third batch.
use crate::common::*;

// ---- 0054b820: byte range predicate ----

/// A u16-truncated value of 0xFF fails; otherwise the low byte must lie
/// in [0x11, 0x16].
pub fn byte_in_sound_range(value: u32) -> bool {
    if value as u16 == 0xff {
        return false;
    }
    let c = value & 0xff;
    c >= 0x11 && c <= 0x16
}

// ---- 0054de40: fixed-tag payload forward ----

pub fn forward_tagged_payload(trace: &mut Trace) {
    ev(trace, "member-write:4096:value:1".into());
}

// ---- 00541470: value difference with inverted member tail ----

pub struct ComparedValue {
    pub flag: u8,
    pub id: i32,
    pub value: f64,
}

/// Null other means different. Flag, id and the double value compare in
/// order; the member callee's "differs" result is then *inverted*: a
/// member difference makes the whole comparison false, and only a
/// member match falls through to true.
pub fn value_differs(
    this: &ComparedValue,
    other: Option<&ComparedValue>,
    member_differs: bool,
    trace: &mut Trace,
) -> bool {
    let other = match other {
        None => return true,
        Some(o) => o,
    };
    if this.flag != other.flag {
        return true;
    }
    if this.id != other.id {
        return true;
    }
    if this.value != other.value {
        return true;
    }
    ev(trace, "member-compare".into());
    if member_differs {
        return false;
    }
    true
}

// ---- 00554680: animation directory loader ----

/// Lookup protocol. When (the global loading flag is clear or force is
/// set) and the directory string is non-empty: a cache lookup runs
/// first and a hit returns at once. On a miss with a files context, a
/// new loader is built from the directory, fed from the files context,
/// registered under a derived key (the directory truncated after its
/// last backslash plus the literal suffix "IdleAnims") and returned.
/// On a miss without files, a fallback loader is built while the global
/// loading flag is raised, fed by a directory load, registered under
/// the directory itself and returned. All other paths return null.
/// (With no backslash in the directory, canon advances a null pointer —
/// undefined behaviour the draft records instead of reproducing.)
#[allow(clippy::too_many_arguments)]
pub fn load_anim_directory(
    loading_flag: bool,
    force: bool,
    directory: Option<&str>,
    lookup_hit: Option<u32>,
    has_files: bool,
    trace: &mut Trace,
) -> Option<u32> {
    let directory = directory?;
    if (!loading_flag || force) && !directory.is_empty() {
        ev(trace, format!("lookup:{}", directory));
        if let Some(hit) = lookup_hit {
            return Some(hit);
        }
        if has_files {
            let key = match directory.rfind('\\') {
                Some(at) => format!("{}IdleAnims", &directory[..=at]),
                None => {
                    ev(trace, "null-slash-not-reproduced".into());
                    directory.to_string()
                }
            };
            ev(trace, format!("create-loader:{}", directory));
            ev(trace, "load-from-files".into());
            ev(trace, format!("register:{}", key));
            return Some(1);
        }
        ev(trace, format!("create-loader:{}", directory));
        ev(trace, "set-loading-flag".into());
        ev(trace, format!("load-directory:{}", directory));
        ev(trace, "clear-loading-flag".into());
        ev(trace, format!("register:{}", directory));
        return Some(2);
    }
    None
}
