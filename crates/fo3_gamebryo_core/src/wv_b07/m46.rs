//! m46: perk record load, leveled record load, name setter.
use crate::common::*;

// ---- 00547410: perk record load ----

pub enum PerkChunk {
    EditorId,
    Bounds,
    FullName,
    Description,
    Icon,
    Conditions,
    Entry(u32),
    Data(u32),
    Other(u32),
}

/// Type must be 0x56. Base load and the global call with false. PRKE
/// requires size 3: create the entry by type (failure aborts the
/// load), set rank and priority, load it (failure aborts), append.
/// DATA accepts sizes 5 (direct), 3 and 4 (with preset defaults
/// trait=false, level=0, ranks=1, and playable=true for 4); any other
/// size aborts. Other chunks dispatch to their member loads.
pub fn load_perk_record(
    type_ok: bool,
    chunks: &[PerkChunk],
    entry_created: bool,
    entry_loads: bool,
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    ev(trace, "global-call:false".into());
    for chunk in chunks {
        match chunk {
            PerkChunk::EditorId => ev(trace, "set-editor-id".into()),
            PerkChunk::Bounds => ev(trace, "read-bounds".into()),
            PerkChunk::FullName => ev(trace, "load-full-name".into()),
            PerkChunk::Description => ev(trace, "load-description".into()),
            PerkChunk::Icon => ev(trace, "load-icon".into()),
            PerkChunk::Conditions => ev(trace, "load-conditions".into()),
            PerkChunk::Entry(size) => {
                if *size != 3 {
                    return false;
                }
                ev(trace, "create-entry".into());
                if !entry_created {
                    return false;
                }
                ev(trace, "set-rank-priority".into());
                if !entry_loads {
                    return false;
                }
                ev(trace, "append-entry".into());
            }
            PerkChunk::Data(size) => match size {
                5 => ev(trace, "read-data:5".into()),
                3 => ev(trace, "read-data:3-defaults".into()),
                4 => ev(trace, "read-data:4-defaults".into()),
                _ => return false,
            },
            PerkChunk::Other(_) => {}
        }
    }
    true
}

// ---- 00552790: leveled record load ----

pub enum LeveledChunk {
    EditorId,
    Data,
    Conditions,
    Bounds,
    Model,
    Pair,
    Other(u32),
}

/// Type must be 0x48. Base load; an immediate zero chunk returns true.
/// DATA reads the 8-byte block typed, and — when the file swap flag is
/// set — the word at 3C swaps afterwards (outside the switch). ANAM
/// reads the id pair, swaps both when flagged, stores lo/hi into 44/48
/// and registers with the manager. Conditions, bounds and model
/// dispatch as usual.
pub fn load_leveled_record(
    type_ok: bool,
    chunks: &[LeveledChunk],
    swap: bool,
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    for chunk in chunks {
        match chunk {
            LeveledChunk::EditorId => ev(trace, "virtual-set-editor-id".into()),
            LeveledChunk::Data => {
                ev(trace, "read-data-typed:8".into());
                if swap {
                    ev(trace, "swap-word3c".into());
                }
            }
            LeveledChunk::Conditions => ev(trace, "load-conditions".into()),
            LeveledChunk::Bounds => ev(trace, "virtual-read-bounds".into()),
            LeveledChunk::Model => ev(trace, "load-model".into()),
            LeveledChunk::Pair => {
                ev(trace, "read-pair:8".into());
                if swap {
                    ev(trace, "swap-pair".into());
                }
                ev(trace, "store-pair:44:48".into());
                ev(trace, "manager-register".into());
            }
            LeveledChunk::Other(_) => {}
        }
    }
    true
}

// ---- 0055ffc0: name setter ----

/// Copy the text to the stack; when the name compare fails, return
/// false; otherwise set the name (flags 0) and return true.
pub fn set_name_if_matching(compares_equal: bool, name: &mut String, text: &str) -> bool {
    if !compares_equal {
        return false;
    }
    *name = text.to_string();
    true
}
