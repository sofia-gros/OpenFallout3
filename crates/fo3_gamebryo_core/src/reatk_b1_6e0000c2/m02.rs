//! Process-dependent selection, action dispatch and lookups.

// VA 0x006fd7f0: branch on process presence / aux flags. Each leaf is a seam; the flag word
// is re-read at every test exactly as the original re-queries it.
pub struct ProcessValueSeams {
    pub f_a: f32, // flag 0x200 set, 0x800 set
    pub f_b: f32, // 0x2000 set (either outer branch)
    pub f_c: f32, // 0x200 set only
    pub f_d: f32, // no 0x200, 0x800 set
    pub f_e: f32, // no 0x200, neither
    pub f_process_arg: f32,
    pub f_plain_44c: f32,
    pub f_process_arg2: f32,
    pub f_plain_448: f32,
}

pub fn process_value_select(
    process_present: bool,
    process_flag28: bool,
    aux_flags: u32,
    has_f8: bool,
    flag_11b: bool,
    process_flag2c: bool,
    seams: &ProcessValueSeams,
) -> f32 {
    if process_present && !process_flag28 {
        if aux_flags & 0x200 != 0 {
            if aux_flags & 0x800 != 0 {
                seams.f_a
            } else if aux_flags & 0x2000 != 0 {
                seams.f_b
            } else {
                seams.f_c
            }
        } else if aux_flags & 0x800 != 0 {
            seams.f_d
        } else if aux_flags & 0x2000 != 0 {
            seams.f_b
        } else {
            seams.f_e
        }
    } else if has_f8 && !flag_11b {
        if process_present && process_flag2c {
            seams.f_process_arg
        } else {
            seams.f_plain_44c
        }
    } else if process_present && process_flag2c {
        seams.f_process_arg2
    } else {
        seams.f_plain_448
    }
}

// VA 0x006ff040: action dispatch. Every path ends with the set-action seam call; the
// high-level early path returns right after its call. `kind_is_two` models the idle-kind
// test inside the negated guard.
#[allow(clippy::too_many_arguments)]
pub fn action_dispatch(
    sit_sleep_state: i32,
    has_anim: bool,
    has_sequence2: bool,
    action: i32,
    seq_idle_kind_is_two: bool,
    has_seq: bool,
    high_level: Option<i32>,
    group_code: u32,
    is_player: bool,
    log: &mut Vec<String>,
) {
    let guarded = sit_sleep_state != 4
        && has_anim
        && has_sequence2
        && action != 7
        && !(has_seq && seq_idle_kind_is_two);
    if guarded {
        if matches!(action, 2 | 4 | 5 | 6) {
            if let Some(level) = high_level {
                if level > 2 {
                    log.push(format!("set_action:{action}"));
                    return;
                }
            }
        }
        if group_code == 0x8b {
            log.push("reset_group2".to_string());
            if is_player {
                log.push("reset_group2_first".to_string());
            }
        }
    } else if action == 7 || !has_anim {
        log.push(format!("set_action:{action}"));
        return;
    }
    log.push(format!("set_action:{action}"));
}

// VA 0x006f6de0: resolve a result from the context thing, by thing kind.
// kind 0/3 -> data path; kind 1 -> target when its sub-object passes; kind 2 -> list lookup.
pub fn result_from_thing(
    thing_kind: Option<i32>,
    sub_target: Option<u64>,
    list_target: Option<u64>,
    data: Option<(u64, i32)>,
    make_result: impl Fn(u64, i32) -> u64,
) -> Option<u64> {
    let mut found_data: Option<(u64, i32)> = None;
    let mut target: Option<u64> = None;
    if let Some(kind) = thing_kind {
        match kind {
            0 | 3 => found_data = data,
            1 => target = sub_target,
            2 => target = list_target,
            _ => {}
        }
    }
    if let Some((form, count)) = found_data {
        Some(make_result(form, count))
    } else if let Some(t) = target {
        Some(make_result(t, 0))
    } else {
        None
    }
}

// VA 0x006f5f80: held item field, or 0 when there is no holder / no item.
pub fn held_item_field(holder_item_field: Option<i32>) -> i32 {
    holder_item_field.unwrap_or(0)
}

// VA 0x006f62b0: record flag lookup; 0 when there is no target or no record.
pub fn record_flag(has_target: bool, record_flag: Option<u8>) -> u8 {
    if !has_target {
        return 0;
    }
    record_flag.unwrap_or(0)
}
