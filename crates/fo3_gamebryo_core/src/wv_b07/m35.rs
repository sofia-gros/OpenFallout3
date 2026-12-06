//! m35: note difference, conditional faction load, ragdoll difference.
use crate::common::*;

// ---- 005454e0: note difference ----

pub struct NoteView {
    pub note_type: i8,
    pub sound_differs: bool,
    /// None = exactly one side has the component (differs);
    /// Some(d) = both present, compare result d; both absent is
    /// represented as Some(false) by the caller.
    pub component: Option<bool>,
    pub component_one_sided: bool,
    pub topic_differs: bool,
    pub speaker_differs: bool,
    pub quests_contained: bool,
    pub quest_count: u32,
    pub other_quest_count: u32,
}

/// Cast failure or base difference means different; then the type
/// byte. Type 0 compares sound pointers; 1 and 2 compare components
/// (one-sided null differs, both present use the compare); 3 compares
/// topic and speaker pointers. Quest counts must match and every own
/// quest must be contained in the other's list.
pub fn note_differs(own_type: i8, cast: Option<(bool, NoteView)>) -> bool {
    let (base_differs, o) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if o.note_type != own_type {
        return true;
    }
    match own_type {
        0 => {
            if o.sound_differs {
                return true;
            }
        }
        1 | 2 => {
            if o.component_one_sided {
                return true;
            }
            if let Some(differs) = o.component {
                if differs {
                    return true;
                }
            }
        }
        3 => {
            if o.topic_differs || o.speaker_differs {
                return true;
            }
        }
        _ => {}
    }
    if o.quest_count != o.other_quest_count {
        return true;
    }
    if !o.quests_contained {
        return true;
    }
    false
}

// ---- 0055d690: conditional faction load ----

pub struct EntryLoad {
    pub key: u8,
    pub value: u8,
    pub found: bool,
    pub ranks: Vec<(u8, bool, bool)>,
}

/// Base load. Bit 1 reads field 3C (1 byte); bit 2 reads field 40 (4).
/// The sign flag reads a counted entry block: per entry, key and
/// value bytes — a found entry takes the value, a missing one logs;
/// then a counted rank block per entry: kind and present bytes, and
/// when present a 4-byte condition read, installed as a fresh copy on
/// the found entry's matching rank. Byte 60 clears and the refresh
/// call runs after the block. Bit 30 loads the extra (through a
/// temporary when the member is absent). Bit 29 reads counted key/value
/// int pairs and assigns matching settings.
pub fn load_faction_conditional(
    flags: u32,
    entries: &[EntryLoad],
    has_extra: bool,
    setting_pairs: &[(i32, i32, bool)],
    byte60: &mut u8,
    trace: &mut Trace,
) {
    ev(trace, "base-load".into());
    if (flags >> 1) & 1 == 1 {
        ev(trace, "read:3c:1".into());
    }
    if (flags >> 2) & 1 == 1 {
        ev(trace, "read:40:4".into());
    }
    if flags & 0x8000_0000 != 0 {
        for entry in entries {
            if entry.found {
                ev(trace, format!("set-entry-value:{}:{}", entry.key, entry.value));
            } else {
                ev(trace, format!("log:entry-missing:{}", entry.key));
            }
            for (kind, present, rank_found) in &entry.ranks {
                if *present {
                    ev(trace, format!("read-condition:{}", kind));
                    if entry.found && *rank_found {
                        ev(trace, format!("install-condition:{}", kind));
                    }
                }
            }
        }
        *byte60 = 0;
        ev(trace, "refresh".into());
    }
    if (flags >> 30) & 1 == 1 {
        if has_extra {
            ev(trace, "load-extra".into());
        } else {
            ev(trace, "load-extra-temp".into());
        }
    }
    if (flags >> 29) & 1 == 1 {
        for (key, value, found) in setting_pairs {
            if *found {
                ev(trace, format!("set-setting:{}:{}", key, value));
            }
        }
    }
}

// ---- 00548c90: ragdoll difference ----

/// Cast failure or base difference means different; then the ragdoll
/// type, the five sub-object compares (0x40, 0x90, 0xD0, 0xF4, 0x118),
/// and the current body-part-data pointer.
pub fn ragdoll_differs(
    cast: Option<(bool, i32, [bool; 5], bool)>,
    own_type: i32,
) -> bool {
    let (base_differs, other_type, subs_differ, body_part_differs) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if other_type != own_type {
        return true;
    }
    if subs_differ.iter().any(|d| *d) {
        return true;
    }
    if body_part_differs {
        return true;
    }
    false
}
