//! Thirtieth group of the 005e0000 block: the object location
//! construction and the flag query.

/// 0x005fd450: constructs a location from an object: the vtable
/// is installed (event); the provider value and key come from the
/// object; a missing value with a zero key on the global player
/// object falls back to the manager's value, and a still-missing
/// value takes the key from the manager seam. The set body
/// (0x005fcac0) runs with the object's slot result for the value
/// and the key (event).
pub fn construct_location_from_object(
    value: Option<u64>,
    key: i32,
    is_player: bool,
    manager_value: Option<u64>,
    manager_key: &dyn Fn() -> i32,
    slot_result: &dyn Fn(Option<u64>) -> u64,
    events: &mut Vec<(&'static str, u64)>,
) -> (u64, i32) {
    events.push(("install_vtable", 0));
    let mut v = value;
    let mut k = key;
    if v.is_none() && k == 0 && is_player {
        v = manager_value;
        if v.is_none() {
            k = manager_key();
        }
    }
    let resolved = slot_result(v);
    events.push(("set_location", resolved));
    (resolved, k)
}

/// A resource view for the flag query.
#[derive(Clone, Copy)]
pub struct QueryResource {
    pub disabled: bool,
    pub triangle: u16,
}

/// A candidate view for the flag query.
#[derive(Clone, Copy)]
pub struct QueryCandidate {
    pub contains: bool,
    pub delta: [f32; 3],
}

/// One array entry for the flag query.
#[derive(Clone, Copy)]
pub struct QueryEntry {
    pub disabled: bool,
    pub candidate: Option<QueryCandidate>,
    pub resource: Option<QueryResource>,
}

/// Mutable state for the flag query.
pub struct QueryState {
    pub raw: u8,
    pub index: u16,
    pub origin: [f32; 3],
    pub current: Option<usize>,
    pub has_array: bool,
}

/// 0x005fda30: the flag query (parameter passed through to the
/// find seams): state bit 1 fails at once; with neither current
/// entry nor array it fails. A current entry fails when disabled;
/// an unknown index is resolved through its resource's find seam;
/// either way it returns true. In array mode with type 6, each
/// entry's resource is tried for a real triangle — a hit selects
/// the entry (current set, array cleared, index set, selected bit
/// set) and returns true; failing that, the prepare body
/// (0x005fcc10) runs through the seam, the index resets to 0xffff,
/// the origin is restored, and the selected bit follows the
/// outcome. In the other array mode, the first entry whose
/// candidate contains the origin is selected the same way. The
/// fallback picks the candidate with the smallest squared delta
/// length (strictly under 16384 selects it with index 0xffff);
/// otherwise the last candidate-less entry becomes current and
/// the graph check (0x005fd770) sets the selected bit, which is
/// returned. (When no candidate-less entry exists the canon
/// fallback index is -1 and the read is out of bounds; that case
/// keeps the current entry unset here.)
#[allow(clippy::too_many_arguments)]
pub fn flag_query(
    state: &mut QueryState,
    current_disabled: bool,
    current_resource: Option<QueryResource>,
    entries: &[QueryEntry],
    type_is_six: Option<bool>,
    prepare: &dyn Fn(&mut QueryState) -> bool,
    graph_check: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    if state.raw & 2 != 0 {
        return false;
    }
    if state.current.is_none() && !state.has_array {
        return false;
    }
    if state.current.is_some() {
        if current_disabled {
            return false;
        }
        if state.index == 0xffff {
            if let Some(resource) = current_resource {
                state.index = resource.triangle;
                events.push("release_resource");
            }
        }
        return true;
    }
    if type_is_six == Some(true) {
        for (i, entry) in entries.iter().enumerate() {
            if let Some(resource) = entry.resource {
                if !resource.disabled && resource.triangle != 0xffff {
                    state.current = Some(i);
                    state.has_array = false;
                    state.index = resource.triangle;
                    state.raw |= 1;
                    events.push("release_resource");
                    return true;
                }
                events.push("release_resource");
            }
        }
        let original = state.origin;
        let done = prepare(state);
        state.index = 0xffff;
        state.origin = original;
        if done {
            state.raw |= 1;
        } else {
            let selected = (state.raw & 1) != 0;
            state.raw = (state.raw & 0xfe) | (selected as u8);
        }
        return done;
    }
    for (i, entry) in entries.iter().enumerate() {
        if !entry.disabled {
            if let Some(candidate) = entry.candidate {
                if candidate.contains {
                    state.current = Some(i);
                    state.has_array = false;
                    if let Some(resource) = current_resource {
                        state.index = resource.triangle;
                        events.push("release_resource");
                    }
                    state.raw |= 1;
                    return true;
                }
            }
        }
    }
    let mut best_distance = f32::MAX;
    let mut fallback_index: i64 = -1;
    let mut best_index: i64 = -1;
    for (i, entry) in entries.iter().enumerate() {
        if entry.disabled {
            continue;
        }
        match entry.candidate {
            Some(candidate) => {
                let d = candidate.delta;
                let squared = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                if squared < best_distance {
                    best_distance = squared;
                    best_index = i as i64;
                }
            }
            None => {
                fallback_index = i as i64;
            }
        }
    }
    if best_distance < 16384.0 {
        state.current = Some(best_index as usize);
        state.has_array = false;
        state.index = 0xffff;
        state.raw |= 1;
        return true;
    }
    if fallback_index >= 0 {
        state.current = Some(fallback_index as usize);
    } else {
        state.current = None;
    }
    state.has_array = false;
    let selected = graph_check();
    state.raw = (state.raw & 0xfe) | (selected as u8);
    selected
}
