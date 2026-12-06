//! m29: field store with virtual call, race difference, size computation, eligible collection.
use crate::common::*;

// ---- 00554cf0: store and notify ----

/// Store the argument at field 0x130, then call the vtable slot at
/// 0x48 with 0x400.
pub fn store_and_notify(field130: &mut u32, value: u32, trace: &mut Trace) {
    *field130 = value;
    ev(trace, "vtable-0x48:0x400".into());
}

// ---- 0055fb00: race difference ----

pub struct RaceView {
    pub data_differs: bool,
    pub fields_differ: [bool; 8],
    pub float_a: f32,
    pub other_float_a: f32,
    pub float_b: f32,
    pub other_float_b: f32,
    pub first_differs: bool,
    pub second_differs: bool,
    pub grid_differs: bool,
    pub list1_count_differs: bool,
    pub list1_contained: bool,
    pub list2_count_differs: bool,
    pub list2_contained: bool,
    pub block458_differs: bool,
    pub block3f8_differs: bool,
    pub revision: u16,
    pub other_revision: u16,
}

/// Cast failure or base difference means different; then the 36-byte
/// race data, fields in 4C4, 4C8, 4BC, 4C0, 94, 98, 9C, 9D order; the
/// two derived floats compared as doubles; first/second components;
/// the component grids; list counts and containment both ways; the
/// 458 block compare — a difference bumps this revision from the
/// global counter and returns true — then the 3F8 block likewise.
/// Finally the revisions compare.
pub fn race_differs(cast: Option<(bool, RaceView)>, revision: &mut u16, new_revision: u16) -> bool {
    let (base_differs, o) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs || o.data_differs {
        return true;
    }
    if o.fields_differ.iter().any(|d| *d) {
        return true;
    }
    if (o.float_a as f64) != (o.other_float_a as f64) {
        return true;
    }
    if (o.float_b as f64) != (o.other_float_b as f64) {
        return true;
    }
    if o.first_differs || o.second_differs || o.grid_differs {
        return true;
    }
    if o.list1_count_differs || !o.list1_contained {
        return true;
    }
    if o.list2_count_differs || !o.list2_contained {
        return true;
    }
    if o.block458_differs {
        *revision = new_revision;
        return true;
    }
    if o.block3f8_differs {
        *revision = new_revision;
        return true;
    }
    *revision != o.other_revision
}

// ---- 0054b030: form size computation ----

/// With the manager flag query true the size starts at 6. Version >=
/// 0x6D adds the base size call. The four component size calls add in
/// B8, 30, 7C, 90 order. Flag 0x20 adds 1 plus the name length
/// (default text when null). The debug flag logs through the current
/// record when one exists.
pub fn compute_form_size(
    framed: bool,
    version: u8,
    flags: u32,
    component_sizes: [u16; 5],
    name: Option<&str>,
    debug: bool,
    has_record: bool,
) -> u16 {
    let mut size: u16 = 0;
    if framed {
        size = 6;
    }
    if version >= 0x6d {
        size += component_sizes[0];
    }
    size += component_sizes[1];
    size += component_sizes[2];
    size += component_sizes[3];
    size += component_sizes[4];
    if flags & 0x20 != 0 {
        size += 1;
        size += name.unwrap_or("").len() as u16;
    }
    let _ = (debug, has_record);
    size
}

// ---- 005596d0: eligible object collection ----

/// Walk the twenty slots: an object that exists and is eligible is
/// appended to the output only when not already present (linear
/// find), at the index the output's grow call returns.
pub fn collect_eligible(slots: &[Option<(u32, bool)>], output: &mut Vec<u32>, trace: &mut Trace) {
    for slot in slots.iter().take(20) {
        if let Some((id, eligible)) = slot {
            if *eligible && !output.contains(id) {
                ev(trace, format!("append-eligible:{}", id));
                output.push(*id);
            }
        }
    }
}
