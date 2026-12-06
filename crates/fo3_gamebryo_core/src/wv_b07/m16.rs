//! m16: derived values, state resets, entry-point dispatch.
use crate::common::*;

// ---- 0054a9d0: derived value switch ----

/// Result starts 0. Indices 5..=11 read the owner's stat getter with
/// the same index; 16 is the owner's derived-value callee; 22 the
/// vitals word getter; 0, 57, 1, 2, 3, 4 are the six skill predicates
/// in that case order; 21 is the owner's word field; 23 truncates the
/// vitals float getter. Everything else stays 0.
pub fn derived_value(
    index: u32,
    stat: &dyn Fn(u32) -> i32,
    derived: i32,
    vitals_word: u16,
    skills: [bool; 6],
    word_field: u16,
    vitals_float: f32,
) -> i32 {
    let mut result = 0i32;
    match index {
        5 | 6 | 7 | 8 | 9 | 10 | 11 => result = stat(index),
        16 => result = derived,
        22 => result = vitals_word as i32,
        0 => result = skills[0] as i32,
        57 => result = skills[1] as i32,
        1 => result = skills[2] as i32,
        2 => result = skills[3] as i32,
        3 => result = skills[4] as i32,
        4 => result = skills[5] as i32,
        21 => result = word_field as i32,
        23 => result = vitals_float as i32,
        _ => {}
    }
    result
}

// ---- 00540020: state block reset ----

#[derive(Default)]
pub struct StateBlock {
    pub f00: i32,
    pub f04: i32,
    pub f08: i32,
    pub f10: i32,
    pub f14: i32,
    pub f18: i32,
    pub f1c: i32,
    pub f20: i32,
    pub f24: i32,
    pub f28: i32,
    pub f2c: i32,
    pub f30: i32,
    pub f34: i32,
    pub f38: i32,
    pub f3c: i32,
    pub f40: i32,
    pub f44: i32,
    pub f48: i32,
    pub flag_a0: bool,
}

/// Canon store order: the 0x18..0x48 run first (starting at 0x20),
/// then 0x00..0x14, then the bool.
pub fn reset_state_block(state: &mut StateBlock) {
    state.f20 = 0;
    state.f18 = 0;
    state.f1c = 0;
    state.f24 = 0;
    state.f28 = 0;
    state.f2c = 0;
    state.f30 = 0;
    state.f34 = 0;
    state.f38 = 0;
    state.f3c = 0;
    state.f40 = 0;
    state.f44 = 0;
    state.f48 = 0;
    state.f00 = 0;
    state.f04 = 0;
    state.f08 = 0;
    state.f10 = 0;
    state.f14 = 0;
    state.flag_a0 = false;
}

// ---- 0054b790: animation group times init ----

/// Store the type truncated to u16. The column is the global table's
/// first field for the byte type. Count how many of the five name
/// slots in that column are non-empty (stopping at the first empty).
/// Free the old times array; with a count, allocate and zero a fresh
/// one, else null the pointer.
pub fn init_anim_times(
    record_type: u32,
    column: i32,
    name_present: [bool; 5],
    times: &mut Vec<f32>,
    trace: &mut Trace,
) -> u16 {
    let stored = record_type as u16;
    let _ = column;
    let mut count = 0usize;
    while count < 5 {
        if !name_present[count] {
            break;
        }
        count += 1;
    }
    if !times.is_empty() {
        ev(trace, "free-times".into());
    }
    times.clear();
    if count > 0 {
        ev(trace, format!("alloc-times:{}", count));
        times.resize(count, 0.0);
    }
    stored
}

// ---- 00555980: name comparator ----

/// Any null pointer in the chain yields 0; otherwise the CRT string
/// compare of the two names (default text when a name is null).
pub fn compare_names(
    first: Option<Option<&str>>,
    second: Option<Option<&str>>,
    default_text: &str,
) -> i32 {
    let a = match first {
        Some(v) => v,
        None => return 0,
    };
    let b = match second {
        Some(v) => v,
        None => return 0,
    };
    let na = a.unwrap_or(default_text);
    let nb = b.unwrap_or(default_text);
    match na.cmp(nb) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

// ---- 00543420: entry-point dispatch ----

pub struct EntryInfo {
    pub kind: u32,
    pub num_args: u8,
}

/// Guards: null actor, id >= 0x25, or a null entry list/entry all
/// return silently. Args (actor plus numArgs-1 variadic values) and
/// params (numParams from the kind table) are collected; any null
/// marks its group bad. Both good: walk the entry list, applying each
/// entry whose check passes. Otherwise log the invalid message — with
/// canon's own pairing: args good/params bad reports "parameters" with
/// expected = numArgs; args bad reports "arguments" with expected =
/// numParams.
#[allow(clippy::too_many_arguments)]
pub fn dispatch_entry_point(
    has_actor: bool,
    id: i32,
    entries: &[(bool, bool)],
    info: &EntryInfo,
    num_params: u8,
    args_ok: bool,
    params_ok: bool,
    trace: &mut Trace,
) {
    if !has_actor {
        return;
    }
    if id >= 0x25 {
        return;
    }
    if entries.is_empty() {
        return;
    }
    if args_ok && params_ok {
        for (present, check_ok) in entries {
            if *present && *check_ok {
                ev(trace, format!("apply-entry:{}", info.kind));
            }
        }
        return;
    }
    let (expected, what) = if args_ok {
        (info.num_args, "parameters")
    } else {
        (num_params, "arguments")
    };
    ev(trace, format!("log:invalid-{}:{}", what, expected));
}

// ---- 00552ed0: landmine construction ----

#[derive(Default)]
pub struct LandmineState {
    pub f4c: i32,
    pub w50: u16,
    pub w52: u16,
    pub base_byte04: u8,
    pub f40: i32,
    pub b38: u8,
    pub b39: u8,
    pub b3a: u8,
    pub w3c: u16,
    pub b3e: u8,
    pub f44: i32,
    pub f48: i32,
}

/// Canon store order: 4C, 50, 52, the base byte 0x48, 40, then the
/// 0x38 group (7, 0, 0, 0, 0), then 44 and 48.
pub fn construct_landmine(state: &mut LandmineState) {
    state.f4c = 0;
    state.w50 = 0;
    state.w52 = 0;
    state.base_byte04 = 0x48;
    state.f40 = 0;
    state.b38 = 7;
    state.b39 = 0;
    state.b3a = 0;
    state.w3c = 0;
    state.b3e = 0;
    state.f44 = 0;
    state.f48 = 0;
}
