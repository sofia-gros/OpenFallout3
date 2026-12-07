//! VV-112 batch A: small self-contained bodies across the block.
//! Each function cites its canon VA in a comment (VAs are addresses, not
//! decompiled identifiers). Seam results are caller-supplied.

use crate::vv112_640000::common::{note, set_trait, Log};

// 006578a0: set/clear one bit of flags12a. Canon declares flags12a as
// unsigned short (16-bit): the 1<<bit result is truncated to 16 bits on
// assignment, so bits >= 16 leave the field unchanged (bit >= 32 is
// undefined in canon and treated the same way here).
pub fn candidate_set_flag_bit(flags12a: &mut u16, bit: u32, enabled: bool) {
    let mask: u16 = if bit < 32 { (1u32 << bit) as u16 } else { 0 };
    if enabled {
        *flags12a |= mask;
    } else {
        *flags12a &= !mask;
    }
}

// 00658570: store value only when value != 0 and index <= 0x0f.
pub fn candidate_store_value(values: &mut [i32; 16], index: usize, value: i32) {
    if value != 0 && index <= 0x0f {
        values[index] = value;
    }
}

// 00641f80: store into values[index] only when index <= 7.
pub fn owner_set_value(values: &mut [i32; 8], index: usize, value: i32) {
    if index <= 7 {
        values[index] = value;
    }
}

// 0065a1c0: on code 0xd, set tr 0xfa9 = 255.0 (update 1) on the sound
// property set of the global menu object (seam: presence supplied).
pub fn on_code_set_sound_alpha(code: i32, menu_present: bool, log: &mut Log) {
    if code == 0xd && menu_present {
        set_trait(log, "menu28_sound", 0xfa9, 255.0, true);
    }
}

// 0065a190: same shape as 0065a1c0 but value 0.0.
pub fn on_code_clear_sound_alpha(code: i32, log: &mut Log) {
    if code == 0xd {
        set_trait(log, "menu_sound", 0xfa9, 0.0, true);
    }
}

// 0065d360: clear the global object's unk80 when it equals p.
pub fn clear_global_ptr_if_matches(current: &mut usize, p: usize) {
    if *current != 0 && *current == p {
        *current = 0;
    }
}

// 0065d5b0: unk78 = 0.0, then tile tr 0xfa3 = 0.0 (update 1).
pub fn reset_field_and_tile_alpha(field78: &mut f32, log: &mut Log) {
    *field78 = 0.0;
    set_trait(log, "tile68", 0xfa3, 0.0, true);
}

// 006550b0: if props has the seam-supplied global tr, increment the
// player value `id` by 1 (get then set, in canon order). Canon's
// GetValue/SetValue value type is unsigned char, so 255 wraps to 0.
pub fn increment_value_if_trait(props_has_trait: bool, id: i32, current: u8, log: &mut Log) -> Option<u8> {
    if props_has_trait {
        let next = current.wrapping_add(1);
        note(log, format!("player.get_value({id})"));
        note(log, format!("player.set_value({id},{next})"));
        return Some(next);
    }
    None
}

// 00655250: "_selected" tr id is a seam-supplied static (resolved by the
// caller); result = tr != 0 && item present && item has the tr.
pub fn selection_is_selected(selected_trait: i32, item_present: bool, item_has_trait: bool) -> bool {
    selected_trait != 0 && item_present && item_has_trait
}

// 0065f280: append source node at the tail of the list. Nodes are indices
// into a caller-owned arena; item/kind/value copied only into an empty tail.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ListNode {
    pub item: usize,
    pub kind: i32,
    pub value: i32,
    pub next: Option<usize>,
}
pub fn node_append(arena: &mut Vec<ListNode>, head: usize, source: usize) {
    if arena[source].item == 0 {
        return;
    }
    let mut tail = head;
    while let Some(n) = arena[tail].next {
        tail = n;
    }
    if arena[tail].item != 0 {
        let copy = arena[source];
        arena.push(ListNode { next: None, ..copy });
        let idx = arena.len() - 1;
        arena[tail].next = Some(idx);
    } else {
        let s = arena[source];
        arena[tail].item = s.item;
        arena[tail].kind = s.kind;
        arena[tail].value = s.value;
    }
}

// 0065ffc0: when type70 is 0x1d or 0x1c, forward the boolean
// (int)(value44 / 120) cast to float > 0.0, with the seam-supplied table ptr.
pub fn menu_refresh_clock(type70: i32, value44: i32, log: &mut Log) {
    if type70 == 0x1d || type70 == 0x1c {
        let flag = ((value44 / 120) as f32) > 0.0;
        note(log, format!("refresh_clock({flag},table_e06900)"));
    }
}

// 00640a70: allocate strlen(text)+1, copy the string into it (safe-copy
// seam), then append the copy pointer to the list (seam).
pub fn owner_store_text_copy(text: &str, log: &mut Log) -> String {
    let size = text.len() + 1;
    note(log, format!("heap_alloc({size})"));
    let copy = text.to_string();
    note(log, format!("str_copy_safe(copy,{size},text)"));
    note(log, "list_append(&copy)".to_string());
    copy
}

// 00657540: if the tile has the seam-supplied global tr, clear it on the
// tile, then run the registry update (seam call) with the tile.
pub fn tile_clear_trait_and_update(tile_has_trait: bool, trait_id: i64, log: &mut Log) {
    if tile_has_trait {
        set_trait(log, "tile", trait_id, 0.0, true);
        note(log, "registry_update(tile)".to_string());
    }
}

// 006535d0: index = tile has global tr ? 5 : menu.unk60; move the cursor
// object to positions[index] (float casts), then enable it.
pub fn menu_position_cursor(
    tile_has_trait: bool,
    menu_index60: usize,
    positions: &[(i32, i32); 6],
    log: &mut Log,
) {
    let index = if tile_has_trait { 5 } else { menu_index60 };
    let (x, y) = positions[index];
    note(log, format!("cursor.set_pos({},{})", x as f32, y as f32));
    note(log, "cursor.enable(true)".to_string());
}

// 006554e0: player.Set(value, player.Get(value) - tile tr) in canon
// evaluation order: Get is called with a false flag out-param first, then
// the tile tr is read; then tile tr is zeroed; then the registry
// name-apply seam runs with the tile.
pub fn apply_tile_value_to_player(
    value_id: i32,
    player_value: f64,
    tile_trait: f64,
    trait_id: i64,
    log: &mut Log,
) -> f32 {
    // Canon: Get returns double and the tile trait getter returns
    // double; Set receives (float)(Get - trait), a double subtraction
    // rounded once to float.
    let result = (player_value - tile_trait) as f32;
    note(log, format!("player.set({value_id},{result})"));
    set_trait(log, "tile", trait_id, 0.0, true);
    note(log, "registry_apply_name(tile)".to_string());
    result
}

// 00655800: walk the node list; stop at a missing entry or when the entry
// tile's 0xfac tr (as int) >= last; invoke the callback for entries
// whose tr >= first. `this` null in canon means no walk at all.
pub fn owner_for_each_in_trait_range(
    present: bool,
    entries: &[(f32, i32)], // (tile tr 0xfac, entry value); a missing entry ends the list
    first: i32,
    last: i32,
    log: &mut Log,
) {
    if !present {
        return;
    }
    for &(tr, value) in entries {
        if (tr as i32) >= last {
            break;
        }
        if (tr as i32) >= first {
            note(log, format!("callback(tile,{value})"));
        }
    }
}

// 006578d0: pick t from the seam-supplied globals in canon order, then
// unk f8 = now - (unsigned)(t * scale). The three global values and the
// two call results are seam inputs (their values are not proven here).
pub fn obj_compute_deadline(
    global_a_present: bool,
    global_a_flags1a0: u32,
    t_when_a: f32,
    global_b_flag: bool,
    t_when_b: f32,
    t_else: f32,
    scale: f64,
    now: u32,
) -> u32 {
    let t = if global_a_present && (global_a_flags1a0 & 1) == 0 {
        t_when_a
    } else if global_b_flag {
        t_when_b
    } else {
        t_else
    };
    // Canon: the scale constant is a const double, so the product is
    // computed in double before the unsigned cast.
    now.wrapping_sub((t as f64 * scale) as u32)
}

// 00653cf0: for event types 0x14/0x15: conditionally reset menu tiles,
// then set the seam-supplied tr to 0.0 (update 1) on props.
pub fn handler_reset_tiles_event(
    ty: i32,
    global28_zero: bool,
    global_cac_nonzero: bool,
    menu_mode: i32,
    trait_id: i64,
    log: &mut Log,
) {
    if ty == 0x14 || ty == 0x15 {
        if global28_zero || global_cac_nonzero || menu_mode != 0x3f8 {
            note(log, "reset_menu_tiles()".to_string());
        }
        set_trait(log, "props", trait_id, 0.0, true);
    }
}

// 0065e610: dispatch on code. 14: second.enable(1) (0065d9f0 shape);
// 15: first.enable(1) (0065d960 shape) then third.enable(0) (0065da80
// shape); 20: clear edit when (global28 && !global_cac) || state == 0;
// -1: when argument present and argument.value == this.value, dispatch
// (this, 15, 0) through the table seam.
pub fn owner_enable_dispatch(
    code: i32,
    state: i32,
    edit: &mut i32,
    global28: bool,
    global_cac: bool,
    argument: Option<i32>,
    this_value: i32,
    log: &mut Log,
) {
    match code {
        14 => note(log, "second.set_enabled(1)".to_string()),
        15 => {
            note(log, "first.set_enabled(1)".to_string());
            note(log, "third.set_enabled(0)".to_string());
        }
        20 => {
            if (global28 && !global_cac) || state == 0 {
                *edit = 0;
            }
        }
        -1 => {
            if let Some(v) = argument {
                if v == this_value {
                    note(log, "table.dispatch(this,15,0)".to_string());
                }
            }
        }
        _ => {}
    }
}

// 0065d9f0 / 0065da80 (identical bodies): set the statically resolved
// "_enabled" tr (seam-supplied id) to (float)value with update true.
pub fn menu_set_enabled(trait_id: i64, value: u8, log: &mut Log) {
    set_trait(log, "tile", trait_id, value as f32, true);
}

// 0065d960: same shape with a seam-supplied static tr id, update 1.
pub fn control_set_byte_trait(trait_id: i64, value: u8, log: &mut Log) {
    set_trait(log, "control", trait_id, value as f32, true);
}
