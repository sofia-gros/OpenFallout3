//! m47: change notification, idle-list load, part-based form load.
use crate::common::*;

// ---- 0054b320: change notification ----

/// A false flag returns at once. A visitor (owner = this, flag, mode
/// 0) goes to the global registry, then again with mode 1. When the
/// player's owner is this, its slot-60 object gets the virtual call
/// with the flag.
pub fn notify_change(flag: bool, is_player_owner: bool, has_slot60: bool, trace: &mut Trace) {
    if !flag {
        return;
    }
    ev(trace, "registry-visit:0".into());
    ev(trace, "registry-visit:1".into());
    if is_player_owner && has_slot60 {
        ev(trace, "slot60-call:flag".into());
    }
}

// ---- 00544dc0: idle-list record load ----

pub enum IdleListChunk {
    EditorId,
    Count(u32),
    DataList(u32),
    Bounds,
    Time,
    Patrol,
    Flags,
    Other(u32),
}

/// Base load and the global call with false (no type check). IDLC
/// reads the count (1-byte form when size is 1, else a u32 truncated
/// to a byte); a nonzero count frees any old list and allocates a
/// zeroed word array. IDLA reads the list only when it exists and the
/// size matches count * 4, swapping each word when big-endian. IDLT
/// reads the time field; PTDT reads the 16-byte patrol block (swap
/// fix, value build, value finalize); IDLF reads the flag byte.
pub fn load_idle_list(
    chunks: &[IdleListChunk],
    big_endian: bool,
    count35: &mut u8,
    has_list: &mut bool,
    trace: &mut Trace,
) -> bool {
    ev(trace, "base-load".into());
    ev(trace, "global-call:false".into());
    for chunk in chunks {
        match chunk {
            IdleListChunk::EditorId => ev(trace, "virtual-set-editor-id".into()),
            IdleListChunk::Count(size) => {
                if *size == 1 {
                    ev(trace, "read-count-byte".into());
                } else {
                    ev(trace, "read-count-word".into());
                }
                // The caller supplies the resulting count via count35.
                if *count35 != 0 {
                    if *has_list {
                        ev(trace, "delete-old-list".into());
                    }
                    ev(trace, format!("alloc-list:{}", count35));
                    *has_list = true;
                }
            }
            IdleListChunk::DataList(size) => {
                if *has_list && *size == (*count35 as u32) * 4 {
                    ev(trace, "read-list".into());
                    if big_endian {
                        ev(trace, "swap-list".into());
                    }
                }
            }
            IdleListChunk::Bounds => ev(trace, "virtual-read-bounds".into()),
            IdleListChunk::Time => ev(trace, "read-time".into()),
            IdleListChunk::Patrol => {
                ev(trace, "read-patrol:0x10".into());
                if big_endian {
                    ev(trace, "swap-patrol".into());
                }
                ev(trace, "build-patrol-value".into());
            }
            IdleListChunk::Flags => ev(trace, "read-flag-byte".into()),
            IdleListChunk::Other(_) => {}
        }
    }
    true
}

// ---- 00551d60: part-based form load ----

pub enum PartFormChunk {
    EditorId,
    Data,
    Bounds,
    FullName,
    PartFileName,
    Vector,
    NewPart,
    PartName,
    PartIcon,
    Other(u32),
}

/// Base load, then a do-while chunk loop (at least one read). DATA:
/// below version 9 a typed 1-byte read sign-extends into field 34;
/// otherwise a typed 4-byte read with optional swap. FNAM / MNAM /
/// INAM set the current part's strings (only when a part exists).
/// XNAM allocates and reads a 12-byte vector (three swapped words when
/// flagged) into list 28. RNAM creates a part into list 38 and makes
/// it current.
pub fn load_part_form(
    chunks: &[PartFormChunk],
    version_low: bool,
    swap: bool,
    trace: &mut Trace,
) -> bool {
    ev(trace, "base-load".into());
    let mut has_part = false;
    for chunk in chunks {
        match chunk {
            PartFormChunk::EditorId => ev(trace, "virtual-set-editor-id".into()),
            PartFormChunk::Data => {
                if version_low {
                    ev(trace, "read-data-byte-sign-extended".into());
                } else {
                    ev(trace, "read-data:4".into());
                    if swap {
                        ev(trace, "swap-data".into());
                    }
                }
            }
            PartFormChunk::Bounds => ev(trace, "virtual-read-bounds".into()),
            PartFormChunk::FullName => ev(trace, "load-full-name".into()),
            PartFormChunk::PartFileName => {
                if has_part {
                    ev(trace, "set-part-file".into());
                }
            }
            PartFormChunk::Vector => {
                ev(trace, "read-vector:12".into());
                if swap {
                    ev(trace, "swap-vector".into());
                }
                ev(trace, "insert-vector".into());
            }
            PartFormChunk::NewPart => {
                ev(trace, "create-part".into());
                has_part = true;
            }
            PartFormChunk::PartName => {
                if has_part {
                    ev(trace, "set-part-name".into());
                }
            }
            PartFormChunk::PartIcon => {
                if has_part {
                    ev(trace, "set-part-icon".into());
                }
            }
            PartFormChunk::Other(_) => {}
        }
    }
    true
}
