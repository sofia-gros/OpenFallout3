//! Priority-slot scans and pruning.

#[derive(Clone, Debug, Default)]
pub struct PrioritySet {
    pub active: [bool; 6],
    pub values: [i32; 6],
    pub current: i32,
    pub ready: bool,
}

/// Scan indices 5 down to 0; the first active slot wins. When the
/// winning value differs from current, clear ready and adopt it.
pub fn rescan_priority(p: &mut PrioritySet) {
    let mut value = 0;
    for i in (0..=5).rev() {
        if p.active[i] {
            value = p.values[i];
            break;
        }
    }
    if p.current != value {
        p.ready = false;
        p.current = value;
    }
}

/// Return the highest active slot value, or None (null) when none.
pub fn highest_active_value(p: &PrioritySet) -> Option<i32> {
    for i in (0..=5).rev() {
        if p.active[i] {
            return Some(p.values[i]);
        }
    }
    None
}

/// Return the highest active slot index, or 0 when none.
pub fn highest_active_index(flags: &[bool; 6]) -> i32 {
    for index in (0..=5).rev() {
        if flags[index] {
            return index as i32;
        }
    }
    0
}

/// Scan reference flags 5 down to 1: any set flag returns false.
/// Otherwise true only when the expiration value (seam) is negative.
pub fn no_flags_above_zero(flags: &[bool; 6], _has_expiration: bool, expiration: f32) -> bool {
    for i in (1..=5).rev() {
        if flags[i] {
            return false;
        }
    }
    if expiration < 0.0 {
        return true;
    }
    false
}

/// Scan reference flags 5 down to 1: any set flag returns false, else true.
pub fn all_flags_clear(flags: &[bool; 6]) -> bool {
    for index in (1..=5).rev() {
        if flags[index] {
            return false;
        }
    }
    true
}

#[derive(Clone, Debug)]
pub struct SlotSet {
    pub enabled: [bool; 6],
    pub records: [Option<i32>; 6],
    pub selected: Option<i32>,
    pub dirty: bool,
}

/// For slots 5 down to 0: an enabled slot whose record is missing or
/// deleted (seam) is disabled and cleared, marking a change. On any
/// change, reselect the highest enabled slot; when the selection
/// differs, clear dirty and adopt it.
pub fn prune_slots(s: &mut SlotSet, is_deleted: impl Fn(i32) -> bool) {
    let mut changed = false;
    for i in (0..=5).rev() {
        if s.enabled[i] && (s.records[i].is_none() || s.records[i].map_or(false, &is_deleted)) {
            s.enabled[i] = false;
            s.records[i] = None;
            changed = true;
        }
    }
    if changed {
        let mut selected = None;
        for index in (0..=5).rev() {
            if s.enabled[index] {
                selected = s.records[index];
                break;
            }
        }
        if s.selected != selected {
            s.dirty = false;
            s.selected = selected;
        }
    }
}

/// Mode name lookup: 0..4 map to fixed names, anything else is NONE.
pub fn mode_name(mode: i32) -> &'static str {
    match mode {
        0 => "DEFAULT",
        1 => "ACTION",
        2 => "SCRIPT",
        3 => "COMBAT",
        4 => "DIALOG",
        _ => "NONE",
    }
}

/// Zero all six value/flag pairs, then rescan like rescan_priority,
/// with the change flag stored as an integer field.
pub fn reset_and_rescan(values: &mut [i32; 6], flags: &mut [bool; 6], current: &mut i32, changed: &mut i32) {
    for i in 0..6 {
        values[i] = 0;
        flags[i] = false;
    }
    let mut selected = 0;
    for i in (0..=5).rev() {
        if flags[i] {
            selected = values[i];
            break;
        }
    }
    if *current != selected {
        *changed = 0;
        *current = selected;
    }
}

/// Clear every slot whose value equals v, then rescan as above.
pub fn clear_value_and_rescan(values: &mut [i32; 6], flags: &mut [bool; 6], current: &mut i32, changed: &mut i32, v: u32) {
    for i in 0..6 {
        if values[i] == v as i32 {
            values[i] = 0;
            flags[i] = false;
        }
    }
    let mut selected = 0;
    for i in (0..=5).rev() {
        if flags[i] {
            selected = values[i];
            break;
        }
    }
    if *current != selected {
        *changed = 0;
        *current = selected;
    }
}
