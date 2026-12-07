//! m27: script runner state, path registration, owner construction, explosion save.
use crate::common::*;

// ---- 00541130: script runner with shared/temp state ----

/// Increment the global counter. A result of 1 (outermost run):
/// create the shared state when missing (alloc + reset), point the
/// current slot at it, run, and clear the slot. Otherwise: build a
/// temporary state (inline construction), swap it into the current
/// slot saving the old, run, restore, and delete the temporary.
/// Decrement and return the run's result either way.
pub fn run_script(
    counter_after_increment: i32,
    shared_exists: bool,
    run_result: i8,
    trace: &mut Trace,
) -> i8 {
    if counter_after_increment == 1 {
        if !shared_exists {
            ev(trace, "alloc-shared-state".into());
            ev(trace, "reset-shared-state".into());
        }
        ev(trace, "set-current:shared".into());
        ev(trace, "run".into());
        ev(trace, "set-current:null".into());
    } else {
        ev(trace, "construct-temp-state".into());
        ev(trace, "set-current:temp".into());
        ev(trace, "run".into());
        ev(trace, "restore-current".into());
        ev(trace, "delete-temp-state".into());
    }
    ev(trace, "dec-counter".into());
    run_result
}

// ---- 0054f4d0: path registration ----

/// For each link name: take the source's path, replace everything
/// after its last backslash with the name, and register the result
/// with the manager (path, 1, 1). A member call with the argument
/// closes.
pub fn register_paths(source_path: &str, names: &[&str], trace: &mut Trace) {
    let base = match source_path.rfind('\\') {
        Some(i) => &source_path[..=i],
        None => "",
    };
    for name in names {
        ev(trace, format!("register:{}{}", base, name));
    }
    ev(trace, "member-call".into());
}

// ---- 0055f840: owner construction ----

/// Zero the 0x24-byte head block; the first seven byte-pairs get low
/// byte 0xFF; the four floats become 1.0 (in 68, 60, 6C, 64 order);
/// pair 94 clears; pair 4BC copies the global; A0/A4 zero; bytes
/// 9C/9D zero; sub 458 initialises before sub 3F8; word 4B8 zeroes;
/// the a/b 2x8 grids, c/d 2x3 grids and e singles initialise from the
/// global string tables; fields 4C4/4C8 zero last.
pub fn construct_face_owner(trace: &mut Trace) {
    ev(trace, "zero-head:0x24".into());
    ev(trace, "low-bytes-ff:7".into());
    ev(trace, "floats-one:68:60:6c:64".into());
    ev(trace, "clear-pair94".into());
    ev(trace, "copy-global-pair".into());
    ev(trace, "zero-a0-a4-9c-9d".into());
    ev(trace, "init-sub:458".into());
    ev(trace, "init-sub:3f8".into());
    ev(trace, "zero-4b8".into());
    for i in 0..2 {
        for j in 0..8 {
            ev(trace, format!("init-a:{}:{}", i, j));
            ev(trace, format!("init-b:{}:{}", i, j));
        }
    }
    for i in 0..2 {
        for j in 0..3 {
            ev(trace, format!("init-c:{}:{}", i, j));
            ev(trace, format!("init-d:{}:{}", i, j));
        }
        ev(trace, format!("init-e:{}", i));
    }
    ev(trace, "zero-4c4-4c8".into());
}

// ---- 00548420: explosion save ----

pub struct ExplosionSave {
    pub w88: u16,
    pub wc8: u16,
    pub wec: u16,
    pub w110: u16,
    pub b40: u8,
    pub b90: u8,
    pub bd0: u8,
    pub bf4: u8,
    pub b118: u8,
    pub ref144: Option<u32>,
    pub ref140: Option<u32>,
    pub count88: u32,
    pub name_len: usize,
}

/// Prologue and model save; NVRE header with count 1. The 14-byte
/// local data packs four truncated words and five bytes; with the
/// endian flag the four words swap before the DATA write and back
/// after. XNAM writes ref 144's id, TNAM ref 140's. The radius block
/// (60 bytes) is written under its tag, bracketed by the in-place swap
/// call when endian. A positive count 88 writes the byte block. The
/// data block (24 bytes) writes under RAPS, swap-bracketed. A
/// non-empty name writes ANAM with length + 1. Close call.
pub fn save_explosion(input: &ExplosionSave, swap_endian: bool, trace: &mut Trace) {
    ev(trace, "save-prologue".into());
    ev(trace, "save-model:MODL:MODT".into());
    ev(trace, "header:NVRE:1".into());
    if swap_endian {
        ev(trace, "swap-local-words".into());
    }
    ev(
        trace,
        format!(
            "write-data:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            input.w88, input.wc8, input.wec, input.w110, input.b40, input.b90, input.bd0, input.bf4, input.b118
        ),
    );
    if swap_endian {
        ev(trace, "swap-local-words".into());
    }
    if let Some(id) = input.ref144 {
        ev(trace, format!("write-xnam:{}", id));
    }
    if let Some(id) = input.ref140 {
        ev(trace, format!("write-tnam:{}", id));
    }
    if swap_endian {
        ev(trace, "swap-radius".into());
    }
    ev(trace, "write-radius:60".into());
    if swap_endian {
        ev(trace, "swap-radius".into());
    }
    if input.count88 > 0 {
        ev(trace, format!("write-bytes:{}", input.count88));
    }
    if swap_endian {
        ev(trace, "swap-data".into());
    }
    ev(trace, "write-raps:24".into());
    if swap_endian {
        ev(trace, "swap-data".into());
    }
    if input.name_len > 0 {
        ev(trace, format!("write-anam:{}", input.name_len + 1));
    }
    ev(trace, "close-save".into());
}
