//! VV-112 batch B: small bodies, second group.

use crate::vv112_640000::common::{note, set_trait, Log};

// 00641b70: create a property from (unk110, string-table e05310, 0), set
// its count to the list allocation count, append it, then format a label
// from (e05308, prop text, list count) and set it as the prop text.
// All engine results are seam inputs.
pub fn owner_add_list_property(
    alloc_count: i32,
    list_count: i32,
    prop_text: &str,
    formatted: &str,
    log: &mut Log,
) {
    note(log, "create_property(unk110,str_e05310,0)".to_string());
    note(log, format!("prop.set_count({alloc_count})"));
    note(log, "list.add_tail(prop)".to_string());
    note(log, format!("format_label(str_e05308,{prop_text},{list_count})"));
    note(log, format!("prop.set_text({formatted})"));
}

// 00653070: idx = menu tile has global trait ? 5 : menu.m60;
// entry[idx].id = selected ? (int)selected tile trait 0xfac : -1;
// entry[idx].val = (int) tile trait resolved from string e04748.
pub fn menu_store_selected_entry(
    tile_has_trait: bool,
    menu_m60: usize,
    selected: Option<f32>,
    tile_trait: f32,
    entries: &mut [(i32, i32); 6],
    log: &mut Log,
) {
    let idx = if tile_has_trait { 5 } else { menu_m60 };
    entries[idx].0 = match selected {
        Some(v) => v as i32,
        None => -1,
    };
    note(log, "resolve_trait(str_e04748)".to_string());
    entries[idx].1 = tile_trait as i32;
}

// 00655040: tile trait (seam global id) = cond_result && req_level <=
// player rank ? seam constant A : seam constant B, update 1. The two
// float constants live in the binary data (values supplied as seam
// inputs, not proven in this lane).
pub fn perk_tile_state(
    cond_result: bool,
    req_level: i32,
    player_rank: i32,
    value_when_ok: f32,
    value_when_not: f32,
    trait_id: i64,
    log: &mut Log,
) {
    let v = if cond_result && req_level <= player_rank {
        value_when_ok
    } else {
        value_when_not
    };
    set_trait(log, "tile", trait_id, v, true);
}

// 00655bc0: close-out sequence, only when the global registry exists.
pub fn registry_close_out(registry_present: bool, gate_open: bool, log: &mut Log) {
    note(log, "call_00645a70()".to_string());
    if registry_present {
        note(log, "player_gate_reset()".to_string());
        note(log, "tasks_for_each(006550b0,0,2147483647)".to_string());
        if gate_open {
            note(log, "player.set_flag(true)".to_string());
        }
        note(log, "call_006854e0()".to_string());
        note(log, "call_006844f0()".to_string());
        set_trait(log, "registry.channel04", 0x1772, 1.0, true);
        note(log, "registry.refresh()".to_string());
        note(log, "registry_global=0".to_string());
    }
}

// 006563c0: select object when the gate seam passes and (object null or
// (object valid and object has the resolved trait)); then run the
// selection refresh seam and return true, else false.
pub fn list_try_select(
    gate: bool,
    object: Option<(bool, bool)>, // (valid, has trait)
    log: &mut Log,
) -> bool {
    let ok = gate
        && match object {
            None => true,
            Some((valid, has)) => valid && has,
        };
    if ok {
        note(log, "selected=object".to_string());
        note(log, "selection_refresh()".to_string());
        true
    } else {
        false
    }
}

// 00657fc0: guarded global update: conditional refresh(1), lock, table
// reset, 22 iterations of (clear i, set i) for i in 1..23, menu update,
// table commit, unlock.
pub fn global_table_refresh(flag: bool, log: &mut Log) {
    if flag {
        note(log, "refresh(1)".to_string());
    }
    note(log, "lock(critical)".to_string());
    note(log, "table.reset()".to_string());
    for i in 1..23 {
        note(log, format!("table.clear(false,{i})"));
        note(log, format!("table.set(true,{i})"));
    }
    note(log, "menu.update(0,0)".to_string());
    note(log, "table.commit()".to_string());
    note(log, "unlock(critical)".to_string());
}

// 00658af0: advance-to-end check. Returns false early when the global
// flag is set or flags&1, or the sub-object state is 1. Otherwise walks
// the node chain to its end, calls the advance seam, stamps time.
pub fn obj_try_advance(
    global_flag: bool,
    flags: u32,
    sub_state: Option<i32>,
    node_chain_len: usize,
    now: u32,
    time_field: &mut u32,
    log: &mut Log,
) -> bool {
    if !global_flag || (flags & 1) != 0 {
        return false;
    }
    if sub_state == Some(1) {
        return false;
    }
    note(log, format!("walk_nodes_to_end({node_chain_len})"));
    note(log, "advance(0)".to_string());
    *time_field = now;
    true
}

// 0065a870: when data present: value = (offset+value)/global_divisor,
// then value = (end-start)*value + start; apply to data, then notify
// the holder target with a zeroed local record (flag0 = 1).
pub fn owner_apply_scaled_value(
    data: Option<(f32, f32)>, // (start, end)
    offset: f32,
    value: f32,
    divisor: f64,
    log: &mut Log,
) {
    if let Some((start, end)) = data {
        // Canon: the divisor global is double; the float sum is divided
        // in double and rounded back to float before the second stage.
        let mut v = ((offset + value) as f64 / divisor) as f32;
        v = (end - start) * v + start;
        note(log, format!("data.apply({v},0)"));
        note(log, "holder_target.notify(local{{0,1,0,0,0,0}})".to_string());
    }
}

// 00648420: for each tile in the root list: set traits 0xfa3, 0xfa9 and
// the two string-resolved traits to 0.0 (update true). When mode != 5:
// free every allocation node data (the loop breaks on a last node with
// null data), then clear the allocation list.
pub fn reset_root_tiles(
    tiles: usize,
    mode: i32,
    alloc_nodes: &[(bool, bool)], // (has_next, has_data)
    log: &mut Log,
) {
    for _ in 0..tiles {
        set_trait(log, "tile", 0xfa3, 0.0, true);
        set_trait(log, "tile", 0xfa9, 0.0, true);
        note(log, "tile.set_trait(resolve(str_e05644),0,true)".to_string());
        note(log, "tile.set_trait(resolve(str_e05638),0,true)".to_string());
    }
    if mode != 5 {
        for &(has_next, has_data) in alloc_nodes {
            if !has_next && !has_data {
                break;
            }
            note(log, "heap_free(node.data)".to_string());
        }
        note(log, "allocations.clear()".to_string());
    }
}

// 00654ff0: key 0xb with tile48 trait 0xfaf true -> mode seam call,
// click handler (7, 0), handled = true.
pub fn menu_handle_key_b(key: i32, tile48_flag: bool, log: &mut Log) -> bool {
    let mut handled = false;
    if key == 0xb && tile48_flag {
        note(log, "set_mode(1)".to_string());
        note(log, "handle_click(7,0)".to_string());
        handled = true;
    }
    handled
}

// 00658760: when row < 3 and the table entry at the current cursor
// (indices[current], supplied as `index_value`) != 26: write the
// formatted label into tiles[row][1] (trait 0xfc4 text), the info name
// (or null) into tiles[row][0]; current += 1, wrapping 26 -> 0. The
// label/info arguments are the values looked up by that same table
// entry.
pub fn owner_fill_row(
    row: usize,
    current: &mut usize,
    index_value: i32,
    label: &str,
    info_name: Option<&str>,
    log: &mut Log,
) {
    if row < 3 && index_value != 26 {
        note(log, format!("tile[{row}][1].set_text(0xfc4,{label},true)"));
        note(log, format!("tile[{row}][0].set_text(0xfc4,{:?},true)", info_name));
        *current += 1;
        if *current == 26 {
            *current = 0;
        }
    }
}

// 00654dd0: when unk24 == 4 and the global mode is 0: build a notice
// through the manager seam (string e0603c, 0x121, 0), refresh it, then
// the global refresh seam with 0.
pub fn boot_notice(unk24: i32, global_mode: i32, log: &mut Log) {
    if unk24 == 4 && global_mode == 0 {
        note(log, "manager.create_notice(buf,str_e0603c,0x121,0)".to_string());
        note(log, "notice.refresh()".to_string());
        note(log, "global_refresh(0)".to_string());
    }
}

// 00657e50: walk the list; stop at a null object; apply flagged objects
// through their table (object, true). Then clear the list and reset the
// cursor to the (new) head.
pub fn owner_apply_flagged(objects: &[Option<bool>], log: &mut Log) {
    for obj in objects {
        match obj {
            None => break,
            Some(flagged) => {
                if *flagged {
                    note(log, "object.table_apply(object,true)".to_string());
                }
            }
        }
    }
    note(log, "list.clear()".to_string());
    note(log, "cursor=list.head()".to_string());
}

// 0065d8c0: when the global object exists: replace current with node,
// then follow the chain seam while it yields a next; changed flag is
// (previous != final current).
pub fn set_current_and_follow(
    present: bool,
    node: usize,
    follow: &[usize], // successive chain results; 0 ends
    current: &mut usize,
    changed: &mut bool,
) {
    if present {
        let prev = *current;
        *current = node;
        for &n in follow {
            if *current == 0 {
                break;
            }
            *current = n;
            if n == 0 {
                break;
            }
        }
        *changed = prev != *current;
    }
}

// 0065e2e0: when nothing selected, input present and input count <= 1:
// scan nodes; stop at null node/item; select the first item whose
// container check passes; loop while not selected.
pub fn scan_select_first(
    already_selected: bool,
    input: Option<&[(bool, bool)]>, // per node: (item present, container check passes); node list ends at slice end
    input_count: i32,
    log: &mut Log,
) -> bool {
    if already_selected {
        return true;
    }
    if let Some(nodes) = input {
        if input_count > 1 {
            return false;
        }
        for &(item_present, passes) in nodes {
            if !item_present {
                break;
            }
            if passes {
                note(log, "selected=item".to_string());
                return true;
            }
        }
    }
    false
}

// 006486f0: lock; when input and menu exist: stamp the global time,
// allocate an 8-byte queue node holding the input, classify by flags
// (64 -> kind 2, 2 -> kind 1, else kind 0 with a conditional forward),
// enqueue, unlock. The lock is taken before the null checks in canon.
pub fn enqueue_input(input: Option<u8>, menu_present: bool, now: u32, player_state: i32, log: &mut Log) {
    note(log, "lock(queue_cs)".to_string());
    if let (Some(flags), true) = (input, menu_present) {
        note(log, format!("global_time={now}"));
        note(log, "heap_alloc(8)".to_string());
        if flags & 64 != 0 {
            note(log, "node.kind=2".to_string());
            note(log, "player.dispatch(0)".to_string());
        } else if flags & 2 != 0 {
            note(log, "node.kind=1".to_string());
            note(log, "player.dispatch(0)".to_string());
        } else {
            note(log, "node.kind=0".to_string());
            if player_state == 0 {
                note(log, "player.dispatch(input)".to_string());
            }
        }
        note(log, "queue.enqueue(&node)".to_string());
        note(log, "unlock(queue_cs)".to_string());
    }
}

// 006487a0: when menu and text exist: lock, stamp time, allocate the
// record, copy text into the 260-byte field, store the two bytes,
// enqueue, unlock.
pub fn enqueue_message(text: Option<&str>, menu_present: bool, first: u8, second: u8, now: u32, log: &mut Log) {
    if menu_present && text.is_some() {
        note(log, "lock(msg_cs)".to_string());
        note(log, format!("global_time={now}"));
        note(log, "heap_alloc(record)".to_string());
        note(log, format!("strcpy_s(text,260,{})", text.unwrap()));
        note(log, format!("record.first={first};record.second={second}"));
        note(log, "queue.enqueue(&record)".to_string());
        note(log, "unlock(msg_cs)".to_string());
    }
}

// 00658960: with a TLS guard: default the model from the shifted flag
// byte when null; format "%s\%s" with "Textures" and the form name;
// resolve through the seam; release the old x124; x124 = model.x60;
// apply the resolved object to the model.
pub fn owner_load_model_texture(
    model_present: bool,
    flag_byte: u8,
    form_name: &str,
    has_x124: bool,
    model_x60: usize,
    x124: &mut usize,
    log: &mut Log,
) {
    note(log, "tls_guard()".to_string());
    if !model_present {
        let f = flag_byte >> 1;
        note(log, format!("model = ({} & 1) ? x104 : x108", f));
    }
    note(log, format!("format(\"%s\\%s\",Textures,{form_name})"));
    note(log, "resolve(path,&out,0,0)".to_string());
    if has_x124 {
        note(log, "release(x124)".to_string());
    }
    *x124 = model_x60;
    note(log, "model.apply(out)".to_string());
}

// 0065d600: optionally convert the point when conv present and
// unk70 == 0x1d; normalise by (min,max); out[2] = 0; for mode 0x1d
// rescale with 0.796875 / 0.1015625 on both axes.
pub fn map_normalise_point(
    conv_present: bool,
    unk70: i32,
    pt: (f32, f32),
    min: (f32, f32),
    max: (f32, f32),
    log: &mut Log,
) -> [f32; 3] {
    if conv_present && unk70 == 0x1d {
        note(log, "conv.convert(&pt,0)".to_string());
    }
    let rx = (pt.0 - min.0) / (max.0 - min.0);
    let mut out = [rx, (pt.1 - min.1) / (max.1 - min.1), 0.0];
    if unk70 == 0x1d {
        // Canon: 0.796875 / 0.1015625 are double literals; the float
        // operand is promoted, the multiply-add runs in double, and the
        // result is rounded once on assignment to the float output.
        out[0] = (rx as f64 * 0.796875 + 0.1015625) as f32;
        out[1] = (out[1] as f64 * 0.796875 + 0.1015625) as f32;
    }
    out
}

// 006456c0: value = player base (seam); multiplier starts 1.0 and is
// rewritten by the modifier seam (26, player, &multiplier); value *=
// multiplier; value *= amount; integer = (0 < value < 1) ? 1 : (int)
// value; print "%i" into tile[first] text trait 0xfc4, and the global
// string into tile[second].
pub fn show_modified_amount(amount: i32, base: f32, multiplier: f32, first: usize, second: usize, log: &mut Log) {
    let mut value = base;
    note(log, "modifier_apply(26,player,&multiplier)".to_string());
    value *= multiplier;
    value *= amount as f32;
    let integer = if value > 0.0 && value < 1.0 { 1 } else { value as i32 };
    note(log, format!("tile[{first}].set_text(0xfc4,{integer},1)"));
    note(log, format!("tile[{second}].set_text(0xfc4,global_str_f63324,1)"));
}

// 00646c00: free list nodes while node && (node.unk04 || node.unk00)
// (freeing node.unk00, advancing via unk04); clear the list; then zero
// trait 0xfa9 on props94, set text 0xfc4 = the 0xdc0cd8 string on
// props90, zero 0xfa9 on props90 and props8c; finally the sibling seam.
pub fn clear_list_and_reset_props(nodes: &[(usize, usize)], log: &mut Log) {
    for &(unk00, unk04) in nodes {
        if unk04 == 0 && unk00 == 0 {
            break;
        }
        note(log, format!("heap_free({unk00})"));
    }
    note(log, "list.clear()".to_string());
    set_trait(log, "props94", 0xfa9, 0.0, true);
    note(log, "props90.set_text(0xfc4,str_dc0cd8,1)".to_string());
    set_trait(log, "props90", 0xfa9, 0.0, true);
    set_trait(log, "props8c", 0xfa9, 0.0, true);
    note(log, "call_00645660()".to_string());
}

// 00649dc0: when menu, input, not busy, and unk228/unk224 are 0: scan
// input nodes; the loop breaks when a node has no next and no entry;
// for entries with lowFlags&1 and Second() false, forward the entry
// text (or the empty-string global) via the message seam (0, 1).
pub fn forward_input_messages(
    menu_present: bool,
    input_present: bool,
    busy: bool,
    unk228: i32,
    unk224: i32,
    nodes: &[(bool, Option<(u8, bool, Option<&str>)>)], // (has_next, entry(lowFlags, second, text))
    log: &mut Log,
) {
    if !(menu_present && input_present && !busy && unk228 == 0 && unk224 == 0) {
        return;
    }
    for &(has_next, entry) in nodes {
        if !has_next && entry.is_none() {
            break;
        }
        if let Some((low, second, text)) = entry {
            if (low & 1) != 0 && !second {
                note(log, format!("enqueue_message({},0,1)", text.unwrap_or("")));
            }
        }
    }
}

// 006569d0: null-this guard; walk the link chain; a null item returns;
// call the child seam (item.unk00, 1) when !flag or item.unk08 == 0.
pub fn menu_apply_to_items(flag: bool, present: bool, items: &[Option<(i32, i32)>], log: &mut Log) {
    if !present {
        return;
    }
    for item in items {
        match item {
            None => return,
            Some((unk00, unk08)) => {
                if !flag || *unk08 == 0 {
                    note(log, format!("apply_item({unk00},1)"));
                }
            }
        }
    }
}

// 00656a30: constructor resolving nine trait ids from string-table
// addresses (contents unproven; resolution order is canon order) into
// the nine globals, in this exact sequence.
pub fn resolve_global_traits(log: &mut Log) -> [i64; 9] {
    let addrs = [
        0x00e04bfc, 0x00e04bf0, 0x00e04be4, 0x00e060dc, 0x00e04bd8, 0x00e04bcc, 0x00e060d4,
        0x00e04bc0, 0x00e060c8,
    ];
    let mut out = [0i64; 9];
    for (i, a) in addrs.iter().enumerate() {
        note(log, format!("global[{i}]=resolve_trait(str_{a:x},-1)"));
        out[i] = *a as i64; // placeholder slot marker; real id is the seam result
    }
    out
}

// 0065e6e0: nearest map-marker highlight. When the map tile exists:
// build the cursor point from tile40 traits (centre of tile40), shift
// it by the map tile origin, then scan the map tile's children: tiles
// whose trait 0xfaa == 22.0 have their position traits scaled by the
// map tile trait 0xfb1; the closest one strictly inside half of
// tile40's 0xfb0 wins; every scanned marker tile gets its highlight
// trait cleared in scan order. A winner is highlighted, and only when
// it changes does the sound play and the title update. With no winner
// the title is cleared and the highlight reset.
pub struct MapMarker {
    pub trait_faa: f32,
    pub pos: (f32, f32), // the two seam position traits
    pub name: String,
    pub trait_1004: bool,
}
pub fn map_highlight_nearest(
    map_present: bool,
    tile40: (f32, f32, f32, f32), // traits 0xfa1, 0xfa2, 0xfb1, 0xfb0
    map_origin: (f32, f32),       // map tile traits 0xfa1, 0xfa2
    map_scale: f32,               // map tile trait 0xfb1
    markers: &[MapMarker],
    highlighted: &mut Option<usize>,
    log: &mut Log,
) -> Option<usize> {
    if !map_present {
        return *highlighted;
    }
    let mut cursor = (
        tile40.0 + tile40.2 / 2.0,
        tile40.1 + tile40.3 / 2.0,
    );
    cursor.0 -= map_origin.0;
    cursor.1 -= map_origin.1;
    let mut closest = 3.402823466e+38f32;
    let mut best: Option<usize> = None;
    for (i, m) in markers.iter().enumerate() {
        if m.trait_faa == 22.0 {
            let pos = (m.pos.0 * map_scale, m.pos.1 * map_scale);
            let dx = cursor.0 - pos.0;
            let dy = cursor.1 - pos.1;
            let dist = ((dx * dx + dy * dy) as f64).sqrt() as f32;
            if dist < closest && dist < tile40.3 / 2.0 {
                closest = dist;
                best = Some(i);
            }
            note(log, format!("marker[{i}].set_trait(highlight,0,1)"));
        }
    }
    match best {
        Some(i) => {
            note(log, format!("marker[{i}].set_trait(highlight,1,1)"));
            if *highlighted != Some(i) {
                note(log, "audio.play(UIPipBoyHighlight,0x121,0)".to_string());
                note(log, format!("tile40.set_text(resolve(_Title),{},1)", markers[i].name));
                *highlighted = Some(i);
                note(log, format!("tile54.set_trait(0xfaf,{},1)", markers[i].trait_1004 as i32));
            }
        }
        None => {
            note(log, "tile40.set_text(resolve(_Title),,1)".to_string());
            *highlighted = None;
            note(log, "tile54.set_trait(0xfaf,0,1)".to_string());
        }
    }
    best
}
