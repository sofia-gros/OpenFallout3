//! Iterator search, land save, seen-data update (interior/exterior core).
use crate::reatk_b1_4c0000d::{push, Ev};

/// One map entry for the 0x004c0600 search model.
#[derive(Clone, Copy)]
pub struct SearchRef {
    pub disabled: bool, pub deleted: bool, pub excluded: bool, pub special: bool,
    pub flag25: bool, pub form_type: u8, pub base_id: i32, pub dead: bool,
    pub has_entries: bool, pub container_gate: bool,
}

/// 0x004c0600: loaded-reference search. The iterator state machine is
/// modelled directly: while a map is active, pending inventory entries
/// are drained first (filter match by object, else form-type match,
/// plus the entry gate), yielding (ref, entry). Map selection advances
/// through stages: stage 0 selects containers when find-flag 1; stage 1
/// selects actors when find-flags & 6; stage 2 ends the search. Refs
/// are filtered in body order (disabled/deleted, excluded/special,
/// flag25 without flag 8). Direct mode (stage 0 map) yields matching
/// refs with no entry. Inventory mode applies the actor dead/alive
/// split when exactly one of flags 2/4 is set, the 0x1b container gate,
/// then takes the ref's entries as the pending drain target.
/// Maps: 0 = general, 1 = containers, 2 = actors.
#[allow(clippy::too_many_arguments)]
pub fn search_next(ev: &mut Ev, maps: &[Vec<SearchRef>; 3], stage: &mut u32,
                   map_sel: &mut Option<usize>, pos: &mut usize,
                   pending: &mut Option<(usize, Vec<(i32, u8, bool)>, usize)>,
                   filter: Option<i32>, form_type: u8, find_flags: u32)
                   -> Option<(usize, Option<i32>)> {
    loop {
        if let Some((owner, entries, idx)) = pending {
            while *idx < entries.len() {
                let (obj, oty, gate) = entries[*idx];
                *idx += 1;
                let matched = match filter { Some(f) => obj == f, None => oty == form_type };
                if !matched { continue; }
                if !gate { continue; }
                let owner = *owner;
                return Some((owner, Some(obj)));
            }
            *pending = None;
        }
        if map_sel.is_none() {
            loop {
                match *stage {
                    0 => { if find_flags & 1 != 0 { *map_sel = Some(1); } }
                    1 => { if find_flags & 6 != 0 { *map_sel = Some(2); } }
                    2 => { *map_sel = None; return None; }
                    _ => { return None; }
                }
                *stage += 1;
                if map_sel.is_some() { *pos = 0; break; }
            }
        }
        let m = map_sel.unwrap();
        let search_inv = *stage > 0;
        let specific = m != 0;
        let mut advanced = false;
        while *pos < maps[m].len() {
            let r = maps[m][*pos];
            let ref_idx = *pos;
            *pos += 1;
            if r.disabled || r.deleted { continue; }
            if r.excluded || r.special { continue; }
            if r.flag25 && find_flags & 8 == 0 { continue; }
            if !search_inv {
                if let Some(f) = filter { if f != r.base_id { continue; } }
                else if !specific && form_type != r.form_type { continue; }
                push(ev, format!("yield:{ref_idx}"));
                return Some((ref_idx, None));
            }
            if m == 2 {
                let allow_actors = find_flags & 2 != 0;
                let allow_corpses = find_flags & 4 != 0;
                if allow_actors != allow_corpses && r.dead == !allow_actors { continue; }
            } else if r.form_type == 0x1b && !r.container_gate { continue; }
            if r.has_entries {
                *pending = Some((ref_idx, Vec::new(), 0));
                advanced = true;
                break;
            }
        }
        if !advanced && pending.is_none() {
            if *pos >= maps[m].len() { *map_sel = None; }
        }
        if map_sel.is_none() && pending.is_none() { continue; }
        if pending.is_some() { continue; }
        if *pos >= maps[m].len() { *map_sel = None; }
    }
}

/// Land-save chunk plan from 0x004d2320: returns the ordered chunk tags
/// the body writes for the given flag set. The header chunk 0x41544144
/// (4 bytes) always follows the begin seams when any of flags 1/2/4 is
/// present (the early return requires flags & 7 != 0 and the data gate
/// for flags without bit 3). Flag 1 adds 0x4c4d4e56 (0xcc3 bytes) and
/// 0x54474856 (0x448); flag 2 adds 0x524c4356 (0xcc3); flag 4 adds per
/// quad the base-texture chunk 0x54585442 and per layer 0x54585441 plus
/// weight chunk 0x54585456 when weights exist.
pub fn save_chunks(flags: u32, has_data: bool, base_tex: [bool; 4],
                   layers: [[bool; 6]; 4], weights_exist: [[bool; 6]; 4]) -> Vec<u32> {
    let mut out = Vec::new();
    if flags & 7 == 0 { return out; }
    if flags & 8 == 0 && !has_data { return out; }
    out.push(0x41544144);
    if flags & 1 != 0 { out.push(0x4c4d4e56); out.push(0x54474856); }
    if flags & 2 != 0 { out.push(0x524c4356); }
    if flags & 4 != 0 {
        for w in 0..4 {
            if base_tex[w] { out.push(0x54585442); }
            for u in 0..6 {
                if layers[w][u] {
                    out.push(0x54585441);
                    if weights_exist[w][u] { out.push(0x54585456); }
                }
            }
        }
    }
    out
}

/// Weight-record collection from 0x004d2320: for one quad/layer, the
/// (percent, vertex) pairs with percent > 0, in vertex order, only when
/// the weights table exists.
pub fn collect_weights(exists: bool, percents: &[f32; 289]) -> Vec<(f32, u16)> {
    let mut out = Vec::new();
    if exists {
        for (i, p) in percents.iter().enumerate() {
            if *p > 0.0 { out.push((*p, i as u16)); }
        }
    }
    out
}

/// 0x004d4fe0: attach a ref's node. Guards: owner, argument, and the
/// argument's node must exist. When the argument's base marker is 0x1e,
/// the node id is forwarded to the map seam and the function returns.
/// Otherwise the node is detached globally and refreshed, the data
/// object falls back to the global player's data (returning when that
/// is also missing), its root must exist, the property seam (slot 2),
/// the attach seam, and the final map insert run in order.
pub fn attach_node(ev: &mut Ev, has_owner: bool, has_arg: bool, has_node: bool,
                   marker: u8, data_from_arg: bool, data_from_global: bool,
                   has_root: bool) {
    if !has_owner { return; }
    if !has_arg { return; }
    if !has_node { return; }
    if marker == 0x1e { push(ev, "map_insert_node_id".into()); return; }
    push(ev, "detach_global".into());
    push(ev, "refresh_node".into());
    if !data_from_arg && !data_from_global { return; }
    if !has_root { return; }
    push(ev, "property_slot:2".into());
    push(ev, "attach".into());
    push(ev, "map_insert".into());
}
