//! m12: collection, insertion, clear sequences and size maths.
use crate::common::*;

// ---- 00543230: collect flagged parts ----

/// With a non-null result list: every present part whose flags carry
/// bit 1 is appended to the list, in slot order.
pub fn collect_flagged_parts(
    has_list: bool,
    parts: &[Option<(u32, u8)>],
    trace: &mut Trace,
) -> Vec<u32> {
    let mut out = Vec::new();
    if has_list {
        for part in parts {
            if let Some((id, flags)) = part {
                if flags & 2 != 0 {
                    ev(trace, format!("append-part:{}", id));
                    out.push(*id);
                }
            }
        }
    }
    out
}

// ---- 00548150: lighting-set difference ----

pub struct LightSet {
    pub lights_equal: Vec<bool>,
    pub names: Vec<String>,
    pub lead: (u8, [f32; 7]),
}

/// Record loop with short-circuit; the name block runs only when the
/// counts match and nothing differs yet (otherwise differs is forced);
/// the tail OR chain covers the lead byte and seven floats.
pub fn light_set_differs(this: &LightSet, other: &LightSet) -> bool {
    let mut differs = false;
    if this.lights_equal.len() != other.lights_equal.len() {
        differs = true;
    } else {
        for eq in &this.lights_equal {
            if differs {
                break;
            }
            if !eq {
                differs = true;
            }
        }
    }
    if this.names.len() == other.names.len() && !differs {
        for (a, b) in this.names.iter().zip(other.names.iter()) {
            if differs {
                break;
            }
            if a != b {
                differs = true;
            }
        }
    } else {
        differs = true;
    }
    if differs
        || this.lead.0 != other.lead.0
        || this.lead.1 != other.lead.1
    {
        differs = true;
    }
    differs
}

// ---- 0054dd50: scaled component value ----

/// The component reads its owner's flag bit 7: when set, the owner's
/// factor is fetched, clamped up to 1 in signed view, and the product
/// truncates to u16; otherwise the raw value. Returned widened to u32.
pub fn scaled_component_value(value: u16, scales: bool, factor: u16) -> u32 {
    let calculated = if scales {
        let mut f = factor;
        if (f as i16) < 1 {
            f = 1;
        }
        (value.wrapping_mul(f)) as u16
    } else {
        value
    };
    calculated as u32
}

// ---- 00559c90: vector insert with growth policy ----

/// MSVC-style insert. count 0 does nothing. Overflow of the max size
/// calls the noreturn length-error. When capacity is short: grow to
/// capacity + capacity/2 (0 when that would pass the max), at least
/// size + count; reallocate, copy the head, fill the gap, copy the
/// tail, free the old buffer. Otherwise shift in place: the short-tail
/// path moves the tail up and fills, the long-tail path rotates
/// through the end.
pub fn vector_insert(
    values: &mut Vec<f32>,
    capacity: &mut usize,
    at: usize,
    count: usize,
    value: f32,
    trace: &mut Trace,
) {
    if count == 0 {
        return;
    }
    if 0x3fff_ffffusize - values.len() < count {
        ev(trace, "length-error".into());
        return;
    }
    if *capacity < values.len() + count {
        let mut new_capacity = if 0x3fff_ffffusize - *capacity / 2 < *capacity {
            0
        } else {
            *capacity + *capacity / 2
        };
        if new_capacity < values.len() + count {
            new_capacity = values.len() + count;
        }
        ev(trace, format!("realloc:{}", new_capacity));
        let tail: Vec<f32> = values.drain(at..).collect();
        for _ in 0..count {
            values.push(value);
        }
        values.extend(tail);
        *capacity = new_capacity;
    } else {
        let tail_len = values.len() - at;
        if tail_len < count {
            let tail: Vec<f32> = values.drain(at..).collect();
            for _ in 0..(count - tail_len) {
                values.push(value);
            }
            values.extend(tail);
            let start = values.len() - count;
            for i in start..start + tail_len {
                values[i] = value;
            }
        } else {
            let split = values.len() - count;
            let moved: Vec<f32> = values.drain(split..).collect();
            values.extend(moved);
            let rotated: Vec<f32> = values.drain(at..at + tail_len - count).collect();
            values.splice(at + count..at + count, rotated);
            for i in at..at + count {
                values[i] = value;
            }
        }
    }
}

// ---- 0055ca40: key lookup in node list ----

/// Walk nodes; the terminal node (no next, no item) breaks the walk.
/// Each visited node's item key compares against the key; a match
/// returns the item's value byte. No match returns 0.
pub fn lookup_key(nodes: &[Option<(u8, u8)>], key: u8) -> u8 {
    for node in nodes {
        let (k, v) = match node {
            None => break,
            Some(p) => *p,
        };
        if k == key {
            return v;
        }
    }
    0
}

// ---- 00553cc0: weapon file-list lookup ----

/// With a non-empty directory: build the lookup key by truncating the
/// directory after its last backslash and appending the shared marker,
/// look the entry up, and return its per-weapon list index when found.
pub fn lookup_weapon_list(
    directory: Option<&str>,
    marker: &str,
    weapon: usize,
    entry_lists: &dyn Fn(&str) -> Option<[u32; 12]>,
) -> Option<u32> {
    let directory = directory?;
    if directory.is_empty() {
        return None;
    }
    let key = match directory.rfind('\\') {
        Some(at) => format!("{}{}", &directory[..=at], marker),
        None => {
            // Canon advances the null search result by one (undefined
            // behaviour); the draft records the miss instead.
            return None;
        }
    };
    entry_lists(&key).map(|lists| lists[weapon])
}

// ---- 00548b10: multi-array clear sequence ----

/// In canon order: clear array A; free every element of array B; clear
/// array C; clear array B; free every element of array D; clear array
/// E; clear array D; free every element of array F; clear array G;
/// clear array F. (Clearing frees the buffer and zeroes count and
/// capacity when a buffer exists.)
pub fn clear_all_arrays(counts: [usize; 3], trace: &mut Trace) {
    ev(trace, "clear:A".into());
    for i in 0..counts[0] {
        ev(trace, format!("free-elem:B:{}", i));
    }
    ev(trace, "clear:C".into());
    ev(trace, "clear:B".into());
    for i in 0..counts[1] {
        ev(trace, format!("free-elem:D:{}", i));
    }
    ev(trace, "clear:E".into());
    ev(trace, "clear:D".into());
    for i in 0..counts[2] {
        ev(trace, format!("free-elem:F:{}", i));
    }
    ev(trace, "clear:G".into());
    ev(trace, "clear:F".into());
}

// ---- 0054d370: class difference via memcmp ----

pub fn class_differs(cast: Option<(bool, [u8; 0x1c])>, own_data: &[u8; 0x1c]) -> bool {
    let (base_differs, other_data) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if own_data != &other_data {
        return true;
    }
    false
}

// ---- 0054d800: serialised size computation ----

/// len1 measures the first string (default when null); the result is
/// (u16)(len1 + 0x1D) + 1, plus the measured length of the second
/// string (default when null).
pub fn serialised_size(first: Option<&str>, second: Option<&str>, default_text: &str) -> u32 {
    let s1 = first.unwrap_or(default_text);
    let len1 = s1.len() as i32;
    let result = ((len1 + 0x1d) as u16 as u32) + 1;
    let s2 = second.unwrap_or(default_text);
    result + s2.len() as u32
}

// ---- 005416a0: sound save with swap dance ----

/// Gate build; sub-object save; with the global swap flag the sound
/// block byte-swaps, writes under the SNDD tag at its full size, and
/// swaps back; finish call.
pub fn save_sound(swap: bool, trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "sub-save".into());
    if swap {
        ev(trace, "swap-sound".into());
    }
    ev(trace, "chunk:SNDD:36".into());
    if swap {
        ev(trace, "swap-sound".into());
    }
    ev(trace, "finish-build".into());
}
