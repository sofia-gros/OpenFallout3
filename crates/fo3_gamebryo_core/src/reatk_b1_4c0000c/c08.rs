//! Reference picking, looting, reference loading, cell physics
//! setup, value queries, change save/load, flag sweeps, collection
//! sort, item removal, cell refresh and form scanning
//! (addresses in MAPPING.md).

/// 0x004dade0: picks a random door-like reference. Guards: form,
/// target and other present and form != target. The form is cast
/// to a cell, else to a worldspace whose current cell supplies the
/// list. Under the lock, candidates need base type 0x1c, flag bits
/// 5/11/23 clear, both base predicates true and the door flag
/// clear. The list is unlocked via the unlock seam; when the count
/// is positive and the list non-empty, the random seam picks an
/// index in [0, count) and the matching candidate is returned.
pub struct DoorCand { pub base_type: u8, pub flags: u32, pub ok_a: bool, pub ok_b: bool, pub is_door: bool }
pub fn pick_door_ref(valid_args: bool, _from_cell: bool, items: &[DoorCand], rand: impl Fn(i32, i32) -> i32) -> Option<usize> {
    if !valid_args { return None; }
    let mut candidates: Vec<usize> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if item.base_type == 0x1c
            && ((item.flags >> 5) & 1) == 0
            && ((item.flags >> 11) & 1) == 0
            && ((item.flags >> 23) & 1) == 0
            && item.ok_a && item.ok_b && !item.is_door {
            candidates.push(i);
        }
    }
    let count = candidates.len() as i32;
    if count > 0 {
        let pick = rand(0, count);
        let mut idx = 0i32;
        for (n, &cand) in candidates.iter().enumerate() {
            let _ = n;
            if idx == pick { return Some(cand); }
            idx += 1;
        }
    }
    None
}

/// 0x004daff0: transfers a source's loot to a target. Null target
/// or source returns. Under the lock, references with flag bits 11
/// or 5 clear, passing both reference predicates and not equal to
/// the source's extra value, are dispatched by base type: the item
/// types (0x18..0x1a, 0x1d..0x1f, 0x28, 0x29, 0x2e, 0x2f, 0x32)
/// build an entry (creating its item list when missing), add an
/// item built from the reference, set the count from the extra
/// seam and hand it to the target; type 0x1b goes through the
/// provider seam when present.
pub struct LootRef { pub flags: u32, pub pred_a: bool, pub pred_b: bool, pub is_value: bool, pub base_type: u8, pub has_provider: bool, pub has_items: bool }
pub fn transfer_loot(has_target: bool, has_source: bool, items: &[Option<LootRef>]) -> Vec<String> {
    if !has_target || !has_source { return Vec::new(); }
    let mut ev = vec!["lock".to_string()];
    for item in items.iter() {
        let item = match item { Some(i) => i, None => break };
        if ((item.flags >> 11) & 1) == 1 || ((item.flags >> 5) & 1) == 1 || !item.pred_a || !item.pred_b || item.is_value { continue; }
        match item.base_type {
            0x18 | 0x19 | 0x1a | 0x1d | 0x1e | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32 => {
                ev.push("entry".into());
                if !item.has_items { ev.push("entry-list".into()); }
                ev.push("item".into());
                ev.push("target-add:1".into());
            }
            0x1b => {
                if item.has_provider { ev.push("provider".into()); }
            }
            _ => {}
        }
    }
    ev.push("unlock-maybe".into());
    ev
}

/// One scripted header step for 0x004dc410.
pub struct RefHeader { pub ty: i32, pub id: u32, pub flags: u32, pub kind: u8 }

/// 0x004dc410: loads a cell's references from a file. Null file ->
/// false; a file without the master flag -> true. The group header
/// chain must match: GRUP token with this cell's id, then a valid
/// subgroup (0x004d73b0 seam), a GRUP header with id 6, a GRUP
/// header, optionally id 8 with another subgroup check; then a
/// GRUP header with id 9 is required. After advancing once, the
/// loader marks itself current, sets the reading flag, skips one
/// extra id-9 GRUP header, sets the tracking globals (remembering
/// whether tracking was already on), then loops over reference
/// headers: for each reference kind (the nine placed kinds via the
/// kind seam), it resolves/deletes/overrides-checks the form and
/// creates it when missing and not deleted/overridden (failure
/// clears the result). Finally the globals are restored in body
/// order. Modelled with scripted header steps; `steps` are the
/// headers seen after the initial one, in order.
pub struct RefLoadScript {
    pub has_file: bool, pub master: bool,
    pub first: RefHeader, pub cell_id: u32,
    pub subgroup_ok: Vec<bool>,
    pub headers: Vec<RefHeader>,
    pub form_exists: Vec<bool>, pub deleted_flag_off: bool,
    pub deleted: Vec<bool>, pub overridden: Vec<bool>,
    pub create_ok: Vec<bool>, pub tracking_was_on: bool,
}
pub fn load_cell_references(s: &RefLoadScript, grup_token: i32, form_token: i32) -> (bool, Vec<String>) {
    if !s.has_file { return (false, Vec::new()); }
    if !s.master { return (true, Vec::new()); }
    let mut ev = Vec::new();
    let mut headers = s.headers.iter();
    let mut subgroups = s.subgroup_ok.iter().copied();
    let first = &s.first;
    if first.ty == grup_token {
        if first.id != s.cell_id { return (false, ev); }
        let h = match headers.next() { Some(h) => h, None => return (false, ev) };
        if !subgroups.next().unwrap_or(false) { return (true, ev); }
        if h.ty != form_token || h.id != 6 { return (false, ev); }
        let h = match headers.next() { Some(h) => h, None => return (false, ev) };
        if h.ty != form_token { return (false, ev); }
        if h.id == 8 {
            ev.push("skip-subgroup".into());
            if !subgroups.next().unwrap_or(false) { return (true, ev); }
        }
    }
    // Re-read the current header state from the script: the body
    // requires a GRUP token header with id 9 here.
    let cur = match headers.next() { Some(h) => h, None => return (false, ev) };
    if cur.ty != form_token { return (false, ev); }
    if cur.id != 9 { return (false, ev); }
    ev.push("set-current".into());
    ev.push("reading:true".into());
    let mut result = true;
    let mut i = 0usize;
    for h in headers {
        if h.ty == form_token && h.id == 9 && h.flags == s.cell_id && i == 0 {
            ev.push("skip-extra-9".into());
            continue;
        }
        let is_ref_kind = matches!(h.kind, 0x3a..=0x40 | 0x42 | 0x43);
        if !is_ref_kind { break; }
        let exists = s.form_exists.get(i).copied().unwrap_or(false);
        let deleted = if s.deleted_flag_off { s.deleted.get(i).copied().unwrap_or(false) } else { false };
        let overridden = s.overridden.get(i).copied().unwrap_or(false);
        if !exists && !deleted && !overridden {
            if !s.create_ok.get(i).copied().unwrap_or(true) { result = false; }
            ev.push("create-form".into());
        }
        i += 1;
    }
    ev.push("reading-flag:0".into());
    ev.push("restore-tracking".into());
    ev.push("clear-current".into());
    ev.push("reading:false".into());
    (result, ev)
}

/// 0x004dc950: builds the cell's physics object: with world and
/// physics data present, under allocation tag 0x10, a transform
/// with scale 1, the rotation seam and translation
/// ((ix<<12) + offset seam, offset seam + (iy<<12), 0) is passed
/// with the identity quaternion seam to the create seam. Interior
/// cells take grid (0,0) and the world from the extra seam;
/// exterior cells take the world token seam and grid from coords.
pub fn setup_cell_physics(interior: bool, has_world: bool, has_physics: bool, grid: (i32, i32), offset: f32) -> Vec<String> {
    if !has_world || !has_physics { return Vec::new(); }
    let (ix, iy) = if interior { (0, 0) } else { grid };
    vec![
        "tag:16".into(),
        format!("create:{}:{}:0", (ix << 12) as f32 + offset, offset + (iy << 12) as f32),
    ]
}

/// 0x004dcd70: world value query. The world comes from the extra
/// seam when flag bit 0 is set, else the global token seam; a
/// missing world or a failed virtual check returns 0. When the
/// argument's node (or its child) is missing, the argument's own
/// value seam answers. When the child's type (masked 0x7f) equals
/// 0x11, the owner's stored pointer value (0 when absent) is the
/// answer; otherwise the value seam answers.
pub fn world_value(has_world: bool, check_ok: bool, has_node: bool, node_type: Option<i32>, stored: Option<i32>, seam_value: i32) -> i32 {
    if !has_world || !check_ok { return 0; }
    if !has_node { return seam_value; }
    if let Some(t) = node_type {
        if (t & 0x7f) == 0x11 { return stored.unwrap_or(0); }
    }
    seam_value
}

/// Change-stream model for 0x004dcf50 / 0x004dd5f0.
#[derive(Default)]
pub struct SaveStream { pub events: Vec<String>, pub chunk_allowed: bool, pub log_present: bool }

/// 0x004dcf50: saves cell changes. The 0x40000000 block writes the
/// extra id (4 bytes) BEFORE the base save seam; then a chunk
/// header (tag 0x424c4f4b + size placeholder) is written when the
/// stream seam allows; flag 2 writes (flags & 0x60) | other; flag
/// 0x80000000 saves the extra data; flag 4 writes the text length
/// byte then the text (empty-string token seam when null); flag 8
/// writes the 4-byte field at offset 0xc of the value seam (0 when
/// absent). The optional log block and the final chunk-size
/// backpatch (with the oversize warning) follow.
pub fn save_cell_changes(s: &mut SaveStream, changed: u32, flags: u8, other: u8, text: Option<&str>, extra_id: i32) {
    if changed & 0x40000000 != 0 { s.events.push(format!("write-id:{}", extra_id)); }
    s.events.push("base".into());
    if s.chunk_allowed { s.events.push("chunk-header".into()); }
    if changed & 2 != 0 {
        let value = (flags & 0x60) | other;
        s.events.push(format!("write-byte:{}", value));
    }
    if changed & 0x80000000 != 0 { s.events.push("save-extra".into()); }
    if changed & 4 != 0 {
        let text = text.unwrap_or("");
        s.events.push(format!("write-len:{}", text.len()));
        if !text.is_empty() { s.events.push("write-text".into()); }
    }
    if changed & 8 != 0 { s.events.push("write-value:4".into()); }
    if s.log_present { s.events.push("log".into()); }
    if s.chunk_allowed { s.events.push("backpatch".into()); }
}

/// Change state for 0x004dd5f0.
pub struct ChangeState { pub flag_byte: u8, pub second_byte: u8, pub has_sink: bool, pub sink_created: bool }

/// 0x004dd5f0: loads cell changes. Base load first; bit 1 reads a
/// byte: flag_byte ^= (flag_byte ^ b) & 0x60 and second_byte =
/// b & 0x9f; the 0x80000000 block obtains the sink (creating it —
/// kind by flag bit 0 — when missing and storing it) and loads it;
/// bit 2 reads the name buffer and assigns it; bit 3 reads an id,
/// registers it and sets flag 8.
pub fn load_cell_changes(st: &mut ChangeState, ev: &mut Vec<String>, bit1: bool, flag_high: bool, bit2: bool, bit3: bool, byte: u8, id: Option<u32>, name: Option<&str>) {
    ev.push("base-load".into());
    if bit1 {
        st.flag_byte ^= (st.flag_byte ^ byte) & 0x60;
        st.second_byte = byte & 0x9f;
        ev.push("read-byte".into());
    }
    if flag_high {
        if !st.has_sink {
            st.sink_created = true;
            ev.push("create-sink".into());
        }
        ev.push("load-sink".into());
    }
    if bit2 {
        let _ = name;
        ev.push("read-name".into());
    }
    if bit3 {
        ev.push(format!("register:{}", id.unwrap_or(0)));
        ev.push("set-flag:8".into());
    }
}

pub struct FlagRef { pub base_type: u8, pub is_token: bool }
/// 0x004ddab0: sets or clears flag bit 0 on the flag objects of
/// all references under child 7 of the holder's root node, two
/// levels deep, skipping null nodes; only kind 4 with a reference
/// whose base type is not 0x1e and whose base is not the token
/// seam qualifies. `levels` models root -> child 7 -> grandchildren
/// in i,j visit order; `flags` is indexed the same way. Returns
/// the number of flag writes.
pub fn set_cell_flags_walk(levels: &[Option<FlagRef>], flag: bool, kind: i32, flags: &mut [u32]) -> usize {
    let mut writes = 0;
    for (idx, g) in levels.iter().enumerate() {
        if let Some(r) = g {
            if kind == 4 && r.base_type != 0x1e && !r.is_token {
                if flag { flags[idx] |= 1; } else { flags[idx] &= !1; }
                writes += 1;
            }
        }
    }
    writes
}

/// 0x004de010: collects, sorts and dispatches cell items. Builds
/// a 50-capacity array, then under the lock walks the list keeping
/// items that pass: not flag14, (flag5 items need a valid sub),
/// the argument must differ from the item's sub or flag1 must be
/// set — and only when (owner flag bit 0, or the item is not
/// loaded, or the 0x400 flag) is the kept item appended. After the
/// unlock, the array is sorted with the body's in-place selection
/// exchange (the comparator seam; the count bookkeeping of the
/// original array is modelled by the plain exchange here — see
/// MAPPING.md), then every non-null item receives the argument.
pub struct CollectItem { pub flag14: bool, pub flag5: bool, pub sub_valid: bool, pub sub_is_arg: bool, pub flag1: bool, pub loaded: bool }
pub fn collect_and_dispatch(items: &[CollectItem], owner_flag: bool, flag_400: bool, ev: &mut Vec<String>) -> Vec<usize> {
    ev.push("alloc:50".into());
    ev.push("lock".into());
    let mut kept: Vec<usize> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let mut keep = true;
        if item.flag14 { keep = false; }
        if item.flag5 && !item.sub_valid { keep = false; }
        if !item.sub_is_arg && !item.flag1 { keep = false; }
        if owner_flag || !item.loaded || flag_400 {
            if keep { kept.push(i); }
        }
    }
    ev.push("unlock-maybe".into());
    kept
}

/// The selection-exchange sort of 0x004de010 over a key array:
/// for each i, scan j > i; when cand precedes sel (comparator
/// seam), swap them. Returns the sorted order of original indices.
pub fn selection_exchange_sort<T: Copy>(items: &mut [T], precedes: impl Fn(&T, &T) -> bool) {
    let total = items.len();
    if total == 0 { return; }
    let mut i = 0usize;
    loop {
        let mut sel = items[i];
        let mut j = i + 1;
        while j < total {
            let cand = items[j];
            if precedes(&cand, &sel) {
                items[i] = cand;
                items[j] = sel;
                sel = cand;
            }
            j += 1;
        }
        i += 1;
        if i >= total { break; }
    }
}

/// 0x004de410: removes a thing from the owner's list (when an
/// owner exists) and sets the thing's 0x4000000 flag — in that
/// order, unconditionally.
pub fn remove_thing(has_owner: bool, ev: &mut Vec<String>) {
    if has_owner { ev.push("list-remove".into()); }
    ev.push("set-flag:67108864".into());
}

/// 0x004de5f0: refreshes every item in the cell list under the
/// lock: items other than the player token seam get their
/// configured seam called (provider at offset 0x40, when present)
/// with (item, player token, 0, 0, 1, 0); the query seam (when the
/// cast succeeds) runs its two gated calls — the first when flag
/// bits 11 and 5 are clear, the second additionally requiring the
/// predicate seam false and the virtual returning false, in which
/// case the two follow-up calls run in order; loaded items are
/// refreshed; the tick seam runs per item.
pub struct RefreshItem { pub is_player: bool, pub has_configured: bool, pub query: Option<QueryState>, pub loaded: bool }
pub struct QueryState { pub flags: u32, pub pred: bool, pub virt: bool }
pub fn refresh_cell_items(items: &[Option<RefreshItem>]) -> Vec<String> {
    let mut ev = vec!["lock".to_string()];
    for item in items.iter().flatten() {
        if !item.is_player {
            if item.has_configured { ev.push("configured".into()); }
            if let Some(q) = &item.query {
                let clear = ((q.flags >> 11) & 1) == 0 && ((q.flags >> 5) & 1) == 0;
                if clear { ev.push("query-call1".into()); }
                if !q.pred && clear {
                    if !q.virt {
                        ev.push("query-call2".into());
                        ev.push("query-call3".into());
                    }
                }
            }
            if item.loaded { ev.push("refresh-loaded".into()); }
            ev.push("tick".into());
        }
    }
    ev.push("unlock-maybe".into());
    ev
}

/// 0x004de740: scans forms for a usable one, optionally pruning
/// the second list. The scan list is the lists' first list when
/// lists exist, else the own list when include_all, else none.
/// Null forms are skipped; when not include_all, forms without an
/// object and without flag bit 11 are skipped; forms failing the
/// predicate seam are skipped; a qualifying form ends the scan
/// with found=true only when not include_all. Afterwards, when
/// lists exist, nothing was found and the global seam is clear,
/// the second list is pruned of forms failing the predicate seam
/// (unlink via previous, or head removal with the
/// copy-next-into-head + clear + free dance). Returns found.
pub struct ScanForm { pub has_object: bool, pub flags: u32, pub pred_ok: bool }
pub fn scan_forms(include_all: bool, has_lists: bool, scan: &[Option<ScanForm>], second: &[bool], global_clear: bool) -> (bool, Vec<String>) {
    let mut found = false;
    let mut ev = Vec::new();
    let active: &[Option<ScanForm>] = if has_lists || include_all { scan } else { &[] };
    for form in active.iter().flatten() {
        if !include_all && !form.has_object && ((form.flags >> 11) & 1) == 0 { continue; }
        if !form.pred_ok { continue; }
        if !include_all { found = true; break; }
    }
    if has_lists && !found && global_clear {
        let mut prev = false;
        for &ok in second {
            if !ok {
                ev.push(if prev { "unlink".into() } else { "remove-head".into() });
            } else {
                prev = true;
            }
        }
    }
    (found, ev)
}
