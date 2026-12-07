//! m19: BLOB save protocol, stage resolution, name-record save, loads.
use crate::common::*;

// ---- 005555c0: owner apply with conditional blob ----

/// Base apply with the flags; with flag 0x200 the member at 0x114 is
/// written as a 14-byte blob.
pub fn apply_with_blob(flags: u32, trace: &mut Trace) {
    ev(trace, format!("base-apply:{}", flags));
    if flags & 0x200 != 0 {
        ev(trace, "write-blob:0x114:14".into());
    }
}

// ---- 0054b150: BLOB-framed form save ----

/// When the manager's flag query is true: write the BLOB tag and
/// reserve the u16 size. Version >= 0x6D adds the extra member apply.
/// Members apply in b8, 30, 7c, 90 order. Flag 0x20 writes the name
/// length byte then the name bytes when nonzero. The debug flag logs
/// the form info line. The size is backpatched last (flag query
/// again).
pub fn save_form_blob(
    framed: bool,
    version: u8,
    flags: u32,
    name: Option<&str>,
    debug: bool,
    trace: &mut Trace,
) {
    if framed {
        ev(trace, "write-tag:BLOB".into());
        ev(trace, "reserve-size".into());
    }
    if version >= 0x6d {
        ev(trace, format!("extra-apply:{}", flags));
    }
    ev(trace, format!("apply-b8:{}", flags));
    ev(trace, format!("apply-30:{}", flags));
    ev(trace, format!("apply-7c:{}", flags));
    ev(trace, format!("apply-90:{}", flags));
    if flags & 0x20 != 0 {
        let text = name.unwrap_or("");
        let len = text.len() as u8;
        ev(trace, format!("write-name-len:{}", len));
        if len != 0 {
            ev(trace, format!("write-name:{}", text));
        }
    }
    if debug {
        ev(trace, "log-form-info".into());
    }
    if framed {
        ev(trace, "backpatch-size".into());
    }
}

// ---- 0054dad0: five-base construction ----

/// The first base's byte 04 is set to 7, then the member init helper
/// runs (the other bases are plain constructions).
pub fn construct_five_base(trace: &mut Trace) {
    ev(trace, "base0-byte04:7".into());
    ev(trace, "init-members".into());
}

// ---- 0055e690: quest stage item resolution ----

pub struct StageResolve {
    pub has_date: bool,
    pub quest_flags: Option<u8>,
    pub force: bool,
    pub condition_ok: bool,
    pub byte00: u8,
    pub byte65: u8,
    pub quest_is_current: bool,
    pub part_gate: bool,
    pub part_field20: i32,
}

/// A stage that already has a log date, with a quest whose flag byte
/// lacks bit 3, logs the warning and returns. Otherwise, when forced
/// or the condition passes: create the log date from the calendar
/// (char, then the two ints); bit 1 of byte 00 runs the first quest
/// call (plus the player clear when it is the current quest); bit 2
/// the second; byte 65 triggers the player stage call; finally the
/// part block runs when its gate and field 0x20 hold, zeroing byte 28
/// first.
pub fn resolve_stage_item(input: &StageResolve, trace: &mut Trace) {
    if input.has_date {
        if let Some(qflags) = input.quest_flags {
            if qflags & 8 == 0 {
                ev(trace, "log:stage-already-dated".into());
                return;
            }
        }
    }
    if input.force || input.condition_ok {
        ev(trace, "create-log-date".into());
        if input.byte00 & 1 != 0 && input.quest_flags.is_some() {
            ev(trace, "quest-call-a:true".into());
            if input.quest_is_current {
                ev(trace, "player-clear-current".into());
            }
        }
        if input.byte00 & 2 != 0 && input.quest_flags.is_some() {
            ev(trace, "quest-call-b:true".into());
            if input.quest_is_current {
                ev(trace, "player-clear-current".into());
            }
        }
        if input.byte65 != 0 {
            ev(trace, "player-stage-call".into());
        }
        if input.part_gate && input.part_field20 != 0 {
            ev(trace, "part-byte28:0".into());
            ev(trace, "part-call".into());
        }
    }
}

// ---- 00551600: name-record save ----

/// Three member saves run first. With the global endian flag the data
/// word is byte-swapped, written (4 bytes) and swapped back. Each
/// entry then writes a record header with its index, followed by the
/// non-empty names under their own tags (length + 1 bytes; the third
/// falls back to the default text). A close call ends.
pub fn save_name_records(
    swap_endian: bool,
    entries: &[(bool, bool, Option<bool>)],
    trace: &mut Trace,
) {
    ev(trace, "save-member-a".into());
    ev(trace, "save-member-18".into());
    ev(trace, "save-member-24".into());
    if swap_endian {
        ev(trace, "byteswap-data".into());
    }
    ev(trace, "write-data:4".into());
    if swap_endian {
        ev(trace, "byteswap-data".into());
    }
    for (index, (first, second, third)) in entries.iter().enumerate() {
        ev(trace, format!("record-header:{}", index));
        if *first {
            ev(trace, format!("write-name-a:{}", index));
        }
        if *second {
            ev(trace, format!("write-name-b:{}", index));
        }
        if let Some(has_text) = third {
            let _ = has_text;
            ev(trace, format!("write-name-c:{}", index));
        }
    }
    ev(trace, "close-save".into());
}

// ---- 0054b2c0: form load ----

/// Base load, then members 30, 7c, b8, 90 in that order; with the
/// stream's format flag the trailing string is read (null becomes the
/// empty string).
pub fn load_form(format_flag: bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    ev(trace, "load-30".into());
    ev(trace, "load-7c".into());
    ev(trace, "load-b8".into());
    ev(trace, "load-90".into());
    if format_flag {
        ev(trace, "read-string".into());
    }
}
