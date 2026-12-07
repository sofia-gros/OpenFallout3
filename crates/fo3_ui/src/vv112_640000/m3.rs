//! VV-112 batch C: small bodies, third group.

use crate::vv112_640000::common::{note, set_trait, Log};

// 006551a0: total (double) = three tile traits summed in canon order;
// v = (int)total clamped to [0,100] by the two comparisons; print "%d"
// into the "_DisplayString" trait (seam-resolved id).
pub fn tile_display_total(traits: [f32; 3], log: &mut Log) -> i32 {
    let total: f64 = traits[0] as f64 + traits[1] as f64 + traits[2] as f64;
    let mut v = total as i32;
    if v <= 0 {
        v = 0;
    } else if v >= 100 {
        v = 100;
    }
    note(log, format!("tile.set_text(resolve(_DisplayString),{v},true)"));
    v
}

// Shared shape of 00655df0 / 00656420: when root/menu and scroll exist:
// write the value trait (update false), set the code trait 1.0, pick the
// tile at min(pos, count-1), notify, select it; then, under the negated
// global condition, select via the root chain and clear the selection.
// The two canon rows differ only in the trait-name strings and in the
// global condition's polarity, both supplied here.
pub fn list_scroll_select(
    root_present: bool,
    scroll_present: bool,
    pos: f32,
    count: f32,
    picked_tile: bool,
    picked_trait_faa: f32,
    clear_selection: bool,
    value_trait: &str,
    code_trait: &str,
    flag: bool,
    log: &mut Log,
) {
    if root_present && scroll_present {
        note(log, format!("scroll.set_trait(resolve({value_trait}),value,false)"));
        note(log, format!("scroll.set_code_trait(resolve({code_trait}),1.0)"));
        // Canon: At((unsigned)Min(pos, count-1.0), 0) — the float
        // minimum is truncated to unsigned before indexing.
        let idx = pos.min(count - 1.0) as u32;
        note(log, format!("tile=at({idx},0)"));
        note(log, format!("menu.notify(tile,0xfc3,{flag})"));
        note(log, "select(tile)".to_string());
        if clear_selection {
            if picked_tile {
                note(log, format!("root.select_chain({})", picked_trait_faa as i32));
            }
            note(log, "select(0)".to_string());
        }
    }
}

// 00657950: flags bit 0x40 set/cleared by enable; the float value is
// written as trait 0xfa3 (update 1) to eight tiles in order.
pub fn menu_set_enabled_eight(flags: &mut u32, enable: bool, log: &mut Log) {
    if enable {
        *flags |= 0x40;
    } else {
        *flags &= !0x40;
    }
    let value = enable as i32 as f32;
    for i in 0..8 {
        set_trait(log, &format!("tile{}", 0x34 + i * 4), 0xfa3, value, true);
    }
}

// 0065f160: guards first (list null, or both counts zero -> null;
// selection null or not ready -> selection itself). Then scan flags
// from flagCount-1 down: first enabled flag with index < count wins.
// Fallback is the seam-supplied member.
pub fn owner_find_selection(
    list: Option<(usize, usize, &[(bool, usize)])>, // (flagCount, count, flags(enabled, entry value))
    selection_ready: Option<bool>,
    fallback: usize,
) -> usize {
    let (flag_count, count, flags) = match list {
        None => return 0,
        Some(x) => x,
    };
    if flag_count == 0 && count == 0 {
        return 0;
    }
    match selection_ready {
        None => return 0, // selection itself is null: canon returns it (null)
        Some(false) => return usize::MAX, // marker: canon returns `selection` unchanged
        Some(true) => {}
    }
    let _ = flag_count;
    for (index, &(enabled, value)) in flags.iter().enumerate().rev() {
        if enabled && index < count {
            return value;
        }
    }
    fallback
}

// 00657a40: do-while over 16 entries: trait 0xfa3 = (index == threshold)
// as float, update 0. Then set/clear bit 0x40 of unk12A (mask 0xffbf).
pub fn aux_mark_threshold(threshold: i32, use_flag: bool, flags12a: &mut u16, log: &mut Log) {
    let mut index: i32 = 0;
    loop {
        let equal = (index == threshold) as i32;
        set_trait(log, &format!("entry[{index}]"), 0xfa3, equal as f32, false);
        index += 1;
        if index >= 0x10 {
            break;
        }
    }
    if use_flag {
        *flags12a |= 0x40;
    } else {
        *flags12a &= 0xffbf;
    }
}

// 0065d6a0: for type 0x1d scale/shift x and y by the two seam-supplied
// double constants (cast to float after the double computation); then
// map through (max-min)*p+min, z = 0; optional adjuster seam.
pub fn obj_map_point(
    ty: i32,
    input: (f32, f32),
    scale_const: f64,
    shift_const: f64,
    min: (f32, f32),
    max: (f32, f32),
    adjust_present: bool,
    log: &mut Log,
) -> (f32, f32, f32) {
    let (mut x, mut y) = input;
    if ty == 0x1d {
        x = (x as f64 * scale_const - shift_const) as f32;
        y = (y as f64 * scale_const - shift_const) as f32;
    }
    let result = ((max.0 - min.0) * x + min.0, (max.1 - min.1) * y + min.1, 0.0f32);
    if adjust_present && ty == 0x1d {
        note(log, "adjust.convert(&result,1)".to_string());
    }
    result
}

// 0065e180: branch on the seam predicate; then, when the global
// condition holds, position the tile from cursor coordinates with the
// exact canon arithmetic (double intermediates); finally trait 0xfa3
// = 1.0. Seam inputs: the two global divisors and the parent offsets.
pub fn update_cursor_tile(
    predicate: bool,
    show: bool,
    cursor: (f32, f32),
    div_x: i32,
    div_y: i32,
    scale: f32,
    parent_x: f64,
    parent_y: f64,
    trait_fb1: f32,
    trait_fb0: f32,
    unk108: &mut i32,
    log: &mut Log,
) {
    if !predicate {
        note(log, "menu.register_callback(callback_0065d2c0)".to_string());
    } else {
        *unk108 = 0;
    }
    if show {
        // Canon: the divisors are int globals; x/y are computed in
        // double (cursor * 1280.0 / div [* scale]) and rounded to float
        // before the double dx/dy subtraction stage.
        let x = (cursor.0 as f64 * 1280.0 / div_x as f64 * scale as f64) as f32;
        let dx = x as f64 - parent_x;
        set_trait(log, "tile", 0xfa1, (dx - trait_fb1 as f64 * 0.5) as f32, true);
        let y = (cursor.1 as f64 * 960.0 / div_y as f64) as f32;
        let dy = y as f64 - parent_y;
        set_trait(log, "tile", 0xfa2, (dy - trait_fb0 as f64 * 0.5) as f32, true);
    }
    set_trait(log, "tile", 0xfa3, 1.0, true);
}

// 006406a0: set trait 0x1772 = 1.0 (update 1) on props, refresh; return
// when m_194 == 0. Otherwise resolve the owner from m_198, set its
// menu byte m_1c = 1, call the mode seam (0), obtain-or-create the
// terminal object, and link it (m_18 = owner, m_14 = owner.m_2c).
pub fn terminal_open(m194: i32, log: &mut Log) {
    set_trait(log, "props", 0x1772, 1.0, true);
    note(log, "refresh()".to_string());
    if m194 == 0 {
        return;
    }
    note(log, "owner=resolve(m_198)".to_string());
    note(log, "owner.menu.m_1c=1".to_string());
    note(log, "set_mode(0)".to_string());
    note(log, "terminal=get_or_create_terminal()".to_string());
    note(log, "terminal.m_18=owner".to_string());
    note(log, "terminal.m_14=owner.m_2c".to_string());
}

// 00640ac0: drain the intrusive list: while unk00 != 0, free unk00;
// when a next node exists, move its fields in, detach and destroy it,
// and free it; otherwise zero unk00.
pub fn drain_intrusive_list_arena(nodes: &[(usize, usize)], log: &mut Log) -> usize {
    // nodes: (unk00, unk04 index or usize::MAX). Canon starts at `this`.
    let mut freed = 0;
    if nodes.is_empty() {
        return 0;
    }
    let mut cur00 = nodes[0].0;
    let mut cur04 = nodes[0].1;
    while cur00 != 0 {
        note(log, format!("heap_free({cur00})"));
        freed += 1;
        if cur04 != usize::MAX {
            let (n00, n04) = nodes[cur04];
            cur04 = n04;
            cur00 = n00;
            note(log, "node.detach_and_destroy()".to_string());
            note(log, "heap_free(node)".to_string());
        } else {
            cur00 = 0;
        }
    }
    freed
}

// Shared shape of 00655390 / 0065dc60 / 0065df00: null tile returns;
// when m_value != 0, fetch the two child tiles by the static traits and
// animate both (2000, m_value, 0xfa2 / 0xfb0) then reset both; else set
// trait1 = -1.0 and trait2 = 0.0 (update 1) on the tile itself.
pub fn menu_highlight_pair(tile_present: bool, value: i32, trait_names: (&str, &str), log: &mut Log) {
    if !tile_present {
        return;
    }
    if value != 0 {
        note(log, format!("a=child({});b=child({})", trait_names.0, trait_names.1));
        note(log, format!("a.animate(2000,{value},0xfa2);a.reset(0)"));
        note(log, format!("b.animate(2000,{value},0xfb0);b.reset(0)"));
    } else {
        note(log, format!("tile.set_trait({},-1,1)", trait_names.0));
        note(log, format!("tile.set_trait({},0,1)", trait_names.1));
    }
}

// Shared shape of 0065db10 / 0065ddb0: like the pair above but guarded
// by tile presence and driven by `source` (0x7d0 duration).
pub fn owner_highlight_pair(tile_present: bool, source: i32, log: &mut Log) {
    if !tile_present {
        return;
    }
    if source != 0 {
        note(log, format!("a.animate(0x7d0,{source},0xfa2);a.reset(0)"));
        note(log, format!("b.animate(0x7d0,{source},0xfb0);b.reset(0)"));
    } else {
        note(log, "tile.set_trait(first,-1,true)".to_string());
        note(log, "tile.set_trait(second,0,true)".to_string());
    }
}

// 006565c0: reset height/count; walk the node chain while node and its
// item exist: for items with unk08 == 0, assign the running index as
// trait 0xfac (update 1) on the item props and run the layout seam.
// Then two sibling seams in order.
pub fn tile_host_layout(items: &[Option<bool>], log: &mut Log) -> i32 {
    note(log, "m_height=0;m_count=0".to_string());
    let mut count: i32 = 0;
    for item in items {
        match item {
            None => break,
            Some(unk08_zero) => {
                if *unk08_zero {
                    note(log, format!("item.props.set_trait(0xfac,{count},1)"));
                    note(log, "layout_item(item.props)".to_string());
                    count += 1;
                }
            }
        }
    }
    note(log, "call_00655aa0()".to_string());
    note(log, "call_00655390()".to_string());
    count
}

// 00657ca0: snapshot three globals from seam getters (in order), then
// write to the stream: first (player ? player.unk10 : 0) as a header,
// then second, the two globals (4 bytes each), and the 1-byte flag.
pub fn write_status_stream(
    player: Option<i32>,
    second: i32,
    global_b: f32,
    global_c: i32,
    flag: u8,
    log: &mut Log,
) {
    note(log, "global_a=player_get()".to_string());
    note(log, "global_b=compute_b()".to_string());
    note(log, "global_c=player_rank()".to_string());
    let first = player.unwrap_or(0);
    note(log, format!("stream.write_header({first},0)"));
    note(log, format!("stream.write(&second={second},4,0)"));
    // Canon: global_b is a float global, written as its 4-byte pattern.
    note(log, format!("stream.write(&global_b={},4,0)", global_b.to_bits()));
    note(log, format!("stream.write(&global_c={global_c},4,0)"));
    note(log, format!("stream.write(&flag={flag},1,0)"));
}

// 00658050: choose count (flag 5 -> alt global; else location &&
// !global byte -> min(count, cap)); then fill the list from the forms
// array: while list count < count and array non-empty, pick a random
// index (seam), add valid forms, and always remove the picked index.
pub fn menu_fill_random_forms(
    flag5: bool,
    base_count: u32,
    alt_count: u32,
    location_present: bool,
    global_byte: u8,
    cap: u32,
    list_count: u32,
    mut forms: Vec<bool>, // validity per form; random indices supplied as seam inputs
    random_indices: &[usize],
    log: &mut Log,
) -> (u32, Vec<bool>) {
    let mut count = base_count;
    if flag5 {
        count = alt_count;
    } else if location_present && global_byte == 0 {
        count = count.min(cap);
    }
    let mut maximum = list_count;
    let mut picks = random_indices.iter();
    while maximum < count && !forms.is_empty() {
        let index = *picks.next().unwrap_or(&0) % forms.len();
        if forms[index] {
            note(log, format!("list.add_tail(form[{index}])"));
            maximum += 1;
        }
        forms.remove(index);
        note(log, format!("forms.remove_at({index},1)"));
    }
    (maximum, forms)
}

// 00647890: breath-meter update. water level and the seam constant
// threshold decide `deep`; fraction = breath / max; visibility drives
// the fade calls (trait 4009); the sequence block runs only when a
// sequence exists and the tile is visible.
pub fn hud_breath_update(
    water: f32,
    deep_threshold: f64,
    breath: f32,
    maximum: f32,
    visible: f32,
    tile_has_trait4009: bool,
    sequence: Option<(f32, f32)>, // (start, end)
    fade_span: f32,
    log: &mut Log,
) {
    let deep = water as f64 >= deep_threshold;
    let fraction = breath / maximum;
    if deep {
        if visible == 0.0 {
            note(log, format!("tile.fade(4009,0,{fade_span},0.5,0)"));
        }
    } else if visible > 0.0 && tile_has_trait4009 {
        note(log, format!("tile.fade(4009,{fade_span},0,0.5,0)"));
    }
    if let Some((start, end)) = sequence {
        if visible > 0.0 {
            note(log, format!("sequence.apply({})", start + fraction * (end - start)));
            note(log, "child0.notify(update(0,true,false))".to_string());
        }
    }
}

// 00653120: with a selection: when its count > 1, format the label
// (seam) into the tile text trait 0xfc4; set trait 0xfaa to the seam
// double constant (update 1). enabled = selection && check(0); write
// (float)enabled to the nested tile trait 0xfa3.
pub fn tile_selection_label(
    selection: Option<(i32, bool)>, // (count, check result)
    name_value: f64,
    log: &mut Log,
) {
    if let Some((count, _)) = selection {
        if count > 1 {
            note(log, "tile.set_text(0xfc4,formatted_label,1)".to_string());
        }
        set_trait(log, "tile", 0xfaa, name_value as f32, true);
    }
    let enabled = matches!(selection, Some((_, true)));
    set_trait(log, "tile.unk04.unk08", 0xfa3, enabled as i32 as f32, true);
}

// 00654d30: count = end[mode]-begin[mode]; 0 -> trait 0xfa3 = 0.0;
// 1 -> singular string (mode selects) as text; else formatted count
// string; then trait 0xfa3 = 1.0.
pub fn owner_count_label(mode: usize, begin: &[i32; 2], end: &[i32; 2], log: &mut Log) {
    let count = end[mode] - begin[mode];
    if count == 0 {
        set_trait(log, "tile", 0xfa3, 0.0, true);
    } else {
        if count == 1 {
            note(log, format!("tile.set_text(0xfc4,singular[mode={mode}],true)"));
        } else {
            note(log, format!("tile.set_text(0xfc4,format(count={count}),true)"));
        }
        set_trait(log, "tile", 0xfa3, 1.0, true);
    }
}

// 00658840: hash the screen name: number = (number<<5)+number+seam(ch)
// per signed char; number %= 100000; format the plate text with
// number/100 and number%100; then set the three tiles and the global
// flag. seam(ch) results are supplied per character.
pub fn menu_plate_text(name_seam_values: &[i32], description: &str, log: &mut Log) -> u32 {
    let mut number: u32 = 0;
    for &v in name_seam_values {
        number = ((number << 5) + number).wrapping_add(v as u32);
    }
    number %= 100000;
    note(log, format!("plate_text=format(str_e0626c,global_f62f70,{},{})", number / 100, number % 100));
    set_trait(log, "plate", 0xfa3, 1.0, true);
    note(log, "plate.set_text(0xfc4,plate_text,true)".to_string());
    set_trait(log, "description", 0xfa3, 1.0, true);
    note(log, format!("description.set_text(0xfc4,{description},true)"));
    note(log, "footer.set_text(0xfc4,global_f62f64,true)".to_string());
    note(log, "global_flag=true".to_string());
    number
}

// Shared shape of 0065f510 / 0065f6f0 / 0065f8d0: scroll progress count.
// primary null returns. count starts 1; under the elapsed/remaining
// window, progress = seam() * (elapsed-remaining)/elapsed; n =
// (int)round_seam(progress)+1; count = n > 2 ? n : 2; when count > 1
// set the scroll-delta trait. secondary gets the count trait.
pub fn scroll_progress_count(
    primary: Option<f32>, // remaining trait 0xfb0
    secondary_present: bool,
    elapsed: f32,
    seam_value: f32,
    rounded: f32,
    log: &mut Log,
) -> i32 {
    let remaining = match primary {
        None => return 1,
        Some(r) => r,
    };
    let mut count: i32 = 1;
    if elapsed > 0.0 && remaining > 0.0 && remaining < elapsed {
        let progress = seam_value * (elapsed - remaining) / elapsed;
        let _ = progress;
        let n = rounded as i32 + 1;
        count = if n > 2 { n } else { 2 };
        if count > 1 {
            note(log, format!("primary.set_trait(resolve(_scroll_delta),{},true)", (elapsed - remaining) / (count - 1) as f32));
        }
    }
    if secondary_present {
        note(log, format!("secondary.set_trait(resolve(_number_of_items),{count},true)"));
    }
    count
}
