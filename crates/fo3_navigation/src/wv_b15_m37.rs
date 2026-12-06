//! Thirty-seventh group of the 005e0000 block: the keyed process,
//! the target drain, the record process, and the full clear.

/// One entry for the keyed process.
pub struct KeyedEntry {
    pub active: bool,
    pub handle: Option<u64>,
    pub comp: u64,
    pub items: Vec<u64>,
}

/// 0x005e7990: processes the list stored under a key: without a
/// list nothing happens. Each entry with the active flag first
/// flushes its items through get-or-create and the typed add
/// 0x21 (events) and clears them; an enabled manager with a target
/// and a handled entry calls the target's slot (event) and clears
/// the handle; the entry is processed, erased from the owner map,
/// and added to the set (events). The holder reset (0x005e7470)
/// then runs on the list (event), and the re-read list is walked
/// again: bounds flag (events), active entries gather sources
/// (0x005e7120) whose keys go through get-or-create and the typed
/// add 0x11 into the entry (events), the attachment body runs when
/// enabled (event), and the entry is unprocessed (event).
pub fn process_keyed_list(
    entries: Option<Vec<KeyedEntry>>,
    enabled: bool,
    has_target: bool,
    reload: &dyn Fn() -> Vec<KeyedEntry>,
    gather: &dyn Fn(u64) -> Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) {
    let entries = match entries {
        Some(e) => e,
        None => return,
    };
    for entry in &entries {
        if entry.active {
            for item in &entry.items {
                events.push(("get_or_create", *item));
                events.push(("typed_add_21", *item));
            }
            events.push(("clear_items", entry.comp));
        }
        if enabled && has_target {
            if let Some(handle) = entry.handle {
                events.push(("call_target", handle));
            }
        }
        events.push(("process_entry", entry.comp));
        events.push(("erase_owner", entry.comp));
        events.push(("set_add", entry.comp));
        events.push(("release_entry", entry.comp));
    }
    events.push(("holder_reset", 0));
    let entries2 = reload();
    for entry in &entries2 {
        events.push(("bounds_flag", entry.comp));
        if entry.active {
            if let Some(sources) = gather(entry.comp) {
                for key in sources {
                    events.push(("get_or_create", key));
                    events.push(("typed_add_11", key));
                    events.push(("entry_add", key));
                }
            }
        }
        if enabled {
            events.push(("attach", entry.comp));
        }
        events.push(("unprocess_entry", entry.comp));
        events.push(("release_entry", entry.comp));
    }
    events.push(("release_list", 0));
}

/// One target for the drain.
#[derive(Clone, Copy)]
pub struct DrainTarget {
    pub key: u64,
    pub ready: bool,
}

/// 0x005e8390: drains the target list: an empty list returns
/// false. The walk repeatedly scans from the head for the first
/// ready target: a group is created (event) and keyed; a
/// successful holder reset (0x005e7470, seam returning the group's
/// items) gathers each item's sink (0x005e7120) whose keys go
/// through get-or-create and the typed add 0x30 into the item's
/// list (events); the key is erased and the group stored (events)
/// and the result set true. The target is removed from the list
/// (event) whether or not the reset succeeded, and the scan
/// restarts. Returns whether any group was stored.
pub fn drain_targets(
    targets: &mut Vec<DrainTarget>,
    group_items: &dyn Fn(u64) -> Option<Vec<u64>>,
    gather: &dyn Fn(u64) -> Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    if targets.is_empty() {
        return false;
    }
    let mut result = false;
    loop {
        let position = targets.iter().position(|t| t.ready);
        let target = match position {
            Some(p) => targets[p],
            None => break,
        };
        events.push(("create_group", target.key));
        if let Some(items) = group_items(target.key) {
            for item in items {
                if let Some(sink) = gather(item) {
                    for key in sink {
                        events.push(("get_or_create", key));
                        events.push(("typed_add_30", key));
                        events.push(("item_add", key));
                    }
                }
            }
            events.push(("erase_key", target.key));
            events.push(("store_group", target.key));
            result = true;
        }
        events.push(("release_group", target.key));
        let p = targets.iter().position(|t| t.key == target.key).unwrap();
        targets.remove(p);
        events.push(("list_remove", target.key));
    }
    result
}

/// One item for the record process.
pub struct RecordItem {
    pub token: u64,
    pub wrap: u64,
    pub split: bool,
}

/// 0x005e8650: processes a record: its entry is fetched or created
/// (creation runs the holder reset 0x005e7470 and stores the
/// entry, events). Each entry item is registered in the item map
/// by its wrap (event), both apply seams run on the wrap (events),
/// an active wrap is submitted (event), the bounds flag and the
/// conditional attachment run (events), and a split item gathers
/// parts (0x005e7120) whose keys go through get-or-create and the
/// typed add 0x10 into its children (events).
pub fn process_record(
    entry_items: Option<Vec<RecordItem>>,
    created_items: &dyn Fn() -> Vec<RecordItem>,
    owner_flag: bool,
    is_active: &dyn Fn(u64) -> bool,
    gather: &dyn Fn(u64) -> Option<Vec<u64>>,
    events: &mut Vec<(&'static str, u64)>,
) {
    let items = match entry_items {
        Some(items) => items,
        None => {
            events.push(("create_entry", 0));
            events.push(("holder_reset", 0));
            events.push(("store_entry", 0));
            created_items()
        }
    };
    for item in &items {
        events.push(("map_set", item.wrap));
        events.push(("apply_a", item.wrap));
        events.push(("apply_b", item.wrap));
        if is_active(item.wrap) {
            events.push(("submit_item", item.token));
        }
        events.push(("bounds_flag", item.token));
        if owner_flag {
            events.push(("attach", item.token));
        }
        if item.split {
            if let Some(parts) = gather(item.token) {
                for key in parts {
                    events.push(("get_or_create", key));
                    events.push(("typed_add_10", key));
                    events.push(("child_add", key));
                }
            }
        }
        events.push(("release_item", item.token));
    }
    events.push(("release_entry", 0));
}

/// One item group for the full clear.
pub struct ClearGroup {
    pub key: u64,
    pub items: Vec<ClearItem>,
}

/// One item for the full clear.
pub struct ClearItem {
    pub token: u64,
    pub resources: Vec<Option<u64>>,
}

/// 0x005e8d50: the full clear: for each map group, each item whose
/// key has no node in the node list attaches its source through
/// both attach seams (events); each loadable resource of the item
/// is processed (0x005c1610, events). Then all four maps and all
/// four node lists are cleared (events), the object list clears
/// (0x005e3010), both objects reset (0x005e8c20 with false), and a
/// valid trailing pointer has its sub-object cleared (event)
/// before the valid flag drops.
pub fn full_clear(
    groups: &[ClearGroup],
    node_has_key: &dyn Fn(u64) -> bool,
    has_trailing: bool,
    valid: &mut bool,
    events: &mut Vec<(&'static str, u64)>,
) {
    for group in groups {
        for item in &group.items {
            if !node_has_key(group.key) {
                events.push(("attach_a", item.token));
                events.push(("attach_b", item.token));
            }
            for resource in &item.resources {
                if let Some(res) = resource {
                    events.push(("process_resource", *res));
                    events.push(("release_resource", *res));
                }
            }
            events.push(("release_item", item.token));
        }
    }
    for name in ["clear_map1", "clear_map2", "clear_map3", "clear_map4"] {
        events.push((name, 0));
    }
    for name in ["clear_nodes1", "clear_nodes2", "clear_nodes3", "clear_nodes4"] {
        events.push((name, 0));
    }
    events.push(("clear_object_list", 0));
    events.push(("reset_object_a", 0));
    events.push(("reset_object_b", 0));
    if *valid {
        if has_trailing {
            events.push(("clear_trailing", 0));
        }
        *valid = false;
    }
}
