//! m21: face texture paths, lazy buckets, faction difference, resets, file classification.
use crate::common::*;

// ---- 005551e0: face texture path ----

/// Walk to the last node of the chain. Its name entry missing returns
/// false. Both ids are masked to 24 bits. When the owner predicate
/// holds: the F format when the index callee returns 1, else the M
/// format (both with holder id then node id). Otherwise the plain
/// format with the node id only.
pub fn face_texture_path(
    entry_name: Option<&str>,
    node_id: u32,
    holder_id: u32,
    owner_pred: bool,
    index_result: u32,
    index: i32,
) -> Option<String> {
    let name = entry_name?;
    let id_b = node_id & 0x00ff_ffff;
    let id_a = holder_id & 0x00ff_ffff;
    if owner_pred {
        if index_result == 1 {
            return Some(format!(
                "data\\Textures\\Characters\\FaceMods\\{}\\F{:08X}_{:08X}_{}.dds",
                name, id_a, id_b, index
            ));
        }
        return Some(format!(
            "data\\Textures\\Characters\\FaceMods\\{}\\M{:08X}_{:08X}_{}.dds",
            name, id_a, id_b, index
        ));
    }
    Some(format!(
        "data\\Textures\\Characters\\FaceMods\\{}\\{:08X}_{}.dds",
        name, id_b, index
    ))
}

// ---- 0054df50: lazy bucket block ----

/// When the state flag (bit 8) is clear or the block is missing: run
/// the flags call (0x100, true, true) and allocate the block. Return
/// the block either way.
pub fn lazy_buckets(has_flag: bool, data: &mut Option<u32>, trace: &mut Trace) -> u32 {
    if !has_flag || data.is_none() {
        ev(trace, "flags-call:0x100:true:true".into());
        ev(trace, "alloc-buckets".into());
        *data = Some(1);
    }
    data.unwrap()
}

// ---- 005517c0: faction difference ----

pub struct RankView {
    pub male: (u32, bool),
    pub female: (u32, bool),
    pub insignia_differs: bool,
}

/// Cast failure or a base difference means different; then the 4-byte
/// data word compares. Ranks walk in lockstep until this list's
/// terminal node: a missing other item differs; male and female names
/// compare only when either side is non-empty (lengths first, then
/// the case-sensitive compare); the insignia predicate decides its
/// part. A non-terminal other list afterwards also differs.
pub fn faction_differs(
    cast: Option<(bool, bool, Vec<RankView>)>,
    own_ranks: &[RankView],
) -> bool {
    let (base_differs, data_differs, other_ranks) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if data_differs {
        return true;
    }
    for (i, rank) in own_ranks.iter().enumerate() {
        let other = match other_ranks.get(i) {
            None => return true,
            Some(o) => o,
        };
        for (mine, theirs) in [(rank.male, other.male), (rank.female, other.female)] {
            if mine.0 != 0 || theirs.0 != 0 {
                if mine.0 != theirs.0 {
                    return true;
                }
                if mine.1 {
                    return true;
                }
            }
        }
        if rank.insignia_differs {
            return true;
        }
    }
    if other_ranks.len() > own_ranks.len() {
        return true;
    }
    false
}

// ---- 005488c0: object reset ----

#[derive(Default)]
pub struct ObjReset {
    pub f44: f32,
    pub f48: f32,
    pub f4c: f32,
    pub f50: f32,
    pub f54: f32,
    pub f58: f32,
    pub f5c: f32,
    pub f60: f32,
    pub f64: f32,
    pub f68: f32,
    pub f6c: f32,
    pub f70: f32,
    pub f74: f32,
    pub f94: f32,
    pub f98: f32,
    pub f9c: f32,
    pub fa0: f32,
    pub fa8: f32,
    pub fac: f32,
    pub b40: u8,
    pub b90: u8,
    pub bd0: u8,
    pub bf4: u8,
    pub b118: u8,
    pub f140: i32,
    pub f144: i32,
    pub s124: i16,
    pub s126: i16,
    pub s128: i16,
}

/// Canon order: the float block (four globals, 1.0, one global, 0.0,
/// 3.0, 0.3, 0.3, 3.0, two globals); clear array 80; free array B0's
/// elements, clear C0 then B0; zero the 94..AC floats; free D4's
/// elements, clear E4 then D4; free F8's elements, clear 108 then F8;
/// zero the five bytes and the two ints; shorts 124/126/128 become -1
/// (12A is untouched).
pub fn reset_object(
    state: &mut ObjReset,
    globals: [f32; 7],
    free_counts: [usize; 3],
    trace: &mut Trace,
) {
    state.f44 = globals[0];
    state.f48 = globals[1];
    state.f4c = globals[2];
    state.f50 = globals[3];
    state.f54 = 1.0;
    state.f58 = globals[4];
    state.f5c = 0.0;
    state.f60 = 3.0;
    state.f64 = 0.3;
    state.f68 = 0.3;
    state.f6c = 3.0;
    state.f70 = globals[5];
    state.f74 = globals[6];
    ev(trace, "clear-array:80".into());
    for i in 0..free_counts[0] {
        ev(trace, format!("heap-free:b0:{}", i));
    }
    ev(trace, "clear-array:c0".into());
    ev(trace, "clear-array:b0".into());
    state.f94 = 0.0;
    state.f98 = 0.0;
    state.f9c = 0.0;
    state.fa0 = 0.0;
    state.fa8 = 0.0;
    state.fac = 0.0;
    for i in 0..free_counts[1] {
        ev(trace, format!("heap-free:d4:{}", i));
    }
    ev(trace, "clear-array:e4".into());
    ev(trace, "clear-array:d4".into());
    for i in 0..free_counts[2] {
        ev(trace, format!("heap-free:f8:{}", i));
    }
    ev(trace, "clear-array:108".into());
    ev(trace, "clear-array:f8".into());
    state.b40 = 0;
    state.b90 = 0;
    state.bd0 = 0;
    state.bf4 = 0;
    state.b118 = 0;
    state.f144 = 0;
    state.f140 = 0;
    state.s124 = -1;
    state.s126 = -1;
    state.s128 = -1;
}

// ---- 00554150: file-list classification ----

/// Drain the source list head-first: parse each name into a type;
/// type 4 names whose basename matches any of the four special names
/// (case-insensitive CRT compare returning 0) are reclassified to 0.
/// Each name is prepended into its type's list (created on demand) and
/// popped from the source. The emptied source list is destroyed and
/// freed at the end.
pub fn classify_file_list(
    names: &[&str],
    parsed_types: &[u32],
    special_matches: &[bool],
    trace: &mut Trace,
) {
    for (i, name) in names.iter().enumerate() {
        let mut ty = parsed_types[i];
        if ty == 4 && special_matches[i] {
            ty = 0;
        }
        ev(trace, format!("prepend:{}:{}", ty, name));
        ev(trace, "pop-front".into());
    }
    ev(trace, "destroy-source-list".into());
    ev(trace, "heap-free-source-list".into());
}
