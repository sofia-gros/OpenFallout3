//! m03: gated loads, list drains, toggles and small dispatchers.
use crate::common::*;

// ---- 00545fc0: stored-form resolution with diagnostics ----

/// Only when a stored value exists: reinterpret it as an id, resolve it
/// through a file-context seam (which may rewrite the id), look the form
/// up and cast it. A null result logs through one of two format strings,
/// chosen by whether the file can produce a name.
pub fn resolve_stored_form(
    stored: Option<u32>,
    resolved_id: u32,
    cast_ok: bool,
    file_has_name: bool,
    file_id: u32,
    trace: &mut Trace,
) -> Option<u32> {
    let id0 = stored?;
    ev(trace, format!("resolve-id:{}", id0));
    let id = resolved_id;
    ev(trace, format!("lookup-form:{}", id));
    if cast_ok {
        return Some(id);
    }
    if file_has_name {
        ev(trace, format!("log-named:{}", id));
    } else {
        ev(trace, format!("log-by-id:{}:{}", id, file_id));
    }
    None
}

// ---- 0054a970: asterisk-type payload forward ----

/// Only the byte value 0x2A ('*') forwards the data to the member writer
/// with size tag 0x10 and count 1.
pub fn forward_if_asterisk(type_byte: u8, trace: &mut Trace) {
    if type_byte == 0x2a {
        ev(trace, "member-write:16:data:1".into());
    }
}

// ---- 0054a9b0: current-object global selection ----

/// When the primary global is non-null and this object is the global
/// state's owner, select the primary; otherwise select the fallback.
pub fn select_global(primary_present: bool, is_state_owner: bool) -> bool {
    if primary_present && is_state_owner {
        return true;
    }
    false
}

// ---- 0054d510: flagged four-dword load ----

pub fn load_four_dwords(has_data: bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    if has_data {
        for i in 0..4 {
            ev(trace, format!("read-dword:{}", i));
        }
    }
}

// ---- 00550330: virtual integer getter widened to float ----

pub fn virtual_get_as_float(raw: i32) -> f32 {
    raw as f32
}

// ---- 00551430: flag propagation with conditional dword ----

pub fn propagate_flags(flags: u32, trace: &mut Trace) {
    ev(trace, format!("set-flags:{}", flags));
    ev(trace, format!("part-set-flags:{}", flags));
    if flags & 2 != 0 {
        ev(trace, "write-dword:34".into());
    }
}

// ---- 00552010: intrusive list drain ----

pub struct DrainNode {
    pub data: Option<u32>,
    pub next: Option<usize>,
}

/// The head node is embedded in the owner. While the head has a next node
/// or a payload: destroy and free the head payload if present; then move
/// the next node's payload and link into the head, destroy and free that
/// node; with no next node, just clear the head payload.
pub fn drain_list(nodes: &mut Vec<DrainNode>, head: usize, trace: &mut Trace) {
    loop {
        let has_next = nodes[head].next.is_some();
        let has_data = nodes[head].data.is_some();
        if !has_next && !has_data {
            break;
        }
        if let Some(data) = nodes[head].data {
            ev(trace, format!("destroy-payload:{}", data));
            ev(trace, format!("heap-free:{}", data));
        }
        match nodes[head].next {
            Some(node_idx) => {
                let next_next = nodes[node_idx].next;
                let next_data = nodes[node_idx].data;
                nodes[head].next = next_next;
                nodes[head].data = next_data;
                nodes[node_idx].next = None;
                ev(trace, format!("destroy-node:{}", node_idx));
                ev(trace, format!("heap-free-node:{}", node_idx));
            }
            None => {
                nodes[head].data = None;
            }
        }
    }
}

// ---- 0055c6b0: change toggle with counter calls ----

pub fn toggle_change(enable: bool, flags: &mut u8, trace: &mut Trace) {
    if enable {
        if *flags & 2 == 0 {
            *flags |= 2;
            ev(trace, "vtable-change:2".into());
            ev(trace, "counter:0:1".into());
            ev(trace, "register".into());
        }
    } else if *flags & 2 != 0 {
        *flags &= !2;
        ev(trace, "vtable-change:2".into());
        ev(trace, "counter:0:-1".into());
    }
}

// ---- 0055e1b0: filtered target application ----

/// Null target stops. The target is reset first; flag 2 stops there.
/// Otherwise each list item found in the filter list (pointer equality,
/// inner scan from the filter head) is applied to the target; a null item
/// breaks the outer walk.
pub fn apply_filtered(
    has_target: bool,
    flags: u32,
    items: &[Option<u32>],
    filter: &[u32],
    trace: &mut Trace,
) {
    if !has_target {
        return;
    }
    ev(trace, "reset-target".into());
    if flags & 2 != 0 {
        return;
    }
    for item in items {
        let id = match item {
            None => break,
            Some(v) => *v,
        };
        for &f in filter {
            if f == id {
                ev(trace, format!("apply-item:{}", id));
                break;
            }
        }
    }
}

// ---- 0055e860: broadcast apply with active clear ----

pub fn broadcast_apply(items: &[Option<u32>], trace: &mut Trace) -> Vec<bool> {
    let mut active = vec![true; items.len()];
    for (i, item) in items.iter().enumerate() {
        if let Some(id) = item {
            ev(trace, format!("apply:{}", id));
            active[i] = false;
        }
    }
    active
}

// ---- 005452e0: sign-flag enable load ----

pub fn load_enable(file_flags: u32, enabled: &mut bool, trace: &mut Trace) {
    ev(trace, "base-load".into());
    if file_flags & 0x8000_0000 != 0 {
        *enabled = true;
    }
}

// ---- 00546480: payload delivery to a receiver ----

pub fn deliver_payload(has_payload: bool, trace: &mut Trace) {
    if has_payload {
        ev(trace, "receiver-vtable-call".into());
        ev(trace, "receiver-finish:0".into());
    }
}

// ---- 0054a880: type 0x2B flag predicate ----

/// For type 0x2B only: when neither flag bit 4 nor flag bit 0 is set the
/// result is false; every other type is true outright.
pub fn type_2b_predicate(record_type: u8, flags: u32) -> bool {
    if record_type == 0x2b {
        if ((flags >> 4) as u8) & 1 == 0 && (flags as u8) & 1 == 0 {
            return false;
        }
    }
    true
}

// ---- 0054bf80: byte-truncated predicate forward ----

pub fn truncated_predicate(value: u32, callee_result: bool) -> bool {
    if value as u16 == 0xff {
        return false;
    }
    callee_result
}

// ---- 0054e930: change-flag size with small bonus ----

pub fn change_size_small(flags: u32, base_size: u32) -> u32 {
    let mut result = base_size;
    if flags & 0x200 != 0 {
        result += 3;
    }
    result
}

// ---- 0055e830: kind search in a node list ----

pub fn find_by_kind(items: &[Option<(u32, u8)>], kind: u8) -> Option<u32> {
    for item in items {
        if let Some((id, k)) = item {
            if *k == kind {
                return Some(*id);
            }
        }
    }
    None
}

// ---- 00540060: formatted error raise ----

/// Format the message into a 260-byte buffer first; a set global log flag
/// forwards the buffer to the logger; then the state value is zeroed and
/// the object error flag set, in that order.
pub fn raise_formatted_error(
    formatted: &str,
    log_flag: bool,
    state_value: &mut i32,
    error: &mut bool,
    trace: &mut Trace,
) {
    if log_flag {
        ev(trace, format!("log:{}", formatted));
    }
    *state_value = 0;
    *error = true;
}

// ---- 00541540: cast-gated data copy ----

/// Cast the input; on success run the base load on the *original* input,
/// then copy the source's nine-dword data block over this data block.
pub fn cast_gated_copy(
    cast_source: Option<[u32; 9]>,
    data: &mut [u32; 9],
    trace: &mut Trace,
) {
    if let Some(source) = cast_source {
        ev(trace, "base-load".into());
        *data = source;
    }
}

// ---- 005438e0: two-chunk value write ----

/// Read the flag byte through the virtual getter, write it under the
/// first chunk tag, then write the float value under the second tag.
pub fn write_two_chunks(flag_byte: u8, value: f32, trace: &mut Trace) {
    ev(trace, format!("chunk:EFPF:{}", flag_byte));
    ev(trace, format!("chunk:EFPD:{}", value));
}

// ---- 0054b840: weapon-type range predicate ----

pub fn type_in_weapon_range(type_byte: u8) -> bool {
    matches!(type_byte as u32, 0x5c | 0x5d | 0x5e | 0x5f | 0x60)
}

// ---- 0054ba50: strict-bounds value store ----

/// Guard is `index < count` (strict) plus a non-null entries pointer.
pub fn store_value_strict(entries: Option<&mut [i32]>, count: u32, index: u32, value: i32) {
    if index < count {
        if let Some(table) = entries {
            table[index as usize] = value;
        }
    }
}

// ---- 0054dbf0: dual virtual sample sum ----

/// The first getter is called before the second despite its later table
/// slot; the result is the float truncation of second + first.
pub fn dual_sample(first: f64, second: f64) -> f32 {
    (second + first) as f32
}

// ---- 00552ca0: array element removal with relink ----

pub struct LinkedArray {
    pub data: Vec<Option<u32>>,
    pub size: u32,
    pub effective: u32,
    pub previous: Vec<Option<u32>>,
}

/// Element fetch goes through an array-get plus cast seam (ids here are
/// the surviving element ids). Removal: fetch next (index+1) and previous
/// (index-1, wrapping) first; a present next gets its previous pointer
/// overwritten; then the slot removal runs and a refresh callee follows.
pub fn remove_linked(
    array: &mut LinkedArray,
    index: u32,
    cast_of: &dyn Fn(u32) -> Option<u32>,
    trace: &mut Trace,
) {
    let next = cast_of(index.wrapping_add(1));
    let previous = cast_of(index.wrapping_sub(1));
    if let Some(next_id) = next {
        let pos = array
            .data
            .iter()
            .position(|d| *d == Some(next_id))
            .unwrap_or(0);
        if pos < array.previous.len() {
            array.previous[pos] = previous;
        }
    }
    if index < array.size {
        let old = array.data[index as usize];
        array.data[index as usize] = None;
        if old.is_some() {
            array.effective -= 1;
        }
        if index == array.size - 1 {
            array.size -= 1;
        }
    }
    ev(trace, "array-refresh".into());
}

// ---- 00552f90: global-gated part refresh ----

/// Four conditions AND-ed in canon order gate an extra refresh call; the
/// part call afterwards is unconditional.
pub fn gated_part_refresh(
    global_a: bool,
    global_b_clear: bool,
    context_byte: bool,
    is_set: bool,
    trace: &mut Trace,
) {
    if global_a && global_b_clear && context_byte && is_set {
        ev(trace, "refresh".into());
    }
    ev(trace, "part-call".into());
}

// ---- 0055c710: notify toggle with wide flag mask ----

pub fn toggle_notify(enable: bool, flags: &mut u8, trace: &mut Trace) {
    if enable {
        if *flags & 0x42 == 0 {
            *flags |= 0x42;
            ev(trace, "notify:2".into());
            ev(trace, "register".into());
        }
    } else if *flags & 0x40 != 0 {
        *flags &= 0xbf;
        ev(trace, "notify:2".into());
    }
}

// ---- 0055da00: action-sequence match validation ----

pub struct MatchAction {
    pub id: u32,
    pub accepts: bool,
}

pub struct MatchGroup {
    pub kind: u32,
    pub actions: Vec<Option<MatchAction>>,
}

/// The expected sequence is consumed in order. For each container group
/// of kind 1 that also appears in the allowed list, its actions are
/// tested in order; an accepting action must equal the current expected
/// entry, which is then consumed. At the end, any leftover expected entry
/// (a node with a successor or a payload) fails the match. A null
/// expected list skips all checks and succeeds.
pub fn validate_sequence(
    expected: Option<&[Option<u32>]>,
    groups: &[MatchGroup],
    allowed_group_indexes: &[usize],
) -> bool {
    let expected = match expected {
        None => return true,
        Some(e) => e,
    };
    let mut cursor = 0usize;
    for (gi, group) in groups.iter().enumerate() {
        if group.kind == 1 && allowed_group_indexes.contains(&gi) {
            for item in &group.actions {
                if let Some(action) = item {
                    if action.accepts {
                        if cursor >= expected.len() || expected[cursor] != Some(action.id) {
                            return false;
                        }
                        cursor += 1;
                    }
                }
            }
        }
    }
    if cursor < expected.len() && (cursor + 1 < expected.len() || expected[cursor].is_some()) {
        return false;
    }
    true
}

// ---- 00542aa0: body-part slot install ----

/// Null part does nothing. The part's limb index must lie in [0, 15): an
/// occupied slot logs the "already in use" message and its old part is
/// deleted before the new part is stored; an out-of-range index logs the
/// "invalid index" message and stores nothing.
pub fn install_body_part(
    slots: &mut [Option<u32>; 15],
    part: Option<(u32, i32)>,
    trace: &mut Trace,
) {
    let (part_id, index) = match part {
        None => return,
        Some(p) => p,
    };
    if index >= 0 && index < 15 {
        if slots[index as usize].is_some() {
            ev(trace, format!("log:already-in-use:{}", index));
            ev(trace, format!("delete-part:{}", slots[index as usize].unwrap()));
        }
        slots[index as usize] = Some(part_id);
    } else {
        ev(trace, format!("log:invalid-index:{}", index));
    }
}

// ---- 0054bf00: action-group classification ----

/// Byte-truncated group: 255 fails; groups 74..=79 pass directly;
/// otherwise the table's first column for the group must be in 5..=9.
pub fn group_is_action(table_first_column: &[u32; 256], group: u16) -> bool {
    let kind = group as u8;
    if kind == 255 {
        return false;
    }
    match kind {
        74 | 75 | 76 | 77 | 78 | 79 => return true,
        _ => {}
    }
    let action = table_first_column[kind as usize];
    matches!(action, 5 | 6 | 7 | 8 | 9)
}

// ---- 0054e830: special-entry value dispatch ----

/// A special entry (flag bit 10) delegates to the owner's byte-value
/// computation; index 56 reads through the leaf getter; every other index
/// goes to the base value callee.
pub fn dispatch_value(
    special: bool,
    index: u32,
    owner_value: u32,
    base_value: u32,
    leaf_value: u32,
) -> u32 {
    if special {
        return owner_value;
    }
    if index != 56 {
        return base_value;
    }
    leaf_value
}

// ---- 005544e0: lookup-miss report ----

/// Reports whether the CRT compare callee found nothing (returned 0).
pub fn lookup_found_nothing(compare_result: i32) -> bool {
    compare_result == 0
}

// ---- 005556c0: current-value holder replacement ----

pub struct ValueHolder {
    pub current_id: Option<u32>,
    pub alternate_id: Option<u32>,
    pub cached: f32,
    pub flag_events: Vec<String>,
}

fn current_value(
    holder: &ValueHolder,
    values_of: &dyn Fn(u32) -> [f32; 2],
    predicate_index: u32,
) -> f32 {
    if let Some(id) = holder.current_id {
        if predicate_index <= 1 {
            return values_of(id)[predicate_index as usize];
        }
    }
    0.0
}

/// Replacement protocol, in canon order: skip when identical. Snapshot
/// the current value; if the cache equals it, mark changed. Install the
/// replacement. If the alternate equals the replacement, clear it and
/// clear the flag; else set the flag and, when the alternate is empty,
/// park the old value there. A changed mark refreshes the cache from
/// the new current value. A non-null finalizer is invoked last.
pub fn replace_current_value(
    holder: &mut ValueHolder,
    replacement: Option<u32>,
    has_finalizer: bool,
    values_of: &dyn Fn(u32) -> [f32; 2],
    predicate_index: u32,
    trace: &mut Trace,
) {
    let old = holder.current_id;
    if replacement == old {
        return;
    }
    let mut changed = false;
    let prior = current_value(holder, values_of, predicate_index);
    if holder.cached == prior {
        changed = true;
    }
    holder.current_id = replacement;
    if holder.alternate_id == replacement {
        holder.alternate_id = None;
        holder.flag_events.push("clear:0x2000000".into());
    } else {
        holder.flag_events.push("set:0x2000000".into());
        if holder.alternate_id.is_none() {
            holder.alternate_id = old;
        }
    }
    if changed {
        holder.cached = current_value(holder, values_of, predicate_index);
    }
    if has_finalizer {
        ev(trace, "finalize".into());
    }
}

// ---- 005436c0: gated value scaling ----

pub fn gated_scale(gate_ok: bool, out_value: f32, factor: f32) -> f32 {
    if gate_ok {
        return out_value * factor;
    }
    out_value
}

// ---- 00545210: player-only item use ----

/// The actor is cast first (result unused). Only the global player actor
/// proceeds: fetch the item base; a present base whose use-check fails
/// branches on kind — kind 8 finishes early only when its special flag
/// is set, other kinds consult a float state probe (states 2 and 4
/// finish early); otherwise the player performs the use action. The
/// finish always notifies the player, resets the item and returns true.
#[allow(clippy::too_many_arguments)]
pub fn player_item_use(
    is_player: bool,
    base: Option<(u8, bool)>,
    use_check_passes: bool,
    probe_state: i32,
    trace: &mut Trace,
) -> bool {
    ev(trace, "cast-actor".into());
    if !is_player {
        return false;
    }
    if let Some((kind, special)) = base {
        if !use_check_passes {
            let mut finish = false;
            if kind == 8 {
                if special {
                    finish = true;
                }
            } else {
                ev(trace, "probe-state:23".into());
                if probe_state == 2 || probe_state == 4 {
                    finish = true;
                }
            }
            if !finish {
                ev(trace, "player-use".into());
            }
        }
    }
    ev(trace, "player-notify:1".into());
    ev(trace, "item-reset".into());
    true
}

// ---- 0054a500: per-list purge ----

pub struct PurgeNode {
    pub item: Option<u32>,
    pub next: Option<usize>,
}

fn purge_is_empty(nodes: &[PurgeNode], idx: usize) -> bool {
    nodes[idx].next.is_none() && nodes[idx].item.is_none()
}

/// Purge one of the twelve lists. The purge loop runs only for indices
/// 0..=11: it frees each node's item, then repeatedly absorbs the next
/// node (destroying and freeing it) until an empty node stops the loop,
/// clearing the tail item instead when no next exists. Afterwards the
/// head node itself is destroyed and freed and the slot is nulled; for
/// an out-of-range index canon reads past the array (undefined
/// behaviour), which the draft records instead of reproducing.
pub fn purge_list(
    lists: &mut [Option<usize>; 12],
    nodes: &mut Vec<PurgeNode>,
    index: u32,
    trace: &mut Trace,
) {
    if index > 11 {
        ev(trace, "oob-read-not-reproduced".into());
        return;
    }
    let head = lists[index as usize];
    if let Some(mut node_idx) = head {
        loop {
            if purge_is_empty(nodes, node_idx) {
                break;
            }
            if let Some(item) = nodes[node_idx].item {
                ev(trace, format!("heap-free-item:{}", item));
            }
            match nodes[node_idx].next {
                Some(next_idx) => {
                    nodes[node_idx].next = nodes[next_idx].next;
                    nodes[node_idx].item = nodes[next_idx].item;
                    nodes[next_idx].next = None;
                    ev(trace, format!("destroy-node:{}", next_idx));
                    ev(trace, format!("heap-free-node:{}", next_idx));
                }
                None => {
                    nodes[node_idx].item = None;
                }
            }
            let _ = &mut node_idx;
        }
    }
    if let Some(node_idx) = lists[index as usize] {
        ev(trace, format!("destroy-node:{}", node_idx));
        ev(trace, format!("heap-free-node:{}", node_idx));
    }
    lists[index as usize] = None;
}
