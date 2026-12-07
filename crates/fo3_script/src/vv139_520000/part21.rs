//! Part 21: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0053ccf0 (canon 55150-55848): show the quest targets. With an
// active quest (getter evaluated again for the name), the quest name
// prints; the target list prints the no-targets line when missing,
// else the count line. The walk runs while the node exists and has an
// item (item getter evaluated twice per node): the door name starts
// as "Same cell/exterior"; with both the original and target
// references, the reference text is the single form when they are
// equal, else the carrying form; a door whose base type is 0x1c
// replaces the door text with its single form. Each target prints
// with its 1-based index. Without an active quest, the no-quest line
// prints. All formats read from the binary.
// ---------------------------------------------------------------------------

pub struct TargetNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn show_quest_targets(
    active_quest: &mut dyn FnMut() -> Option<usize>,
    quest_name: &mut dyn FnMut(usize) -> String,
    target_list: &mut dyn FnMut() -> Option<usize>,
    list_count: &mut dyn FnMut(usize) -> i32,
    nodes: &[TargetNode],
    original_of: &mut dyn FnMut(usize, bool) -> Option<usize>,
    door_of: &mut dyn FnMut(usize) -> Option<usize>,
    base_type: &mut dyn FnMut(usize) -> i32,
    base_of: &mut dyn FnMut(usize) -> usize,
    name_of: &mut dyn FnMut(usize) -> String,
    form_id: &mut dyn FnMut(usize) -> u32,
    print_line: &mut dyn FnMut(String),
) -> bool {
    if let Some(quest) = active_quest() {
        let quest_again = active_quest().expect("checked above");
        let name = quest_name(quest_again);
        print_line(format!("Active quest: {}", name));
        let _ = quest;
        let list = target_list();
        match list {
            None => print_line("No current targets".to_string()),
            Some(list_id) => {
                let count = list_count(list_id);
                print_line(format!("{} current targets", count));
            }
        }
        let mut index = 1i32;
        let mut current = list;
        while let Some(node_id) = current {
            let item = match nodes[node_id].item {
                Some(i) => i,
                None => break,
            };
            current = nodes[node_id].next;
            let mut reference_name = String::new();
            let mut door_name = "Same cell/exterior".to_string();
            let original = original_of(item, false);
            let target = original_of(item, true);
            if let (Some(target_id), Some(original_id)) = (target, original) {
                if target_id == original_id {
                    let name = name_of(original_id);
                    let id = form_id(original_id);
                    reference_name = format!("{} ({:08X})", name, id);
                } else {
                    let target_name = name_of(target_id);
                    let target_id_value = form_id(target_id);
                    let original_name = name_of(original_id);
                    let original_id_value = form_id(original_id);
                    reference_name = format!(
                        "{} ({:08X}) (carrying {} ({:08X}))",
                        target_name, target_id_value, original_name, original_id_value
                    );
                }
            }
            if let Some(door) = door_of(item) {
                let base = base_of(door);
                if base_type(base) == 0x1c {
                    let name = name_of(door);
                    let id = form_id(door);
                    door_name = format!("{} ({:08X})", name, id);
                }
            }
            print_line(format!(
                "Target {}:  Reference: {}, load door: {}",
                index, reference_name, door_name
            ));
            index += 1;
        }
    } else {
        print_line("No active quest".to_string());
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053cf40 (canon 35858-36366): equip an item from a script. Item,
// lock and silent are extracted (failure -> false). With an object:
// the actor is cast; noUnequip is lock > 0. With an item and an actor:
// the changes (extras getter) may hold an entry whose extra list is
// walked — the first extra passing its check takes the setter with
// noUnequip, clears the equip flag and breaks; the entry is deleted
// after the walk. When equipping proceeds, the equip call runs with
// (item, 1, 0, 1, noUnequip, 1); for the player and not silent, the
// message (item name and the equip setting text, a runtime setting
// value modelled as a seam input) is notified with the vault-boy icon
// (literal read from the binary) and duration 2.0 (float verified in
// the binary), followed by the player refresh, the process update
// (1, 0, 0) and the global call. A missing item prints the script
// error with the script editor id.
// ---------------------------------------------------------------------------

pub struct ExtraNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn equip_item_script(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut i32) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    changes_of: &mut dyn FnMut(usize) -> Option<usize>,
    entry_of: &mut dyn FnMut(usize, usize, i32) -> Option<usize>,
    entry_nodes: &[ExtraNode],
    entry_head: &mut dyn FnMut(usize) -> usize,
    extra_check: &mut dyn FnMut(usize, i32) -> bool,
    extra_set: &mut dyn FnMut(usize, bool),
    delete_entry: &mut dyn FnMut(usize),
    equip: &mut dyn FnMut(usize, usize, i32, i32, i32, bool, i32),
    player: usize,
    item_name: &mut dyn FnMut(usize) -> String,
    equip_setting_text: &str,
    notify: &mut dyn FnMut(String, i32, &str, i32, f32),
    player_refresh: &mut dyn FnMut(),
    process_update: &mut dyn FnMut(i32, i32, i32),
    global_call: &mut dyn FnMut(),
    script_editor_id: &mut dyn FnMut() -> String,
    error_print: &mut dyn FnMut(String),
) -> bool {
    let mut item: Option<usize> = None;
    let mut lock = 0i32;
    let mut silent = 0i32;
    if !extract(&mut item, &mut lock, &mut silent) {
        return false;
    }
    if let Some(obj) = object {
        let actor = cast_actor(obj);
        let no_unequip = lock > 0;
        match item {
            Some(item_id) => {
                if let Some(actor_id) = actor {
                    let mut do_equip = true;
                    if let Some(changes) = changes_of(actor_id) {
                        if let Some(entry) = entry_of(changes, item_id, 0) {
                            let mut node = Some(entry_head(entry));
                            while let Some(node_id) = node {
                                let extra = match entry_nodes[node_id].item {
                                    Some(e) => e,
                                    None => break,
                                };
                                if extra_check(extra, 0) {
                                    extra_set(extra, no_unequip);
                                    do_equip = false;
                                    break;
                                }
                                node = entry_nodes[node_id].next;
                            }
                            delete_entry(entry);
                        }
                    }
                    if do_equip {
                        equip(actor_id, item_id, 1, 0, 1, no_unequip, 1);
                        if actor_id == player && silent == 0 {
                            let name = item_name(item_id);
                            let message = format!("{} {}.", name, equip_setting_text);
                            notify(
                                message,
                                0,
                                "Interface\\\\Icons\\\\Message Icons\\\\glow_message_vaultboy_neutral.dds",
                                0,
                                2.0,
                            );
                            player_refresh();
                            process_update(1, 0, 0);
                            global_call();
                        }
                    }
                }
            }
            None => {
                let editor = script_editor_id();
                error_print(format!(
                    "SCRIPTS: EquipItem in script '{}' failed to generate an item.",
                    editor
                ));
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0053d170 (canon 35366-35857): unequip an item from a script.
// Form, count and flag are extracted (failure -> false). With an
// object: the actor is cast and the set flag is count > 0. With a
// form and an actor: the changes (from the object) may hold an extra
// for the form — its setter runs with false, the unequip call runs
// with (form, 1, 0, 1, set flag, 1), and for the player with flag 0
// the message (form name and the unequip setting text) is notified
// with the same icon and 2.0f, followed by the refresh, the process
// slot (1, 0, 0) and the global call. Without a form: the changes may
// hold a holder (looked up with the null form) — an existing list
// item takes the setter with the set flag; an empty list or a missing
// list creates a new extra, sets it, and adds it at the head (the
// missing-list path creates the list first); the holder is deleted
// after.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn unequip_item_script(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut i32) -> bool,
    object: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    changes_of: &mut dyn FnMut(usize) -> Option<usize>,
    extra_of: &mut dyn FnMut(usize, usize, i32) -> Option<usize>,
    extra_set: &mut dyn FnMut(usize, bool),
    unequip: &mut dyn FnMut(usize, usize, i32, i32, i32, bool, i32),
    player: usize,
    form_name: &mut dyn FnMut(usize) -> String,
    unequip_setting_text: &str,
    notify: &mut dyn FnMut(String, i32, &str, i32, f32),
    player_refresh: &mut dyn FnMut(),
    process_slot: &mut dyn FnMut(i32, i32, i32),
    global_call: &mut dyn FnMut(),
    holder_of: &mut dyn FnMut(usize, Option<usize>, i32) -> Option<usize>,
    holder_list: &mut dyn FnMut(usize) -> Option<usize>,
    list_item: &mut dyn FnMut(usize) -> Option<usize>,
    create_extra: &mut dyn FnMut() -> usize,
    create_list: &mut dyn FnMut(usize) -> usize,
    add_head: &mut dyn FnMut(usize, usize),
    delete_holder: &mut dyn FnMut(usize),
) -> bool {
    let mut form: Option<usize> = None;
    let mut count = 0i32;
    let mut flag = 0i32;
    if !extract(&mut form, &mut count, &mut flag) {
        return false;
    }
    if let Some(obj) = object {
        let actor = cast_actor(obj);
        let set_flag = count > 0;
        match form {
            Some(form_id) => {
                if let Some(actor_id) = actor {
                    if let Some(changes) = changes_of(obj) {
                        if let Some(extra) = extra_of(changes, form_id, 0) {
                            extra_set(extra, false);
                            unequip(actor_id, form_id, 1, 0, 1, set_flag, 1);
                            if actor_id == player && flag == 0 {
                                let name = form_name(form_id);
                                let message = format!("{} {}.", name, unequip_setting_text);
                                notify(
                                    message,
                                    0,
                                    "Interface\\\\Icons\\\\Message Icons\\\\glow_message_vaultboy_neutral.dds",
                                    0,
                                    2.0,
                                );
                                player_refresh();
                                process_slot(1, 0, 0);
                                global_call();
                            }
                        }
                    }
                }
            }
            None => {
                if let Some(changes) = changes_of(obj) {
                    if let Some(holder) = holder_of(changes, None, 0) {
                        match holder_list(holder) {
                            Some(list) => match list_item(list) {
                                Some(item) => {
                                    extra_set(item, set_flag);
                                }
                                None => {
                                    let new_extra = create_extra();
                                    extra_set(new_extra, set_flag);
                                    let list = holder_list(holder).expect("checked above");
                                    add_head(list, new_extra);
                                }
                            },
                            None => {
                                let list = create_list(holder);
                                let new_extra = create_extra();
                                extra_set(new_extra, set_flag);
                                let list_again = holder_list(holder).unwrap_or(list);
                                add_head(list_again, new_extra);
                            }
                        }
                        delete_holder(holder);
                    }
                }
            }
        }
    }
    true
}
