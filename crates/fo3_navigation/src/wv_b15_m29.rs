//! Twenty-ninth group of the 005e0000 block: the pending
//! reference sweep.

/// One pending item for the sweep.
pub struct PendingItem {
    pub token: u64,
    pub key: u64,
    pub process: Option<u64>,
}

/// 0x005e8a10: sweeps the pending list: an item whose key has a
/// map entry goes to the entry process (event) and joins the
/// removal list; otherwise an item with a process whose temporary
/// record checks out and is active goes to the create process
/// (event) and joins the removal list. After the walk, every
/// removal-list item is removed from the pending list (events),
/// and the removal array is destroyed (event).
pub fn sweep_pending(
    items: &[PendingItem],
    map_has: &dyn Fn(u64) -> bool,
    record_active: &dyn Fn(u64) -> bool,
    events: &mut Vec<(&'static str, u64)>,
) {
    let mut remove: Vec<u64> = Vec::new();
    for item in items {
        if map_has(item.key) {
            events.push(("process_entry", item.token));
            remove.push(item.token);
        } else if let Some(process) = item.process {
            if record_active(process) {
                events.push(("process_create", item.token));
                remove.push(item.token);
            }
        }
    }
    for token in remove {
        events.push(("list_remove", token));
    }
    events.push(("destroy_remove_list", 0));
}
