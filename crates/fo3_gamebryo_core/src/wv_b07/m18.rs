//! m18: slot fetch, gated table addition, perk-entry difference, form collection.
use crate::common::*;

// ---- 0055f400: slot fetch ----

/// Only the column is bounds-checked (<= 7); the row indexes the 8x8
/// grid unchecked in canon. Returns the flat index row * 8 + column.
pub fn fetch_slot_index(row: u32, column: u32) -> Option<usize> {
    if column <= 7 {
        return Some((row * 8 + column) as usize);
    }
    None
}

// ---- 00543790: gated table-scaled addition ----

/// Gate first. On success: *value += (float)table_get((unsigned)f) *
/// scale, where f and scale are the source's two floats in that order.
pub fn gated_table_add(gate_ok: bool, current: f32, scale: f32, table_index_float: f32, table_value: i32) -> f32 {
    if gate_ok {
        let _ = table_index_float as u32;
        return current + table_value as f32 * scale;
    }
    current
}

// ---- 005467a0: entry-point perk entry difference ----

pub struct PerkEntryView {
    pub rank: u8,
    pub priority: u8,
    pub entry_point: u8,
    pub function_type: u8,
    pub condition_count: u8,
    pub has_function_data: bool,
    pub function_data_differs: bool,
    pub conditions_differ: Vec<bool>,
}

/// Cast failure means different. Then rank and priority against the
/// *uncast* entry; entry point, function type and condition count
/// against the cast one. Function-data presence must match on both
/// sides (two one-sided checks); when both are present their own
/// difference predicate decides. Finally each condition pair compares
/// in index order.
pub fn perk_entry_differs(
    own: &PerkEntryView,
    entry: (u8, u8),
    cast: Option<&PerkEntryView>,
) -> bool {
    let other = match cast {
        None => return true,
        Some(o) => o,
    };
    if own.rank != entry.0 {
        return true;
    }
    if own.priority != entry.1 {
        return true;
    }
    if own.entry_point != other.entry_point {
        return true;
    }
    if own.function_type != other.function_type {
        return true;
    }
    if own.condition_count != other.condition_count {
        return true;
    }
    if own.has_function_data && !other.has_function_data {
        return true;
    }
    if !own.has_function_data && other.has_function_data {
        return true;
    }
    if own.has_function_data && other.has_function_data && own.function_data_differs {
        return true;
    }
    for differs in &own.conditions_differ {
        if *differs {
            return true;
        }
    }
    false
}

// ---- 005595d0: NPC form collection ----

pub struct FormCandidate {
    pub type_id: u8,
    pub owner_field: i32,
    pub index_result: u32,
    pub flag2: bool,
    pub is_player_form: bool,
    pub name: String,
}

/// Null output returns at once. Collect global forms of type 0x2A
/// whose owner field matches, whose index callee equals kind, and
/// which are not the player's form — the first pass also requires flag
/// bit 2; when it collects nothing, a second pass runs without the
/// flag requirement. The result is then sorted by the name comparator.
pub fn collect_npc_forms(
    has_out: bool,
    owner: i32,
    kind: u32,
    forms: &[FormCandidate],
) -> Vec<String> {
    if !has_out {
        return Vec::new();
    }
    let mut collected: Vec<&FormCandidate> = Vec::new();
    let mut require_flag = true;
    loop {
        for form in forms {
            if form.type_id == 0x2a
                && form.owner_field == owner
                && form.index_result == kind
                && (!require_flag || form.flag2)
                && !form.is_player_form
            {
                collected.push(form);
            }
        }
        if !collected.is_empty() || !require_flag {
            break;
        }
        require_flag = false;
    }
    let mut names: Vec<String> = collected.iter().map(|f| f.name.clone()).collect();
    names.sort();
    names
}

// ---- 00554860: form path directory clear ----

/// Derive the form's path (marker derivation), then run the directory
/// clear protocol with no files context and no force — so a cache hit
/// returns, and a miss builds the fallback loader under the path key.
pub fn clear_form_directory(
    form_name: Option<&str>,
    marker: &str,
    loading_flag: bool,
    lookup_hit: Option<u32>,
    trace: &mut Trace,
) -> Option<u32> {
    let raw = form_name?;
    let path = crate::m02::derive_marker_path(Some(raw), marker);
    crate::m04::load_anim_directory(loading_flag, false, Some(&path), lookup_hit, false, trace)
}

// ---- 0055ff70: insert when absent (node-stop variant) ----

/// The find walk stops (reporting absence) at the first node with a
/// null item; an absent id is appended through the list seam.
pub fn insert_if_absent_node_stop(existing_ids: &[u32], item: Option<u32>, trace: &mut Trace) {
    if let Some(id) = item {
        if !existing_ids.contains(&id) {
            ev(trace, format!("insert:{}", id));
        }
    }
}
