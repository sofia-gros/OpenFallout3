//! Band A drafts: hotkey menu fill, table iteration, packet build,
//! menu refresh, cell wrapper construction, wheel initialisation.
//! All unidentified callees/globals are named seams; no values invented.

// canon 0x00618d70: fill the eight hotkey tiles from the player's item list.
#[allow(clippy::too_many_arguments)]
pub fn hotkey_menu_fill(
    list_present: bool,
    prefix_text: &str,
    name_trait_src: &str,
    value_trait_src: &str,
    count_format: &str,
    empty_text: &str,
    get_item: &mut dyn FnMut(i32) -> Option<u32>,
    item_object: &mut dyn FnMut(u32) -> i32,
    form_of: &mut dyn FnMut(i32) -> u32,
    name_of: &mut dyn FnMut(u32) -> String,
    count_of: &mut dyn FnMut(u32) -> i32,
    display_of: &mut dyn FnMut(u32) -> String,
    format_text: &mut dyn FnMut(&str, &str, i32) -> String,
    trait_id: &mut dyn FnMut(&str) -> u32,
    tile_text: &mut dyn FnMut(usize, u32, &str, bool),
    tile_value: &mut dyn FnMut(usize, u32, f32, bool),
    release_item: &mut dyn FnMut(u32),
    free_item: &mut dyn FnMut(u32),
) {
    if !list_present {
        return;
    }
    for index in 0..8i32 {
        let item = get_item(index);
        if let Some(it) = item {
            let mut text = prefix_text.to_string();
            text.push_str(&name_of(form_of(item_object(it))));
            tile_text(index as usize, trait_id(name_trait_src), &text, true);
            tile_value(index as usize, trait_id(value_trait_src), 1.0, true);
            if count_of(it) > 1 {
                let disp = display_of(it);
                let cnt = count_of(it);
                text = format_text(count_format, &disp, cnt);
            } else {
                text = display_of(it);
            }
            tile_text(index as usize, 0xfc4, &text, true);
        } else {
            tile_value(index as usize, trait_id(value_trait_src), 0.0, true);
            tile_text(index as usize, 0xfc4, empty_text, true);
        }
        if let Some(it) = item {
            release_item(it);
            free_item(it);
        }
    }
}

// canon 0x006080e0: advance a table iterator by one found entry.
pub struct TableIterState {
    pub index: u32,
    pub key: u32,
    pub flags: u32,
}

pub fn table_iterate(
    state: &mut TableIterState,
    bound: u32,
    fourth: u8,
    reader_object: &mut dyn FnMut() -> u32,
    reader_first: &mut dyn FnMut(u32, u32, &mut u32) -> bool,
    reader_next: &mut dyn FnMut(u32, u32, &mut u32) -> bool,
    result: &mut Option<u32>,
) -> bool {
    if state.flags & 2 != 0 {
        return false;
    }
    let found;
    loop {
        let found_now = if state.flags & 1 == 0 {
            let object = reader_object();
            let f = reader_first(object, state.index, &mut state.key);
            state.flags |= 1;
            f
        } else {
            let object = reader_object();
            reader_next(object, state.index, &mut state.key)
        };
        if !found_now {
            state.index += 1;
            if state.index >= bound {
                state.flags |= 2;
                found = false;
                break;
            }
            if fourth == 0 {
                found = false;
                break;
            }
            state.flags &= 0xfe;
            continue;
        }
        *result = Some(state.key);
        found = true;
        break;
    }
    found
}

// canon 0x0060c2b0: build one packet plus its two side records.
#[derive(Clone, Copy, Default)]
pub struct PacketEntry {
    pub item: u32,
    pub value: u16,
}

#[derive(Clone, Copy, Default)]
pub struct Packet {
    pub item: u32,
    pub value: u16,
    pub first: u32,
    pub second: u32,
    pub third: u32,
}

#[derive(Clone, Copy, Default)]
pub struct SideRecord {
    pub previous: Option<usize>,
    pub packet: usize,
    pub active: bool,
    pub item: u32,
    pub value: u16,
    pub index: i32,
    pub state: u32,
}

#[derive(Default)]
pub struct PacketBuilder {
    pub first: u32,
    pub second: u32,
    pub third: u32,
    pub entries: Vec<PacketEntry>,
    pub packets_first: Vec<Packet>,
    pub packets_second: Vec<Packet>,
    pub sides_first: Vec<SideRecord>,
    pub sides_second: Vec<SideRecord>,
}

pub fn build_packet(
    b: &mut PacketBuilder,
    side_record_size: u32,
    alloc_tag: u32,
    make_packet: &mut dyn FnMut() -> Packet,
    clone_item: &mut dyn FnMut(u32) -> u32,
    alloc_side: &mut dyn FnMut(u32, u32),
) {
    let mut packet = make_packet();
    let entry = b.entries[b.entries.len() - 1];
    packet.item = clone_item(entry.item);
    packet.value = entry.value;
    packet.first = b.first;
    packet.second = b.second;
    packet.third = b.third;
    // Canon appends the packet only after both side records are built, so
    // each side's `previous` is the packet that was last before this one.
    let packet_slot = b.packets_first.len();
    let prev_first = b.packets_first.len().checked_sub(1);
    let prev_second = b.packets_second.len().checked_sub(1);

    alloc_side(side_record_size, alloc_tag);
    let first_side = SideRecord {
        previous: prev_first,
        packet: packet_slot,
        active: true,
        item: clone_item(entry.item),
        value: entry.value,
        index: -1,
        state: b.sides_first.len() as u32,
    };
    alloc_side(side_record_size, alloc_tag);
    let second_side = SideRecord {
        previous: prev_second,
        packet: packet_slot,
        active: true,
        item: clone_item(entry.item),
        value: entry.value,
        index: -1,
        state: b.sides_second.len() as u32,
    };
    b.packets_first.push(packet);
    b.packets_second.push(packet);
    b.sides_first.push(first_side);
    b.sides_second.push(second_side);
}

// canon 0x0061b370: open/close the main menu set.
#[allow(clippy::too_many_arguments)]
pub fn menu_refresh(
    state_active: Option<bool>,
    open: bool,
    alternate: bool,
    update_overlay: bool,
    overlay_active: bool,
    tile_float: f32,
    lookup: &mut dyn FnMut(i32) -> Option<u32>,
    change: &mut dyn FnMut(i32, i32) -> bool,
    create_main: &mut dyn FnMut() -> Option<u32>,
    show_root: &mut dyn FnMut(u32),
    focus: &mut dyn FnMut(),
    notify: &mut dyn FnMut(),
    activate_root: &mut dyn FnMut(u32),
    refresh: &mut dyn FnMut(),
    tile_set: &mut dyn FnMut(u32, f32, bool),
    overlay_update: &mut dyn FnMut(),
    overlay_mode: &mut dyn FnMut(i32),
    deactivate: &mut dyn FnMut(i32),
    tail_call: &mut dyn FnMut(),
) {
    let active = match state_active {
        Some(a) if a => true,
        _ => return,
    };
    let _ = active;
    let first = lookup(1003);
    let mut main = lookup(1002);
    let third = lookup(1035);
    let fourth = lookup(1023);
    let changed = change(1002, if alternate { 11 } else { 0 });
    if open {
        if main.is_none() {
            main = create_main();
        }
        if !changed {
            if let Some(f) = first {
                show_root(f);
                focus();
            }
            if let Some(f) = fourth {
                show_root(f);
            }
            if let Some(t) = third {
                show_root(t);
                notify();
            }
            if let Some(m) = main {
                activate_root(m);
            }
        }
        if main.is_some() {
            refresh();
            tile_set(0x1771, tile_float, true);
        }
        if update_overlay {
            overlay_update();
            overlay_mode(2);
        }
        if overlay_active {
            deactivate(0);
        }
    } else if changed {
        if let Some(m) = main {
            show_root(m);
            tail_call();
        }
    }
}

// canon 0x00610aa0: construct a cell-load wrapper.
#[derive(Default)]
pub struct CellWrapper {
    pub parent: u32,
    pub slot_a: Option<u32>,
    pub slot_b: Option<u32>,
    pub slot_c: Option<u32>,
    pub task: Option<u32>,
    pub flag1: bool,
    pub flag2: bool,
    pub flag3: bool,
    pub flag4: bool,
    pub flag5: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn cell_wrapper_new(
    owner: u32,
    parent: u32,
    level: i32,
    x: i16,
    y: i16,
    keep: bool,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    parent_world: &mut dyn FnMut(u32) -> u32,
    volatile_write: &mut dyn FnMut(bool),
    make_task: &mut dyn FnMut(u32, u32, i32, i32, i32, bool, bool) -> u32,
    task_start: &mut dyn FnMut(u32),
) -> CellWrapper {
    scope_enter(0x24);
    let mut w = CellWrapper {
        parent,
        ..Default::default()
    };
    w.slot_b = None;
    w.slot_a = None;
    w.slot_c = None;
    w.flag1 = false;
    w.flag2 = false;
    w.flag3 = false;
    let keep_inv = !keep;
    w.flag4 = keep_inv;
    w.flag5 = false;
    volatile_write(keep_inv);
    let world = parent_world(parent);
    let task = make_task(owner, world, x as i32, y as i32, level, false, keep_inv);
    w.task = Some(task);
    task_start(task);
    scope_exit();
    w
}

// canon 0x00618c70: initialise the hotkey wheel tiles.
#[derive(Default)]
pub struct Wheel {
    pub tile: Option<u32>,
    pub slots: [Option<u32>; 8],
    pub has_selection: bool,
    pub selected_hotkey: i32,
    pub selected_text: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn wheel_init(
    w: &mut Wheel,
    parent: Option<u32>,
    name_format: &str,
    hotkey_name: &str,
    text_name: &str,
    empty_text: &str,
    format_name: &mut dyn FnMut(&str, i32) -> String,
    child_of: &mut dyn FnMut(u32, &str) -> Option<u32>,
    trait_id: &mut dyn FnMut(&str, i32) -> i32,
    tile_value: &mut dyn FnMut(u32, i32, f32, i32),
    tile_text: &mut dyn FnMut(u32, i32, &str, i32),
) {
    let parent = match parent {
        Some(p) => p,
        None => return,
    };
    w.tile = Some(parent);
    for index in 0..8i32 {
        let name = format_name(name_format, index);
        w.slots[index as usize] = child_of(parent, &name);
    }
    w.selected_hotkey = trait_id(hotkey_name, -1);
    w.selected_text = trait_id(text_name, -1);
    w.has_selection = false;
    tile_value(parent, w.selected_hotkey, -1.0, 1);
    tile_text(parent, w.selected_text, empty_text, 1);
}
