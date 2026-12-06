//! m48: NPC save, process dispatch, player transform update.
use crate::common::*;

// ---- 00558180: NPC save ----

pub struct NpcSave {
    pub rec130: Option<u32>,
    pub list_items: Vec<u32>,
    pub derived198: u32,
    pub f19c: f32,
    pub rec1a0: Option<u32>,
    pub u1b8: u32,
    pub record: Option<u32>,
    pub u1c4: u32,
    pub arrays: [(u32, usize); 3],
    pub w1b0: u16,
    pub f1d4: f32,
    pub f1d8: f32,
}

/// Prologue and member saves (D0, DC model, 30, 10C, 7C, 70, 104).
/// CNAM for record 130; the string-set call; DNAM writes the 0x1C
/// block; PNAM per list item; when the derived 198 is nonzero, HNAM
/// with its id and LNAM with float 19C; ENAM for record 1A0; HCLR with
/// field 1B8; ZNAM for the record getter; NAM4. Three strided float
/// arrays are gathered into fresh buffers and written under FGGE /
/// FGGA / FGTS with their counts, then freed. NAM5 (word), NAM6 and
/// NAM7 (floats) and the close call finish.
pub fn save_npc(input: &NpcSave, trace: &mut Trace) {
    ev(trace, "save-prologue".into());
    for name in ["d0", "dc", "30", "10c", "7c", "70", "104"] {
        ev(trace, format!("save-member:{}", name));
    }
    if let Some(id) = input.rec130 {
        ev(trace, format!("write-cnam:{}", id));
    }
    ev(trace, "string-set-call".into());
    ev(trace, "write-dnam:0x1c".into());
    for id in &input.list_items {
        ev(trace, format!("write-pnam:{}", id));
    }
    if input.derived198 != 0 {
        ev(trace, format!("write-hnam:{}", input.derived198));
        ev(trace, format!("write-lnam:{}", input.f19c));
    }
    if let Some(id) = input.rec1a0 {
        ev(trace, format!("write-enam:{}", id));
    }
    ev(trace, format!("write-hclr:{}", input.u1b8));
    if let Some(id) = input.record {
        ev(trace, format!("write-znam:{}", id));
    }
    ev(trace, format!("write-nam4:{}", input.u1c4));
    let tags = ["FGGE", "FGGA", "FGTS"];
    for (i, (count, _stride)) in input.arrays.iter().enumerate() {
        if *count != 0 {
            ev(trace, format!("gather-array:{}", tags[i]));
            ev(trace, format!("write-array:{}:{}", tags[i], count));
            ev(trace, "heap-free-buffer".into());
        }
    }
    ev(trace, format!("write-nam5:{}", input.w1b0));
    ev(trace, format!("write-nam6:{}", input.f1d4));
    ev(trace, format!("write-nam7:{}", input.f1d8));
    ev(trace, "close-save".into());
}

// ---- 0054e7d0: process dispatch ----

/// When the ref casts to a mobile object with a process that casts to
/// the middle-high process, run it on the object.
pub fn dispatch_process(cast_mobile: bool, has_process: bool, cast_middle: bool, trace: &mut Trace) {
    if cast_mobile && has_process && cast_middle {
        ev(trace, "run-process".into());
    }
}

// ---- 00557430: player transform update ----

/// Set the global flag, run the controller update, clear the flag.
/// For the player: fetch graph node 1; its first child (when any)
/// receives the player's rotation computed from the identity matrix.
pub fn update_transform(is_player: bool, has_child: bool, trace: &mut Trace) {
    ev(trace, "set-global-flag".into());
    ev(trace, "controller-update".into());
    ev(trace, "clear-global-flag".into());
    if is_player {
        ev(trace, "fetch-graph:1".into());
        if has_child {
            ev(trace, "set-child-rotation".into());
        }
    }
}
